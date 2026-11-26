# Craft NURBS

**CN.002 — upstream geometry, color and path operations integration candidate**

Craft NURBS is a GUI-independent Rust workspace for editable rational B-spline geometry, native vector objects, colored strokes, distance-based regions, partitioned areas, SDF Meta compositions and CPU rasterization. It is intended to be shared by VectorCraft, AniCraft and ComposeCraft. A host may embed the native objects in its own document or graph without depending on another application's executable or document engine.

CN.001 (tag v0.1.0) passed the standalone Windows release build and 512 tests (one ignored). CN.002 is an unvalidated integration candidate for VectorCraft upstream 0.24.1; its build and tests must run before a new tag is published. Existing consumers should remain pinned to v0.1.0 until migrated. No native float32 renderer, GPU backend, C ABI or Python binding is supplied by this revision.

## Packages

| Cargo package | Role |
| --- | --- |
| `craft-nurbs` | Primary native model, host adapters, preparation and CPU rasterization API |
| `craft-nurbs-math` | Validated NURBS mathematics and editable topology |
| `vectorcraft-geom` | Common paths and geometry types, including compatibility re-exports |
| `vectorcraft-color` | Color models, gradients, paints and color management |
| `vectorcraft-pathops` | Boolean operations, shape partitioning and stroke outlines |
| `craft-nurbs-test-support` | Standalone geometric test helpers; not a runtime dependency |

The five runtime packages retain the existing package names and version 0.22.0 for the API-breaking upstream integration. CN.002 is the development revision, not the Cargo package version or the storage schema version.

## Build and test

Requires Rust 1.95 or later, Cargo, and access to crates.io and the pinned storytold/craft-libs and egui Git sources for the initial dependency download. No adjacent VectorCraft checkout, Python, Qt, FFmpeg or GUI runtime is required by the workspace manifests.

```sh
cargo build --workspace --release
cargo test --workspace --all-targets
cargo test --workspace --doc
cargo run -p craft-nurbs --example native_curve
```

On Windows, `scripts\build\build.cmd` builds the release libraries and `scripts\build\check.cmd` runs tests. They stream Cargo output, including errors, to stdout, report elapsed time, diagnostic line counts and exit code, and do not create extra log files or directories. Cargo itself uses its normal `target` directory. The existing CN.001 `Cargo.lock` is retained as a resolution seed; Cargo must resolve the changed graph and regenerate it. Review and commit the resulting lockfile. CI is configured for Windows and Linux; inspect actual results before tagging a release.

## Use from another application

Use the public `craft_nurbs` API and its `geom`, `color` and `pathops` re-exports when practical. All hosts must resolve the shared types from the same Cargo source within one dependency graph. Do not mix a copied geometry crate with the Git dependency. The following is a local development example for sibling checkouts:

```toml
[dependencies]
craft-nurbs = { path = "../craft-nurbs/crates/craft-nurbs" }
```

The relative path is relative to the manifest containing the dependency; adjust it for nested host crates. In a host workspace, prefer a root `[workspace.dependencies]` entry and `craft-nurbs.workspace = true` in the consuming crate. For regular builds, use a Git dependency pinned to a verified commit or release tag (see [compatibility contract](docs/contracts/compatibility.md)). The validated baseline is v0.1.0; v0.2.0 is proposed for CN.002 only after validation.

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
