//! Public U is independent of corner-induced changes to the internal knot vectors.
//! Greville abscissae identify controls in the original parameter space; a strictly
//! monotone piecewise affine map relates that space to the current piece parameters.
use super::{MAX_CONTROLS, NurbsCurve, NurbsError, NurbsPath};

fn interpolate(map: &[[f64; 2]], value: f64, axis: usize) -> f64 {
    if map.is_empty() || value == 0.0 || value == 1.0 {
        return value;
    }
    let k = map.partition_point(|p| p[axis] <= value).clamp(1, map.len() - 1);
    let [a, b] = [map[k - 1], map[k]];
    let other = 1 - axis;
    if value == a[axis] {
        return a[other];
    }
    (a[other] + (b[other] - a[other]) * ((value - a[axis]) / (b[axis] - a[axis]))).clamp(0.0, 1.0)
}

// Avoid representing a seam twice due solely to floating point round-off.
fn wrap(u: f64) -> f64 {
    let u = u.rem_euclid(1.0);
    if u <= 8.0 * f64::EPSILON || 1.0 - u <= 8.0 * f64::EPSILON { 0.0 } else { u }
}

impl NurbsPath {
    pub(super) fn with_parameter_map(mut self, map: Vec<[f64; 2]>) -> Result<Self, NurbsError> {
        if !map.is_empty()
            && (map.len() > MAX_CONTROLS + 2
                || map.first() != Some(&[0.0, 0.0])
                || map.last() != Some(&[1.0, 1.0])
                || map.iter().flatten().any(|u| !u.is_finite())
                || map.windows(2).any(|w| w[0][0] >= w[1][0] || w[0][1] >= w[1][1]))
        {
            return Err(NurbsError::Parameter);
        }
        self.parameter_map = map;
        Ok(self)
    }

    pub(super) fn mapped_parameter(&self, u: f64) -> f64 {
        interpolate(&self.parameter_map, u, 0)
    }

    pub(super) fn public_parameter(&self, u: f64) -> f64 {
        interpolate(&self.parameter_map, u, 1)
    }

    // Replacing positions/weights/colors (including attachment materialization)
    // leaves the internal piece parameterization and the public map unchanged.
    pub(super) fn rebuild_pieces(&self, pieces: Vec<NurbsCurve>) -> Result<Self, NurbsError> {
        Self::from_parts(pieces, self.periodic)?
            .ordered(self.control_start, self.parameter_start)?
            .with_parameter_map(self.parameter_map.clone())
    }

    fn raw_control_parameters(&self) -> Vec<f64> {
        let count = self.pieces.len() as f64;
        let mut out = Vec::with_capacity(self.controls.len());
        for (i, piece) in self.pieces.iter().enumerate() {
            let degree = piece.degree();
            for j in usize::from(i > 0)..piece.controls().len() {
                // Greville abscissa: average of the p knots after control j.
                // In a periodic cubic this is (j-1)/n, not j/n.
                let local = piece.knots()[j + 1..=j + degree].iter().sum::<f64>() / degree as f64;
                out.push((i as f64 + local) / count);
            }
        }
        if self.periodic && !self.corners.is_empty() {
            out.pop(); // duplicate closing control of joined pieces
        }
        out.rotate_right(self.control_start);
        out
    }

    /// Public parameter landmarks of the CVs, in public control order. A smooth
    /// CV does not generally lie on the curve at its landmark. A corner does.
    /// For periodic paths, values wrap into [0,1). Corner toggles preserve these
    /// landmarks; insertion/removal of controls can change the landmark set.
    pub fn control_parameters(&self) -> Vec<f64> {
        self.raw_control_parameters()
            .into_iter()
            .map(|u| {
                let u = if self.periodic { wrap(u - self.parameter_start) } else { u };
                // Retain the exact authored public value when the raw CV
                // landmark differs from its stored map knot only by round-off.
                let k = self.parameter_map.partition_point(|p| p[1] < u);
                self.parameter_map.get(k.saturating_sub(1)..(k + 1).min(self.parameter_map.len()))
                    .and_then(|near| near.iter().min_by(|a, b| (a[1] - u).abs().total_cmp(&(b[1] - u).abs())))
                    .filter(|p| (p[1] - u).abs() <= 8.0 * f64::EPSILON)
                    .map_or_else(|| self.public_parameter(u), |p| p[0])
            })
            .collect()
    }

    pub(super) fn preserve_control_parameters(mut self, previous: &Self) -> Result<Self, NurbsError> {
        if self.controls != previous.controls || self.periodic != previous.periodic {
            return Err(NurbsError::Join);
        }
        let mut pairs: Vec<[f64; 2]> = previous.control_parameters().into_iter()
            .zip(self.raw_control_parameters()).map(|(u, raw)| [u, raw]).collect();
        pairs.sort_by(|a, b| a[0].total_cmp(&b[0]));
        if self.periodic {
            // Unwrap raw landmarks in the cyclic order of the old public U.
            let mut last = f64::NEG_INFINITY;
            for pair in &mut pairs {
                let raw = wrap(pair[1]);
                pair[1] = if raw > last { raw } else { raw + 1.0 };
                if pair[1] <= last { return Err(NurbsError::Parameter); }
                last = pair[1];
            }
            let first = *pairs.first().ok_or(NurbsError::Size)?;
            let last = *pairs.last().ok_or(NurbsError::Size)?;
            // Locate the old public seam between the same pair of CVs in the
            // new internal parameterization, even when U=0 is not a corner.
            let seam = if first[0] == 0.0 { first[1] } else {
                let u = last[0] - 1.0;
                let raw = last[1] - 1.0;
                raw + (first[1] - raw) * (-u / (first[0] - u))
            };
            self.parameter_start = wrap(seam);
            for pair in &mut pairs {
                pair[1] = wrap(pair[1].rem_euclid(1.0) - self.parameter_start);
            }
        }
        let mut map = vec![[0.0, 0.0]];
        map.extend(pairs.into_iter().filter(|p| p[0] > 0.0 && p[0] < 1.0));
        map.push([1.0, 1.0]);
        // Uniform smooth -> corners -> smooth needs no extra wire data.
        if map.iter().all(|p| (p[0] - p[1]).abs() <= 8.0 * f64::EPSILON) {
            map.clear();
        }
        self.with_parameter_map(map)
    }
}
