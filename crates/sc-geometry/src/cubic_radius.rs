//! Curvature extrema of a cubic Bézier, measured before its cut polyline loses the curve.
use crate::Point;
use sc_units::pure;

#[derive(Clone, Copy)]
struct Vector {
    x: f64,
    y: f64,
}

impl Vector {
    #[allow(clippy::cast_precision_loss)]
    fn between(from: Point, to: Point) -> Self {
        Self {
            x: (to.x() - from.x()) as f64,
            y: (to.y() - from.y()) as f64,
        }
    }

    fn plus(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn scaled(self, factor: f64) -> Self {
        Self {
            x: self.x * factor,
            y: self.y * factor,
        }
    }

    fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    fn cross(self, other: Self) -> f64 {
        self.x * other.y - self.y * other.x
    }
}

fn evaluate(coefficients: &[f64], parameter: f64) -> f64 {
    coefficients
        .iter()
        .rev()
        .fold(0.0, |value, coefficient| value * parameter + coefficient)
}

fn derivative(coefficients: &[f64]) -> Vec<f64> {
    coefficients
        .iter()
        .skip(1)
        .zip(1_u32..)
        .map(|(value, degree)| *value * f64::from(degree))
        .collect()
}

fn add_product(sum: &mut [f64], left: &[f64], right: &[f64], scale: f64) {
    for (offset, left) in left.iter().enumerate() {
        for (sum, right) in sum.iter_mut().skip(offset).zip(right) {
            *sum += scale * left * right;
        }
    }
}

// Between roots of a polynomial's derivative the polynomial is monotone. Include near-zero
// turning points too, so a root that touches zero without crossing is considered.
fn unit_roots(coefficients: &[f64]) -> Vec<f64> {
    let Some(last) = coefficients.iter().rposition(|value| *value != 0.0) else {
        return vec![];
    };
    let Some(coefficients) = coefficients.get(..=last) else {
        return vec![];
    };
    match coefficients {
        [] | [_] => return vec![],
        [constant, linear] => {
            let root = -constant / linear;
            return if root > 0.0 && root < 1.0 {
                vec![root]
            } else {
                vec![]
            };
        }
        _ => {}
    }

    let slop = coefficients.iter().map(|value| value.abs()).sum::<f64>() * f64::EPSILON * 32.0;
    let mut roots = Vec::new();
    let mut start = 0.0;
    let mut start_value = evaluate(coefficients, start);
    for end in unit_roots(&derivative(coefficients))
        .into_iter()
        .chain([1.0])
    {
        let end_value = evaluate(coefficients, end);
        if start_value != 0.0
            && end_value != 0.0
            && start_value.is_sign_positive() != end_value.is_sign_positive()
        {
            let (mut low, mut high) = (start, end);
            for _ in 0..56 {
                let middle = (low + high) / 2.0;
                let value = evaluate(coefficients, middle);
                if value == 0.0 {
                    low = middle;
                    high = middle;
                    break;
                }
                if value.is_sign_positive() == start_value.is_sign_positive() {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            roots.push((low + high) / 2.0);
        }
        if end < 1.0 && end_value.abs() <= slop {
            roots.push(end);
        }
        start = end;
        start_value = end_value;
    }
    roots
}

/// Smallest source-derived radius of the remaining parallel cubic, rounded to micrometres.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
pub(super) fn minimum_offset_radius(points: [Point; 4], allowance: i64) -> Option<i64> {
    let [from, first, second, to] = points;
    let d0 = Vector::between(from, first);
    let d1 = Vector::between(first, second);
    let d2 = Vector::between(second, to);
    // The derivative is 3D, where D(t) = a + bt + ct².
    let a = d0;
    let b = d1.plus(d0.scaled(-1.0)).scaled(2.0);
    let c = d0.plus(d1.scaled(-2.0)).plus(d2);
    let cross = [a.cross(b), 2.0 * a.cross(c), b.cross(c)];
    if cross.iter().all(|coefficient| *coefficient == 0.0) {
        return None;
    }
    let speed_squared = [
        a.dot(a),
        2.0 * a.dot(b),
        b.dot(b) + 2.0 * a.dot(c),
        2.0 * b.dot(c),
        c.dot(c),
    ];
    let speed_derivative = derivative(&speed_squared);
    // The radius is 3 S^(3/2) / |C|, with S = D·D and C = D×D'. Its stationary
    // points solve 3 S' C − 2 S C' = 0. These polynomials have degree at most five.
    let mut stationary = [0.0; 6];
    add_product(&mut stationary, &speed_derivative, &cross, 3.0);
    add_product(&mut stationary, &speed_squared, &derivative(&cross), -2.0);

    let scale = [d0, d1, d2]
        .into_iter()
        .map(|point| pure::hypot(point.x, point.y))
        .fold(0.0, f64::max);
    unit_roots(&stationary)
        .into_iter()
        .chain(unit_roots(&speed_derivative))
        .chain([0.0, 1.0])
        .filter_map(|t| {
            let inverse = 1.0 - t;
            let tangent = d0
                .scaled(inverse * inverse)
                .plus(d1.scaled(2.0 * t * inverse))
                .plus(d2.scaled(t * t));
            let speed = pure::hypot(tangent.x, tangent.y);
            let acceleration = b.plus(c.scaled(2.0 * t));
            let (radius, sign) = if speed <= scale * f64::EPSILON * 8.0 {
                (0.0, acceleration.cross(c))
            } else {
                let turns = tangent.cross(acceleration);
                (3.0 * speed * speed * speed / turns.abs(), turns)
            };
            if sign == 0.0 {
                return None;
            }
            let remaining = radius + sign.signum() * allowance as f64;
            (remaining >= 0.0).then_some(remaining.round() as i64)
        })
        .min()
}
