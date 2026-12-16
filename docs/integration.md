# Host integration guide

This describes integration procedures and the supplied source-candidate status, not completed host acceptance. CN.002/v0.2.0 is the validated baseline used by VC.044. CN.003 adds opt-in length-bounded sampling (release build passed, tests/commit unconfirmed); CN.004 adds per-request parallel and progressive raster APIs, validation pending; existing consumers should stay on their pinned release until migrated.

## Shared workflow

1. Build and test this repository independently. Review Cargo's first resolution, fix diagnostics, commit the lockfile and pin a known commit after validation.
2. Pin the neutral NURBS packages to one verified commit. Host geometry, color and pathops may be separate application packages. Keep the host API and implement explicit conversion or share neutral types only when contracts match. Never replace an entire host workspace dependency just to add NURBS.
3. Preserve the host document format. Integrate the native Rust types and host adapters, resolve identifiers and image resources, and compare visual output and save/reopen behavior. The standalone ObjectSet is optional; it does not automatically migrate a host document.
4. Keep edit/animation state in the host. Prepare on change, reuse geometry across ROI requests, render and composite with the host color/alpha contract. Test the actual consumer build.
5. Changes to shared algorithms go to this repository. Changes to UI, timeline, graph evaluation, host document or caching orchestration go to the host repository. Link to the pinned contracts from host documentation.

## VectorCraft

Use the existing compatibility re-exports and `AreaHost`, `AreaAppearance`, `RasterResource`, `StrokeSource`, `region::Sources` and SDF source resolver. The existing app renderer may call the shared low-level colored quad implementation with its own ink callback. Retain old document semantics and the cached Region mask adapter until parity is demonstrated. Check corner/periodic/pasted editing, colored strokes, linked and copied Areas materials, raster placement, SDF Meta contours, gradients, old document open/save/reopen and undo. For VectorCraft 0.25.1 restore the local upstream geometry/color/pathops members and adapt the NURBS boundary; do not transplant its new API into this library. See [host boundary](contracts/host-boundary.md). Windows icon changes are a separate host task, not shared library work.

## AniCraft

Source candidate in AniCraft AC-R239: native NURBS data within symbols/frames, host-owned Timeline and keyed attachment/CV edits, signed scale, Debris phase insertion/extraction, and shared preparation/rasterization. R240 documents this source; no completed integration acceptance is claimed. Evaluate keyframes and instance transforms in the host. Keep original controls, weights, profiles and dependency IDs, not PNG or Bezier-only animation data. Test symbol nesting and placement, interpolation policy, topology changes, masks, opacity and temporal cache invalidation. The library does not supply keyframe interpolation, timeline ownership, or a GPU animation backend. The supplied AC-R239 lockfile still selects the earlier Git SHA `9b6a12d1d05183bf3e414a7fd3fa5e785c9e7ca3`; verify the published CN.011 or later commit, update the host dependency, rebuild and test before claiming the Corner fix in AniCraft. The host must preserve the optional parameter map through save/reopen, sampling and conversion; do not round-trip mapped files with older readers.

## ComposeCraft

Proposed integration: native curve objects as graph source data, with an image-generating node or equivalent host adapter. Store portable native state in the graph, use a prepared cache per input revision and evaluated time, and satisfy pull requests via `raster::Request`. Use global view/ROI consistently. Start with `PreparedCurve`, then colored strokes, Region, Areas and SDF Meta. The existing RGBA8 output can be used as a compatibility adapter with correct alpha/color conversion; do not claim float32 precision merely by expansion. Plan a native linear float32 rendering contract before production integration. Test full frame vs tile/scanline, negative ROI origin, nontrivial transform, transparent edges, invalidation and multithreaded requests. Benchmark repeated small ROIs and verify actual graph integration.

## Definition of a validated integration

Standalone Rust build/test results are recorded; the host resolves one source for shared types; old data remains readable; native objects round-trip; required rendered cases agree with the intended semantics; and known warnings/errors are handled. Report any remaining differences explicitly. Until then, the integration is experimental.

## CN.003 sampling integration

Use `SamplingOptions::default()` (2 px maximum length, 0.25 px deviation) as an initial interactive quality, or supply 1 px for finer rendering. Other hosts can choose quality per render/request policy. Pass `view * xf` to the raw sampler or separate `view`, `xf` to the strip API. Cache the resulting strip at the global output metric, not the tile dimensions. In VC.044, the host call in `crates/render/src/nurbs_color.rs` currently derives a `steps` count from bounding-box size and keys the cache by `f.px`. Migration must change that call and cache key together; retain `crates/doc/src/hit.rs` legacy hit-test behavior unless separately migrated. Do not switch the host to an unpublished or untested tag.

## CN.004 per-request scheduling

- VectorCraft: native prepared raster APIs and `render_roi` can use per-request worker ceilings. The current application still calls its existing low-level quad adapter and does not automatically migrate to banded rendering. Keep the host ink callback semantics, snapshot document geometry and color profile; measure large colored strokes and Region fields before adopting.
- AniCraft: use immutable evaluated snapshots, prepare once per frame/transform/quality, and choose the thread ceiling based on the host's concurrent frame/symbol render policy. Never schedule a full worker budget independently for each already-parallel host job.
- ComposeCraft: for pull/ROI or scanline evaluation under its own scheduler, call the prepared raster with `threads: 1` or a deliberately partitioned budget. For a large standalone pull, consume `render_bands` or `stream_bands` and use the delivered global x/y and tightly packed rows. Native float32 remains outside this API.
- PhotoCraft: possible integration, not yet implemented. A layer may reuse immutable preparation and request dirty rectangles, or stream a large region to a host-managed backing store. Do not write GUI resources from worker callbacks.

The band height is a scheduling/memory granularity, independent of `SamplingOptions`. A fixed band partition is recommended for reproducible comparisons; serial versus parallel band jobs retain the same overlap order. Validate seams on the actual host content and measure before tuning. Use `try_recv` from the GUI event loop and discard superseded streams by dropping the handle. See the [rasterization contract](contracts/rasterization.md).

CN.006 supersedes the CN.005 candidate. The previous whole-package replacement procedure is historical, not a prescription for future integrations.

## CN.007 native curve interchange

Export the native curve and recursively collect all supported debris phase source records, including dependencies between debris bindings. Assign file-local IDs and preserve coordinate frames, source ordering and profiles; import through `CurveFile::load_json` and remap into the host document. The format does not inspect a host document or render debris automatically. Reject unsupported host-only source artwork rather than silently dropping it. See [native curve JSON](contracts/curve-json.md).

## CN.008–CN.011 geometry acceptance across hosts

Test longitudinal opacity independently of transverse opacity, colored ribbon alpha at joins, and Debris base-only evaluation with enabled/disabled/changed pastes. For Corner, compare public CV landmarks and seam before/after toggles, especially a periodic four-control contour with an attached curve opposite the edited Corner. Check exact outline, anchors, color and sampling agreement, multiple corners, nested attachments, animation and JSON round-trip. A deformation due to actual shape change is expected; a parameter-address jump is not. Do not silently migrate legacy anchors or claim an unchanged internal knot vector. See [geometry](contracts/geometry.md#stable-public-control-landmarks-cn011), [curve JSON](contracts/curve-json.md) and [compatibility](contracts/compatibility.md). CN.012 only updates documentation and publication revision metadata.
