# Native curve JSON interchange (CN.007)

`craft_nurbs::CurveFile` is an independent, versioned bundle for moving editable NURBS curves between applications or storing a standalone JSON file. It does not replace `model::ObjectSet`, alter the existing `NurbsPath` representation, or change a host's document format. Cargo packages remain at 0.23.0 and ObjectSet remains schema 1. The new file format is `craft-nurbs-curve`, version 1.

## API

```rust
use craft_nurbs::{CurveFile, CurveFileError, model::Curve};

fn exchange(curve: Curve) -> Result<CurveFile, CurveFileError> {
    let bundle = CurveFile::new(curve);
    bundle.save_json("curve.json")?;
    CurveFile::load_json("curve.json")
}
```

`new(curve)` creates one record with local ID `NodeId(1)` as root. The host can supply further `CurveRecord` and `DebrisBinding` entries in the public `curves` and `debris` vectors, and change `root` if needed. `curve(id)` looks up a native curve. `to_json` / `from_json` operate on UTF-8 strings; `write_json` / `read_json` accept `std::io::Write` / `Read`, e.g. for in-memory transfer or host-managed transactional saves. `validate` checks the bundle without I/O. File errors, JSON errors and semantic validation failures are returned through `CurveFileError` (semantic errors during decoding can be wrapped in the JSON error). `save_json` validates and encodes before opening the destination, but an I/O failure while overwriting is not atomic; use a host-managed temporary file and replacement for crash-safe saves. No automatic file-name extension or directory creation is performed.

## Stored data

CN.008 adds an optional `colored.length_opacity` profile to a curve's existing colored-stroke data. It modulates alpha along normalized stroke arc length independently from the existing cross-width `colored.opacity`. Old CurveFile JSON lacking the field remains readable (constant `1.0`), while RGB values are unchanged. The `craft-nurbs-curve` marker and version `1` do not change.

The envelope consists of `format`, `version`, `root`, `curves`, `debris`. Each native curve record contains `id`, `name`, and the existing `model::Curve`: native path, affine, fill/stroke appearance, optional colored stroke profiles, opacity and visibility. A path is stored using the existing validated Serde representation: rational degree, knots, CV coordinates, positive weights, vertex RGBA, periodicity, joined clamped pieces, control order and parameter seam. Corner indices are reconstructed from the pieces/order. The legacy single-piece representation may still occur inside a record. CN.011 optionally stores `parameter_map` on joined paths to retain public CV parameter landmarks through corner edits. Old files without the field keep their original parameterization. Older readers may ignore this field, so newly mapped files must not be round-tripped through those readers. The marker and version remain unchanged. See [geometry contract](geometry.md#stable-public-control-landmarks-cn011). No Bezier conversion or resampling takes place.

Pasted contours are already part of `NurbsPath` and are persisted recursively, including disabled children, closed children, source controls, names, modes, tangent/normal anchors and scales. Their native subtrees are not flattened or duplicated into separate records. The existing paste limits (maximum depth 8, 128 children per path, 16,384 controls per tree) still apply.

### Live debris

`DebrisBinding` contains `id`, `name`, `base`, `phases`, `blend`, `scale`, `offset`, `map`, `display`. `base` points to a native curve in `curves`. Each `DebrisPhase` contains its numeric `key`, `source`, `reference` (the binding-time `NurbsPath`, including pastes), `bind_scale`, `bind_offset`, `bind_map`, the ordered array of `DebrisAnchor { u, tangent, normal }`, and an opaque optional source `signature` (default zero). `source` points to either a native curve or another debris record in the same bundle. Several phases may reference the same source without copying it. The display values are `normal`, `mute`, `outline`. These records preserve authored data and relationships, not materialized point clouds, generated child IDs, cached raster or transient diagnostics.

The host must collect every native source and attachment it wants to export, including transitive source dependencies, assign unique nonzero file-local IDs, preserve its binding coordinate frame and anchor order, and remap IDs on import. No host object is fetched by the library. A phase reference is not its source art. `u` can be outside [0,1] for an unwrapped periodic binding; maps may reverse direction and offsets/scale may be signed. Do not normalize or clamp these during serialization. On import revalidate the opaque signature against the actual source topology and rebuild invalidated anchor bindings. The JSON layer does not evaluate/blend debris or determine a host's point ordering, topology or resource resolution. Use `nurbs::debris::DebrisFrames` for frame calculations. Since CN.010 the guide is always the base curve, ignoring all pasted subtrees; the reference still preserves pasted data for round-trip fidelity. Hosts may need to rebuild previously saved anchors that were calculated against composed geometry. See [geometry contract](geometry.md#debris-guide-cn010). Existing `PreparedCurve` does not automatically render the attached debris bundle.

Version 1 supports native NURBS curve sources and dependencies between debris records, not arbitrary host groups, mesh envelopes, text, raster objects or other application-specific artwork. Exporters must report an unsupported source rather than silently omit it or approximate it as a NURBS curve. A swatch/pattern identifier inside `Paint` is preserved as data but the referenced external resources and document color-management profile are not embedded. Host animation/keyframes, hierarchy and full appearance stacks are outside this format. Do not claim that an entire host scene is self-contained.

## Validation and limits

Only the supported marker/version are accepted. The root and every base/source must resolve locally, IDs are unique and nonzero across both record kinds, and debris source dependencies must be acyclic. Unresolved or cyclic relationships are errors in this portable file, even if a host document supports broken links for editing. Phase keys must be strictly ascending and finite, with 1..128 phases per binding. Binding and map values must be finite with magnitude at most 1e6; map span magnitude is at least 1e-12. Each anchor component is finite with magnitude at most 1e12. Anchor order is preserved, including empty lists for deferred rebinding; source-specific counts are not inferred.

The public JSON methods limit input/output to 64 MiB, records to 1,024 total, total recursive native controls (including each phase reference) and total phase anchors to 1,048,576 each, and anchors per phase to 16,384. Serde's ordinary recursion limit and the existing per-path validation are retained. Direct use of generic Serde on `CurveFile` validates the envelope and relationships on deserialize but does not enforce the byte budget or the extra write-time round-trip check. Use the JSON methods for file I/O. They encode with the existing `serde_json` float-roundtrip feature and verify equality after decoding to avoid silently writing lossy/nonfinite values. The inherited native Serde readers still have their existing compatibility/default behavior; unknown fields inside older native model types are not made strict by this envelope. IDs and signatures are u64; consumers using JSON number implementations with only 53 bits of integer precision must preserve them with an exact-integer parser.

The added integration tests cover native equality, periodic/corner and refined rational geometry, nested/disabled/closed pasted data, colored appearance, shared debris phase sources and binding frame materialization, file and stream I/O, bad version/marker/geometry/IDs/keys/anchors, cycles and finite-value/anchor limits. Test execution is required before publication; no host migration is implied.

### CN.015 cutout

Each Debris binding accepts an optional JSON boolean `"cutout": true`. Absence and false mean ordinary drawing. False is omitted on save. CurveFile stays at version 1. Older strict readers reject true. Rust struct literals must specify `cutout: false` for the previous behavior.

CN.017: NurbsPath::with_control_positions accepts one position per public control. It preserves weights, colors, joined ends, periodic seam, knot and parameter maps and pasted children. No wire changes.
