# Geometry contract

Use `craft_nurbs::{ControlPoint, NurbsCurve, NurbsPath, NurbsError, NurbsPaste, PasteAnchor, PasteMode}` and `craft_nurbs::geom` for shared geometry types. The mathematics can also be used directly from `craft-nurbs-math`.

- `ControlPoint::new(Point, weight)` creates a point with white RGBA. Position is f64 in caller-defined geometry units. Weights are positive (validated range 1e-100..=1e100), not zero or negative; RGBA is unassociated display color in [0,1].
- `NurbsCurve::new(degree, controls, knots)` validates an explicitly supplied clamped curve. Degree 1 through 3, at least two and at most 4096 control points, degree below the point count. `from_controls` selects the automatic degree. Use `periodic_from_controls` for a smooth periodic curve.
- `NurbsPath` stores a joined path of rational pieces with shared corner controls, or a smooth periodic curve. `with_topology(controls, corners, periodic)` rebuilds automatic-degree segments. Corners are indices in the logical control list, not additional independent Bezier handles. Topology rebuilds may reshape the curve. Do not confuse them with shape-preserving refinement.
- Evaluation uses the normalized curve domain; `evaluate`, `evaluate_control` (on a curve) and `evaluate_color` (on a path) return validated results. `insert_knot` refines in homogeneous coordinates without changing the underlying curve; insertion has parameter/multiplicity constraints. Use the actual `insert_vertex` implementations for editing behavior. Not all topology-changing operations are shape preserving.
- `NurbsPath::to_bezpath(tolerance)` produces an approximation/derived path for downstream operations. It is not a replacement for rational source data. Tolerance is in geometry units, not automatically in pixels.
- Pasted curves retain native nested sources and anchor/interval semantics. Use `paste_curve`, `paste_closed_curve`, `with_pastes`, `materialize_at`, `replace_source_at` and `source_at` rather than modifying derived flattened data. See the paste implementation for validation and supported modes.

`NurbsError` distinguishes invalid sizes, controls, knots, parameters, multiplicities, joins, pastes and numerical limits. Hosts must handle errors and not assume arbitrary external data is valid.

Storage uses Serde: `NurbsPath` supports the legacy single-curve representation and the joined representation containing pieces, periodic state, optional start ordering and pastes. Derived control/corner caches are reconstructed. Do not hand-author a different knot representation or serialize internal caches. Use Rust serialization and round-trip tests. Existing geometry property tests are retained.

## Common editable paths (CN.002)

`geom::SubPath::anchors` is now `geom::Anchors`, a chunked copy-on-write sequence. Use `SubPath::new(Vec<Anchor>, closed)` to construct from a vector, `SubPath::of(Anchors, closed)` to share chunks, `.iter()`/`.iter_mut()` for traversal, `.contiguous()` for a temporary slice view and `.to_vec()` for an owned vector. Direct assignments and struct literals with a `Vec<Anchor>` need `.into()`. `Anchors` serializes as a flat sequence, not chunks; the upstream reader also bounds the number of anchors. The NURBS math/paste controls are unaffected by this change. Upstream bounded flattening and additional curvature algorithms are part of the common geometry.

## Length-bounded sampling (CN.003)

`NurbsPath::sample_by_length(object_to_pixels, SamplingOptions)` returns ordered `CurveSample { u, point, length_px }`. The original normalized `u` and source-space point are retained; `length_px` is the cumulative chord-length estimate in output pixels. `SamplingOptions` defaults to `max_segment_length_px: 2.0` and `max_deviation_px: 0.25`; both must be positive finite values. `sample_by_length_with_parameters` additionally accepts required normalized parameters, e.g. attribute keys. It is independent of the stored curve and does not insert editable knots or modify serialization.

The sampler decomposes nonempty B-spline knot spans in homogeneous coordinates and chooses approximately equal arc-length segments using rational Bezier subdivision. With positive weights the transformed control polygon provides a conservative bound on subarc length, and its distances from the endpoint chord bound geometric deviation. Shorter segments are expected at span boundaries, corners, seams, open pasted interval boundaries and high curvature; exact globally equidistant sampling is neither promised nor desirable there. Length is measured after the linear part of the full object-to-output transform (rotation, scale, shear, anisotropic scale); translation and ROI origin do not affect sampling. The main composed contour includes materialized open pasted children, reversed intervals and periodic seams. Closed pasted contours are separate outlines and are not included in this single parameter-domain result. The current legacy `to_bezpath(tolerance)` remains unchanged; it still preserves exact polynomial cubics where possible and handles separate closed outlines.

The sample limit is 32,769 points, span limit 32,768, and prefix search is bounded. Invalid input or a requested precision that cannot be represented within these bounds returns an error instead of silently increasing the requested length cap. Arc length itself is not analytically integrated. Floating point accuracy and performance require host testing, especially for extreme weights, large transforms and very long curves.

CN.007 provides a separate [JSON file API](curve-json.md) for complete native curve bundles. Existing path Serde representations and recursive pasted-source validation are unchanged.

## Debris guide (CN.010)

`nurbs::debris::DebrisFrames` always uses the authored base `NurbsPath::evaluate` and base knots, including the public parameter seam. Pasted NURBS (open, closed, enabled, disabled or nested) never influence frame positions, tangent/normal directions, projection, guide length or parameter/length conversion. Adding, moving, scaling or disabling a paste must not move attached debris. Base edits still deform debris. The visible composed outline and colored/raster sampling retain their existing pasted-curve behavior.

Existing `DebrisAnchor` values and the JSON format are unchanged. Bindings generated with the old composed-guide semantics may need to be rebuilt by the host from the authored source and binding-time base reference; this library does not silently migrate saved anchors or invalidate host caches.
