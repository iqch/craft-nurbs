# Craft NURBS

**CN.001 — initial standalone extraction from VectorCraft VC.036**

Craft NURBS is a GUI-independent Rust workspace for editable rational B-spline geometry, native vector objects, colored strokes, distance-based regions, partitioned areas, SDF Meta compositions and CPU rasterization. It is intended to be shared by VectorCraft, AniCraft and ComposeCraft. A host may embed the native objects in its own document or graph without depending on another application's executable or document engine.

This is an integration baseline, not a verified production release. The extracted algorithms were used in VectorCraft; the standalone workspace and its full test suite still require their first Cargo build and test run. No native float32 renderer, GPU backend, C ABI or Python binding is supplied by this revision.

## Packages

| Cargo package | Role |
| --- | --- |
| `craft-nurbs` | Primary native model, host adapters, preparation and CPU rasterization API |
| `craft-nurbs-math` | Validated NURBS mathematics and editable topology |
| `vectorcraft-geom` | Common paths and geometry types, including compatibility re-exports |
| `vectorcraft-color` | Color models, gradients, paints and color management |
| `vectorcraft-pathops` | Boolean operations, shape partitioning and stroke outlines |
| `craft-nurbs-test-support` | Standalone geometric test helpers; not a runtime dependency |

The five runtime packages retain the existing package names and version 0.21.0 to minimize migration changes. CN.001 is the extraction revision, not the Cargo package version or the storage schema version.

## Build and test

Requires Rust 1.95 or later, Cargo, and access to crates.io for the initial dependency download. No adjacent VectorCraft checkout, Python, Qt, FFmpeg or GUI runtime is required by the workspace manifests.

```sh
cargo build --workspace --release
cargo test --workspace --all-targets
cargo test --workspace --doc
cargo run -p craft-nurbs --example native_curve
```

On Windows, `scripts\build\build.cmd` builds the release libraries and `scripts\build\check.cmd` runs tests. They stream Cargo output, including errors, to stdout, report elapsed time, diagnostic line counts and exit code, and do not create extra log files or directories. Cargo itself uses its normal `target` directory. The initial `Cargo.lock` is a dependency seed derived from the VectorCraft lockfile; the first Cargo resolution may update it. Review and commit the resulting lockfile. CI is configured for Windows and Linux; inspect actual results before tagging a release.

## Use from another application

Use the public `craft_nurbs` API and its `geom`, `color` and `pathops` re-exports when practical. All hosts must resolve the shared types from the same Cargo source within one dependency graph. Do not mix a copied geometry crate with the Git dependency. The following is a local development example for sibling checkouts:

```toml
[dependencies]
craft-nurbs = { path = "../craft-nurbs/crates/craft-nurbs" }
```

The relative path is relative to the manifest containing the dependency; adjust it for nested host crates. In a host workspace, prefer a root `[workspace.dependencies]` entry and `craft-nurbs.workspace = true` in the consuming crate. For regular builds, use a Git dependency pinned to a verified commit or release tag (see [compatibility contract](docs/contracts/compatibility.md)). No initial release tag is asserted to exist yet.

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

The source and contracts in this repository are the authoritative shared implementation after hosts migrate. Changes to public interfaces or behavior must include contract updates and tests. The project remains in the initial extraction/validation phase.

## License

MIT OR Apache-2.0. This is a downstream extraction from VectorCraft; see [NOTICE](NOTICE), the license files and upstream attribution in `docs/provenance/`. No application logos, fonts or other GUI assets are included.
