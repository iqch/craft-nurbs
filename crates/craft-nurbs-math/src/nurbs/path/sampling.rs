//! Length-bounded sampling of rational Bezier spans, in the caller's pixel metric.
use super::{ControlPoint, NurbsCurve, NurbsError, NurbsPath};
use kurbo::{Affine, Point};

/// Screen/output-space quality, independent of the serialized curve and its parameter domain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SamplingOptions {
    pub max_segment_length_px: f64,
    pub max_deviation_px: f64,
}
impl Default for SamplingOptions {
    fn default() -> Self { Self { max_segment_length_px: 2.0, max_deviation_px: 0.25 } }
}
impl SamplingOptions {
    pub fn validate(self) -> Result<(), NurbsError> {
        if !self.max_segment_length_px.is_finite() || self.max_segment_length_px <= 0.0
            || !self.max_deviation_px.is_finite() || self.max_deviation_px <= 0.0 {
            return Err(NurbsError::Parameter);
        }
        Ok(())
    }
}

/// Position is in source coordinates; length is the cumulative sampled chord length in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveSample {
    pub u: f64,
    pub point: Point,
    pub length_px: f64,
}
const MAX_SAMPLES: usize = 32769;
const MAX_SPANS: usize = 32768;

impl NurbsCurve {
    // Caller selects a nonempty clamped span. Elevate in descending order so
    // the neighbouring homogeneous controls remain available until consumed.
    pub(in crate::nurbs) fn cubic_span(&self, k: usize) -> Result<[ControlPoint; 4], NurbsError> {
        let mut cp = Bezier::from_span(self, k)?.controls;
        for degree in self.degree()..3 {
            cp[degree + 1] = cp[degree];
            for i in (1..=degree).rev() {
                cp[i] = cp[i - 1].blend(cp[i], 1.0 - i as f64 / (degree + 1) as f64)?;
            }
        }
        Ok(cp)
    }
}

#[derive(Clone, Copy)]
struct Bezier {
    controls: [ControlPoint; 4],
    n: usize,
}
impl Bezier {
    // The homogeneous B-spline blossom gives the Bezier controls on one nonempty
    // knot span directly. Cost is bounded by degree, not total control count.
    fn from_span(curve: &NurbsCurve, k: usize) -> Result<Self, NurbsError> {
        let degree = curve.degree();
        let knots = curve.knots();
        let a = knots[k];
        let b = knots[k + 1];
        let mut local = [curve.controls()[0]; 4];
        for (j, cp) in local.iter_mut().enumerate().take(degree + 1) {
            *cp = curve.controls()[(k - degree + j) % curve.controls().len()];
        }
        let mut controls = local;
        for (j, cp) in controls.iter_mut().enumerate().take(degree + 1) {
            let mut work = local;
            for r in 1..=degree {
                let u = if r <= degree - j { a } else { b };
                for i in (r..=degree).rev() {
                    let index = k - degree + i;
                    let lo = knots[index];
                    let hi = knots[index + degree + 1 - r];
                    if hi <= lo { return Err(NurbsError::Numerical); }
                    work[i] = work[i - 1].blend(work[i], (u - lo) / (hi - lo))?;
                }
            }
            *cp = work[degree];
        }
        Ok(Self { controls, n: degree + 1 })
    }
    fn split(self, t: f64) -> Result<(Self, Self), NurbsError> {
        let mut work = self.controls;
        let mut left = self;
        let mut right = self;
        for level in 1..self.n {
            for i in 0..self.n - level {
                work[i] = work[i].blend(work[i + 1], t)?;
            }
            left.controls[level] = work[0];
            right.controls[self.n - level - 1] = work[self.n - level - 1];
        }
        Ok((left, right))
    }
    fn crop(mut self, a: f64, b: f64) -> Result<Self, NurbsError> {
        if !(0.0 <= a && a < b && b <= 1.0) { return Err(NurbsError::Parameter); }
        if b < 1.0 { self = self.split(b)?.0; }
        if a > 0.0 { self = self.split(a / b)?.1; }
        Ok(self)
    }
    fn reversed(mut self) -> Self { self.controls[..self.n].reverse(); self }
    fn start(self) -> Point { self.controls[0].position }
    fn end(self) -> Point { self.controls[self.n - 1].position }
    // Positive rational weights give the convex-hull and variation-diminishing properties.
    // The control polygon bounds arc length, and distances to the chord bound deviation.
    fn bounds(self, metric: Affine) -> Result<(f64, f64), NurbsError> {
        let origin = self.start();
        let points = self.controls.map(|p| metric * Point::new(p.position.x - origin.x, p.position.y - origin.y));
        let points = &points[..self.n];
        let length: f64 = points.windows(2).map(|p| p[0].distance(p[1])).sum();
        let chord = points[self.n - 1] - points[0];
        let chord_length = chord.hypot();
        let deviation = points.iter().map(|p| {
            let t = if chord_length > 0.0 { ((*p - points[0]).dot(chord / chord_length) / chord_length).clamp(0.0, 1.0) } else { 0.0 };
            p.distance(points[0] + chord * t)
        }).fold(0.0, f64::max);
        if !length.is_finite() || !deviation.is_finite() { return Err(NurbsError::Numerical); }
        Ok((length, deviation))
    }
}
#[derive(Clone, Copy)]
struct Span { a: f64, b: f64, bezier: Bezier }
impl Span {
    fn crop(self, a: f64, b: f64) -> Result<Self, NurbsError> {
        let width = self.b - self.a;
        if width <= 0.0 { return Err(NurbsError::Numerical); }
        Ok(Self { a, b, bezier: self.bezier.crop(((a - self.a) / width).clamp(0.0, 1.0), ((b - self.a) / width).clamp(0.0, 1.0))? })
    }
}
fn push_span(out: &mut Vec<Span>, span: Span) -> Result<(), NurbsError> {
    if out.len() >= MAX_SPANS || !(span.a < span.b) { return Err(NurbsError::Numerical); }
    out.push(span);
    Ok(())
}
fn base_spans(path: &NurbsPath) -> Result<Vec<Span>, NurbsError> {
    let mut out = Vec::new();
    let count = path.pieces.len() as f64;
    for (i, source) in path.pieces.iter().enumerate() {
        let degree = source.degree();
        let end = source.controls().len() + if source.is_periodic() { degree } else { 0 };
        for k in degree..end {
            let pair = &source.knots()[k..=k + 1];
            if pair[1] <= pair[0] { continue; }
            let bezier = Bezier::from_span(source, k)?;
            let a = (i as f64 + pair[0]) / count - path.parameter_start;
            let b = (i as f64 + pair[1]) / count - path.parameter_start;
            // Map the stored piece seam to the public periodic parameter seam.
            for shift in [0.0, 1.0] {
                let span = Span { a: a + shift, b: b + shift, bezier };
                let lo = span.a.max(0.0);
                let hi = span.b.min(1.0);
                if hi <= lo { continue; }
                // A public-to-internal map is affine only between its landmarks.
                // Split the rational span at those raw parameters before mapping
                // its bounds, so pixel-space sampling agrees with evaluate(U).
                let epsilon = 8.0 * f64::EPSILON;
                let begin = path.parameter_map.partition_point(|p| p[1] <= lo + epsilon);
                let end = path.parameter_map.partition_point(|p| p[1] < hi - epsilon).max(begin);
                let mut a = lo;
                for b in path.parameter_map[begin..end].iter().map(|p| p[1]).chain(std::iter::once(hi)) {
                    let public_a = path.public_parameter(a);
                    let public_b = path.public_parameter(b);
                    if public_b > public_a {
                        let part = span.crop(a, b)?;
                        push_span(&mut out, Span { a: public_a, b: public_b, bezier: part.bezier })?;
                    }
                    a = b;
                }
            }
        }
    }
    out.sort_by(|a, b| a.a.total_cmp(&b.a));
    Ok(out)
}
fn crop_spans(spans: &[Span], a: f64, b: f64) -> Result<Vec<Span>, NurbsError> {
    let mut out = Vec::new();
    for &span in spans {
        let lo = a.max(span.a);
        let hi = b.min(span.b);
        if hi > lo { push_span(&mut out, span.crop(lo, hi)?)?; }
    }
    Ok(out)
}
fn composed_spans(path: &NurbsPath) -> Result<Vec<Span>, NurbsError> {
    let base = base_spans(path)?;
    let parts = path.sampling_pastes()?;
    if parts.is_empty() { return Ok(base); }
    let mut out = Vec::new();
    let mut cursor: f64 = 0.0;
    for (start, end, child, x, y) in parts {
        let start_clipped = start.max(cursor);
        if end <= start_clipped { continue; }
        for span in crop_spans(&base, cursor, start_clipped)? { push_span(&mut out, span)?; }
        let x = (x + (y - x) * (start_clipped - start) / (end - start)).clamp(0.0, 1.0);
        let y = y.clamp(0.0, 1.0);
        if x == y { return Err(NurbsError::Numerical); }
        let child = composed_spans(&child)?;
        let mut spans = crop_spans(&child, x.min(y), x.max(y))?;
        if y < x { spans.reverse(); }
        for span in spans {
            let map = |u: f64| (start_clipped + (end - start_clipped) * ((u - x) / (y - x))).clamp(start_clipped, end);
            let (a, b, bezier) = if y > x { (map(span.a), map(span.b), span.bezier) } else { (map(span.b), map(span.a), span.bezier.reversed()) };
            push_span(&mut out, Span { a, b, bezier })?;
        }
        cursor = end;
    }
    for span in crop_spans(&base, cursor, 1.0)? { push_span(&mut out, span)?; }
    Ok(out)
}

fn append_sample(out: &mut Vec<CurveSample>, u: f64, point: Point, metric: Affine) -> Result<(), NurbsError> {
    if out.len() >= MAX_SAMPLES { return Err(NurbsError::Size); }
    let length_px = if let Some(prev) = out.last() {
        if u <= prev.u { return Err(NurbsError::Numerical); }
        let delta = point - prev.point;
        prev.length_px + (metric * Point::new(delta.x, delta.y)).distance(Point::ZERO)
    } else { 0.0 };
    if !length_px.is_finite() { return Err(NurbsError::Numerical); }
    out.push(CurveSample { u, point, length_px });
    Ok(())
}

// Find a length-limited prefix of the remaining rational span, not a uniform increment in u.
fn prefix(bezier: Bezier, metric: Affine, limit: f64, deviation: f64) -> Result<(f64, Bezier, Bezier), NurbsError> {
    let mut low = 0.0;
    let mut high = 1.0;
    let mut best = None;
    for _ in 0..64 {
        let mid = low + (high - low) * 0.5;
        if mid == low || mid == high { break; }
        let (left, right) = bezier.split(mid)?;
        let (len, flat) = left.bounds(metric)?;
        if len <= limit && flat <= deviation {
            low = mid;
            best = Some((mid, left, right));
            if len >= limit * 0.9999 || high - low <= low * 1e-10 { break; }
        } else { high = mid; }
    }
    best.ok_or(NurbsError::Numerical)
}
fn sample_span(mut span: Span, metric: Affine, options: SamplingOptions, out: &mut Vec<CurveSample>) -> Result<(), NurbsError> {
    let (length, _) = span.bezier.bounds(metric)?;
    let delta = span.bezier.end() - span.bezier.start();
    let chord = (metric * Point::new(delta.x, delta.y)).distance(Point::ZERO);
    if chord > options.max_segment_length_px * (MAX_SAMPLES - out.len()) as f64 {
        return Err(NurbsError::Size);
    }
    // Balance straight stretches instead of leaving an arbitrarily short final segment.
    let target = if length > options.max_segment_length_px {
        length / (length / options.max_segment_length_px * 1.0001).ceil()
    } else { options.max_segment_length_px };
    if !target.is_finite() || target <= 0.0 { return Err(NurbsError::Numerical); }
    loop {
        let (length, flat) = span.bezier.bounds(metric)?;
        if length <= options.max_segment_length_px && flat <= options.max_deviation_px {
            return append_sample(out, span.b, span.bezier.end(), metric);
        }
        let (t, left, right) = prefix(span.bezier, metric, target, options.max_deviation_px)?;
        let u = span.a + (span.b - span.a) * t;
        if !(span.a < u && u < span.b) { return Err(NurbsError::Numerical); }
        append_sample(out, u, left.end(), metric)?;
        span = Span { a: u, b: span.b, bezier: right };
    }
}
impl NurbsPath {
    /// Sample the main composed contour. Exact knot, corner, seam and open-paste boundaries
    /// are retained. The pixel metric is the full object-to-output transform; translation
    /// has no effect. Closed pasted contours are separate outlines, not part of this domain.
    pub fn sample_by_length(&self, object_to_pixels: Affine, options: SamplingOptions) -> Result<Vec<CurveSample>, NurbsError> {
        self.sample_by_length_with_parameters(object_to_pixels, options, &[])
    }
    /// Additional exact parameters (e.g. attribute keys) can only increase detail.
    pub fn sample_by_length_with_parameters(&self, object_to_pixels: Affine, options: SamplingOptions, required: &[f64]) -> Result<Vec<CurveSample>, NurbsError> {
        options.validate()?;
        let [a, b, c, d, e, f] = object_to_pixels.as_coeffs();
        if ![a, b, c, d, e, f].iter().all(|v| v.is_finite()) || required.iter().any(|u| !u.is_finite() || !(0.0..=1.0).contains(u)) {
            return Err(NurbsError::Parameter);
        }
        if required.len() > MAX_SAMPLES { return Err(NurbsError::Size); }
        let metric = Affine::new([a, b, c, d, 0.0, 0.0]);
        let mut cuts = required.to_vec();
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        let spans = composed_spans(self)?;
        let first = spans.first().ok_or(NurbsError::Size)?;
        let mut out = Vec::new();
        append_sample(&mut out, 0.0, first.bezier.start(), metric)?;
        for span in spans {
            let lo = cuts.partition_point(|&u| u <= span.a);
            let hi = cuts.partition_point(|&u| u < span.b);
            let mut start = span.a;
            for end in cuts[lo..hi].iter().copied().chain(std::iter::once(span.b)) {
                sample_span(span.crop(start, end)?, metric, options, &mut out)?;
                start = end;
            }
        }
        if out.last().is_none_or(|s| s.u != 1.0) || out.windows(2).any(|pair| {
            let delta = pair[1].point - pair[0].point;
            (metric * Point::new(delta.x, delta.y)).distance(Point::ZERO) > options.max_segment_length_px * (1.0 + 1e-8)
        }) { return Err(NurbsError::Numerical); }
        Ok(out)
    }
}

#[cfg(test)]
#[path = "sampling/tests.rs"]
mod tests;
