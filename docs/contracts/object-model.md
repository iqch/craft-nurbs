# Native object model and storage contract

`model::ObjectSet` is an optional portable envelope. It is not the document format of any host application. JSON example:

```json
{"version":1,"objects":{}}
```

The map keys are transparent `NodeId(u64)` values (decimal string keys in JSON). IDs are opaque, stable and host-assigned. Zero is reserved and rejected for stored object keys. Do not reuse allocated IDs or confuse them with host indices. The host owns reference resolution, remapping when copying objects, dependency cycles, ownership and resource lifetime. Serde validates the envelope version and rejects unknown envelope fields, but does not validate the complete graph or all field values.

`Object` uses Serde's adjacent tagging with `kind` and `data` and camelCase variant names:

| kind | payload |
| --- | --- |
| `curve` | `Curve`: native `NurbsPath`, `xf`, minimal `appearance`, optional `colored`, `opacity`, `visible` |
| `path` | `PathSource`: arbitrary path, placement, paint, fill rule, opacity and visibility; also usable as an SDF source |
| `region` | `RegionObject`: linked `Region` and paint |
| `areas` | `Areas`: source links, frame, material table and persisted face identities |
| `sdfMeta` | `Composition`: component links, field settings, frame and legacy derived IDs |

`Appearance` contains a fill `Paint` and `StrokeStyle` (paint, width, cap, join, miter limit). The richer VectorCraft appearance is deliberately not the standalone schema. `StrokeSource`, `AreaAppearance`, `RasterResource` and `AreaHost` are adapter points for hosts. Image resource metadata uses an opaque key, dimensions and placement; actual pixels are not embedded by these types. Host documents must provide resource persistence and resolution.

Native curve and composition inputs are authoritative. Areas retain face outlines, seeds, material references and raster assignments so identities and material continuity survive changes. SDF Meta retains legacy derived-node IDs; generated mesh and raster are not stored by the portable model. A host must allocate/manage these IDs even if it has no GUI child tree. Store original object references and native controls, not just derived outlines or pixels.

Serialize and deserialize with `serde`/`serde_json` using the library types. Unknown envelope versions return an error. Full backward compatibility with every host's file format is not implied. For animation, construct the state at the desired time in the host; this model does not contain keyframes, scene hierarchy or undo history. See compatibility contract for versioning.

CN.002 uses upstream gradient kinds Conic/Diamond, hue interpolation and optional spread/repeats fields. Missing fields retain legacy Pad/one-repeat defaults; old kinds and values are retained. CN.001 cannot be assumed to read new kinds/methods without error, or to honor new spread fields. The geometry wire form remains a flat anchor list. Schema 1 is unchanged for the envelope; new paint capabilities make downgrade compatibility a host concern. Verify old documents and avoid silently dropping new paint parameters.

CN.007 adds a separate versioned [native curve JSON bundle](curve-json.md) with explicit file-local debris dependencies. It does not add debris fields to `Curve` or alter `ObjectSet` schema 1. Use `CurveFile` when transferring editable native curve graphs between hosts.
