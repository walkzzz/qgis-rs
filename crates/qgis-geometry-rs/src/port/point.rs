//! Port of `src/core/qgspointxy.h/.cpp` (QGIS 3.44) — `QgsPointXY`.
//!
//! `QgsPointXY` is QGIS's strictly 2-dimensional point. The Qt bits
//! (`Q_PROPERTY`, `QVariant`, `Q_GADGET`) are dropped; the computation and
//! its exact comparison semantics are kept.

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

use super::num::{distance_2d, fuzzy_equal, qgs_double_to_string, sqr_distance_2d};
use super::vector::QgsVector;

/// Faithful port of QGIS's `QgsPointXY`.
#[derive(Debug, Clone, Copy)]
pub struct QgsPointXY {
    pub(crate) x: f64,
    pub(crate) y: f64,
    /// C++ `mIsEmpty`: true only for the default-constructed (0, 0) point.
    pub(crate) is_empty: bool,
}

impl Default for QgsPointXY {
    /// `QgsPointXY() = default;` — coordinates (0, 0), marked empty since
    /// QGIS 3.10.
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            is_empty: true,
        }
    }
}

impl QgsPointXY {
    /// `QgsPointXY(const QgsPoint&)` (qgspointxy.cpp:36) — an empty point
    /// becomes (0, 0) marked empty, otherwise the x/y pass through.
    pub fn from_qgs_point(p: &super::qgspoint::QgsPoint) -> Self {
        if p.isEmpty() {
            Self::default()
        } else {
            Self::new(p.x(), p.y())
        }
    }
}

#[allow(non_snake_case)]
impl QgsPointXY {
    /// `QgsPointXY(double x, double y)`.
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            is_empty: false,
        }
    }

    /// `setX(x)` — also clears the empty flag.
    pub fn setX(&mut self, x: f64) {
        self.x = x;
        self.is_empty = false;
    }

    /// `setY(y)` — also clears the empty flag.
    pub fn setY(&mut self, y: f64) {
        self.y = y;
        self.is_empty = false;
    }

    /// `set(x, y)` — also clears the empty flag.
    pub fn set(&mut self, x: f64, y: f64) {
        self.x = x;
        self.y = y;
        self.is_empty = false;
    }

    /// `x()`.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// `y()`.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// `isEmpty()` — since QGIS 3.10: true only until coordinates are set.
    pub fn isEmpty(&self) -> bool {
        self.is_empty
    }

    /// `sqrDist(x, y)` — `QgsGeometryUtilsBase::sqrDistance2D`.
    pub fn sqrDist(&self, x: f64, y: f64) -> f64 {
        sqr_distance_2d(self.x, self.y, x, y)
    }

    /// `sqrDist(other)`.
    pub fn sqrDistTo(&self, other: Self) -> f64 {
        self.sqrDist(other.x, other.y)
    }

    /// `distance(x, y)` — `QgsGeometryUtilsBase::distance2D`.
    pub fn distance(&self, x: f64, y: f64) -> f64 {
        distance_2d(self.x, self.y, x, y)
    }

    /// `distance(other)`.
    pub fn distanceTo(&self, other: Self) -> f64 {
        self.distance(other.x, other.y)
    }

    /// `compare(other, epsilon)` — `fuzzyEqual` with the given epsilon
    /// (QGIS default: `4 * DBL_EPSILON`).
    pub fn compare(&self, other: Self, epsilon: f64) -> bool {
        fuzzy_equal(epsilon, self.x, self.y, other.x, other.y)
    }

    /// `azimuth(other)` — clockwise in degrees, starting from north
    /// (qgspointxy.cpp: `atan2(dx, dy) * 180 / M_PI`).
    pub fn azimuth(&self, other: Self) -> f64 {
        let dx = other.x - self.x;
        let dy = other.y - self.y;
        dx.atan2(dy) * 180.0 / std::f64::consts::PI
    }

    /// `multiply(scalar)`.
    pub fn multiply(&mut self, scalar: f64) {
        self.x *= scalar;
        self.y *= scalar;
    }

    /// `operator-(const QgsPointXY&)` → `QgsVector`.
    pub fn point_diff(&self, p: Self) -> QgsVector {
        QgsVector::new(self.x - p.x, self.y - p.y)
    }

    /// `operator+(QgsVector)`.
    pub fn add_vector(&self, v: QgsVector) -> Self {
        Self::new(self.x + v.x(), self.y + v.y())
    }

    /// `operator-(QgsVector)`.
    pub fn sub_vector(&self, v: QgsVector) -> Self {
        Self::new(self.x - v.x(), self.y - v.y())
    }

    /// `operator+=(QgsVector)`.
    pub fn add_assign_vector(&mut self, v: QgsVector) {
        *self = self.add_vector(v);
    }

    /// `operator-=(QgsVector)`.
    pub fn sub_assign_vector(&mut self, v: QgsVector) {
        *self = self.sub_vector(v);
    }

    /// `operator*(double)`.
    pub fn mul_scalar(&self, scalar: f64) -> Self {
        Self::new(self.x * scalar, self.y * scalar)
    }

    /// `operator/(double)`.
    pub fn div_scalar(&self, scalar: f64) -> Self {
        Self::new(self.x / scalar, self.y / scalar)
    }

    /// `operator*=(double)`.
    pub fn mul_assign_scalar(&mut self, scalar: f64) {
        self.x *= scalar;
        self.y *= scalar;
    }

    /// `operator/=(double)`.
    pub fn div_assign_scalar(&mut self, scalar: f64) {
        self.x /= scalar;
        self.y /= scalar;
    }

    /// `toString(precision)` (qgspointxy.cpp).
    ///
    /// The `precision < 0` branch of the C++ original writes through a
    /// `QTextStream` in smart notation with 12 significant digits; Rust's
    /// `{:.*}` (`%g`-style, significant digits) is the closest standard
    /// equivalent. The `precision >= 0` branch is exact: fixed notation,
    /// non-finite values printed as `"infinite"`.
    pub fn toString(&self, precision: i32) -> String {
        if precision < 0 {
            format!("{:.*}, {:.*}", 12, self.x, 12, self.y)
        } else {
            let p = precision as usize;
            let x = if self.x.is_finite() {
                format!("{:.p$}", self.x, p = p)
            } else {
                "infinite".to_string()
            };
            let y = if self.y.is_finite() {
                format!("{:.p$}", self.y, p = p)
            } else {
                "infinite".to_string()
            };
            format!("{x},{y}")
        }
    }

    /// `asWkt()` — `"POINT (x y)"`, or `"POINT EMPTY"` for the default point
    /// (qgspointxy.cpp).
    pub fn asWkt(&self) -> String {
        if self.is_empty {
            "POINT EMPTY".to_string()
        } else {
            format!(
                "POINT({} {})",
                qgs_double_to_string(self.x, 17),
                qgs_double_to_string(self.y, 17)
            )
        }
    }

    /// `project(distance, bearing)` (qgspointxy.cpp) — Cartesian
    /// projection by `distance` at `bearing` degrees clockwise from north;
    /// never gains a z dimension.
    pub fn project(&self, distance: f64, bearing: f64) -> Self {
        let rads = bearing * std::f64::consts::PI / 180.0;
        let dx = distance * rads.sin();
        let dy = distance * rads.cos();
        Self::new(self.x + dx, self.y + dy)
    }
}

impl PartialEq for QgsPointXY {
    /// `operator==` — empty/empty is equal, empty/non-empty is not,
    /// otherwise `fuzzyEqual` with epsilon `1E-8`.
    fn eq(&self, other: &Self) -> bool {
        if self.is_empty && other.is_empty {
            return true;
        }
        if self.is_empty != other.is_empty {
            return false;
        }
        fuzzy_equal(1e-8, self.x, self.y, other.x, other.y)
    }
}

/// C++ `operator+(QgsVector)`.
impl Add<QgsVector> for QgsPointXY {
    type Output = Self;
    fn add(self, v: QgsVector) -> Self {
        self.add_vector(v)
    }
}

/// C++ `operator-(QgsVector)`.
impl Sub<QgsVector> for QgsPointXY {
    type Output = Self;
    fn sub(self, v: QgsVector) -> Self {
        self.sub_vector(v)
    }
}

/// C++ `operator-(QgsPointXY)` → `QgsVector`.
impl Sub<QgsPointXY> for QgsPointXY {
    type Output = QgsVector;
    fn sub(self, p: QgsPointXY) -> QgsVector {
        self.point_diff(p)
    }
}

/// C++ `operator+=(QgsVector)`.
impl AddAssign<QgsVector> for QgsPointXY {
    fn add_assign(&mut self, v: QgsVector) {
        self.add_assign_vector(v)
    }
}

/// C++ `operator-=(QgsVector)`.
impl SubAssign<QgsVector> for QgsPointXY {
    fn sub_assign(&mut self, v: QgsVector) {
        self.sub_assign_vector(v)
    }
}

/// C++ `operator*(double)`.
impl Mul<f64> for QgsPointXY {
    type Output = Self;
    fn mul(self, scalar: f64) -> Self {
        self.mul_scalar(scalar)
    }
}

/// C++ `operator/(double)`.
impl Div<f64> for QgsPointXY {
    type Output = Self;
    fn div(self, scalar: f64) -> Self {
        self.div_scalar(scalar)
    }
}

/// C++ `operator*=(double)`.
impl MulAssign<f64> for QgsPointXY {
    fn mul_assign(&mut self, scalar: f64) {
        self.mul_assign_scalar(scalar)
    }
}

/// C++ `operator/=(double)`.
impl DivAssign<f64> for QgsPointXY {
    fn div_assign(&mut self, scalar: f64) {
        self.div_assign_scalar(scalar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_distance() {
        let p = QgsPointXY::new(1.0, 2.0);
        assert_eq!(p.distance(4.0, 6.0), 5.0);
        assert_eq!(p.sqrDist(4.0, 6.0), 25.0);
        assert_eq!(p.distanceTo(QgsPointXY::new(4.0, 6.0)), 5.0);
    }

    #[test]
    fn point_azimuth() {
        let p = QgsPointXY::new(0.0, 0.0);
        // straight north: 0°; east: 90°; south: 180°
        assert_eq!(p.azimuth(QgsPointXY::new(0.0, 1.0)), 0.0);
        assert_eq!(p.azimuth(QgsPointXY::new(1.0, 0.0)), 90.0);
        assert_eq!(p.azimuth(QgsPointXY::new(0.0, -1.0)), 180.0);
    }

    #[test]
    fn point_equality() {
        assert_eq!(QgsPointXY::default(), QgsPointXY::default());
        assert_ne!(QgsPointXY::default(), QgsPointXY::new(0.0, 0.0));
        assert_eq!(QgsPointXY::new(1.0, 1.0), QgsPointXY::new(1.0 + 1e-12, 1.0));
        assert_ne!(QgsPointXY::new(1.0, 1.0), QgsPointXY::new(1.0 + 1e-6, 1.0));
    }

    #[test]
    fn point_wkt() {
        assert_eq!(QgsPointXY::new(1.5, -2.0).asWkt(), "POINT(1.5 -2)");
        assert_eq!(QgsPointXY::default().asWkt(), "POINT EMPTY");
    }
}
