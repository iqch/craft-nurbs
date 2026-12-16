use super::{SamplingOptions, CurveSample};
use crate::{ControlPoint, NurbsCurve, NurbsPath, PasteMode};
use kurbo::{Affine, Point};

fn cp(x: f64, y: f64, w: f64) -> ControlPoint { ControlPoint::new(Point::new(x, y), w) }
fn options(step: f64) -> SamplingOptions { SamplingOptions { max_segment_length_px: step, max_deviation_px: 0.1 } }
fn verify(path: &NurbsPath, view: Affine, samples: &[CurveSample], step: f64) {
    assert_eq!(samples.first().unwrap().u, 0.0);
    assert!((samples.last().unwrap().u - 1.0).abs() < 1e-12);
    let parameters: Vec<_> = samples.iter().map(|s| s.u).collect();
    let actual = path.colored_samples(&parameters, false).unwrap();
    for (sample, (point, _)) in samples.iter().zip(actual) {
        assert!(sample.point.distance(point) < 1e-6, "u={}: {:?} != {:?}", sample.u, sample.point, point);
    }
    for pair in samples.windows(2) {
        assert!(pair[1].u > pair[0].u);
        assert!((view * pair[0].point).distance(view * pair[1].point) <= step + 1e-7);
        assert!(pair[1].length_px >= pair[0].length_px);
    }
}
#[test]
fn nonuniform_rational_line_is_sampled_by_distance() {
    let path = NurbsPath::from_controls(vec![cp(0.0, 0.0, 1.0), cp(100.0, 0.0, 1000.0)]).unwrap();
    let samples = path.sample_by_length(Affine::IDENTITY, options(2.0)).unwrap();
    verify(&path, Affine::IDENTITY, &samples, 2.0);
    assert!((samples.last().unwrap().length_px - 100.0).abs() < 1e-7);
    assert!((50..=53).contains(&samples.len()));
    for pair in samples.windows(2) { assert!(pair[1].point.distance(pair[0].point) > 1.9); }
    assert!(samples[1].u < 0.001);
}
#[test]
fn clustered_knots_and_hidden_bend_have_bounded_arc() {
    // A long curved span in a tiny fraction of the normalized parameter range.
    let path = NurbsPath::from_curve(NurbsCurve::new(3,
        vec![cp(0.0,0.0,1.0), cp(0.0,100.0,1.0), cp(100.0,100.0,1.0), cp(100.0,0.0,1.0), cp(120.0,0.0,1.0), cp(140.0,0.0,1.0), cp(160.0,0.0,1.0)],
        vec![0.0,0.0,0.0,0.0,0.00001,0.00001,0.00001,1.0,1.0,1.0,1.0]).unwrap()).unwrap();
    let view = Affine::scale_non_uniform(2.0, 0.75);
    let samples = path.sample_by_length(view, options(2.0)).unwrap();
    verify(&path, view, &samples, 2.0);
    assert!(samples.iter().filter(|s| s.u < 0.00001).count() > 80);
    assert!(samples.iter().any(|s| s.u == 0.00001));
    // Independent fine numerical arc measurement for every emitted segment.
    for pair in samples.windows(2) {
        let mut prev = view * pair[0].point;
        let mut length = 0.0;
        for i in 1..=32 {
            let u = pair[0].u + (pair[1].u - pair[0].u) * f64::from(i) / 32.0;
            let p = view * path.evaluate(u).unwrap();
            length += p.distance(prev);
            prev = p;
        }
        assert!(length <= 2.000001, "arc length {length}");
    }
}
#[test]
fn loop_and_periodic_seam_keep_geometry() {
    let loop_path = NurbsPath::from_controls(vec![cp(0.0,0.0,1.0),cp(100.0,100.0,1.0),cp(-100.0,100.0,1.0),cp(0.0,0.0,1.0)]).unwrap();
    let samples = loop_path.sample_by_length(Affine::IDENTITY, options(3.0)).unwrap();
    verify(&loop_path, Affine::IDENTITY, &samples, 3.0);
    assert!(samples.len() > 40);
    let closed = NurbsPath::with_topology(vec![cp(0.0,0.0,1.0),cp(60.0,0.0,1.0),cp(60.0,60.0,1.0),cp(0.0,60.0,1.0)], vec![], true).unwrap();
    let samples = closed.sample_by_length(Affine::IDENTITY, options(2.0)).unwrap();
    verify(&closed, Affine::IDENTITY, &samples, 2.0);
    assert!(samples.first().unwrap().point.distance(samples.last().unwrap().point) < 1e-8);
}
#[test]
fn open_paste_is_sampled_in_its_actual_geometry() {
    let base = NurbsPath::from_controls(vec![cp(0.0,0.0,1.0), cp(100.0,0.0,1.0)]).unwrap();
    let child = NurbsPath::from_controls(vec![cp(20.0,0.0,1.0),cp(30.0,80.0,1.0),cp(40.0,0.0,1.0)]).unwrap();
    let path = base.paste_curve(child, "bump".into(), PasteMode::Normalized, 1.0).unwrap();
    let samples = path.sample_by_length(Affine::IDENTITY, options(2.0)).unwrap();
    verify(&path, Affine::IDENTITY, &samples, 2.0);
    assert!(samples.iter().any(|s| s.point.y > 35.0));
    assert!(samples.last().unwrap().length_px > 140.0);
}
#[test]
fn transform_detail_and_required_parameters() {
    let path = NurbsPath::from_controls(vec![cp(0.0,0.0,1.0),cp(40.0,0.0,1.0)]).unwrap();
    let a = path.sample_by_length_with_parameters(Affine::IDENTITY, options(2.0), &[0.123]).unwrap();
    let b = path.sample_by_length_with_parameters(Affine::translate((1000.0, -800.0)), options(2.0), &[0.123]).unwrap();
    let c = path.sample_by_length(Affine::scale(4.0), options(2.0)).unwrap();
    assert_eq!(a,b);
    assert!(a.iter().any(|s| s.u == 0.123));
    assert!(c.len() > a.len() * 3);
    assert!(path.sample_by_length(Affine::IDENTITY, options(0.0)).is_err());
    assert!(path.sample_by_length(Affine::IDENTITY, options(f64::NAN)).is_err());
    assert!(path.sample_by_length(Affine::IDENTITY, options(0.00001)).is_err());
}

#[test]
fn periodic_public_seam_and_reversed_paste() {
    let closed = NurbsPath::with_topology(vec![cp(0.0,0.0,1.0),cp(60.0,0.0,2.0),cp(60.0,60.0,1.0),cp(0.0,60.0,1.0)], vec![1,3], true).unwrap();
    let samples = closed.sample_by_length(Affine::IDENTITY, options(2.0)).unwrap();
    verify(&closed, Affine::IDENTITY, &samples, 2.0);
    let base = NurbsPath::from_controls(vec![cp(0.0,0.0,1.0),cp(100.0,0.0,1.0)]).unwrap();
    let child = NurbsPath::from_controls(vec![cp(80.0,0.0,1.0),cp(70.0,40.0,1.0),cp(60.0,0.0,1.0)]).unwrap();
    let path = base.paste_curve(child, "reverse".into(), PasteMode::Normalized, 1.0).unwrap();
    let samples = path.sample_by_length(Affine::IDENTITY, options(2.0)).unwrap();
    verify(&path, Affine::IDENTITY, &samples, 2.0);
    assert!(samples.iter().any(|s| s.point.y > 15.0));
}

#[test]
fn mapped_corner_sampling_matches_rational_evaluation() {
    let path = NurbsPath::from_controls(vec![cp(0.0,0.0,1.0),cp(60.0,0.0,2.0),cp(60.0,60.0,1.0),cp(0.0,60.0,1.0),cp(-20.0,30.0,0.7)]).unwrap().with_periodic(true).unwrap();
    let first = path.toggle_corner(3).unwrap();
    let second = first.toggle_corner(1).unwrap();
    for mapped in [first, second] {
        let xf = Affine::scale_non_uniform(1.2, 0.7);
        let samples = mapped.sample_by_length_with_parameters(xf, options(2.0), &[0.137, 0.801]).unwrap();
        verify(&mapped, xf, &samples, 2.0);
    }
}

#[test]
fn mapped_paste_source_and_periodic_parent_share_public_parameter_space() {
    use crate::{NurbsPaste, PasteAnchor};
    let base = NurbsPath::from_controls(vec![cp(0.0,0.0,1.0),cp(100.0,0.0,1.0),cp(100.0,100.0,1.0),cp(0.0,100.0,1.0)]).unwrap().with_periodic(true).unwrap().toggle_corner(2).unwrap();
    let source = NurbsPath::from_controls(vec![cp(0.0,0.0,1.0),cp(1.0,2.0,1.0),cp(3.0,3.0,1.0),cp(4.0,2.0,1.0),cp(5.0,0.0,1.0)]).unwrap().toggle_corner(1).unwrap();
    let paste = NurbsPaste { name: "wrap".into(), curve: source.clone(), enabled: true, mode: PasteMode::Normalized, scale: 1.0,
        anchors: [0.9, 0.95, 1.0, 1.05, 1.1].into_iter().enumerate().map(|(i, coordinate)| PasteAnchor { coordinate, tangent: 0.0, normal: if i == 0 || i == 4 { 0.0 } else { -20.0 } }).collect() };
    let composed = base.with_pastes(vec![paste]).unwrap();
    let child = composed.materialize_at(&["wrap".into()]).unwrap();
    assert_eq!(child.control_parameters(), source.control_parameters());
    let samples = composed.sample_by_length(Affine::IDENTITY, options(2.0)).unwrap();
    verify(&composed, Affine::IDENTITY, &samples, 2.0);
}
