//! Port of QGIS's numeric helpers: `qgis.h` `qgsNumberNear` / `qgsDoubleNear`
//! / `qgsDoubleToString` and `QgsGeometryUtilsBase` 2D math.
//!
//! Semantics were transcribed line by line from QGIS 3.44 `src/core/qgis.h`
//! (lines ~6328-6435) and `src/core/geometry/qgsgeometryutils_base.h`
//! (lines ~50-60, ~500-540).

/// `qgis.h::qgsNumberNear(a, b, epsilon)` — NaN-aware absolute-difference
/// test: equal if both NaN, otherwise `|a - b| <= epsilon`.
pub fn qgs_number_near(a: f64, b: f64, epsilon: f64) -> bool {
    let a_is_nan = a.is_nan();
    let b_is_nan = b.is_nan();
    if a_is_nan || b_is_nan {
        return a_is_nan && b_is_nan;
    }
    let diff = a - b;
    diff >= -epsilon && diff <= epsilon
}

/// `qgis.h::qgsDoubleNear(a, b)` with the default epsilon `4 * f64::EPSILON`.
pub fn qgs_double_near(a: f64, b: f64) -> bool {
    qgs_number_near(a, b, 4.0 * f64::EPSILON)
}

/// `qgis.h::qgsDoubleNear(a, b, tolerance)` with an explicit tolerance
/// (the three-argument overload QGIS's tests call, e.g.
/// `qgsDoubleNear(x, y, 0.000001)`).
pub fn qgs_double_near_tol(a: f64, b: f64, tolerance: f64) -> bool {
    qgs_number_near(a, b, tolerance)
}

/// `QgsGeometryUtilsBase::fuzzyEqual(epsilon, x1, y1, x2, y2)` — pairwise
/// NaN-aware comparison within `epsilon`.
pub fn fuzzy_equal(epsilon: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
    qgs_number_near(x1, x2, epsilon) && qgs_number_near(y1, y2, epsilon)
}

/// `QgsGeometryUtilsBase::sqrDistance2D`.
pub fn sqr_distance_2d(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x1 - x2;
    let dy = y1 - y2;
    dx * dx + dy * dy
}

/// `QgsGeometryUtilsBase::distance2D`.
pub fn distance_2d(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    sqr_distance_2d(x1, y1, x2, y2).sqrt()
}

/// `qgis.h::qgsDoubleToString(a, precision = 17)`.
///
/// - `precision > 0`: fixed notation with exactly that many decimals,
///   trailing zeros (and a trailing `.`) stripped;
/// - `precision < 0`: value rounded to `-precision` decimals and printed
///   as an integer (the C++ code rounds, then casts to `long long`);
/// - `precision == 0`: one-digit fixed notation;
/// - a result of `"-0"` is printed as `"0"` (Qt bug QTBUG-71439 workaround).
pub fn qgs_double_to_string(a: f64, precision: i32) -> String {
    let s = if precision != 0 {
        if precision < 0 {
            let round_factor = 10_f64.powi(-precision);
            let v = (a / round_factor).round() * round_factor;
            format!("{v_as_i64}", v_as_i64 = v as i64)
        } else {
            let prec = precision as usize;
            let mut s = format!("{a:.prec$}", prec = prec);
            if s.contains('.') {
                // remove ending 0s
                let mut idx = s.len() - 1;
                while s.as_bytes()[idx] == b'0' && idx > 1 {
                    idx -= 1;
                }
                if idx < s.len() - 1 {
                    let at = s.as_bytes()[idx];
                    s.truncate(if at == b'.' { idx } else { idx + 1 });
                }
            }
            s
        }
    } else {
        format!("{a:.0}")
    };
    if s == "-0" {
        return "0".to_string();
    }
    s
}

/// `QgsGeometryUtilsBase::fuzzyEqual(epsilon, args...)` — the variadic
/// template (QGIS 3.36+): pairwise NaN-aware comparison, first half of
/// `values` against the second half (pattern `x1, y1, z1, m1, x2, y2, z2, m2`).
pub fn fuzzy_equal_n(epsilon: f64, values: &[f64]) -> bool {
    let half = values.len() / 2;
    (0..half).all(|i| qgs_number_near(values[i], values[i + half], epsilon))
}

/// `QgsGeometryUtilsBase::fuzzyDistanceEqual(epsilon, args...)` — true if
/// the sum of squared component differences is below `epsilon * epsilon`.
pub fn fuzzy_distance_equal_n(epsilon: f64, values: &[f64]) -> bool {
    let half = values.len() / 2;
    let mut sum = 0.0;
    for i in 0..half {
        let diff = values[i] - values[i + half];
        sum += diff * diff;
    }
    sum < epsilon * epsilon
}

/// `QgsGeometryUtilsBase::sqrDistance3D`.
pub fn sqr_distance_3d(x1: f64, y1: f64, z1: f64, x2: f64, y2: f64, z2: f64) -> f64 {
    let dx = x1 - x2;
    let dy = y1 - y2;
    let dz = z1 - z2;
    dx * dx + dy * dy + dz * dz
}

/// `QgsGeometryUtilsBase::distance3D`.
pub fn distance_3d(x1: f64, y1: f64, z1: f64, x2: f64, y2: f64, z2: f64) -> f64 {
    sqr_distance_3d(x1, y1, z1, x2, y2, z2).sqrt()
}

/// `QgsGeometryUtilsBase::azimuth` — clockwise in degrees, starting from
/// north.
pub fn azimuth(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    dx.atan2(dy) * 180.0 / std::f64::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_near_nan() {
        assert!(qgs_double_near(f64::NAN, f64::NAN));
        assert!(!qgs_double_near(f64::NAN, 1.0));
        assert!(!qgs_double_near(1.0, f64::NAN));
    }

    #[test]
    fn double_to_string_trailing_zeros() {
        assert_eq!(qgs_double_to_string(10.0, 17), "10");
        assert_eq!(qgs_double_to_string(1.5, 17), "1.5");
        assert_eq!(qgs_double_to_string(0.0, 17), "0");
        // "-0.000" -> trailing zeros stripped to "-0" -> "0" (QTBUG-71439)
        assert_eq!(qgs_double_to_string(-0.0001, 3), "0");
        assert_eq!(qgs_double_to_string(0.1, 2), "0.1");
        assert_eq!(qgs_double_to_string(123.0, 0), "123");
        assert_eq!(qgs_double_to_string(-0.0, 2), "0");
    }

    #[test]
    fn double_to_string_negative_precision() {
        // The C++ original computes round(a / 10^(-precision)) * 10^(-precision)
        // and prints it as a long long — i.e. it rounds to a multiple of the
        // factor: round(15/10)*10 == 20, round(1.4/10)*10 == 0.
        assert_eq!(qgs_double_to_string(15.0, -1), "20");
        assert_eq!(qgs_double_to_string(1.4, -1), "0");
        assert_eq!(qgs_double_to_string(150.0, -2), "200");
    }
}
