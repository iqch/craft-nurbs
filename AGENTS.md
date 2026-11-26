# Repository instructions

## Scope and ownership

This repository owns the common native NURBS mathematics, geometry, color, path operations, colored strokes, regions, areas, SDF Meta and shared rasterization. Keep it independent of VectorCraft, AniCraft, ComposeCraft and their document engines, UI, timelines, IPC and application runtimes. Host-specific behavior belongs in adapters in the host repositories. Do not introduce dependencies on sibling checkout paths.

## Read before changing an interface

Read `README.md`, `docs/contracts/README.md`, the relevant contract and the current Rust implementation/tests. The exact Git revision matters: a host can be pinned to an older version. Do not assume `main` matches the host's dependency. Public Rust signatures and actual Serde code define current behavior; report and resolve any discrepancy with documentation rather than inventing support.

## Change discipline

- Preserve existing geometry and serialized object semantics unless an explicit migration is approved. Stable IDs, resource references, coordinate transforms, alpha, color management, antialiasing, and error behavior are part of the contract.
- Update affected contract documents, public API comments, examples and regression tests in the same change as a public interface, serialization or behavior change. Record the change in `CHANGELOG.md`. Never silently reinterpret existing data.
- Prefer small reviewable revisions. Keep one authoritative implementation per algorithm, and avoid copying the shared source into consumer applications.
- Handle invalid inputs through `Result`/`Option`; avoid panics on external data. Test-only assertions and unwraps are permitted by the existing lint configuration. Keep numerical limits and memory budgets explicit.
- Keep docs, API comments and changelog in English. Preserve upstream attribution and licenses.
- Do not silently change the package version, storage schema or dependency source; update all relevant manifests and the lockfile deliberately.
- Run `cargo test --workspace --all-targets`, `cargo test --workspace --doc`, and `cargo build --workspace --release` when a toolchain is available. Address known build warnings together with errors. Clearly distinguish static checks, actual executed tests and unverified host builds.
- Verify ROI and full-frame correspondence, source IDs, and backward compatibility for changes that can affect rendering or stored models. Benchmark meaningful rendering changes before claiming speedups.
- Do not publish or create a release tag until the maintainer approves and the required checks pass. The maintainer may apply ZIP deltas locally: `cn-<REV>-<YYYYMMDD_HHMM>.zip`, with full changed/new files at repository-relative paths, no wrapper directory. Archive metadata is not source code. Report deletions separately if needed.

## Compatibility baseline

CN.001 is extracted from VectorCraft VC.036, workspace version 0.21.0, storage schema 1. CN.001 passed the standalone Windows build and 512 tests (one ignored). CN.002 (workspace 0.22.0) updates upstream common crates; its build and tests remain pending. The existing lockfile is a seed pending resolution of the changed graph. The current standalone rasterizer is RGBA8 premultiplied display-sRGB; float expansion is a compatibility conversion only.
