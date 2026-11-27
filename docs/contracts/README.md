# Contract index

Development: CN.004, adding per-request parallel raster work and ordered progressive bands, on top of CN.003 output-pixel arc-length sampling. Rust package version 0.22.0; ObjectSet storage schema 1. No frozen ABI. CN.002/v0.2.0 remains the validated baseline; CN.003 release build passed; its tests/commit and CN.004 validation remain unconfirmed.

| Contract | Source of implementation |
| --- | --- |
| [Geometry](geometry.md) | `crates/craft-nurbs-math/src/nurbs.rs`, `nurbs/` |
| [Object model and storage](object-model.md) | `crates/craft-nurbs/src/model.rs` |
| [Colored NURBS](colored-nurbs.md) | `crates/craft-nurbs/src/colored.rs`, `colored/` |
| [Regions](region.md) | `crates/craft-nurbs/src/region.rs`, `prepare.rs` |
| [Areas](areas.md) | `crates/craft-nurbs/src/areas.rs`, `prepare.rs` |
| [SDF Meta](sdf-meta.md) | `crates/craft-nurbs/src/sdf_meta.rs`, `sdf_meta/` |
| [Rasterization](rasterization.md) | `crates/craft-nurbs/src/raster.rs`, `prepare.rs`, `raster_parallel.rs`, `bands.rs` |
| [Compatibility and versioning](compatibility.md) | Workspace manifests, Serde wire types, tests |

Read these documents at the same pinned Git commit as the host dependency. The Rust code is the exact source for signatures, validation rules and wire representations. The documents describe the supported integration surface, coordinate conventions and limitations; they are not a promise of functionality not present in code. See also [host integration](../integration.md). Changes to contracts require corresponding code and tests, as described in `AGENTS.md`.
