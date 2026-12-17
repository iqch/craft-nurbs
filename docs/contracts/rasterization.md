# Rasterization contract

## Request and result

`raster::Request { view: Affine, x: i32, y: i32, width: u32, height: u32, threads: u16 }` defines an integer ROI in global pixel coordinates. `view` maps the coordinate system of the supplied geometry to the global pixel grid. Local output pixel (i,j) samples the global pixel center (x+i+0.5,y+j+0.5), mapped back through the inverse transform. Width and height must be nonzero; transform and inverse must be finite. The current two-pixel halo limits each dimension to u16::MAX-4 and total expanded area to 4,194,304 pixels. Split large requests into tiles or scanlines (`height=1`). Preserve the same global transform and change only ROI origin/size across requests.

`Raster { width, height, pixels: Vec<u8> }` contains tightly packed row-major RGBA8, stride width*4 bytes, premultiplied display-sRGB and transparent background. Alpha is linear coverage/opacity. `Raster::rgba32f()` only expands the same bytes to [0,1]; it does not linearize or recover precision. For a linear premultiplied compositor, unassociate RGB at nonzero alpha, convert straight RGB using the agreed display-sRGB transfer function, then premultiply again in the target space. At alpha zero use zero RGB. Do not apply sRGB decoding directly to premultiplied channels. The current standalone path uses the shared Craft NURBS color types/conversions; host-wide color-management equivalence still needs validation. Do not assume native HDR or native f32 output.

## Preparation and entry points

- `PreparedCurve::new(&Curve, tolerance, steps)` then `rasterize(Request)`: minimal native fill and plain/colored stroke. Curve placement is baked into prepared geometry. Set `view` from the prepared coordinate system; do not reapply `Curve::xf`.
- `PreparedRegion::new(&Region, &impl Sources, tolerance)` then `rasterize(Request, &Paint)`: internally applies the region frame.
- `PreparedArea::new(&Area)` and `rasterize`/`rasterize_with`, or `rasterize_area_material`: independent face rendering and host resource sampling. Host performs face blend operations.
- `sdf_meta::render` then `rasterize_meta`: caller applies SDF composition frame to the request view.
- `rasterize_fill` samples a path using a straight-alpha sRGB callback in the geometry coordinate system. `paint_sampler` handles solid and gradient paints; pattern paints need a host sampler. `rasterize_quads` renders a clipped mesh/colored strip. `draw_colored_quads` is the lower-level existing Vello draw adapter. `over` composites equal-sized premultiplied RGBA8 rasters in the current representation; it is not a general linear-light blend engine.

Retain prepared geometry between requests for identical native state, and invalidate on geometry, style, transform, linked input, resource or relevant color-management changes. Host owns cache synchronization, scheduling, clipping and final composition. `threads` feeds the existing shared worker policy (small jobs may remain serial; worker cap 64); Vello itself is configured serial in standalone context creation. Existing process-level worker controls remain for compatibility, including `CRAFT_NURBS_RENDER_THREADS` when calling `default_threads`.

## Validation status and limitations

The ROI convention is implemented with a two-pixel halo and cropping. A regression test compares a small rectangular full-frame subsection to a separately rendered ROI. Exact parity for all stroke/mesh/region inputs, large tile boundaries, scanlines and visual parity with every host is not yet established. No performance claims are made; scanline calls may repeat preparation inside the raster backend and should be benchmarked. Host patterns, full appearance, layer effects, native f32/linear rendering and GPU backends are outside CN.002's standalone contract.

## Gradient changes in CN.002

The upstream gradient implementation adds Conic and Diamond geometry, hue-direction interpolation and Pad/Repeat/Reflect spread with a repeat count. `Gradient::sample(t)` samples stops; use `Gradient::spread_param(geom.param_at(kind, p))` to map geometry to the stop parameter first. The standalone `paint_sampler` and SDF component fill sampler now use that mapping. Freeform sampling is unchanged. The current portable sampler does not add upstream UI/renderer's optional dithering; RGBA8/alpha and ROI contracts are unchanged. Colored NURBS longitudinal RGBA profiles retain their existing semantics and are not redefined as spatial gradient spread.

CN.002 also rejects device-space quad outlines wider or taller than 2^24 pixels in the shared draw path, rather than flattening an unbounded off-screen outline. The host retains its existing fallback when the shared draw routine returns false.

## Explicit longitudinal detail (CN.003)

`PreparedCurve::new_with_sampling(&Curve, tolerance, view, SamplingOptions)` supplies the output pixel metric at preparation time. For colored strokes it uses the new shared length-bounded sampler. Native fill and ordinary stroke still use the existing Bezier/path-ops representation; their geometry tolerance is a separate setting. General consumers that need length-bounded polylines may call `NurbsPath::sample_by_length` directly. The legacy `PreparedCurve::new(..., steps)` remains available.

Use the same global `view` when rasterizing full frames, tiles and scanlines; prepare once and reuse. Cache keys must include the full relevant linear transform, sampling options, source and style revision (not just ROI size or zoom scalar). Reprepare when the metric or quality changes; the prepared object does not enforce this automatically. A pure translation does not require resampling. No wire, color format, alpha or ROI convention changes in CN.003.


## Per-request parallel rendering (CN.004)

`Request.threads` is a per-call ceiling: 0/1 = serial CPU raster work; 2..64 = up to that many active library pixel/band jobs; values above 64 are capped. A shared Rayon pool (or a host-installed Rayon pool on a synchronous call) executes native work. Small pixel jobs stay serial under the existing 32K-work-per-worker policy; band count, memory caps and pool availability may also reduce concurrency. No new dedicated Rayon pool per request, no mutation of process defaults. The host must coordinate total CPU budget across concurrent requests. WASM remains serial; background streaming is native-only.

- `rasterize_fill_parallel(outline, request, even_odd, sample: impl Fn(Point) -> [f32; 4] + Sync)` uses the same full-ROI coverage mask and disjoint row shading. `PreparedCurve::rasterize`, `PreparedRegion::rasterize` and `PreparedArea::rasterize` use it automatically. `PreparedArea::rasterize_with_parallel` and `prepare::rasterize_area_material_parallel` accept immutable resource callbacks. `rasterize_fill`, `PreparedArea::rasterize_with` and the image callback of `rasterize_area_material` preserve their stateful serial contracts. Parallel samplers can be invoked out of order and must be reentrant and deterministic. Resolve assets and build immutable caches on the host before rendering; avoid GUI calls, stateful sampling or per-pixel global locks.
- Existing quad row shading and Region `sample_mask` already use the shared worker policy. `PreparedMeta::new(&sdf_meta::Rendered, subdivisions)` caches the tessellated mesh and outline; `rasterize(Request)` uses the existing quad path. Keep the existing source-over order for translucent overlaps. No shared mutable Vello contexts across jobs.
- Standalone coverage and edge spreading remain serial inside a single ordinary ROI call. For full pipeline concurrency, use independent band jobs via the APIs below. Each job has its own Vello context and original two-pixel halo, and uses the same global transform. Geometry/Meta tessellation can be reused, although the backend may still transform quads and prepare paints in each band. Caller-scoped CMS is captured and installed on workers and the stream coordinator; restore the prior context afterwards. Hold the host's document/resources immutable during a render.

### Banded output

```rust
// use craft_nurbs::raster::{self, BandOptions, Request};
// Given a prepared object and global request:
// let options = BandOptions { rows_per_band: 128 };
// let full = raster::render_roi(request, options, |r| prepared.rasterize(r))?;
// raster::render_bands(request, options, |r| prepared.rasterize(r), |band| {
//     // band.x, band.y: global origin. band.raster: finished RGBA8 block.
//     // Copy or composite only the delivered rows.
//     Ok(())
// })?;
```

`render_roi` assembles one image and requires the existing 4 MP halo-inclusive request limit. `render_bands` accepts larger heights (including 4K/8K frames), without allocating the whole image; width remains <=65531 and global integer pixel coordinates must fit i32. Band height is at most `rows_per_band` (default 128, nonzero), reduced as required by each child's halo/size budget. The last band may be shorter. For wider regions split horizontally in the host. Concurrent batches contain at most the requested workers and a 4 MP sum of expanded band extents; this is a result-buffer budget, not a total working-set/RSS bound. Within a multi-band batch, child `Request.threads=1` prevents nested library fan-out. If the batch has one band, it retains the original worker limit. Render closure must honor the child request. Indexed collection preserves top-to-bottom delivery; `emit` runs serially on the calling thread, after a batch finishes. Partial earlier bands may already be delivered on error; do not mark a frame complete until `Ok(())`.

### Native background stream

```rust
// use craft_nurbs::raster::{self, BandOptions, StreamEvent};
// use std::sync::Arc;
// let prepared = Arc::new(prepared);
// let stream = raster::stream_bands(request, BandOptions::default(),
//     move |r| prepared.rasterize(r))?;
// loop {
//     match stream.recv()? {
//         StreamEvent::Band(band) => { /* commit rows in global coordinates */ }
//         StreamEvent::Finished => break,
//         StreamEvent::Failed(message) => return Err(message.into()),
//     }
// }
```

The render closure must be `Fn(Request) -> Result<Raster, String> + Sync + Send + 'static`. Move an Arc snapshot into it; borrow-free ownership keeps the host responsive and safe across shutdown. No async runtime required. `RasterStream::recv`, `recv_timeout`, and `try_recv` use standard mpsc error types. For UI, poll `try_recv` without blocking; Empty means no event yet, disconnection before a terminal event is an error. Two queued events plus one bounded batch may be outstanding. Each `Band` is final for its ROI; bands are delivered in increasing global y, after all jobs in a batch finish. `Finished` signals success; `Failed(String)` signals a returned renderer error. Drop the stream or call `cancel(self)` to request cancellation: no new batches start once cancellation is observed; an already-started batch can finish, and Drop does not join or interrupt a running sample. Dropping the receiver also unblocks a blocked send. Discard results belonging to an obsolete document/frame revision. Do not assume a panic is a normal terminal event; handle channel disconnection. A coordinator OS thread is additional to the raster worker ceiling, but does not multiply the active band jobs. Multiple streams require host-side resource budgeting.

### Validation and limitations

CN.004 keeps the existing wire schema, RGBA8 premultiplied display-sRGB output, geometry and pixel-sampling quality controls. New tests cover full-ROI serial/parallel shade equality, simple full-vs-banded coverage, negative origins, translucent quad order, Region and Areas samplers, ordered large ROI delivery, invalid requests, errors, background CMS/termination and concurrent-job budget. The Rust toolchain was not available when this delta was authored; compilation, tests, arbitrary curved/tiled seam parity, runtime performance and host integration remain unverified. Compare fixed band partitions across worker counts; confirm actual direct-vs-banded output for complex curves and all materials before enabling by default. Lower band height to expose more concurrent jobs or to reduce latency; larger bands may reduce repeated geometry setup. No guaranteed speedup or total-memory ceiling.

CN.006: the library does not inspect a product-specific environment variable. A host that previously used `VECTORCRAFT_RENDER_THREADS` must translate it in its own startup adapter to `set_default_threads` or explicit `Request.threads`. The generic `CRAFT_NURBS_RENDER_THREADS` applies only to `default_threads()`. Prefer per-request scheduling.

## CPU scheduling (CN.013)

A prepared curve with no fill can use its stroke raster directly. Opacity is applied after compositing, with an identity fast path. Ordinary gradients resolve geometry, spread and the stop search table once per sampler. Freeform and colored stroke interpolation keep their own sampling rules.

Large strips use ordered quad indices for each 512-pixel tile including the two-pixel halo. Worker rows use local pixel-center bounds. The last covered sample still wins within a ribbon. Each index has a budget of 1,048,576 entries, with an ordered full scan if exceeded. Host ink conversion remains on the calling thread. Callers should not depend on a conversion count for off-tile geometry.

### CN.015 Debris fill subtraction

Prepare the base and each evaluated Debris in the same coordinate space using PreparedCurve constructors. Call `base.apply_debris_cutout(binding, &mut debris)?` once per binding before tile rendering. With a periodic base, a visible Normal Debris and cutout enabled, the base fill loses the union of the cutters. Each cutter retains its own paint outside the original base. Both stroke outlines, paint bounds, opacity and compositing order stay intact. Other bindings retain normal rendering. For closed pasted holes use `rasterize_with_rule(request, true)`. Boolean errors leave both prepared inputs unchanged.
