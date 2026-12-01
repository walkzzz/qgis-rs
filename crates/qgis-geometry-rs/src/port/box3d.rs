//! Port of QGIS 3.44 `src/core/geometry/qgsbox3d.h/.cpp` — the subset of
//! `QgsBox3D` needed by the point unit: construction with normalization,
//! `contains`, `isNull`, `is2d`, `toRectangle` and `operator==`.

use super::num::qgs_double_near;
use super::rectangle::QgsRectangle;

/// `QgsBox3D` — a 3D box: a 2D bounds rectangle (`mBounds2d`) plus
/// `mZmin` / `mZmax`.
#[derive(Debug, Clone, Copy)]
pub struct QgsBox3D {
    bounds: QgsRectangle,
    z_min: f64,
    z_max: f64,
}

#[allow(non_snake_case)]
impl QgsBox3D {
    /// `QgsBox3D(xmin, ymin, zmin, xmax, ymax, zmax)` — normalized by
    /// default (the C++ `normalize` flag defaults to true).
    pub fn new(xmin: f64, ymin: f64, zmin: f64, xmax: f64, ymax: f64, zmax: f64) -> Self {
        Self::with_normalize(xmin, ymin, zmin, xmax, ymax, zmax, true)
    }

    /// The C++ constructor with the explicit `normalize` flag.
    #[allow(clippy::too_many_arguments)]
    pub fn with_normalize(
        xmin: f64,
        ymin: f64,
        zmin: f64,
        xmax: f64,
        ymax: f64,
        zmax: f64,
        normalize: bool,
    ) -> Self {
        let mut box_ = Self {
            bounds: QgsRectangle::new_unchecked(xmin, ymin, xmax, ymax),
            z_min: zmin,
            z_max: zmax,
        };
        if normalize {
            box_.normalize();
        }
        box_
    }

    /// `normalize()` — swaps inverted bounds. NaN-safe: a NaN comparison is
    /// false, so null bounds pass through unchanged.
    pub fn normalize(&mut self) {
        self.bounds.normalize();
        if self.z_min > self.z_max {
            std::mem::swap(&mut self.z_min, &mut self.z_max);
        }
    }

    /// `xMinimum()`.
    pub fn xMinimum(&self) -> f64 {
        self.bounds.xMinimum()
    }

    /// `yMinimum()`.
    pub fn yMinimum(&self) -> f64 {
        self.bounds.yMinimum()
    }

    /// `zMinimum()`.
    pub fn zMinimum(&self) -> f64 {
        self.z_min
    }

    /// `xMaximum()`.
    pub fn xMaximum(&self) -> f64 {
        self.bounds.xMaximum()
    }

    /// `yMaximum()`.
    pub fn yMaximum(&self) -> f64 {
        self.bounds.yMaximum()
    }

    /// `zMaximum()`.
    pub fn zMaximum(&self) -> f64 {
        self.z_max
    }

    /// `is2d()` — no z bounds stored (both NaN).
    pub fn is2d(&self) -> bool {
        self.z_min.is_nan() && self.z_max.is_nan()
    }

    /// `contains(x, y, z)` (qgsbox3d.cpp) — the 2D bounds must contain
    /// (x, y); a NaN `z` or a 2D box satisfies the z check automatically.
    pub fn contains(&self, x: f64, y: f64, z: f64) -> bool {
        if !self.bounds.contains_xy(x, y) {
            return false;
        }
        if z.is_nan() || self.is2d() {
            true
        } else {
            self.z_min <= z && z <= self.z_max
        }
    }

    /// `isNull()` (qgsbox3d.cpp) — all six values NaN, or the "maximal
    /// inverted" sentinel layout.
    pub fn isNull(&self) -> bool {
        (self.bounds.isNull() && self.z_min.is_nan() && self.z_max.is_nan())
            || (self.bounds.xMinimum() == f64::MAX
                && self.bounds.yMinimum() == f64::MAX
                && self.z_min == f64::MAX
                && self.bounds.xMaximum() == -f64::MAX
                && self.bounds.yMaximum() == -f64::MAX
                && self.z_max == -f64::MAX)
    }

    /// `toRectangle()` — the 2D bounds.
    pub fn toRectangle(&self) -> QgsRectangle {
        self.bounds
    }
}

impl PartialEq for QgsBox3D {
    /// `operator==` — 2D bounds via `QgsRectangle::operator==`, z bounds
    /// via `qgsDoubleNear`.
    fn eq(&self, other: &Self) -> bool {
        self.bounds == other.bounds
            && qgs_double_near(self.z_min, other.z_min)
            && qgs_double_near(self.z_max, other.z_max)
    }
}
