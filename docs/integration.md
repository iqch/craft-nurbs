# Host integration guide

This describes the intended integration procedure, not already completed host migrations. CN.002/v0.2.0 is the validated baseline used by VC.044. CN.003 adds opt-in length-bounded sampling and awaits validation; existing consumers should stay on their pinned release until migrated.

## Shared workflow

1. Build and test this repository independently. Review Cargo's first resolution, fix diagnostics, commit the lockfile and pin a known commit after validation.
2. In the host repository, point dependencies to the same shared commit (or a coordinated local checkout during development). Remove old duplicate workspace members and switch old import paths to re-exports or the shared packages. Audit the host's test helpers and direct dependencies before removal; they may still be needed for host-specific tests.
3. Preserve the host document format. Integrate the native Rust types and host adapters, resolve identifiers and image resources, and compare visual output and save/reopen behavior. The standalone ObjectSet is optional; it does not automatically migrate a host document.
4. Keep edit/animation state in the host. Prepare on change, reuse geometry across ROI requests, render and composite with the host color/alpha contract. Test the actual consumer build.
5. Changes to shared algorithms go to this repository. Changes to UI, timeline, graph evaluation, host document or caching orchestration go to the host repository. Link to the pinned contracts from host documentation.

## VectorCraft

Use the existing compatibility re-exports and `AreaHost`, `AreaAppearance`, `RasterResource`, `StrokeSource`, `region::Sources` and SDF source resolver. The existing app renderer may call the shared low-level colored quad implementation with its own ink callback. Retain old document semantics and the cached Region mask adapter until parity is demonstrated. Check corner/periodic/pasted editing, colored strokes, linked and copied Areas materials, raster placement, SDF Meta contours, gradients, old document open/save/reopen and undo. Do not delete inactive or duplicate crates in VectorCraft until the external dependencies resolve correctly. Windows icon changes are a separate host task, not shared library work.

## AniCraft

Proposed integration: native NURBS data within symbols/frames; evaluate keyframes and instance transforms in the host and call shared preparation/rasterization. Keep original controls, weights, profiles and dependency IDs, not PNG or Bezier-only animation data. Test symbol nesting and placement, interpolation policy, topology changes, masks, opacity and temporal cache invalidation. The library does not supply keyframe interpolation, timeline ownership, or a GPU animation backend.

## ComposeCraft

Proposed integration: native curve objects as graph source data, with an image-generating node or equivalent host adapter. Store portable native state in the graph, use a prepared cache per input revision and evaluated time, and satisfy pull requests via `raster::Request`. Use global view/ROI consistently. Start with `PreparedCurve`, then colored strokes, Region, Areas and SDF Meta. The existing RGBA8 output can be used as a compatibility adapter with correct alpha/color conversion; do not claim float32 precision merely by expansion. Plan a native linear float32 rendering contract before production integration. Test full frame vs tile/scanline, negative ROI origin, nontrivial transform, transparent edges, invalidation and multithreaded requests. Benchmark repeated small ROIs and verify actual graph integration.

## Definition of a validated integration

Standalone Rust build/test results are recorded; the host resolves one source for shared types; old data remains readable; native objects round-trip; required rendered cases agree with the intended semantics; and known warnings/errors are handled. Report any remaining differences explicitly. Until then, the integration is experimental.

## CN.003 sampling integration

Use `SamplingOptions::default()` (2 px maximum length, 0.25 px deviation) as an initial interactive quality, or supply 1 px for finer rendering. Other hosts can choose quality per render/request policy. Pass `view * xf` to the raw sampler or separate `view`, `xf` to the strip API. Cache the resulting strip at the global output metric, not the tile dimensions. In VC.044, the host call in `crates/render/src/nurbs_color.rs` currently derives a `steps` count from bounding-box size and keys the cache by `f.px`. Migration must change that call and cache key together; retain `crates/doc/src/hit.rs` legacy hit-test behavior unless separately migrated. Do not switch the host to an unpublished or untested tag.
