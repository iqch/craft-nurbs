# Compatibility and versioning contract

Development revision CN.014 (evaluation and raster optimizations), Cargo package version 0.23.0, `ObjectSet` schema 1 and the new independent curve file format version 1 are separate version axes. Git commit IDs identify exact source and documentation. CN.014 retains the existing public API and wire formats. Numerical and raster comparisons are pending. Do not infer package version from ZIP revision.

For ordinary host builds, pin a verified repository commit. Example template (replace the placeholder with a real full commit SHA):

```toml
[workspace.dependencies]
craft-nurbs = { git = "https://github.com/iqch/craft-nurbs.git", rev = "REPLACE_WITH_VERIFIED_COMMIT_SHA" }
```

If a host directly imports `craft-nurbs-geom`, `craft-nurbs-color`, `craft-nurbs-pathops` or `craft-nurbs-math`, point all those dependencies at the same Git URL and revision. Prefer re-exports from `craft_nurbs` for new integrations. Cargo type identity includes the resolved package source; avoid mixing path and Git versions of the same common crate. Commit the host's `Cargo.lock` for reproducible application builds. Use local path dependencies or a carefully coordinated local patch for simultaneous development; do not publish machine-specific absolute paths.

When starting work on a host, inspect its dependency manifest and lockfile; read the shared contract files at that exact commit, not blindly at `main`. Use the repository's `README.md` and `docs/contracts/README.md` as stable discovery entry points. A public GitHub repository allows reading via ordinary web access when reachable; no connector is required for public files. A commit-pinned GitHub blob or raw-file URL is preferable to a mutable branch link when reproducing behavior. Hosts should retain a short link or note identifying their dependency revision.

Policy for future changes: document every public API/behavior change, add relevant tests, preserve old wire semantics or provide an explicit migration. Schema 1 currently rejects unknown envelope versions. Do not change the schema silently. A semantically incompatible API may need a new package version; incompatible storage may need a new schema and migration. Tag releases only after standalone tests and the intended host compatibility checks pass. CN.001 is pinned by tag v0.1.0. CN.002 was validated and published as v0.2.0. CN.003 and CN.004 add APIs and CN.004 changes the execution policy for immutable native samplers; legacy stateful callbacks remain serial. Both revisions retain the existing storage contract; package version, wire schema and dependency graph are unchanged. Publish a new Git tag only after validation and maintainer approval. The upstream API changes are documented in [the migration notes](../upstream-0.24.1.md).

CN.006 changes the identities of the three extracted packages. It is not a drop-in replacement for the product package names. Keep application-local geometry and paint types at the host boundary and convert explicitly where required. A host may share the neutral types directly if their semantics match. See [host boundary](host-boundary.md). The CN.005 upstream import was withdrawn.

CN.007 adds `CurveFile` with its own format marker/version, without migrating existing native model data. See [native curve JSON](curve-json.md). `serde_json` is now a runtime dependency at the already locked version.

CN.011 adds an optional `NurbsPath.parameter_map` for stable public control parameters during corner edits. The new reader preserves old path evaluation when the field is absent. Older readers may ignore the field, so downgrade or editing mapped paths with older versions is not supported. Package versions, the dependency graph and the envelope versions are unchanged. See [geometry](geometry.md#stable-public-control-landmarks-cn011).
