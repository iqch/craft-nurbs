//! Host-controlled ROI scheduling. All native pixel jobs share the existing Rayon pool.
//! Each band is an independent raster request with the original global transform and halo.
use crate::raster::{MESH_RASTER_MAX_PIXELS, Raster, Request};

/// Maximum number of rows in one delivered full-width band. A band is further limited by
/// the single-ROI allocation/halo budget. Independent of curve sampling quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BandOptions {
    pub rows_per_band: u32,
}
impl Default for BandOptions {
    fn default() -> Self { Self { rows_per_band: 128 } }
}

/// One finished, tightly packed raster in global output pixel coordinates.
#[derive(Debug, PartialEq, Eq)]
pub struct RasterBand {
    pub x: i32,
    pub y: i32,
    pub raster: Raster,
}

fn band_height(request: Request, options: BandOptions) -> Result<u32, String> {
    if request.width == 0 || request.height == 0 || options.rows_per_band == 0
        || request.width > u32::from(u16::MAX) - 4
        || i64::from(request.x) + i64::from(request.width) - 1 > i64::from(i32::MAX)
        || i64::from(request.y) + i64::from(request.height) - 1 > i64::from(i32::MAX) {
        return Err("invalid banded ROI dimensions, coordinates or band height".into());
    }
    let max_rows = (MESH_RASTER_MAX_PIXELS as u64 / (u64::from(request.width) + 4)).saturating_sub(4);
    let rows = options.rows_per_band.min(request.height).min(u32::from(u16::MAX) - 4).min(max_rows as u32);
    // Validate the largest child, including the global affine inverse and halo.
    Request { height: rows, ..request }.validate()?;
    Ok(rows)
}

fn batch_size(request: Request, rows: u32) -> usize {
    // Bound simultaneous result buffers (including halo). Scratch buffers depend on the
    // renderer and are not included in this budget. No per-request Rayon pool is created.
    let pixels = (u64::from(request.width) + 4) * (u64::from(rows) + 4);
    let memory_cap = (MESH_RASTER_MAX_PIXELS as u64 / pixels).max(1) as usize;
    let threads = if cfg!(target_arch = "wasm32") { 1 } else { usize::from(request.threads).clamp(1, 64) };
    threads.min(memory_cap)
}

fn render_one(request: Request, render: &impl Fn(Request) -> Result<Raster, String>) -> Result<RasterBand, String> {
    let raster = render(request)?;
    if raster.width != request.width || raster.height != request.height
        || raster.pixels.len() != request.width as usize * request.height as usize * 4 {
        return Err("band renderer returned incorrect raster dimensions".into());
    }
    Ok(RasterBand { x: request.x, y: request.y, raster })
}

fn render_batch(requests: &[Request], render: &(impl Fn(Request) -> Result<Raster, String> + Sync)) -> Vec<Result<RasterBand, String>> {
    let cms = craft_nurbs_color::cms::active();
    let draw = |&r: &Request| craft_nurbs_color::cms::with_active(cms.clone(), || render_one(r, render));
    #[cfg(not(target_arch = "wasm32"))]
    if requests.len() > 1 {
        use rayon::prelude::*;
        // Indexed collect preserves the request order, not the completion order.
        return requests.par_iter().map(draw).collect();
    }
    requests.iter().map(draw).collect()
}

fn run_bands(request: Request, options: BandOptions, render: &(impl Fn(Request) -> Result<Raster, String> + Sync), mut emit: impl FnMut(RasterBand) -> Result<(), String>, cancelled: impl Fn() -> bool) -> Result<(), String> {
    let rows = band_height(request, options)?;
    let batch = batch_size(request, rows);
    let cms = craft_nurbs_color::cms::active();
    let mut offset = 0u32;
    while offset < request.height {
        if cancelled() { return Err("band rendering cancelled".into()); }
        let mut requests = Vec::with_capacity(batch);
        while requests.len() < batch && offset < request.height {
            let height = rows.min(request.height - offset);
            let y = (i64::from(request.y) + i64::from(offset)) as i32;
            requests.push(Request { y, height, ..request });
            offset += height;
        }
        // Never run N inner workers for each of N parallel bands. For a single band,
        // allow the existing inner pixel parallelism to use the original request limit.
        if requests.len() > 1 {
            for r in &mut requests { r.threads = 1; }
        }
        for result in craft_nurbs_color::cms::with_active(cms.clone(), || render_batch(&requests, render)) {
            if cancelled() { return Err("band rendering cancelled".into()); }
            emit(result?)?;
        }
    }
    Ok(())
}

/// Render an arbitrary-height ROI as bounded full-width bands. Calls `emit` on the calling
/// thread, in strictly increasing global y order. The render closure may run concurrently.
/// Each invocation must render exactly the given request, including its thread ceiling.
/// Earlier bands may have been emitted when a later job or the receiver returns an error.
pub fn render_bands(request: Request, options: BandOptions, render: impl Fn(Request) -> Result<Raster, String> + Sync, emit: impl FnMut(RasterBand) -> Result<(), String>) -> Result<(), String> {
    run_bands(request, options, &render, emit, || false)
}

/// Assemble a single bounded ROI using the same band partition as `render_bands`.
/// For larger regions, consume bands instead of allocating a full output here.
pub fn render_roi(request: Request, options: BandOptions, render: impl Fn(Request) -> Result<Raster, String> + Sync) -> Result<Raster, String> {
    request.validate()?;
    let mut pixels = Vec::with_capacity(request.width as usize * request.height as usize * 4);
    render_bands(request, options, render, |band| { pixels.extend(band.raster.pixels); Ok(()) })?;
    Ok(Raster { width: request.width, height: request.height, pixels })
}

#[cfg(not(target_arch = "wasm32"))]
mod background {
    use super::{BandOptions, Raster, RasterBand, Request, band_height, run_bands};
    use std::time::Duration;
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, RecvError, RecvTimeoutError, TryRecvError}};

    /// Exactly one terminal event follows the bands on normal completion or a render error.
    /// A disconnected channel without a terminal event indicates an interrupted worker.
    #[derive(Debug)]
    pub enum StreamEvent { Band(RasterBand), Finished, Failed(String) }

    /// A bounded native worker stream. No async runtime required. Drop requests cancellation;
    /// the current batch may finish but no new batch will start. No blocking join in Drop.
    pub struct RasterStream {
        receiver: Receiver<StreamEvent>,
        cancelled: Arc<AtomicBool>,
    }
    impl RasterStream {
        pub fn recv(&self) -> Result<StreamEvent, RecvError> { self.receiver.recv() }
        pub fn recv_timeout(&self, timeout: Duration) -> Result<StreamEvent, RecvTimeoutError> { self.receiver.recv_timeout(timeout) }
        pub fn try_recv(&self) -> Result<StreamEvent, TryRecvError> { self.receiver.try_recv() }
        pub fn cancel(self) { drop(self); }
    }
    impl Drop for RasterStream {
        fn drop(&mut self) { self.cancelled.store(true, Ordering::Relaxed); }
    }

    /// Start an owned background render. The callback normally captures Arc<PreparedCurve>
    /// (or another immutable scene snapshot). At most two events queue ahead of the receiver,
    /// plus one bounded batch of render results. No application/UI callbacks from this worker.
    pub fn stream_bands(request: Request, options: BandOptions, render: impl Fn(Request) -> Result<Raster, String> + Sync + Send + 'static) -> Result<RasterStream, String> {
        band_height(request, options)?;
        let (sender, receiver) = mpsc::sync_channel(2);
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = Arc::clone(&cancelled);
        // The detached thread owns all of its inputs; dropping the receiver releases a
        // blocked send. Dropping the handle does not block the GUI or host scheduler.
        let cms = craft_nurbs_color::cms::active();
        let _worker = std::thread::Builder::new().name("craft-nurbs-bands".into()).spawn(move || {
            let result = craft_nurbs_color::cms::with_active(cms, || run_bands(request, options, &render,
                |band| sender.send(StreamEvent::Band(band)).map_err(|_| "band receiver disconnected".into()),
                || worker_cancelled.load(Ordering::Relaxed)));
            if !worker_cancelled.load(Ordering::Relaxed) {
                let terminal = match result { Ok(()) => StreamEvent::Finished, Err(e) => StreamEvent::Failed(e) };
                let _ = sender.send(terminal);
            }
        }).map_err(|e| format!("cannot start band renderer: {e}"))?;
        Ok(RasterStream { receiver, cancelled })
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use background::{RasterStream, StreamEvent, stream_bands};
