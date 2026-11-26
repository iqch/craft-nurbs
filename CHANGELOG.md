# Changelog

## CN.002 — upstream 0.24.1 integration candidate (2026-11-26)

- Import upstream geometry, color and path operations; retain NURBS re-exports and standalone test support.
- Adopt chunked Anchors, bounded flattening, curvature, new gradients and path operations. Pin upstream craft-libs and its linesweeper; share the upstream ecolor/emath revisions.
- Adapt native paint and SDF samplers to gradient spread. Add flat anchor wire and spread regressions.
- Bump workspace packages to 0.22.0 for Rust API changes. ObjectSet envelope schema remains 1; new paints are not guaranteed to downgrade.
- Standalone build/test and Cargo lock refresh pending. Do not publish a release tag until validated.

## CN.001 — initial extraction (2026-11-26)

- Extract the five shared runtime packages from the VectorCraft VC.036 source state; keep package names and version 0.21.0.
- Create an independent workspace and replace geometry/pathops testkit dependencies with a geometry-only test-support package. Retain relocated NURBS regression tests; omit inactive duplicate source trees.
- Preserve standalone ObjectSet schema 1, host adapters, and existing CPU RGBA8 rendering algorithms. No intentional algorithm or wire-format changes.
- Add English contracts, host integration guidance, a public API example, Windows stdout-only build/test scripts and a Windows/Linux CI workflow.
- Preserve upstream licensing and attribution. Seed Cargo.lock from the source dependency graph; final standalone resolution, compilation, runtime validation and host migration remain pending.
