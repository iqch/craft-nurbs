# Craft NURBS

**CN.017 — Batch control positions**

Craft NURBS is a GUI-independent Rust workspace for editable rational B-spline geometry, native vector objects, colored strokes, distance-based regions, partitioned areas, SDF Meta compositions and CPU rasterization. It is intended to be shared by VectorCraft, AniCraft and ComposeCraft. A host may embed the native objects in its own document or graph without depending on another application's executable or document engine.

CN.001 (tag v0.1.0) passed the standalone Windows release build and 512 tests (one ignored). CN.002 (tag v0.2.0) passed the standalone Windows build and 906 tests (one ignored) and is used by VectorCraft VC.044. CN.003 adds opt-in length-bounded sampling and passed the Windows release build; workspace tests and the local commit are not confirmed. CN.004 adds parallel ROI rendering and native background band streams; validation pending. Keep hosts pinned to their validated revision until migrated. No native float32 renderer, GPU backend, C ABI or Python binding is supplied by this revision.

Set `binding.cutout = true` and call `base.apply_debris_cutout(&binding, &mut debris)?` on prepared curves before rendering tiles. See [rasterization](docs/contracts/rasterization.md).

## Packages

| Cargo package | Role |
| --- | --- |
| `craft-nurbs` | Primary native model, host adapters, preparation and CPU rasterization API |
| `craft-nurbs-math` | Validated NURBS mathematics and editable topology |
| `craft-nurbs-geom` | Common paths and geometry types, including compatibility re-exports |
| `craft-nurbs-color` | Color models, gradients, paints and color management |
| `craft-nurbs-pathops` | Boolean operations, shape partitioning and stroke outlines |
| `craft-nurbs-test-support` | Standalone geometric test helpers; not a runtime dependency |

CN.006 renames the three extracted support packages to neutral identities. All six workspace packages use version 0.23.0; the ObjectSet schema stays 1. CN.005 (upstream 0.25.1 import) was withdrawn and is not a release.

## Build and test

Requires Rust 1.95 or later, Cargo, and access to crates.io and the pinned storytold/craft-libs and egui Git sources for the initial dependency download. No adjacent VectorCraft checkout, Python, Qt, FFmpeg or GUI runtime is required by the workspace manifests.

Apply CN.017 over CN.015 or CN.016. The Windows build workflow validates before Git publication. From the repository root:

```powershell
.\scripts\build\check.cmd
.\scripts\build\build.cmd
```

CN.006 already handled quarantine of the withdrawn CN.005 candidate. The CN.007 entry points no longer run that one-time migration. They verify that the lockfile has no product package identities. `check.cmd` runs workspace tests and doctests; `build.cmd` runs them and the optimized release build. All Cargo commands use `--locked`; CN.007 retains the CN.006 lockfile and moves the already resolved serde_json from dev to runtime use. If Cargo rejects it, inspect the mismatch before changing dependency pins. `check.cmd` never changes Git. After all checks and release build pass without diagnostics, `build.cmd` stages only the reviewed revision paths, creates a revision-labelled commit when needed, and pushes the current branch to the verified `origin` (iqch/craft-nurbs), without force or tags. Unrelated staged files or tracked edits outside the delta (except unstaged local `.gitignore`) block publication. Untracked local files are not added. A failed push retains the local commit and returns failure; retry after resolving the remote issue. Do not clean target. For validation without Git publication, run `powershell -NoProfile -File scripts/build/cargo-output.ps1 validate` from the root.

Equivalent Cargo commands:

```sh
cargo test --locked --workspace --all-targets
cargo test --locked --workspace --doc
cargo build --locked --workspace --release
```

Stop on errors or warnings. The automatic commit message is: `CN.017: Batch update NURBS path positions`.

## Use from another application

Use the public `craft_nurbs` API and its `geom`, `color` and `pathops` re-exports when practical. All hosts must resolve the shared types from the same Cargo source within one dependency graph. Do not mix types from different package identities. A host may retain its own geometry/color/pathops packages and adapt them explicitly at its NURBS boundary. The following is a local development example for sibling checkouts:

```toml
[dependencies]
craft-nurbs = { path = "../craft-nurbs/crates/craft-nurbs" }
```

The relative path is relative to the manifest containing the dependency; adjust it for nested host crates. In a host workspace, prefer a root `[workspace.dependencies]` entry and `craft-nurbs.workspace = true` in the consuming crate. For regular builds, use a Git dependency pinned to a verified commit or release tag (see [compatibility contract](docs/contracts/compatibility.md)). The validated baseline is v0.2.0; No later release tag is confirmed by the supplied snapshots; CN.005 was withdrawn.

## Native curve JSON files

Use `CurveFile::new(curve)`, `save_json` and `load_json` for an editable native curve bundle, including all pasted subtrees. Supply file-local source records and live debris bindings to transfer native debris phases, references and anchors without depending on a host document. For in-memory exchange use `to_json` / `from_json`. See [curve JSON contract](docs/contracts/curve-json.md) for exact fields, limits and host responsibilities. Arbitrary host artwork and external resource resolution are not part of this format.

## Native geometry and attachment changes (CN.008–CN.011)

- CN.008: independent longitudinal `length_opacity` for Colored NURBS, sampled by normalized arc length; existing data defaults to constant 1. The transverse opacity profile remains separate.
- CN.009: colored ribbon rasterization avoids repeated alpha accumulation within one stroke ribbon; authored ordering between strokes remains.
- CN.010: `DebrisFrames` uses base-only evaluation, even when the path contains Pasted curves. Existing anchors projected against a formerly composed guide may require host-side rebinding; the library does not migrate them automatically.
- CN.011: public CV parameter landmarks and the periodic seam survive Corner toggles using an optional serialized `parameter_map` on joined paths. The internal rational pieces/knots may change; attached geometry still follows actual base deformation. Evaluation, color, sampling and exact pasted ranges use the same public mapping. Legacy paths without a map retain their existing evaluation; old readers may discard new maps and must not edit/round-trip mapped paths. Adding/removing CVs, closure changes and fresh topology construction are not covered by the Corner-preservation guarantee.

Pasted and Debris remain distinct: open Pasted replacement ranges on a common base must be disjoint; closed Pasted contours and Debris can overlap. The shared library supplies geometry, binding and portable data; the host owns animation channels, phase/attachment editing UI, key isolation, extraction workflow and Undo. See [geometry](docs/contracts/geometry.md), [native curve JSON](docs/contracts/curve-json.md) and [host integration](docs/integration.md). CN.012 changes documentation and publication revision metadata only; it introduces no new algorithm or schema.

## Output-pixel sampling

```rust
use craft_nurbs::SamplingOptions;

let quality = SamplingOptions { max_segment_length_px: 2.0, max_deviation_px: 0.25 };
// Given a native path and an object-to-pixel transform:
// let samples = path.sample_by_length(object_to_pixels, quality)?;
// Given a Curve and a global raster view:
// let prepared = PreparedCurve::new_with_sampling(&curve, 0.025, view, quality)?;
```

The limit is a maximum centerline subarc length, not a minimum spacing or fixed increment in `u`. See [geometry](docs/contracts/geometry.md) and [rasterization](docs/contracts/rasterization.md) for boundaries, limits and cache rules.

## Parallel and progressive ROI rendering (CN.004)

Choose a global `Request` with `threads` set per call. 0 or 1 selects serial raster work; larger values are ceilings (up to 64), not a guaranteed number of active CPUs. Prepared Curve/Region/Area rendering uses parallel immutable paint/alpha sampling; Colored NURBS and Meta retain the existing parallel quad shader. Use `raster::render_roi` to additionally parallelize coverage across independent bands within the existing single-result ROI limit. Use `render_bands` to consume an arbitrarily tall ROI incrementally, or native `stream_bands` to receive completed bands asynchronously with a bounded queue.

```rust
use craft_nurbs::raster::{self, BandOptions, Request};
// Given `prepared: PreparedCurve` and the global pixel-space `view`:
// let request = Request { view, x: 0, y: 0, width: 1920, height: 1080, threads: 8 };
// let image = raster::render_roi(request, BandOptions::default(), |band| prepared.rasterize(band))?;
```

For host-owned scheduling, set `threads: 1` on the individual tile or scanline requests. Use `rasterize_fill_parallel`, `PreparedArea::rasterize_with_parallel` and `rasterize_area_material_parallel` for immutable `Fn + Sync` resource callbacks. Existing stateful `FnMut` image/fill callbacks remain serial. See [rasterization](docs/contracts/rasterization.md) for thread limits, color context, delivery order, cancellation, memory, and validation status. `PreparedMeta` lets hosts reuse tessellation across requests. No change to geometry sampling or pixel representation in CN.004.

## Integration workflow

1. Read [the contract index](docs/contracts/README.md) at the exact commit selected by the host's Cargo manifest and lockfile.
2. Create or deserialize native curves and compositions. Resolve stable IDs and resources through the supplied host adapters.
3. Evaluate animation in the host, prepare geometry when relevant inputs change, and reuse prepared geometry for rendering.
4. Render a full image, tile or scanline with global pixel coordinates. Composite in the host using its documented alpha and color-space conversion policy.
5. Keep native data for later editing; do not treat a tessellation or bitmap as the source of truth.

The current CPU output is tightly packed, premultiplied display-sRGB RGBA8. Expanding bytes to f32 does not create a high-precision linear-light image. See the [rasterization contract](docs/contracts/rasterization.md) before integrating a compositor.

## Documentation and maintenance

- [Contract index](docs/contracts/README.md) — stable entry point for humans and integration agents.
- [Host integration guide](docs/integration.md) — VectorCraft, AniCraft and ComposeCraft migration and acceptance checks.
- [Roadmap](docs/roadmap.md) — planned work, not implemented features.
- [AGENTS.md](AGENTS.md) — repository rules for future changes.
- [CHANGELOG.md](CHANGELOG.md) — revision history.
- `crates/craft-nurbs/examples/native_curve.rs` — public API example; `examples/empty-object-set.json` — minimal storage envelope.

The source and contracts in this repository are the authoritative shared implementation after hosts migrate. Changes to public interfaces or behavior must include contract updates and tests. See [upstream migration](docs/upstream-0.24.1.md) for the exact API changes, provenance, and validation gates.

## License

MIT OR Apache-2.0. This is a downstream extraction from VectorCraft; see [NOTICE](NOTICE), the license files and upstream attribution in `docs/provenance/`. No application logos, fonts or other GUI assets are included.
