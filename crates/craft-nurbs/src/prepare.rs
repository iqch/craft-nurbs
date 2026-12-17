//! Standalone preparation. Host effects and layer blending are intentionally outside this API.
use crate::{SamplingOptions, colored::Strip, model::{Curve, LineCap, LineJoin, StrokeStyle}, raster::{self, Raster, Request}};
use craft_nurbs_color::Paint;
use craft_nurbs_geom::{Affine, BezPath, PathData, Shape};
use craft_nurbs_pathops::{Cap, Join};

pub struct PreparedCurve {
    pub outline: BezPath,
    // Preserve the original outline for stroke geometry, paint coordinates
    // and subtraction from subsequent Debris on the same base.
    cut_fill: Option<BezPath>,
    closed_base: bool,
    even_odd: bool,
    pub fill: Paint,
    pub stroke: Option<PreparedStroke>,
    pub opacity: f32,
    pub visible: bool,
}
pub enum PreparedStroke {
    Plain { outline: BezPath, paint: Paint },
    Colored(Strip),
}
fn plain_outline(path: &BezPath, stroke: &StrokeStyle) -> BezPath {
    let cap = match stroke.cap { LineCap::Butt => Cap::Butt, LineCap::Round => Cap::Round, LineCap::Square => Cap::Square };
    let join = match stroke.join { LineJoin::Miter => Join::Miter, LineJoin::Round => Join::Round, LineJoin::Bevel => Join::Bevel };
    craft_nurbs_pathops::outline_stroke(&PathData::from_bezpath(path), stroke.width, cap, join, stroke.miter_limit).to_bezpath()
}
impl PreparedCurve {
    pub fn new(curve: &Curve, tolerance: f64, steps: usize) -> Result<Self, String> {
        Self::prepare(curve, tolerance, |colored, style| colored.strip(&curve.path, curve.xf, style, steps))
    }
    /// Prepare once for the global output transform used by all subsequent ROI requests.
    /// The explicit length cap affects colored centerline tessellation; fill and plain
    /// stroke keep their existing Bezier/path-ops representation and geometry tolerance.
    pub fn new_with_sampling(curve: &Curve, tolerance: f64, view: Affine, sampling: SamplingOptions) -> Result<Self, String> {
        sampling.validate().map_err(|e| e.to_string())?;
        if !view.as_coeffs().iter().all(|v| v.is_finite()) { return Err("invalid sampling transform".into()); }
        Self::prepare(curve, tolerance, |colored, style| colored.strip_with_sampling(&curve.path, curve.xf, style, view, sampling))
    }
    fn prepare(curve: &Curve, tolerance: f64, colored_strip: impl FnOnce(&crate::colored::ColorStroke, &StrokeStyle) -> Result<Strip, String>) -> Result<Self, String> {
        if !curve.opacity.is_finite() || !tolerance.is_finite() || tolerance <= 0.0 || !curve.xf.as_coeffs().iter().all(|v| v.is_finite()) { return Err("invalid curve preparation".into()); }
        let mut outline = curve.path.to_bezpath(tolerance).map_err(|e| e.to_string())?;
        outline.apply_affine(curve.xf);
        let style = &curve.appearance.stroke;
        let stroke = if !style.width.is_finite() || style.width < 0.0 { return Err("invalid stroke width".into()); }
        else if style.width == 0.0 || style.paint.is_none() { None }
        else if let Some(colored) = &curve.colored { Some(PreparedStroke::Colored(colored_strip(colored, style)?)) }
        else { Some(PreparedStroke::Plain { outline: plain_outline(&outline, style), paint: style.paint.clone() }) };
        Ok(Self { outline, cut_fill: None, closed_base: curve.path.is_periodic(), even_odd: curve.path.has_closed_pastes(), fill: curve.appearance.fill.clone(), stroke, opacity: curve.opacity.clamp(0.0, 1.0), visible: curve.visible })
    }
    /// Apply once per evaluated binding before tiling. Both outlines are
    /// already in one coordinate space. A failed operation changes neither.
    pub fn apply_debris_cutout(&mut self, binding: &crate::DebrisBinding, debris: &mut Self) -> Result<(), String> {
        use craft_nurbs_geom::FillRule;
        use craft_nurbs_pathops::{BoolOp, DEFAULT_PRECISION, try_boolean};
        if !binding.cutout || !self.closed_base || binding.display != crate::DebrisDisplay::Normal
            || !self.visible || !debris.visible { return Ok(()); }
        let rule = |even: bool| if even { FillRule::EvenOdd } else { FillRule::NonZero };
        let subtract = |a: &BezPath, ar, b: &BezPath, br| {
            if a.elements().is_empty() || b.elements().is_empty() { return Ok(a.clone()); }
            try_boolean(&PathData::from_bezpath(a), rule(ar), &PathData::from_bezpath(b), rule(br),
                BoolOp::Difference, DEFAULT_PRECISION).map(|p| p.to_bezpath()).map_err(|e| e.to_string())
        };
        let remaining = subtract(self.cut_fill.as_ref().unwrap_or(&self.outline),
            self.cut_fill.is_none() && self.even_odd, &debris.outline, debris.even_odd)?;
        let outside = subtract(&debris.outline, debris.even_odd, &self.outline, self.even_odd)?;
        self.cut_fill = Some(remaining);
        debris.cut_fill = Some(outside);
        Ok(())
    }

    pub fn rasterize(&self, request: Request) -> Result<Raster, String> {
        self.rasterize_with_rule(request, false)
    }

    /// Fill with the prepared cutout, retaining the original paint bounds.
    pub fn rasterize_with_rule(&self, request: Request, even_odd: bool) -> Result<Raster, String> {
        if !self.visible { return raster::transparent(request); }
        let shape = self.cut_fill.as_ref().unwrap_or(&self.outline);
        let fill = if self.fill.is_none() || shape.elements().is_empty() {
            None
        } else {
            let sampler = raster::paint_sampler(&self.fill, self.outline.bounding_box())?;
            Some(raster::rasterize_fill_parallel(shape, request, self.cut_fill.is_none() && even_odd, sampler)?)
        };
        let mut target = if let Some(stroke) = &self.stroke {
            let layer = match stroke {
                PreparedStroke::Plain { outline, paint } => raster::rasterize_fill_parallel(outline, request, false, raster::paint_sampler(paint, outline.bounding_box())?)?,
                PreparedStroke::Colored(strip) => raster::rasterize_quads(&strip.outline, &strip.quads, request, 1.0, true, false)?,
            };
            if let Some(mut base) = fill {
                raster::over(&mut base, &layer)?;
                base
            } else {
                layer
            }
        } else if let Some(base) = fill {
            base
        } else {
            return raster::transparent(request);
        };
        if self.opacity != 1.0 {
            for v in &mut target.pixels { *v = (f32::from(*v) * self.opacity).round() as u8; }
        }
        Ok(target)
    }
}

pub struct PreparedRegion {
    pub outline: BezPath,
    pub field: crate::region::Field,
    pub frame: Affine,
}
impl PreparedRegion {
    pub fn new(spec: &crate::region::Region, sources: &impl crate::region::Sources, tolerance: f64) -> Result<Self, String> {
        let (outer, inner) = spec.outlines(sources)?;
        if !spec.frame.inverse().as_coeffs().iter().all(|v| v.is_finite()) { return Err("invalid region placement".into()); }
        let field = crate::region::Field::new(&outer, &inner, spec.profile.clone(), tolerance)?;
        Ok(Self { outline: outer, field, frame: spec.frame })
    }
    /// Direct alpha-field rasterization; unlike VectorCraft's cached PNG adapter, does not
    /// quantize the field to a fixed 1024-pixel texture. Paint is in the source/local frame.
    pub fn rasterize(&self, mut request: Request, paint: &Paint) -> Result<Raster, String> {
        request.view = request.view * self.frame;
        let sample = raster::paint_sampler(paint, self.outline.bounding_box())?;
        raster::rasterize_fill_parallel(&self.outline, request, false, |p| {
            let mut c = sample(p);
            c[3] *= self.field.alpha(p) as f32;
            c
        })
    }
}

/// A prepared area face in the host's document coordinates. Render independently so the host
/// can preserve its own layer blend semantics. The sampler can resolve an external raster.
pub struct PreparedArea {
    pub outline: BezPath,
    pub opacity: f32,
    pub blend: craft_nurbs_color::BlendMode,
}
impl PreparedArea {
    pub fn new(face: &crate::areas::Area) -> Self { Self { outline: face.outline.to_bezpath(), opacity: face.fill_opacity, blend: face.fill_blend } }
    pub fn rasterize(&self, request: Request, paint: &Paint) -> Result<Raster, String> {
        self.rasterize_with_parallel(request, raster::paint_sampler(paint, self.outline.bounding_box())?)
    }
    pub fn rasterize_with(&self, request: Request, mut sample: impl FnMut(craft_nurbs_geom::Point) -> [f32; 4]) -> Result<Raster, String> {
        raster::rasterize_fill(&self.outline, request, false, |p| { let mut c = sample(p); c[3] *= self.opacity; c })
    }
    /// Thread-safe host sampler. Pixel order is unspecified when threads > 1.
    pub fn rasterize_with_parallel(&self, request: Request, sample: impl Fn(craft_nurbs_geom::Point) -> [f32; 4] + Sync) -> Result<Raster, String> {
        raster::rasterize_fill_parallel(&self.outline, request, false, |p| { let mut c = sample(p); c[3] *= self.opacity; c })
    }
}

// Resolve material placement before raster work; both callback contracts use the same plan.
enum AreaMaterialPlan<'a> {
    Paint(Paint),
    Image { resource: &'a crate::areas::ImageResource, inverse: Affine },
}
fn area_material_plan<'a>(spec: &crate::areas::Areas, face: &crate::areas::Area, material: &'a crate::areas::Material) -> Result<AreaMaterialPlan<'a>, String> {
    use crate::areas::Material;
    if spec.region_colors {
        if let Material::Raster { image: resource, enabled: true, .. } = material {
            let xf = spec.frame * crate::areas::raster_cover(spec, face, resource.as_ref())? * resource.xf;
            let inverse = xf.inverse();
            if !inverse.as_coeffs().iter().all(|v| v.is_finite()) { return Err("invalid area raster placement".into()); }
            return Ok(AreaMaterialPlan::Image { resource, inverse });
        }
        let mut paint = material.color_paint().clone();
        if let Paint::Gradient(g) = &mut paint { g.transform(spec.frame); }
        return Ok(AreaMaterialPlan::Paint(paint));
    }
    Ok(AreaMaterialPlan::Paint(spec.common_appearance.fill.clone()))
}
fn image_sample(resource: &crate::areas::ImageResource, inverse: Affine, p: craft_nurbs_geom::Point, mut image: impl FnMut(&str, craft_nurbs_geom::Point) -> [f32; 4]) -> [f32; 4] {
    let p = inverse * p;
    if p.x < 0.0 || p.y < 0.0 || p.x >= f64::from(resource.width) || p.y >= f64::from(resource.height) { [0.0; 4] }
    else { image(&resource.key, p) }
}

/// Legacy stateful image resolver: the image callback runs on the calling thread.
pub fn rasterize_area_material(
    spec: &crate::areas::Areas, face: &crate::areas::Area, material: &crate::areas::Material,
    request: Request, mut image: impl FnMut(&str, craft_nurbs_geom::Point) -> [f32; 4],
) -> Result<Raster, String> {
    let prepared = PreparedArea::new(face);
    match area_material_plan(spec, face, material)? {
        AreaMaterialPlan::Paint(paint) => prepared.rasterize(request, &paint),
        AreaMaterialPlan::Image { resource, inverse } => prepared.rasterize_with(request, |p| image_sample(resource, inverse, p, &mut image)),
    }
}

/// Concurrent image resolver using immutable host resources. No GUI callbacks on workers.
pub fn rasterize_area_material_parallel(
    spec: &crate::areas::Areas, face: &crate::areas::Area, material: &crate::areas::Material,
    request: Request, image: impl Fn(&str, craft_nurbs_geom::Point) -> [f32; 4] + Sync,
) -> Result<Raster, String> {
    let prepared = PreparedArea::new(face);
    match area_material_plan(spec, face, material)? {
        AreaMaterialPlan::Paint(paint) => prepared.rasterize(request, &paint),
        AreaMaterialPlan::Image { resource, inverse } => prepared.rasterize_with_parallel(request, |p| image_sample(resource, inverse, p, &image)),
    }
}

/// Prepare the Meta mesh once and reuse it for all bands and ROI calls.
pub struct PreparedMeta {
    pub outline: BezPath,
    pub quads: Vec<crate::MeshQuad>,
}
impl PreparedMeta {
    pub fn new(meta: &crate::sdf_meta::Rendered, subdivisions: usize) -> Self {
        Self { outline: meta.outline.to_bezpath(), quads: meta.mesh.quads(subdivisions) }
    }
    pub fn rasterize(&self, request: Request) -> Result<Raster, String> {
        raster::rasterize_quads(&self.outline, &self.quads, request, 1.0, false, true)
    }
}
