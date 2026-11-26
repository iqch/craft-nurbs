# Upstream 0.24.1 integration (CN.002)

Candidate based on CN.001 (`v0.1.0`, commit `36936cd18cee2135017d99d64e3107e962eea9c5`) and the supplied upstream source snapshot `vc.261126-1832.zip` (Cargo version 0.24.1). The subsequently fetched upstream HEAD was reported as `36b5a50cc08cae7845336595b59a8bd07f7ce739`; the ZIP does not embed that SHA, so exact identity is not established. Common ancestor reported as `4338ef75e35e1f92fa89e013a2770ca22cdd5867`.

## Scope

- Geometry, color and pathops production sources follow the supplied upstream snapshot. Geometry retains `pub mod nurbs` and its dependency on `craft-nurbs-math`. The two standalone property test files keep their independent test-support imports. Native NURBS math is unchanged.
- `craft-nurbs` native models and host interfaces are retained. Native gradient sampling and SDF sampling are adapted to spatial spread; bounded flatten is used in SDF input preparation. The new tests cover flat anchor serialization, copy-on-write independence and gradient repeat/reflect.
- `craft-cms`, `craft-color-ui` (without UI features), `craft-theme` and `linesweeper` use pinned `storytold/craft-libs` revision `b0d422cf0c23baccdaca314b916458a89c0952e0`. `ecolor`/`emath` use the upstream patched egui revision `b15ffe9bfc2c8e6748533b32b708e10abaf2afec` in this workspace. A consuming workspace must set its own compatible patches: Cargo does not inherit patches from dependencies. No dependency on the VectorCraft application or its document engine is introduced.

## Migration and acceptance

1. Apply CN.002 over a clean CN.001 working tree. Run `scripts\build\build.cmd` and `scripts\build\check.cmd` (or Cargo workspace build/tests); review and commit the regenerated Cargo.lock.
2. Check all diagnostics, including any unused patch warnings. The pinned external repositories and actual Cargo feature resolution were not available during preparation.
3. Existing hosts remain on v0.1.0 until they are migrated. Publish a new tag only after standalone validation; use a fixed tag or commit in all five host dependencies.
4. Adapt host `Vec<Anchor>` struct literals/slice calls and new gradient enum variants; read the geometry, storage and rasterization contracts. Check host formats, visual output and native NURBS/SDF behavior.

This candidate is not a statement that the combined application compiles. The upstream common crates have real public API changes and require coordinated host migration.
