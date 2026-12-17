//! Versioned JSON interchange of native curves and their live debris bindings.
//! No host document, resource resolver or generated render cache is required.
use crate::{model::Curve, nurbs::debris::DebrisAnchor, NodeId, NurbsPath};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet, VecDeque}, fmt, io::{self, Read, Write}, path::Path};

pub const FORMAT: &str = "craft-nurbs-curve";
pub const VERSION: u32 = 1;
/// Maximum encoded file size, including whitespace.
pub const MAX_JSON_BYTES: usize = 64 * 1024 * 1024;
const MAX_RECORDS: usize = 1024;
const MAX_PHASES: usize = 128;
const MAX_PHASE_ANCHORS: usize = 16384;
const MAX_TOTAL_ANCHORS: usize = 1_048_576;
const MAX_TOTAL_CONTROLS: usize = 1_048_576;

#[derive(Debug)]
pub enum CurveFileError {
    Io(io::Error),
    Json(serde_json::Error),
    Invalid(String),
}
impl fmt::Display for CurveFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "curve file I/O: {e}"),
            Self::Json(e) => write!(f, "curve file JSON: {e}"),
            Self::Invalid(e) => write!(f, "invalid curve file: {e}"),
        }
    }
}
impl std::error::Error for CurveFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Json(e) => Some(e),
            Self::Invalid(_) => None,
        }
    }
}
impl From<io::Error> for CurveFileError {
    fn from(e: io::Error) -> Self { Self::Io(e) }
}
impl From<serde_json::Error> for CurveFileError {
    fn from(e: serde_json::Error) -> Self { Self::Json(e) }
}
fn invalid(message: impl Into<String>) -> CurveFileError { CurveFileError::Invalid(message.into()) }

/// File-local ID and native, editable source (including its pasted tree).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurveRecord {
    pub id: NodeId,
    #[serde(default)]
    pub name: String,
    pub curve: Curve,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DebrisDisplay {
    #[default]
    Normal,
    Mute,
    Outline,
}

/// Authored binding state at one blend key. Source is another record in this file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DebrisPhase {
    pub key: f64,
    pub source: NodeId,
    /// Base contour at binding time, in the binding frame chosen by the host.
    pub reference: NurbsPath,
    pub bind_scale: f64,
    pub bind_offset: f64,
    pub bind_map: [f64; 2],
    pub anchors: Vec<DebrisAnchor>,
    /// Optional opaque source signature; hosts must revalidate it after import.
    #[serde(default)]
    pub signature: u64,
}

fn cutout_disabled(value: &bool) -> bool { !*value }

/// Portable live attachment; derived children and projected point caches are not stored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DebrisBinding {
    pub id: NodeId,
    #[serde(default)]
    pub name: String,
    /// A native curve record, not a generated debris result.
    pub base: NodeId,
    pub phases: Vec<DebrisPhase>,
    pub blend: f64,
    pub scale: f64,
    pub offset: f64,
    pub map: [f64; 2],
    #[serde(default)]
    pub display: DebrisDisplay,
    /// Subtract the shared fill from both shapes when the base is closed.
    #[serde(default, skip_serializing_if = "cutout_disabled")]
    pub cutout: bool,
}

/// A self-contained native curve bundle, independent of the ObjectSet schema.
/// IDs are unique within this file; a host remaps them on import.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "CurveFileWire")]
pub struct CurveFile {
    format: String,
    version: u32,
    pub root: NodeId,
    pub curves: Vec<CurveRecord>,
    pub debris: Vec<DebrisBinding>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CurveFileWire {
    format: String,
    version: u32,
    root: NodeId,
    curves: Vec<CurveRecord>,
    debris: Vec<DebrisBinding>,
}
impl TryFrom<CurveFileWire> for CurveFile {
    type Error = CurveFileError;
    fn try_from(w: CurveFileWire) -> Result<Self, Self::Error> {
        let file = Self { format: w.format, version: w.version, root: w.root, curves: w.curves, debris: w.debris };
        file.validate()?;
        Ok(file)
    }
}

fn count_path(path: &NurbsPath, total: &mut usize) -> Result<(), CurveFileError> {
    *total = total.saturating_add(path.controls().len());
    if *total > MAX_TOTAL_CONTROLS { return Err(invalid("total control budget exceeded")); }
    for paste in path.pastes() { count_path(&paste.curve, total)?; }
    Ok(())
}
fn finite_parameters(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite() && v.abs() <= 1e6)
}
fn valid_map(map: [f64; 2]) -> bool { finite_parameters(&map) && map[1].abs() >= 1e-12 }
fn validate_phase(phase: &DebrisPhase, controls: &mut usize, anchors: &mut usize) -> Result<(), CurveFileError> {
    if !finite_parameters(&[phase.key, phase.bind_scale, phase.bind_offset]) || !valid_map(phase.bind_map) {
        return Err(invalid("invalid debris phase parameters"));
    }
    *anchors = anchors.saturating_add(phase.anchors.len());
    if phase.anchors.len() > MAX_PHASE_ANCHORS || *anchors > MAX_TOTAL_ANCHORS {
        return Err(invalid("debris anchor budget exceeded"));
    }
    if phase.anchors.iter().any(|a| ![a.u, a.tangent, a.normal].iter().all(|v| v.is_finite() && v.abs() <= 1e12)) {
        return Err(invalid("invalid debris anchor"));
    }
    count_path(&phase.reference, controls)
}
fn validate_binding(binding: &DebrisBinding, controls: &mut usize, anchors: &mut usize) -> Result<(), CurveFileError> {
    if !(1..=MAX_PHASES).contains(&binding.phases.len())
        || !finite_parameters(&[binding.blend, binding.scale, binding.offset]) || !valid_map(binding.map)
        || binding.phases.windows(2).any(|p| p[0].key >= p[1].key)
    {
        return Err(invalid("invalid debris parameters or unordered phase keys"));
    }
    for phase in &binding.phases { validate_phase(phase, controls, anchors)?; }
    Ok(())
}

/// Check debris-to-debris source dependencies without recursively following IDs.
fn validate_links(file: &CurveFile, curve_ids: &BTreeSet<NodeId>, all_ids: &BTreeSet<NodeId>) -> Result<(), CurveFileError> {
    let mut indegree = BTreeMap::<NodeId, usize>::new();
    let mut followers = BTreeMap::<NodeId, Vec<NodeId>>::new();
    for binding in &file.debris {
        if !curve_ids.contains(&binding.base) { return Err(invalid("missing native debris base")); }
        let mut count = 0;
        for phase in &binding.phases {
            if !all_ids.contains(&phase.source) { return Err(invalid("missing debris source")); }
            if !curve_ids.contains(&phase.source) {
                count += 1;
                followers.entry(phase.source).or_default().push(binding.id);
            }
        }
        indegree.insert(binding.id, count);
    }
    let mut ready: VecDeque<_> = indegree.iter().filter_map(|(&id, &n)| (n == 0).then_some(id)).collect();
    let mut visited = 0;
    while let Some(id) = ready.pop_front() {
        visited += 1;
        if let Some(next) = followers.remove(&id) {
            for follower in next {
                let n = indegree.get_mut(&follower).ok_or_else(|| invalid("missing debris dependency"))?;
                *n -= 1;
                if *n == 0 { ready.push_back(follower); }
            }
        }
    }
    if visited != file.debris.len() { return Err(invalid("cyclic debris source dependencies")); }
    Ok(())
}

// Bound the serialized output before it can grow beyond the format's file limit.
#[derive(Default)]
struct LimitedBytes(Vec<u8>);
impl Write for LimitedBytes {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_JSON_BYTES.saturating_sub(self.0.len()) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "curve JSON byte budget exceeded"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

impl CurveFile {
    /// Create a bundle with one native root, including every pasted child already in its path.
    pub fn new(curve: Curve) -> Self {
        Self { format: FORMAT.into(), version: VERSION, root: NodeId(1), curves: vec![CurveRecord { id: NodeId(1), name: String::new(), curve }], debris: vec![] }
    }
    pub fn curve(&self, id: NodeId) -> Option<&Curve> {
        self.curves.iter().find(|r| r.id == id).map(|r| &r.curve)
    }
    /// Validate archive identity, native placements, budgets and all file-local dependencies.
    /// Hosts still own source topology compatibility, anchor ordering and resource resolution.
    pub fn validate(&self) -> Result<(), CurveFileError> {
        if self.format != FORMAT || self.version != VERSION { return Err(invalid("unsupported format or version")); }
        if self.curves.is_empty() || self.curves.len().saturating_add(self.debris.len()) > MAX_RECORDS {
            return Err(invalid("curve/debris record budget exceeded"));
        }
        let mut curve_ids = BTreeSet::new();
        let mut controls = 0;
        let mut anchors = 0;
        for record in &self.curves {
            if record.id.0 == 0 || !curve_ids.insert(record.id) { return Err(invalid("duplicate or zero curve ID")); }
            let curve = &record.curve;
            if !curve.xf.as_coeffs().iter().all(|v| v.is_finite()) || !(0.0..=1.0).contains(&curve.opacity)
                || !curve.appearance.stroke.width.is_finite() || !curve.appearance.stroke.miter_limit.is_finite() {
                return Err(invalid("invalid curve placement or appearance"));
            }
            if let Some(colored) = &curve.colored { colored.validate().map_err(invalid)?; }
            count_path(&curve.path, &mut controls)?;
        }
        if !curve_ids.contains(&self.root) { return Err(invalid("missing native root")); }
        let mut all_ids = curve_ids.clone();
        for binding in &self.debris {
            if binding.id.0 == 0 || !all_ids.insert(binding.id) { return Err(invalid("duplicate or zero debris ID")); }
            validate_binding(binding, &mut controls, &mut anchors)?;
        }
        validate_links(self, &curve_ids, &all_ids)
    }
    fn encode(&self) -> Result<Vec<u8>, CurveFileError> {
        self.validate()?;
        let mut bytes = LimitedBytes::default();
        serde_json::to_writer_pretty(&mut bytes, self)?;
        // A JSON serializer may encode nonfinite floats as null; refuse output that
        // does not reconstruct the original native state, rather than silently losing data.
        if Self::decode(&bytes.0)? != *self { return Err(invalid("JSON does not preserve native state")); }
        Ok(bytes.0)
    }
    fn decode(bytes: &[u8]) -> Result<Self, CurveFileError> {
        if bytes.len() > MAX_JSON_BYTES { return Err(invalid("JSON byte budget exceeded")); }
        Ok(serde_json::from_slice(bytes)?)
    }
    /// UTF-8 JSON text; all native data is validated and round-trip checked before return.
    pub fn to_json(&self) -> Result<String, CurveFileError> {
        String::from_utf8(self.encode()?).map_err(|e| invalid(e.to_string()))
    }
    pub fn from_json(text: &str) -> Result<Self, CurveFileError> { Self::decode(text.as_bytes()) }
    /// Validate before writing; the caller owns the stream and any transactional save policy.
    pub fn write_json(&self, mut writer: impl Write) -> Result<(), CurveFileError> {
        writer.write_all(&self.encode()?)?;
        Ok(())
    }
    pub fn read_json(reader: impl Read) -> Result<Self, CurveFileError> {
        let mut bytes = Vec::new();
        reader.take(MAX_JSON_BYTES as u64 + 1).read_to_end(&mut bytes)?;
        Self::decode(&bytes)
    }
    /// Write a UTF-8 JSON file, replacing existing contents only after successful encoding.
    /// An I/O failure during writing is not transactional; use write_json for host-managed atomic saves.
    pub fn save_json(&self, path: impl AsRef<Path>) -> Result<(), CurveFileError> {
        std::fs::write(path, self.encode()?)?;
        Ok(())
    }
    pub fn load_json(path: impl AsRef<Path>) -> Result<Self, CurveFileError> {
        Self::read_json(std::fs::File::open(path)?)
    }
}
