//! Create, serialize, restore and rasterize a native colored NURBS object.
use craft_nurbs::{ControlPoint, NodeId, NurbsPath, SamplingOptions, colored::ColorStroke,
    color::{Color, Paint}, geom::{Affine, Point},
    model::{Appearance, Curve, Object, ObjectSet, StrokeStyle},
    prepare::PreparedCurve, raster::{self, BandOptions, Request}};
use std::collections::BTreeMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = NurbsPath::from_controls(vec![
        ControlPoint::new(Point::new(4.0, 12.0), 1.0),
        ControlPoint::new(Point::new(20.0, 4.0), 1.0),
        ControlPoint::new(Point::new(28.0, 20.0), 1.0),
    ])?;
    let curve = Curve { path, xf: Affine::IDENTITY,
        appearance: Appearance { fill: Paint::None, stroke: StrokeStyle::new(Paint::solid(Color::WHITE), 4.0) },
        colored: Some(ColorStroke::default()), opacity: 1.0, visible: true };
    let set = ObjectSet { objects: BTreeMap::from([(NodeId(1), Object::Curve(curve))]) };
    let json = serde_json::to_string_pretty(&set)?;
    println!("{json}");
    let restored: ObjectSet = serde_json::from_str(&json)?;
    let Some(Object::Curve(curve)) = restored.objects.get(&NodeId(1)) else {
        return Err("missing curve".into());
    };
    let prepared = PreparedCurve::new_with_sampling(curve, 0.025, Affine::IDENTITY, SamplingOptions::default())?;
    let request = Request { view: Affine::IDENTITY, x: 0, y: 0, width: 32, height: 32, threads: 4 };
    let image = raster::render_roi(request, BandOptions { rows_per_band: 8 }, |band| prepared.rasterize(band))?;
    assert_eq!(image.pixels.len(), 32 * 32 * 4);
    assert!(image.pixels.chunks_exact(4).any(|p| p[3] > 0));
    Ok(())
}
