#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use craft_nurbs::{MeshQuad, color::{Color, cms}, geom::{Affine, Point, Rect, Shape}, raster::{self, BandOptions, Request}};
use std::sync::Arc;

fn request(threads: u16) -> Request {
    Request { view: Affine::IDENTITY, x: -13, y: -7, width: 512, height: 256, threads }
}
fn sampler(p: Point) -> [f32; 4] {
    [p.x as f32 / 512.0, p.y as f32 / 256.0, 0.25, 0.7]
}

#[test]
fn parallel_fill_matches_mutable_serial_sampler_with_scoped_cms() {
    let outline = Rect::new(-20.0, -20.0, 600.0, 300.0).to_path(0.01);
    let settings = cms::ColorSettings { rgb: cms::DISPLAY_P3.into(), ..Default::default() };
    let profile = Arc::new(cms::Cms::new(&settings).unwrap());
    let sample = |p: Point| {
        assert!(Arc::ptr_eq(&cms::active(), &profile));
        let [r,g,b] = Color::rgb(0.8, p.y.max(0.0) as f32 / 256.0, 0.15).to_rgb();
        [r,g,b,0.7]
    };
    cms::with_active(profile.clone(), || {
        let serial = raster::rasterize_fill(&outline, request(1), false, sample).unwrap();
        for threads in [0,1,2,4] {
            let parallel = raster::rasterize_fill_parallel(&outline, request(threads), false, sample).unwrap();
            assert_eq!(serial, parallel);
        }
    });
}

#[test]
fn ordered_bands_and_full_roi_match_for_rectangular_coverage() {
    let outline = Rect::new(0.25, 1.5, 482.75, 222.5).to_path(0.01);
    let options = BandOptions { rows_per_band: 31 };
    let render = |r| raster::rasterize_fill_parallel(&outline, r, false, sampler);
    let serial = render(request(1)).unwrap();
    for threads in [0,1,2,4,64] {
        let r = request(threads);
        let image = raster::render_roi(r, options, render).unwrap();
        assert_eq!(serial, image);
        let mut y = r.y;
        raster::render_bands(r, options, render, |band| {
            assert_eq!((band.x,band.y), (r.x,y));
            assert!(band.raster.height <= 31);
            y += band.raster.height as i32;
            Ok(())
        }).unwrap();
        assert_eq!(y, r.y + r.height as i32);
    }
}

#[test]
fn colored_quads_keep_overlap_order_at_different_thread_counts() {
    let outline = Rect::new(0.0, 0.0, 512.0, 256.0).to_path(0.01);
    let quad = |color, x0, x1| MeshQuad {
        pts: [Point::new(x0,0.0), Point::new(x1,0.0), Point::new(x1,256.0), Point::new(x0,256.0)],
        color, opacity: 0.6, corners: [(color,0.6);4],
    };
    let quads = [quad(Color::rgb(1.0,0.0,0.0),0.0,350.0), quad(Color::rgb(0.0,0.0,1.0),160.0,512.0)];
    let r = Request { x: 0, y: 0, ..request(1) };
    let render = |r| raster::rasterize_quads(&outline, &quads, r, 1.0, true, false);
    let serial = render(r).unwrap();
    assert!(serial.pixels.chunks_exact(4).any(|p| p[3] > 0));
    assert_eq!(serial, render(Request { threads: 4, ..r }).unwrap());
    let options = BandOptions { rows_per_band: 64 };
    assert_eq!(raster::render_roi(r, options, render).unwrap(), raster::render_roi(Request { threads: 4, ..r }, options, render).unwrap());
}

#[test]
fn overlapping_colored_ribbon_mesh_pieces_apply_alpha_once() {
    let outline = Rect::new(0.0, 0.0, 128.0, 128.0).to_path(0.01);
    let quad = |color, left, right| MeshQuad {
        pts: [Point::new(left, 0.0), Point::new(right, 0.0), Point::new(right, 128.0), Point::new(left, 128.0)],
        color, opacity: 0.5, corners: [(color, 0.5); 4],
    };
    let red = quad(Color::rgb(1.0, 0.0, 0.0), 0.0, 95.0);
    let blue = quad(Color::rgb(0.0, 0.0, 1.0), 40.0, 128.0);
    let request = Request { x: 0, y: 0, width: 128, height: 128, ..request(1) };
    let solo = raster::rasterize_quads(&outline, &[blue], request, 1.0, true, false).expect("solo");
    let combined = raster::rasterize_quads(&outline, &[red, blue], request, 1.0, true, false).expect("combined");
    let pixel = (64 * 128 + 64) * 4;
    let a = solo.pixels[pixel + 3] as i32;
    let b = combined.pixels[pixel + 3] as i32;
    assert!((a - b).abs() <= 2, "internal quad overlap should not multiply one stroke alpha: {a} vs {b}");
}

#[test]
fn large_roi_is_delivered_without_full_allocation() {
    let r = Request { width: 1024, height: 5000, ..request(4) };
    assert!(r.validate().is_err());
    let mut rows = 0;
    raster::render_bands(r, BandOptions { rows_per_band: 500 }, raster::transparent, |b| {
        assert_eq!(b.y, r.y + rows as i32);
        rows += b.raster.height;
        Ok(())
    }).unwrap();
    assert_eq!(rows, r.height);
    let impossible = Request { y: i32::MAX, ..r };
    assert!(raster::render_bands(impossible, BandOptions::default(), raster::transparent, |_| Ok(())).is_err());
    assert!(raster::render_bands(r, BandOptions { rows_per_band: 0 }, raster::transparent, |_| Ok(())).is_err());
}

#[test]
fn band_errors_and_receiver_stop_propagate() {
    let r = request(1);
    let options = BandOptions { rows_per_band: 16 };
    let mut emitted = 0;
    let result = raster::render_bands(r, options, |child| {
        if child.y > r.y { Err("test failure".into()) } else { raster::transparent(child) }
    }, |_| { emitted += 1; Ok(()) });
    assert_eq!(emitted, 1);
    assert_eq!(result.unwrap_err(), "test failure");
    let result = raster::render_bands(r, options, raster::transparent, |_| Err("stop".into()));
    assert_eq!(result.unwrap_err(), "stop");
    let wrong = raster::render_bands(r, options, |_| Ok(raster::Raster { width: 1, height: 1, pixels: vec![0;4] }), |_| Ok(()));
    assert!(wrong.is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn async_stream_preserves_cms_order_and_reports_completion() {
    use raster::StreamEvent;
    use std::time::Duration;
    let settings = cms::ColorSettings { rgb: cms::DISPLAY_P3.into(), ..Default::default() };
    let profile = Arc::new(cms::Cms::new(&settings).unwrap());
    let expected = profile.clone();
    let r = request(4);
    let stream = cms::with_active(profile, || raster::stream_bands(r, BandOptions { rows_per_band: 37 }, move |child| {
        assert!(Arc::ptr_eq(&cms::active(), &expected));
        raster::transparent(child)
    })).unwrap();
    let mut rows = 0;
    loop {
        match stream.recv_timeout(Duration::from_secs(30)).unwrap() {
            StreamEvent::Band(band) => { assert_eq!(band.y,r.y+rows as i32); rows += band.raster.height; }
            StreamEvent::Finished => break,
            StreamEvent::Failed(e) => panic!("{e}"),
        }
    }
    assert_eq!(rows, r.height);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn async_stream_reports_render_error() {
    use raster::StreamEvent;
    use std::time::Duration;
    let stream = raster::stream_bands(request(2), BandOptions::default(), |_| Err("test error".into())).unwrap();
    assert!(matches!(stream.recv_timeout(Duration::from_secs(30)).unwrap(), StreamEvent::Failed(e) if e == "test error"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn concurrent_band_jobs_respect_request_budget() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap();
    let active = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    let r = Request { height: 32, ..request(2) };
    pool.install(|| raster::render_bands(r, BandOptions { rows_per_band: 16 }, |r| {
        assert_eq!(r.threads, 1);
        let count = active.fetch_add(1, Ordering::SeqCst) + 1;
        peak.fetch_max(count, Ordering::SeqCst);
        let start = std::time::Instant::now();
        while peak.load(Ordering::SeqCst) < 2 && start.elapsed() < std::time::Duration::from_secs(2) {
            std::thread::yield_now();
        }
        let out = raster::transparent(r);
        active.fetch_sub(1, Ordering::SeqCst);
        out
    }, |_| Ok(()))).unwrap();
    assert_eq!(peak.load(Ordering::SeqCst), 2);
}
