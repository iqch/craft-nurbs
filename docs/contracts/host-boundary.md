# Host dependency boundary (CN.006)

Craft NURBS is owned and versioned independently of every consumer. The extracted `geom`, `color`, and `pathops` sources are owned by this repository and are now compiled under the neutral Cargo identities `craft-nurbs-geom`, `craft-nurbs-color`, and `craft-nurbs-pathops`. This is a package-boundary migration, not a rewrite of those algorithms. The public facade remains `craft_nurbs::{geom, color, pathops, nurbs}`. Shared `craft-cms`, `craft-color-ui`, `craft-theme`, and `linesweeper` are allowed; CN.004 dependency pins are retained. No dependency on a product crate, document engine, UI or runtime is allowed. Do not auto-import new product releases. Preserve upstream notices and licenses.

## Contract

- CN.004 algorithms, CN.003 pixel-metric sampling, parallel ROI and ordered band streams are retained. CN.005's 0.25.1 imports and changed `bounds()` semantics are withdrawn; `drawn_bounds()` is not added in CN.006. A future generic geometry API may add it under independent review.
- Native NURBS math remains authoritative here. Host adapters own document state, IDs/resources resolution, timeline, caching and application-specific geometry operations.
- Neutral packages still contain inherited generic operations and compatibility formats. Historical `.vcswatches` identifiers, old CMYK profile names, attribution and compatibility strings remain unchanged to preserve stored data. They do not link to an app. No native serialization migration is intended.
- Prefer `Request.threads`; `default_threads()` reads `CRAFT_NURBS_RENDER_THREADS`, not a product-specific key. Host translates its own settings via `set_default_threads` if needed. Keep scoped CMS propagation for workers.
- Host and neutral `PathData`, `Color`, `Paint`, etc. have distinct Rust identities. Equal layout or matching wire data is not type identity. Convert explicitly at the host boundary; preserve anchors, weights, topology, IDs, gradient and alpha semantics. Never use unsafe casts or lossy raster/Bezier conversion of native NURBS. Share one `craft-nurbs-math` source within a host graph. Common `kurbo` primitives are interchangeable only with one resolved compatible package identity.
- Color-management context can be duplicated if the host has its own color crate; establish the matching shared CMS profile/working-space context explicitly at the NURBS render boundary and test parity. Host-only color profiles may require registered profile bytes or a host sampler. Do not silently fall back to defaults.

## Validation gates

Standalone checks: workspace all-target tests, doctests, release build and locked dependency graph with no product identities. CN.006 is a candidate until actual local results pass. Then test each host independently (type bridges, serialized data, old documents, native render and parallel ROI). The maintainer-authorized Windows build workflow commits and pushes the validated library branch; release tags and host migration still require separate approval. Do not confuse a neutral name with validated absence of transitive product dependencies; check the resolved lock and graph.
