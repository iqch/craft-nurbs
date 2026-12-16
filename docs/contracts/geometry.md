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

## Stable public control landmarks (CN.011)

`NurbsPath::control_parameters()` returns the public parameter landmark for each authored CV in public control order. It uses the Greville abscissae of the validated rational pieces (the average of the degree following knots). A smooth CV generally does not lie on the curve at this parameter; a Corner does. For a uniform periodic cubic with `n` controls, CV `i` initially has landmark `(i - 1) / n` modulo one, not `i / n`.

`toggle_corner(index)` preserves these public landmarks to floating-point precision, including the public seam on a closed path. It tracks the exact cyclic control permutation by index even when controls coincide. Affected pieces still rebuild their internal knot vectors and degree as needed, so the shape and arc length can change. Existing parameter-based Pasted and Debris coordinates remain in the same public address space; the attachments still follow the new shape and its tangent/normal frame. Absolute-length bindings can move when the base length changes. The existing finite-difference tangent convention remains in place at corners.

The optional joined-path `parameter_map` stores strictly increasing `[public_u, seam_relative_internal_u]` pairs with endpoints `[0,0]` and `[1,1]` and at most 4098 entries. Interpolation is piecewise affine. The existing `parameter_start` is applied after mapping, before selecting the internal piece. `evaluate`, `evaluate_color`, mapped knot/landmark breaks, rational sampling and pasted outline clipping all respect this map. `knots()` on mapped paths includes the public map breakpoints and deduplicates exact duplicates. Control edits, transforms, materialization and shape-preserving vertex insertion retain the map. `with_topology` remains a fresh topology constructor, and adding/removing controls or changing open/closed status can rebuild parameterization; these are not the Corner-preservation contract.

Missing `parameter_map` means the exact legacy parameterization; deserialization does not repair or migrate earlier corner edits. The composed outline range calculation now also respects the seam of legacy paths, correcting previous outline/anchor disagreement. Do not reopen newly mapped files in older libraries for editing, since they can ignore the new field. Package and envelope versions are unchanged; this is an additive native field. See [curve JSON](curve-json.md). The mapped Pasted frame-grid bound is 262145 entries to accommodate the added breakpoints. No raster or host dependency changes are introduced.

## Evaluation and display paths (CN.013)

The degree bound permits a four-control workspace for both de Boor evaluators. RGB sampling takes position and color from the same homogeneous evaluation. HSV retains its hue interpolation. Transforms and Pasted materialization update only cloned pieces and validate each changed control before rebuilding the path.

Display conversion extracts each nonempty span with the length sampler's homogeneous blossom and elevates degrees one and two locally. Periodic curves still use the clamped seam. The former refined-control count, display element and subdivision limits remain in force. Local extraction can change floating-point rounding near a tolerance threshold. Editable controls, knots, parameter maps and serialized data are unaffected.
