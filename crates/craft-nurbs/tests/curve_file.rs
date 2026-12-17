#![allow(clippy::unwrap_used, clippy::expect_used)]
use craft_nurbs::{ControlPoint, CurveFile, CurveRecord, DebrisBinding, DebrisDisplay, DebrisPhase, NodeId, NurbsPath, PasteMode};
use craft_nurbs::{colored::{ColorStroke, ColorMode, Profile}, color::{Color, Paint}, geom::{Affine, Point}, model::{Appearance, Curve, StrokeStyle}, nurbs::debris::{DebrisAnchor, DebrisFrames}};
use serde_json::{Value, json};

fn path(points: &[(f64, f64)]) -> NurbsPath {
    NurbsPath::from_controls(points.iter().map(|&(x,y)| ControlPoint::new(Point::new(x,y), 1.0)).collect()).unwrap()
}
fn native(path: NurbsPath) -> Curve {
    Curve { path, xf: Affine::new([1.25, 0.25, -0.1, 2.0, 5.0, 7.0]), appearance: Appearance { fill: Paint::solid(Color::lab(40.0, 15.0, -20.0)), stroke: StrokeStyle::new(Paint::solid(Color::BLACK), 3.25) }, colored: Some(ColorStroke { interpolation: ColorMode::Hsv, width: Profile { points: vec![[0.0, 0.7], [0.35, 1.6], [1.0, 0.2]] }, ..Default::default() }), opacity: 0.65, visible: true }
}
fn root_path() -> NurbsPath {
    let child_base = path(&[(20.0, 0.0), (40.0, 0.0)]);
    let inner = path(&[(25.0, 0.0), (30.0, 8.0), (35.0, 0.0)]);
    let nested = child_base.paste_curve(inner, "inner".into(), PasteMode::Normalized, 1.0).unwrap();
    let root = path(&[(0.0, 0.0), (100.0, 0.0)]).paste_curve(nested, "outer".into(), PasteMode::Normalized, 1.0).unwrap();
    let (root, name) = root.duplicate_paste("outer", Some("disabled")).unwrap();
    assert_eq!(name, "disabled");
    let closed = NurbsPath::with_topology(path(&[(60.0, 1.0), (65.0, 8.0), (70.0, 1.0)]).controls().to_vec(), vec![], true).unwrap();
    root.paste_closed_curve(closed, "closed".into(), PasteMode::Length, 0.75).unwrap()
}
fn bundle() -> CurveFile {
    let root = root_path();
    let mut file = CurveFile::new(native(root.clone()));
    file.curves[0].name = "Основная кривая".into();
    let mut cv = ControlPoint::new(Point::new(25.0, 12.0), 0.37);
    cv.color = [0.15, 0.2, 0.9, 0.61];
    let source = NurbsPath::from_controls(vec![ControlPoint::new(Point::new(20.0, 3.0), 1.0), cv, ControlPoint::new(Point::new(40.0, 1.0), 2.5)]).unwrap().insert_vertex(0.371).unwrap();
    let source = source.with_periodic(true).unwrap().toggle_corner(2).unwrap();
    file.curves.push(CurveRecord { id: NodeId(2), name: "shared source".into(), curve: native(source) });
    let phase = DebrisPhase { key: -1.0, source: NodeId(2), reference: root, bind_scale: 1.25, bind_offset: -2.0, bind_map: [0.25, 0.5], anchors: vec![DebrisAnchor { u: 0.2, tangent: 1.25, normal: 12.5 }, DebrisAnchor { u: 1.1, tangent: -2.0, normal: -7.0 }], signature: u64::MAX };
    let mut other = phase.clone();
    other.key = 3.0;
    file.debris.push(DebrisBinding { cutout: false, id: NodeId(3), name: "debris".into(), base: NodeId(1), phases: vec![phase, other], blend: 1.5, scale: -0.5, offset: 6.0, map: [0.9, -0.6], display: DebrisDisplay::Outline });
    file
}

#[test]
fn nested_pastes_phases_and_native_attributes_roundtrip() {
    let file = bundle();
    let text = file.to_json().unwrap();
    let restored = CurveFile::from_json(&text).unwrap();
    assert_eq!(restored, file);
    let original = file.curve(file.root).unwrap();
    let loaded = restored.curve(restored.root).unwrap();
    assert_eq!(loaded.path.pastes().len(), 3);
    assert!(!loaded.path.pastes()[1].enabled);
    assert!(loaded.path.pastes()[2].curve.is_periodic());
    assert_eq!(loaded.path.pastes()[0].curve.pastes().len(), 1);
    for i in 0..=40 {
        let u = i as f64 / 40.0;
        assert_eq!(original.path.evaluate_composed(u).unwrap(), loaded.path.evaluate_composed(u).unwrap());
    }
    let a = DebrisFrames::new(&original.path).unwrap();
    let b = DebrisFrames::new(&loaded.path).unwrap();
    let binding = &restored.debris[0];
    for anchor in &binding.phases[0].anchors {
        assert_eq!(a.materialize(*anchor, binding.map, binding.scale, binding.offset).unwrap(), b.materialize(*anchor, binding.map, binding.scale, binding.offset).unwrap());
    }
    assert_eq!(restored.debris[0].phases[0].source, restored.debris[0].phases[1].source);
}

#[test]
fn plain_native_curve_and_stream_roundtrip() {
    let file = CurveFile::new(native(path(&[(0.0, 0.0), (1.0, 2.0)])));
    let mut bytes = Vec::new();
    file.write_json(&mut bytes).unwrap();
    assert_eq!(CurveFile::read_json(bytes.as_slice()).unwrap(), file);
}

#[test]
fn file_io_and_invalid_save_preserves_existing_file() {
    let file = bundle();
    let p = std::env::temp_dir().join(format!("craft-nurbs-curve-file-{}.json", std::process::id()));
    file.save_json(&p).unwrap();
    assert_eq!(CurveFile::load_json(&p).unwrap(), file);
    let original = std::fs::read(&p).unwrap();
    let mut invalid = file;
    invalid.debris[0].map[1] = 0.0;
    assert!(invalid.save_json(&p).is_err());
    assert_eq!(std::fs::read(&p).unwrap(), original);
    std::fs::remove_file(p).unwrap();
}

#[test]
fn rejects_invalid_wire_and_missing_references() {
    let wire: Value = serde_json::from_str(&bundle().to_json().unwrap()).unwrap();
    for (field, value) in [("version", json!(999)), ("format", json!("other")), ("root", json!(0))] {
        let mut bad = wire.clone();
        bad[field] = value;
        assert!(CurveFile::from_json(&bad.to_string()).is_err());
    }
    let mut bad = wire.clone();
    bad["debris"][0]["phases"][0]["source"] = json!(999);
    assert!(CurveFile::from_json(&bad.to_string()).is_err());
    let mut bad = wire.clone();
    bad["debris"][0]["phases"][1]["key"] = json!(-1);
    assert!(CurveFile::from_json(&bad.to_string()).is_err());
    let mut bad = wire.clone();
    bad["curves"][0]["curve"]["path"]["pasted"][0]["anchors"] = json!([]);
    assert!(CurveFile::from_json(&bad.to_string()).is_err());
    let mut bad = wire;
    bad["curves"][1]["id"] = json!(1);
    assert!(CurveFile::from_json(&bad.to_string()).is_err());
    assert!(CurveFile::from_json("{bad").is_err());
}

#[test]
fn debris_dependency_graph_supports_sharing_but_not_cycles() {
    let mut file = bundle();
    let mut another = file.debris[0].clone();
    another.id = NodeId(4);
    another.phases[0].source = NodeId(3);
    another.phases[1].source = NodeId(3);
    file.debris.insert(0, another);
    assert_eq!(CurveFile::from_json(&file.to_json().unwrap()).unwrap(), file);
    file.debris[1].phases[0].source = NodeId(4);
    assert!(file.to_json().is_err());
}

#[test]
fn rejects_nonfinite_values_and_budget_overflow() {
    let mut file = bundle();
    file.debris[0].phases[0].anchors[0].normal = f64::NAN;
    assert!(file.to_json().is_err());
    let mut file = bundle();
    file.curves[0].curve.appearance.fill = Paint::solid(Color::rgb(f32::NAN, 0.0, 0.0));
    assert!(file.to_json().is_err());
    let mut file = bundle();
    file.debris[0].phases[0].anchors.resize(16385, DebrisAnchor { u: 0.0, tangent: 0.0, normal: 0.0 });
    assert!(file.to_json().is_err());
}

#[test]
fn rational_nonuniform_knots_survive_without_rebuilding() {
    let mut middle = ControlPoint::new(Point::new(1.25, 5.125), 0.2718281828459045);
    middle.color = [0.12345678901234567, 0.2, 0.3, 0.4];
    let curve = craft_nurbs::NurbsCurve::new(2, vec![ControlPoint::new(Point::ZERO, 1.0), middle, ControlPoint::new(Point::new(2.0, -3.0), 2.0), ControlPoint::new(Point::new(5.0, 2.0), 1.0)], vec![0.0, 0.0, 0.0, 0.12345678901234567, 1.0, 1.0, 1.0]).unwrap();
    let file = CurveFile::new(native(NurbsPath::from_curve(curve).unwrap()));
    let restored = CurveFile::from_json(&file.to_json().unwrap()).unwrap();
    assert_eq!(restored, file);
    assert_eq!(restored.curve(restored.root).unwrap().path.pieces()[0].knots(), &[0.0, 0.0, 0.0, 0.12345678901234567, 1.0, 1.0, 1.0]);
}

#[test]
fn cutout_is_opt_in_and_round_trips() {
    let mut file = bundle();
    let old = file.to_json().unwrap();
    assert!(!old.contains("cutout"));
    assert!(!CurveFile::from_json(&old).unwrap().debris[0].cutout);
    file.debris[0].cutout = true;
    assert!(CurveFile::from_json(&file.to_json().unwrap()).unwrap().debris[0].cutout);
}
