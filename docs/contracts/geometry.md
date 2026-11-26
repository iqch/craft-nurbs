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
