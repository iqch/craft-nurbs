# Craft NURBS

**CN.003 — output-pixel arc-length sampling candidate**

Craft NURBS is a GUI-independent Rust workspace for editable rational B-spline geometry, native vector objects, colored strokes, distance-based regions, partitioned areas, SDF Meta compositions and CPU rasterization. It is intended to be shared by VectorCraft, AniCraft and ComposeCraft. A host may embed the native objects in its own document or graph without depending on another application's executable or document engine.

CN.001 (tag v0.1.0) passed the standalone Windows release build and 512 tests (one ignored). CN.002 (tag v0.2.0) passed the standalone Windows build and 906 tests (one ignored) and is used by VectorCraft VC.044. CN.003 adds opt-in length-bounded sampling and passed the Windows release build; workspace tests remain pending. Keep hosts pinned to their validated revision until migrated. No native float32 renderer, GPU backend, C ABI or Python binding is supplied by this revision.

## Packages

| Cargo package | Role |
| --- | --- |
| `craft-nurbs` | Primary native model, host adapters, preparation and CPU rasterization API |
| `craft-nurbs-math` | Validated NURBS mathematics and editable topology |
| `vectorcraft-geom` | Common paths and geometry types, including compatibility re-exports |
| `vectorcraft-color` | Color models, gradients, paints and color management |
| `vectorcraft-pathops` | Boolean operations, shape partitioning and stroke outlines |
| `craft-nurbs-test-support` | Standalone geometric test helpers; not a runtime dependency |

The five runtime packages retain the existing package names and version 0.22.0 for the API-breaking upstream integration. CN.003 is the development revision, not the Cargo package version or the storage schema version.

## Build and test

Requires Rust 1.95 or later, Cargo, and access to crates.io and the pinned storytold/craft-libs and egui Git sources for the initial dependency download. No adjacent VectorCraft checkout, Python, Qt, FFmpeg or GUI runtime is required by the workspace manifests.

For each revision, run checks and tests, then an optimized release build, then commit the validated revision locally. Stop at any failure or warning.

### Windows (from the repository root)

```powershell
.\scripts\build\build.cmd
```

`build.cmd` runs all workspace tests and doctests, then the release build, then stages and commits only the files listed for the current delta in `scripts/build/cargo-output.ps1`. It reports each stage and the resulting commit hash; it exits nonzero if any Cargo command fails or reports warnings/errors, or if Git fails. Unrelated staged files or unfinished Git operations block the workflow. Other unstaged local files are left alone; inspect the remaining status after the run. The current local commit message is `CN.003: Add arc-length sampling and pixel-space quality controls`. Running again without changes does not create an empty commit. No push or tag is performed. Run `scripts\build\check.cmd` for tests only, without committing. The scripts use the existing target directory and locked dependencies, and stream diagnostics to stdout without extra log files.

### Other platforms

Run the equivalent commands in order, stopping at each failure or warning:

```sh
cargo test --workspace --all-targets
cargo test --workspace --doc
cargo build --workspace --release
```

Then review, stage and commit the intended changes using the revision-specific message above. The optional public API example can be run with `cargo run -p craft-nurbs --example native_curve`.

CN.003 does not change the dependency graph. Preserve the validated CN.002 lockfile. CI is configured for Windows and Linux; inspect actual results before tagging a release.

## Use from another application

Use the public `craft_nurbs` API and its `geom`, `color` and `pathops` re-exports when practical. All hosts must resolve the shared types from the same Cargo source within one dependency graph. Do not mix a copied geometry crate with the Git dependency. The following is a local development example for sibling checkouts:

```toml
[dependencies]
craft-nurbs = { path = "../craft-nurbs/crates/craft-nurbs" }
```

The relative path is relative to the manifest containing the dependency; adjust it for nested host crates. In a host workspace, prefer a root `[workspace.dependencies]` entry and `craft-nurbs.workspace = true` in the consuming crate. For regular builds, use a Git dependency pinned to a verified commit or release tag (see [compatibility contract](docs/contracts/compatibility.md)). The validated baseline is v0.2.0; CN.003 has no release tag yet.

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
