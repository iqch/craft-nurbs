# Rasterization contract

## Request and result

`raster::Request { view: Affine, x: i32, y: i32, width: u32, height: u32, threads: u16 }` defines an integer ROI in global pixel coordinates. `view` maps the coordinate system of the supplied geometry to the global pixel grid. Local output pixel (i,j) samples the global pixel center (x+i+0.5,y+j+0.5), mapped back through the inverse transform. Width and height must be nonzero; transform and inverse must be finite. The current two-pixel halo limits each dimension to u16::MAX-4 and total expanded area to 4,194,304 pixels. Split large requests into tiles or scanlines (`height=1`). Preserve the same global transform and change only ROI origin/size across requests.

`Raster { width, height, pixels: Vec<u8> }` contains tightly packed row-major RGBA8, stride width*4 bytes, premultiplied display-sRGB and transparent background. Alpha is linear coverage/opacity. `Raster::rgba32f()` only expands the same bytes to [0,1]; it does not linearize or recover precision. For a linear premultiplied compositor, unassociate RGB at nonzero alpha, convert straight RGB using the agreed display-sRGB transfer function, then premultiply again in the target space. At alpha zero use zero RGB. Do not apply sRGB decoding directly to premultiplied channels. The current standalone path uses the existing VectorCraft color types/conversions; host-wide color-management equivalence still needs validation. Do not assume native HDR or native f32 output.

## Preparation and entry points

- `PreparedCurve::new(&Curve, tolerance, steps)` then `rasterize(Request)`: minimal native fill and plain/colored stroke. Curve placement is baked into prepared geometry. Set `view` from the prepared coordinate system; do not reapply `Curve::xf`.
- `PreparedRegion::new(&Region, &impl Sources, tolerance)` then `rasterize(Request, &Paint)`: internally applies the region frame.
- `PreparedArea::new(&Area)` and `rasterize`/`rasterize_with`, or `rasterize_area_material`: independent face rendering and host resource sampling. Host performs face blend operations.
- `sdf_meta::render` then `rasterize_meta`: caller applies SDF composition frame to the request view.
- `rasterize_fill` samples a path using a straight-alpha sRGB callback in the geometry coordinate system. `paint_sampler` handles solid and gradient paints; pattern paints need a host sampler. `rasterize_quads` renders a clipped mesh/colored strip. `draw_colored_quads` is the lower-level existing Vello draw adapter. `over` composites equal-sized premultiplied RGBA8 rasters in the current representation; it is not a general linear-light blend engine.

Retain prepared geometry between requests for identical native state, and invalidate on geometry, style, transform, linked input, resource or relevant color-management changes. Host owns cache synchronization, scheduling, clipping and final composition. `threads` feeds the existing shared worker policy (small jobs may remain serial; worker cap 64); Vello itself is configured serial in standalone context creation. Existing process-level worker controls remain for compatibility, including `VECTORCRAFT_RENDER_THREADS` when calling `default_threads`.

## Validation status and limitations

The ROI convention is implemented with a two-pixel halo and cropping. A regression test compares a small rectangular full-frame subsection to a separately rendered ROI. Exact parity for all stroke/mesh/region inputs, large tile boundaries, scanlines and visual parity with every host is not yet established. No performance claims are made; scanline calls may repeat preparation inside the raster backend and should be benchmarked. Host patterns, full appearance, layer effects, native f32/linear rendering and GPU backends are outside CN.002's standalone contract.

## Gradient changes in CN.002

The upstream gradient implementation adds Conic and Diamond geometry, hue-direction interpolation and Pad/Repeat/Reflect spread with a repeat count. `Gradient::sample(t)` samples stops; use `Gradient::spread_param(geom.param_at(kind, p))` to map geometry to the stop parameter first. The standalone `paint_sampler` and SDF component fill sampler now use that mapping. Freeform sampling is unchanged. The current portable sampler does not add upstream UI/renderer's optional dithering; RGBA8/alpha and ROI contracts are unchanged. Colored NURBS longitudinal RGBA profiles retain their existing semantics and are not redefined as spatial gradient spread.

CN.002 also rejects device-space quad outlines wider or taller than 2^24 pixels in the shared draw path, rather than flattening an unbounded off-screen outline. The host retains its existing fallback when the shared draw routine returns false.

## Explicit longitudinal detail (CN.003)

`PreparedCurve::new_with_sampling(&Curve, tolerance, view, SamplingOptions)` supplies the output pixel metric at preparation time. For colored strokes it uses the new shared length-bounded sampler. Native fill and ordinary stroke still use the existing Bezier/path-ops representation; their geometry tolerance is a separate setting. General consumers that need length-bounded polylines may call `NurbsPath::sample_by_length` directly. The legacy `PreparedCurve::new(..., steps)` remains available.

Use the same global `view` when rasterizing full frames, tiles and scanlines; prepare once and reuse. Cache keys must include the full relevant linear transform, sampling options, source and style revision (not just ROI size or zoom scalar). Reprepare when the metric or quality changes; the prepared object does not enforce this automatically. A pure translation does not require resampling. No wire, color format, alpha or ROI convention changes in CN.003.
