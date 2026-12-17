## CN.017 - Correct publication manifest (2026-12-17)

Include the path implementation and remove unrelated CN.015 entries. Supersedes unpublished CN.016.

## CN.016 - Batch control positions (2026-12-17)

NurbsPath::with_control_positions updates all pieces in one pass. No schema changes.

## CN.015 - Debris cutouts (2026-12-17)

Optional cutout flag and prepared fill subtraction. Construct PreparedCurve with its constructors. Suggested commit: `CN.015: Add fill-only Debris cutouts on closed curves`.

Changed files

- `CHANGELOG.md`
- `README.md`
- `crates/craft-nurbs/src/curve_file.rs`
- `crates/craft-nurbs/src/prepare.rs`
- `crates/craft-nurbs/tests/curve_file.rs`
- `docs/contracts/README.md`
- `docs/contracts/curve-json.md`
- `docs/contracts/rasterization.md`
- `scripts/build/cargo-output.ps1`

## CN.014 - cumulative publication allowlist (2026-12-16)

- Include docs/contracts/colored-nurbs.md and docs/integration.md from the supplied CN.012 snapshot alongside all CN.013 paths. The two documents remain in place. Unrelated tracked and staged changes are still rejected.
- Apply over CN.013. No Rust, dependency or validation step changes.

## CN.013 - curve evaluation and CPU raster optimizations (2026-12-16)

- Update validated private control copies in place for transforms and Pasted materialization.
- Use four stack slots for de Boor evaluation and reuse the position/RGBA result in RGB sampling. Keep HSV interpolation separate.
- Skip absent fills, use a standalone stroke raster directly and skip the identity opacity pass. Prepare ordinary gradient geometry, spread and stop lookup once per sampler.
- Extract nonempty spans locally for display paths, including local degree elevation. Keep clamping at periodic seams and the existing display limits.
- Index quads by strip tile and worker band in source order, retaining the two-pixel halo and a bounded fallback.
- Public interfaces, dependency versions, JSON and parameter maps are unchanged. No validation or timing results for this revision. Compare rational outlines, periodic seams and tiled translucent ribbons before publication.

## CN.012 — documentation synchronization (2026-12-16)

- Update README, contract index, compatibility and integration guide to describe CN.008–CN.011 and the supplied AniCraft R239 source candidate without claiming host adoption of CN.011.
- Advance revision publication metadata and reviewed documentation allowlist. No geometry, dependency, package version or envelope changes. No new build/test result.

## CN.011 — stable public parameter landmarks during Corner edits (2026-12-16)

- Preserve the public Greville parameter landmarks of all authored controls when toggling corners, including the cyclic seam, while rebuilding the affected internal rational pieces. Track public control order by index, not coincident position.
- Serialize an optional monotone `parameter_map` in joined paths. Old paths without it retain their saved evaluation; older readers do not preserve the new map. Keep the map through control edits, transforms, attachment materialization and shape-preserving refinement.
- Apply the public mapping consistently to knots, color, rational length sampling, and exact pasted outline ranges (including the stored periodic seam). Debris uses the same base-only evaluation. Keep all authored attachment coordinates and scale values unchanged on a corner toggle.
- Add regressions for unequal splits, periodic corners and coincident CVs, legacy JSON, parameter maps, refinement, attachment materialization, pasted seam/outline agreement and rational sampling. Standalone validation and host integration pending.

## CN.010 — base-only Debris guide correction (2026-12-05)

- Use base NURBS evaluation for every DebrisFrames operation; pasted geometry no longer affects length, projection, tangent/normal frames or materialization.
- Add regressions for all paste modes, changed/disabled/removed pastes, nested and closed children, base edits and periodic seams. Keep rendering, source data and JSON schema unchanged.
- Existing anchors authored against the former composed guide may need host-side rebinding. Validation and publication remain gated on the existing build workflow.

## CN.009 — colored stroke compositing correction candidate (2026-12-03)

- Change colored-quad rasterization to avoid repeated alpha accumulation within one stroke ribbon while retaining authored ordering between strokes.
- Add raster regression coverage in `crates/craft-nurbs/tests/bands.rs`.
- Update the strict Windows publish allowlist and revision label; tests, optimized build, and automatic publication remain gated on successful warning-free validation. This is a candidate until run on the maintainer's machine.

## CN.008 — 2026-12-02

- Added `length_opacity` (normalized arc-length profile) to native Colored NURBS independently of the existing transverse `opacity` profile. Existing serialized curves default to constant opacity 1 along length. RGB is unchanged by opacity modulation.
- Increased adaptive sampling support for length-profile key positions.

# Changelog

## CN.007 — native curve JSON interchange candidate (2026-12-01)

- Add versioned `CurveFile` with native curve records, recursive pasted subtrees and file-local debris bindings, including phase sources, binding reference contours, anchor coordinates and blend/mapping settings.
- Add string, stream and file JSON APIs, validation, bounded I/O and round-trip checks. Native geometry and ObjectSet storage schema 1 are unchanged; external host artwork/resource resolution is not included.
- Promote the existing locked serde_json dependency to runtime use; no new dependency version or product package. Keep package version 0.23.0. Add regressions for native state, I/O and malformed data.
- Advance the revision allowlist and commit message, preserve validation-before-commit/push, and stop rerunning the one-time CN.005 quarantine. Standalone build and host integration pending.

## CN.006 — independent package boundary candidate (2026-11-30)

- Withdraw the unvalidated CN.005 0.25.1 import and restore the supplied CN.004 snapshot. Restore its dependency pins and old `bounds()` semantics.
- Rename the three owned support packages to `craft-nurbs-geom`, `craft-nurbs-color`, and `craft-nurbs-pathops`; migrate Rust imports and workspace package version to 0.23.0. Keep the public `craft_nurbs::{geom,color,pathops}` facade and schema 1.
- Replace the product-specific default thread environment key with `CRAFT_NURBS_RENDER_THREADS`; host adapters translate old settings. No NURBS algorithm changes.
- Preserve attribution, historical swatch identifiers and legacy ICC profile names; these are data compatibility, not application dependencies.
- Guard the lockfile against product package identities and quarantine the withdrawn candidate-only files by SHA256. Restore the maintainer-authorized automatic revision commit and normal origin push after successful tests, doctests and release build. Check-only remains non-publishing; no automatic tags. Standalone and host checks pending.

## CN.004 — parallel ROI and progressive raster bands candidate (2026-11-27)

- Honor `Request.threads` for immutable fill/gradient, Region alpha and Areas material samplers; preserve serial `FnMut` APIs. Existing colored quad/Meta row shading stays ordered.
- Add `BandOptions`, `render_roi`, `render_bands` and native `stream_bands`; bound concurrent bands and queue, deliver top to bottom, avoid nested library worker fan-out. Propagate caller-scoped color management to all workers.
- Add reusable `PreparedMeta`, native worker error/cancellation handling, and tests for ROI, overlap, scoped CMS, budget and ordered delivery. No new dependencies or wire-format changes.
- Cumulative delta includes CN.003. Windows tests, release build and local revision-labelled commit pending; no tag or host migration.

## CN.003 — output-pixel arc-length sampling candidate (2026-11-27)

- Add shared rational knot-span sampling with explicit maximum segment length and deviation in the full output-pixel metric; preserve original parameters and editable source geometry.
- Add `ColorStroke::strip_with_sampling` and `PreparedCurve::new_with_sampling`; retain legacy parameter-grid APIs, existing wire schema and dependencies.
- Add geometry, paste, periodic, quality and raster ROI regressions. Windows release build succeeded (13.04 s, zero warnings/errors); tests and host migration pending.
- Automate the check/test, release build and revision-labelled local commit workflow in build.cmd. Stop on diagnostics or failures; stage only the explicit delta file list, never push or tag automatically.

## CN.002 — upstream 0.24.1 integration (2026-11-26)

- Import upstream geometry, color and path operations; retain NURBS re-exports and standalone test support.
- Adopt chunked Anchors, bounded flattening, curvature, new gradients and path operations. Pin upstream craft-libs and its linesweeper; share the upstream ecolor/emath revisions.
- Adapt native paint and SDF samplers to gradient spread. Add flat anchor wire and spread regressions.
- Bump workspace packages to 0.22.0 for Rust API changes. ObjectSet envelope schema remains 1; new paints are not guaranteed to downgrade.
- Subsequently validated on Windows (906 passed, one ignored); published v0.2.0 at `21a29737b1fd432074923d0f5a118a4329a90f82` and integrated in VectorCraft VC.044.

## CN.001 — initial extraction (2026-11-26)

- Extract the five shared runtime packages from the VectorCraft VC.036 source state; keep package names and version 0.21.0.
- Create an independent workspace and replace geometry/pathops testkit dependencies with a geometry-only test-support package. Retain relocated NURBS regression tests; omit inactive duplicate source trees.
- Preserve standalone ObjectSet schema 1, host adapters, and existing CPU RGBA8 rendering algorithms. No intentional algorithm or wire-format changes.
- Add English contracts, host integration guidance, a public API example, Windows stdout-only build/test scripts and a Windows/Linux CI workflow.
- Preserve upstream licensing and attribution. Seed Cargo.lock from the source dependency graph; final standalone resolution, compilation, runtime validation and host migration remain pending.
