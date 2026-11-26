# Roadmap

This is a proposal; items below are not claims of completed features.

- CN.001: standalone extraction, dependency/test separation, English contracts and CI definition. Windows release build and 512 tests passed (one ignored).
- CN.002: resolve and validate the independent workspace; fix compiler warnings and errors, confirm serialization and geometry tests, test ROI parity and establish the first verified integration commit/tag.
- VectorCraft VC.037 or a later coordinated revision: consume the shared workspace externally, preserve existing documents, remove redundant active sources after verification, and handle host-only issues separately.
- ComposeCraft: first native curve data/source adapter, then the remaining native object types. AniCraft: native symbol/frame object adapter. Each host records the commit used and its own acceptance checks.
- Subsequent shared revisions: native linear float32 rasterization with an explicit color/alpha contract, performance benchmarks and ROI/scanline parity, cache/preparation refinements, and a future GPU backend if required.

Do not add a second implementation inside a host to bypass a shared API limitation. Extend the common implementation and contracts when appropriate. CN.002 is the upstream common-crate integration candidate; validate before publishing v0.2.0. Further sequence and version numbers remain subject to maintainer approval and actual test results.
