//! Port of `src/core/qgsvector.h` (QGIS 3.44) — `QgsVector`.
//!
//! All methods below were inline in the C++ header; they are transcribed
//! directly, keeping QGIS's names so the mapping stays auditable.

use super::num::{qgs_double_near, qgs_double_to_string};

/// Faithful port of QGIS's `QgsVector` — a 2D vector.
#[derive(Debug, Clone, Copy, Default)]
pub struct QgsVector {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

#[allow(non_snake_case)]
impl QgsVector {
    /// `QgsVector(double x, double y)`. The default-constructed vector is
    /// (0, 0), matching the C++ member defaults.
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// `x()`.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// `y()`.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// `operator*(double)` — scale by a scalar.
    pub fn mul_scalar(self, scalar: f64) -> Self {
        Self::new(self.x * scalar, self.y * scalar)
    }

    /// `operator/(double)` — implemented in QGIS as `*this * (1.0 / scalar)`.
    pub fn div_scalar(self, scalar: f64) -> Self {
        self.mul_scalar(1.0 / scalar)
    }

    /// `operator*(QgsVector)` — dot product.
    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// `operator+=(QgsVector)`.
    pub fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }

    /// `operator-=(QgsVector)`.
    pub fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }

    /// `perpVector()` — rotated 90 degrees counter-clockwise.
    pub fn perpVector(&self) -> Self {
        Self::new(-self.y, self.x)
    }

    /// `angle()` — radians in [0, 2π).
    pub fn angle(&self) -> f64 {
        let angle = self.y.atan2(self.x);
        if angle < 0.0 {
            angle + 2.0 * std::f64::consts::PI
        } else {
            angle
        }
    }

    /// `angle(QgsVector v)` — the angle from this vector to `v`, radians.
    pub fn angle_to(&self, v: Self) -> f64 {
        v.angle() - self.angle()
    }

    /// `crossProduct(v)` — `x1 * y2 - y1 * x2`.
    pub fn crossProduct(&self, v: Self) -> f64 {
        self.x * v.y() - self.y * v.x()
    }

    /// `toString(precision = 17)` — `"Vector (x, y)"`.
    pub fn toString(&self, precision: i32) -> String {
        format!(
            "Vector ({}, {})",
            qgs_double_to_string(self.x, precision),
            qgs_double_to_string(self.y, precision)
        )
    }

    /// `length()` — `sqrt(x^2 + y^2)`.
    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    /// `lengthSquared()`.
    pub fn lengthSquared(&self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    /// `rotateBy(rot)` — via polar coordinates (qgsvector.cpp):
    /// `angle = atan2(y, x) + rot`, then `(len * cos, len * sin)`.
    pub fn rotateBy(&self, rot: f64) -> Self {
        let angle = self.y.atan2(self.x) + rot;
        let len = self.length();
        Self::new(len * angle.cos(), len * angle.sin())
    }

    /// `normalized()` — the unit vector. C++ throws `QgsException` for a
    /// zero-length vector; the port panics with the same message (Rust
    /// counterpart of the C++ exception).
    pub fn normalized(&self) -> Self {
        let len = self.length();
        if len == 0.0 {
            panic!("normalized vector of null vector undefined");
        }
        self.div_scalar(len)
    }
}

impl PartialEq for QgsVector {
    /// `operator==` — `qgsDoubleNear` on both components.
    fn eq(&self, other: &Self) -> bool {
        qgs_double_near(self.x, other.x) && qgs_double_near(self.y, other.y)
    }
}

/// C++ `operator-()` (unary).
impl std::ops::Neg for QgsVector {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

/// C++ `operator+(QgsVector)`.
impl std::ops::Add for QgsVector {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

/// C++ `operator-(QgsVector)`.
impl std::ops::Sub for QgsVector {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

/// C++ `operator*(double)` — scale by a scalar.
impl std::ops::Mul<f64> for QgsVector {
    type Output = Self;
    fn mul(self, scalar: f64) -> Self {
        self.mul_scalar(scalar)
    }
}

/// C++ `operator/(double)`.
impl std::ops::Div<f64> for QgsVector {
    type Output = Self;
    fn div(self, scalar: f64) -> Self {
        self.div_scalar(scalar)
    }
}

/// C++ `operator*(QgsVector)` — dot product.
impl std::ops::Mul<QgsVector> for QgsVector {
    type Output = f64;
    fn mul(self, other: QgsVector) -> f64 {
        self.dot(other)
    }
}

/// C++ `operator+=(QgsVector)`.
impl std::ops::AddAssign for QgsVector {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

/// C++ `operator-=(QgsVector)`.
impl std::ops::SubAssign for QgsVector {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_algebra() {
        let a = QgsVector::new(3.0, 4.0);
        let b = QgsVector::new(1.0, 2.0);
        assert_eq!(a.dot(b), 11.0);
        assert_eq!(a + b, QgsVector::new(4.0, 6.0));
        assert_eq!(a - b, QgsVector::new(2.0, 2.0));
        assert_eq!(a.mul_scalar(2.0), QgsVector::new(6.0, 8.0));
        assert_eq!(a.div_scalar(2.0), QgsVector::new(1.5, 2.0));
        assert_eq!(a.perpVector(), QgsVector::new(-4.0, 3.0));
        assert_eq!(a.crossProduct(b), 3.0 * 2.0 - 4.0 * 1.0);
    }

    #[test]
    fn vector_angle() {
        let east = QgsVector::new(1.0, 0.0);
        let north = QgsVector::new(0.0, 1.0);
        assert!((east.angle() - 0.0).abs() < 1e-12);
        assert!((north.angle() - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        // angle from east to north is +90°
        assert!((east.angle_to(north) - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    }
}
