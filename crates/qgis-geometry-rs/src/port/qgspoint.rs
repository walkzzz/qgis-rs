//! Port of QGIS 3.44 `src/core/geometry/qgspoint.h/.cpp` — `QgsPoint`.
//!
//! A point with x/y and optional z/m dimensions, identified by a
//! `WkbType` (Point / PointZ / PointM / PointZM / Point25D). The Qt bits
//! (Q_PROPERTY, QVariant, QDomElement, QPainter), the CRS transform
//! (S2), the abstract geometry transformer and the GML/JSON/KML exports
//! are out of scope for this unit — see `REPORT.md`.

use std::ops::{Add, AddAssign, Sub, SubAssign};

use super::box3d::QgsBox3D;
use super::num::{
    azimuth, distance_2d, distance_3d, fuzzy_distance_equal_n, fuzzy_equal_n, qgs_double_near,
    qgs_double_to_string, sqr_distance_2d, sqr_distance_3d,
};
use super::point::QgsPointXY;
use super::rectangle::QgsRectangle;
use super::vector::QgsVector;
use super::vertex_id::QgsVertexId;
use super::wkbtype::WkbType;

/// `QgsPoint` — a 2/3/4-dimensional point with a WKB type.
#[derive(Debug, Clone, Copy)]
pub struct QgsPoint {
    x: f64,
    y: f64,
    z: f64,
    m: f64,
    wkb_type: WkbType,
}

impl Default for QgsPoint {
    /// `QgsPoint()`.
    fn default() -> Self {
        Self::new()
    }
}

#[allow(non_snake_case)]
impl QgsPoint {
    /// `QgsPoint()` — all coordinates NaN, type inferred (Point).
    pub fn new() -> Self {
        Self::coords(f64::NAN, f64::NAN, f64::NAN, f64::NAN, WkbType::UNKNOWN)
    }

    /// `QgsPoint(x, y, z, m, wkbType)` with the C++ default arguments
    /// (all NaN, type Unknown → inferred from which of z/m are present).
    pub fn coords(x: f64, y: f64, z: f64, m: f64, wkb_type: WkbType) -> Self {
        let wkb_type = if wkb_type != WkbType::UNKNOWN {
            // C++ asserts flatType(wkbType) == Point here; the assert is
            // stripped in release builds, so the value passes through.
            wkb_type
        } else if z.is_nan() {
            if m.is_nan() {
                WkbType::POINT
            } else {
                WkbType::POINT_M
            }
        } else if m.is_nan() {
            WkbType::POINT_Z
        } else {
            WkbType::POINT_ZM
        };
        Self {
            x,
            y,
            z,
            m,
            wkb_type,
        }
    }

    /// `QgsPoint(Qgis::WkbType, x, y, z, m)` — z/m kept only when the type
    /// carries the corresponding dimension.
    pub fn with_type(wkb_type: WkbType, x: f64, y: f64, z: f64, m: f64) -> Self {
        let z = if wkb_type.has_z() { z } else { f64::NAN };
        let m = if wkb_type.has_m() { m } else { f64::NAN };
        Self {
            x,
            y,
            z,
            m,
            wkb_type,
        }
    }

    /// `QgsPoint(x, y)` — z/m NaN, type inferred (Point).
    pub fn xy(x: f64, y: f64) -> Self {
        Self::coords(x, y, f64::NAN, f64::NAN, WkbType::UNKNOWN)
    }

    /// `QgsPoint(x, y, z)` — m NaN, type inferred (PointZ).
    pub fn xyz(x: f64, y: f64, z: f64) -> Self {
        Self::coords(x, y, z, f64::NAN, WkbType::UNKNOWN)
    }

    /// `QgsPoint(const QgsPointXY&)` — 2D; an empty point becomes NaN/NaN.
    pub fn from_point_xy(p: QgsPointXY) -> Self {
        let (x, y) = if p.isEmpty() {
            (f64::NAN, f64::NAN)
        } else {
            (p.x(), p.y())
        };
        Self {
            x,
            y,
            z: f64::NAN,
            m: f64::NAN,
            wkb_type: WkbType::POINT,
        }
    }

    /// `x()`.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// `y()`.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// `z()`.
    pub fn z(&self) -> f64 {
        self.z
    }

    /// `m()`.
    pub fn m(&self) -> f64 {
        self.m
    }

    /// `wkbType()`.
    pub fn wkbType(&self) -> WkbType {
        self.wkb_type
    }

    /// `is3D()` — the type carries a z dimension.
    pub fn is3D(&self) -> bool {
        self.wkb_type.has_z()
    }

    /// `isMeasure()` — the type carries an m dimension.
    pub fn isMeasure(&self) -> bool {
        self.wkb_type.has_m()
    }

    /// `setX(x)`.
    pub fn setX(&mut self, x: f64) {
        self.x = x;
    }

    /// `setY(y)`.
    pub fn setY(&mut self, y: f64) {
        self.y = y;
    }

    /// `setZ(z)` — no effect unless the point has a z dimension.
    pub fn setZ(&mut self, z: f64) {
        if !self.is3D() {
            return;
        }
        self.z = z;
    }

    /// `setM(m)` — no effect unless the point has an m dimension.
    pub fn setM(&mut self, m: f64) {
        if !self.isMeasure() {
            return;
        }
        self.m = m;
    }

    /// `rx()` — mutable reference to the x coordinate (in-place edits,
    /// qgspoint.h).
    pub fn rx(&mut self) -> &mut f64 {
        &mut self.x
    }

    /// `ry()` — mutable reference to the y coordinate.
    pub fn ry(&mut self) -> &mut f64 {
        &mut self.y
    }

    /// `rz()` — mutable reference to the z coordinate.
    pub fn rz(&mut self) -> &mut f64 {
        &mut self.z
    }

    /// `rm()` — mutable reference to the m value.
    pub fn rm(&mut self) -> &mut f64 {
        &mut self.m
    }

    /// `fuzzyEqual(other, epsilon = 1e-8)` — the WKB types must match,
    /// then pairwise comparison of the dimensions the type carries
    /// (qgspoint.h `fuzzyHelper`).
    pub fn fuzzyEqual(&self, other: &QgsPoint, epsilon: f64) -> bool {
        if self.wkb_type != other.wkb_type {
            return false;
        }
        let is_3d = self.is3D();
        let is_m = self.isMeasure();
        if is_3d && is_m {
            fuzzy_equal_n(
                epsilon,
                &[
                    self.x, self.y, self.z, self.m, other.x, other.y, other.z, other.m,
                ],
            )
        } else if is_3d {
            fuzzy_equal_n(
                epsilon,
                &[self.x, self.y, self.z, other.x, other.y, other.z],
            )
        } else if is_m {
            fuzzy_equal_n(
                epsilon,
                &[self.x, self.y, self.m, other.x, other.y, other.m],
            )
        } else {
            fuzzy_equal_n(epsilon, &[self.x, self.y, other.x, other.y])
        }
    }

    /// `fuzzyDistanceEqual(other, epsilon = 1e-8)` — the squared component
    /// differences must sum to less than `epsilon^2`.
    pub fn fuzzyDistanceEqual(&self, other: &QgsPoint, epsilon: f64) -> bool {
        if self.wkb_type != other.wkb_type {
            return false;
        }
        let is_3d = self.is3D();
        let is_m = self.isMeasure();
        if is_3d && is_m {
            fuzzy_distance_equal_n(
                epsilon,
                &[
                    self.x, self.y, self.z, self.m, other.x, other.y, other.z, other.m,
                ],
            )
        } else if is_3d {
            fuzzy_distance_equal_n(
                epsilon,
                &[self.x, self.y, self.z, other.x, other.y, other.z],
            )
        } else if is_m {
            fuzzy_distance_equal_n(
                epsilon,
                &[self.x, self.y, self.m, other.x, other.y, other.m],
            )
        } else {
            fuzzy_distance_equal_n(epsilon, &[self.x, self.y, other.x, other.y])
        }
    }

    /// `isEmpty()` — either x or y is NaN.
    pub fn isEmpty(&self) -> bool {
        self.x.is_nan() || self.y.is_nan()
    }

    /// `wktTypeStr()` — `"Point"`, `"Point Z"`, `"Point M"` or
    /// `"Point ZM"` (qgsabstractgeometry.cpp).
    pub fn wktTypeStr(&self) -> String {
        let mut s = String::from("Point");
        let mut suffix = String::new();
        if self.is3D() {
            suffix.push('Z');
        }
        if self.isMeasure() {
            suffix.push('M');
        }
        if !suffix.is_empty() {
            s.push(' ');
            s.push_str(&suffix);
        }
        s
    }

    /// `clear()` (qgspoint.cpp) — x/y NaN; z/m become 0 when the dimension
    /// exists, NaN otherwise; the type is preserved.
    pub fn clear(&mut self) {
        self.x = f64::NAN;
        self.y = f64::NAN;
        self.z = if self.is3D() { 0.0 } else { f64::NAN };
        self.m = if self.isMeasure() { 0.0 } else { f64::NAN };
    }

    /// `distance(x, y)` — Cartesian 2D distance.
    pub fn distance(&self, x: f64, y: f64) -> f64 {
        distance_2d(self.x, self.y, x, y)
    }

    /// `distance(other)`.
    pub fn distanceTo(&self, other: &QgsPoint) -> f64 {
        distance_2d(self.x, self.y, other.x, other.y)
    }

    /// `distanceSquared(x, y)`.
    pub fn distanceSquared(&self, x: f64, y: f64) -> f64 {
        sqr_distance_2d(self.x, self.y, x, y)
    }

    /// `distanceSquared(other)`.
    pub fn distanceSquaredTo(&self, other: &QgsPoint) -> f64 {
        sqr_distance_2d(self.x, self.y, other.x, other.y)
    }

    /// `distance3D(x, y, z)` — 3D when this point is 3D or `z` is present,
    /// otherwise 2D (a missing z makes the result NaN).
    pub fn distance3D(&self, x: f64, y: f64, z: f64) -> f64 {
        if self.is3D() || !z.is_nan() {
            distance_3d(self.x, self.y, self.z, x, y, z)
        } else {
            distance_2d(self.x, self.y, x, y)
        }
    }

    /// `distance3D(other)`.
    pub fn distance3DTo(&self, other: &QgsPoint) -> f64 {
        if self.is3D() || other.is3D() {
            distance_3d(self.x, self.y, self.z, other.x, other.y, other.z)
        } else {
            distance_2d(self.x, self.y, other.x, other.y)
        }
    }

    /// `distanceSquared3D(x, y, z)`.
    pub fn distanceSquared3D(&self, x: f64, y: f64, z: f64) -> f64 {
        if self.is3D() || !z.is_nan() {
            sqr_distance_3d(self.x, self.y, self.z, x, y, z)
        } else {
            sqr_distance_2d(self.x, self.y, x, y)
        }
    }

    /// `distanceSquared3D(other)`.
    pub fn distanceSquared3DTo(&self, other: &QgsPoint) -> f64 {
        if self.is3D() || other.is3D() {
            sqr_distance_3d(self.x, self.y, self.z, other.x, other.y, other.z)
        } else {
            sqr_distance_2d(self.x, self.y, other.x, other.y)
        }
    }

    /// `azimuth(other)` — clockwise in degrees, starting from north.
    pub fn azimuth(&self, other: &QgsPoint) -> f64 {
        azimuth(self.x, self.y, other.x, other.y)
    }

    /// `inclination(other)` — 0 (zenith) to 180 (nadir); 90 for coincident
    /// points (qgspoint.cpp).
    pub fn inclination(&self, other: &QgsPoint) -> f64 {
        let distance = self.distance3DTo(other);
        if qgs_double_near(distance, 0.0) {
            return 90.0;
        }
        let dz = other.z - self.z;
        (dz / distance).acos() * 180.0 / std::f64::consts::PI
    }

    /// `project(distance, azimuth, inclination = 90)` (qgspoint.cpp) —
    /// Cartesian projection; gains a z dimension unless the inclination is
    /// 90 (horizon).
    pub fn project(&self, distance: f64, azimuth_deg: f64, inclination: f64) -> Self {
        let mut p_type = self.wkb_type;
        let rads_xy = azimuth_deg * std::f64::consts::PI / 180.0;
        let inclination = inclination % 360.0;

        if !qgs_double_near(inclination, 90.0) {
            p_type = p_type.add_z();
        }

        let (dx, dy, dz) = if !self.is3D() && qgs_double_near(inclination, 90.0) {
            (distance * rads_xy.sin(), distance * rads_xy.cos(), 0.0)
        } else {
            let rads_z = inclination * std::f64::consts::PI / 180.0;
            (
                distance * rads_z.sin() * rads_xy.sin(),
                distance * rads_z.sin() * rads_xy.cos(),
                distance * rads_z.cos(),
            )
        };

        Self::coords(self.x + dx, self.y + dy, self.z + dz, self.m, p_type)
    }

    /// `operator-(QgsPoint)` → `QgsVector` (the 2D difference, qgspoint.h).
    pub fn point_diff(&self, p: &QgsPoint) -> QgsVector {
        QgsVector::new(self.x - p.x, self.y - p.y)
    }
}

impl PartialEq for QgsPoint {
    /// `operator==` — `fuzzyEqual(other, 1e-8)`.
    fn eq(&self, other: &Self) -> bool {
        self.fuzzyEqual(other, 1e-8)
    }
}

/// C++ `operator-(QgsPoint)` → `QgsVector`.
impl Sub<QgsPoint> for QgsPoint {
    type Output = QgsVector;
    fn sub(self, other: QgsPoint) -> QgsVector {
        QgsVector::new(self.x - other.x, self.y - other.y)
    }
}

/// C++ `operator+(QgsVector)` — x/y only; z/m are carried over unchanged.
impl Add<QgsVector> for QgsPoint {
    type Output = QgsPoint;
    fn add(self, v: QgsVector) -> QgsPoint {
        let mut r = self;
        r.x += v.x();
        r.y += v.y();
        r
    }
}

/// C++ `operator-(QgsVector)`.
impl Sub<QgsVector> for QgsPoint {
    type Output = QgsPoint;
    fn sub(self, v: QgsVector) -> QgsPoint {
        let mut r = self;
        r.x -= v.x();
        r.y -= v.y();
        r
    }
}

/// C++ `operator+=(QgsVector)`.
impl AddAssign<QgsVector> for QgsPoint {
    fn add_assign(&mut self, v: QgsVector) {
        self.x += v.x();
        self.y += v.y();
    }
}

/// C++ `operator-=(QgsVector)`.
impl SubAssign<QgsVector> for QgsPoint {
    fn sub_assign(&mut self, v: QgsVector) {
        self.x -= v.x();
        self.y -= v.y();
    }
}

#[allow(non_snake_case)]
impl QgsPoint {
    /// `addZValue(zValue = 0)` (qgspoint.cpp) — false if already 3D.
    pub fn addZValue(&mut self, z_value: f64) -> bool {
        if self.wkb_type.has_z() {
            return false;
        }
        self.wkb_type = self.wkb_type.add_z();
        self.z = z_value;
        true
    }

    /// `addMValue(mValue = 0)` (qgspoint.cpp) — false if it already has a
    /// measure.
    pub fn addMValue(&mut self, m_value: f64) -> bool {
        if self.wkb_type.has_m() {
            return false;
        }
        self.wkb_type = self.wkb_type.add_m();
        self.m = m_value;
        true
    }

    /// `dropZValue()` (qgspoint.cpp) — false unless 3D; z becomes NaN.
    pub fn dropZValue(&mut self) -> bool {
        if !self.is3D() {
            return false;
        }
        self.wkb_type = self.wkb_type.drop_z();
        self.z = f64::NAN;
        true
    }

    /// `dropMValue()` (qgspoint.cpp) — false unless it has a measure; m
    /// becomes NaN.
    pub fn dropMValue(&mut self) -> bool {
        if !self.isMeasure() {
            return false;
        }
        self.wkb_type = self.wkb_type.drop_m();
        self.m = f64::NAN;
        true
    }

    /// `swapXy()` (qgspoint.cpp).
    pub fn swapXy(&mut self) {
        std::mem::swap(&mut self.x, &mut self.y);
    }

    /// `convertTo(type)` (qgspoint.cpp) — true for the point family only;
    /// drops the values of dimensions the target type does not carry.
    pub fn convertTo(&mut self, type_: WkbType) -> bool {
        if type_ == self.wkb_type {
            return true;
        }
        match type_ {
            WkbType::POINT => {
                self.z = f64::NAN;
                self.m = f64::NAN;
                self.wkb_type = type_;
                true
            }
            WkbType::POINT_Z | WkbType::POINT_25D => {
                self.m = f64::NAN;
                self.wkb_type = type_;
                true
            }
            WkbType::POINT_M => {
                self.z = f64::NAN;
                self.wkb_type = type_;
                true
            }
            WkbType::POINT_ZM => {
                self.wkb_type = type_;
                true
            }
            _ => false,
        }
    }

    /// `transformVertices(transform)` (qgspoint.cpp) — x/y always taken
    /// from the result; z/m only when the point has the dimension.
    pub fn transformVertices(&mut self, transform: impl Fn(QgsPoint) -> QgsPoint) {
        let res = transform(*self);
        self.x = res.x();
        self.y = res.y();
        if self.is3D() {
            self.z = res.z();
        }
        if self.isMeasure() {
            self.m = res.m();
        }
    }

    /// `transform(QTransform::fromScale(sx, sy), ...)` — the affine-scale
    /// subset of `transform(const QTransform&, ...)` (qgspoint.cpp):
    /// `x' = sx * x`, `y' = sy * y`; z/m scaled and translated only when
    /// the point has the dimension.
    #[allow(clippy::too_many_arguments)]
    pub fn transform_scale(
        &mut self,
        sx: f64,
        sy: f64,
        z_translate: f64,
        z_scale: f64,
        m_translate: f64,
        m_scale: f64,
    ) {
        self.x *= sx;
        self.y *= sy;
        if self.is3D() {
            self.z = self.z * z_scale + z_translate;
        }
        if self.isMeasure() {
            self.m = self.m * m_scale + m_translate;
        }
    }

    /// `filterVertices(filter)` (qgspoint.cpp) — no meaning for points
    /// (no-op).
    pub fn filterVertices(&mut self, _filter: impl Fn(&QgsPoint) -> bool) {}

    /// `snappedToGrid(hSpacing, vSpacing, dSpacing, mSpacing)`
    /// (qgspoint.cpp) — each present coordinate rounded to the nearest
    /// multiple of its spacing.
    pub fn snappedToGrid(
        &self,
        h_spacing: f64,
        v_spacing: f64,
        d_spacing: f64,
        m_spacing: f64,
    ) -> Self {
        fn gridify(value: f64, spacing: f64, extra_condition: bool) -> f64 {
            if spacing > 0.0 && extra_condition {
                (value / spacing).round() * spacing
            } else {
                value
            }
        }

        let x = gridify(self.x, h_spacing, true);
        let y = gridify(self.y, v_spacing, true);
        let z = gridify(self.z, d_spacing, self.wkb_type.has_z());
        let m = gridify(self.m, m_spacing, self.wkb_type.has_m());
        Self::with_type(self.wkb_type, x, y, z, m)
    }

    // ------------------------------------------------------------------
    // Vertex interface (qgspoint.cpp) — a point is its own single vertex.
    // ------------------------------------------------------------------

    /// `nCoordinates()` — 1.
    pub fn nCoordinates(&self) -> i32 {
        1
    }

    /// `vertexNumberFromVertexId(id)`.
    pub fn vertexNumberFromVertexId(&self, id: QgsVertexId) -> i32 {
        if id.vertex != 0 {
            -1
        } else {
            0
        }
    }

    /// `nextVertex(id, vertex)` — the point is the only vertex; a negative
    /// `id.vertex` restarts the cursor at 0 (part/ring are preserved).
    pub fn nextVertex(&self, id: &mut QgsVertexId, vertex: &mut QgsPoint) -> bool {
        if id.vertex < 0 {
            id.vertex = 0;
            if id.part < 0 {
                id.part = 0;
            }
            if id.ring < 0 {
                id.ring = 0;
            }
            *vertex = *self;
            true
        } else {
            false
        }
    }

    /// `adjacentVertices(vertex, previous, next)` — both neighbors
    /// invalid.
    pub fn adjacentVertices(
        &self,
        _vertex: QgsVertexId,
        previous: &mut QgsVertexId,
        next: &mut QgsVertexId,
    ) {
        *previous = QgsVertexId::default();
        *next = QgsVertexId::default();
    }

    /// `vertexAngle(vertex)` — undefined for points; 0.0.
    pub fn vertexAngle(&self, _vertex: QgsVertexId) -> f64 {
        0.0
    }

    /// `vertexCount(part = 0, ring = 0)` — the C++ parameters are unused; 1.
    pub fn vertexCount(&self) -> i32 {
        1
    }

    /// `ringCount(part = 0)` — the C++ parameter is unused; 1.
    pub fn ringCount(&self) -> i32 {
        1
    }

    /// `partCount()` — 1.
    pub fn partCount(&self) -> i32 {
        1
    }

    /// `vertexAt(id)` — always this point.
    pub fn vertexAt(&self, _id: QgsVertexId) -> QgsPoint {
        *self
    }

    /// `insertVertex(position, vertex)` — no effect; false.
    pub fn insertVertex(&mut self, _position: QgsVertexId, _vertex: QgsPoint) -> bool {
        false
    }

    /// `moveVertex(position, newPos)` (qgspoint.cpp) — `position` is
    /// ignored: x/y are always replaced, z/m only when both points carry
    /// the dimension.
    pub fn moveVertex(&mut self, _position: QgsVertexId, new_pos: &QgsPoint) -> bool {
        self.x = new_pos.x;
        self.y = new_pos.y;
        if self.is3D() && new_pos.is3D() {
            self.z = new_pos.z;
        }
        if self.isMeasure() && new_pos.isMeasure() {
            self.m = new_pos.m;
        }
        true
    }

    /// `deleteVertex(position)` — no effect; false.
    pub fn deleteVertex(&mut self, _position: QgsVertexId) -> bool {
        false
    }

    /// `removeDuplicateNodes(epsilon = 4*DBL_EPSILON, useZValues = false)`
    /// — always false for a point.
    pub fn removeDuplicateNodes(&mut self) -> bool {
        false
    }

    /// `closestSegment(pt, segmentPt, vertexAfter, leftOf)` — points have
    /// no segments: returns -1 and sets `leftOf` to 0.
    pub fn closestSegment(
        &self,
        _pt: &QgsPoint,
        _segment_pt: &mut QgsPoint,
        _vertex_after: &mut QgsVertexId,
        left_of: Option<&mut i32>,
    ) -> f64 {
        if let Some(lo) = left_of {
            *lo = 0;
        }
        -1.0
    }

    /// `segmentLength(id)` — 0.0.
    pub fn segmentLength(&self, _id: QgsVertexId) -> f64 {
        0.0
    }

    /// `boundary()` — null for points.
    pub fn boundary(&self) -> Option<QgsPoint> {
        None
    }

    /// `isValid(error, flags)` — always true; the C++ validity flags are
    /// dropped (a point is always valid).
    pub fn isValid(&self, _error: &mut String) -> bool {
        true
    }

    // ------------------------------------------------------------------
    // Measures — QgsAbstractGeometry base-class defaults.
    // ------------------------------------------------------------------

    /// `length()` — 0.0.
    pub fn length(&self) -> f64 {
        0.0
    }

    /// `perimeter()` — 0.0.
    pub fn perimeter(&self) -> f64 {
        0.0
    }

    /// `area()` — 0.0.
    pub fn area(&self) -> f64 {
        0.0
    }

    /// `centroid()` — the point's own single vertex.
    pub fn centroid(&self) -> QgsPoint {
        *self
    }

    /// `hasCurvedSegments()` — false.
    pub fn hasCurvedSegments(&self) -> bool {
        false
    }

    /// `segmentize()` — a clone.
    pub fn segmentize(&self) -> QgsPoint {
        *self
    }

    /// `toCurveType()` (qgspoint.cpp) — a clone.
    pub fn toCurveType(&self) -> QgsPoint {
        *self
    }

    /// `createEmptyWithSameType()` (qgspoint.cpp) — all coordinates NaN,
    /// same type.
    pub fn createEmptyWithSameType(&self) -> QgsPoint {
        let nan = f64::NAN;
        Self::coords(nan, nan, nan, nan, self.wkb_type)
    }

    /// `geometryType()` — "Point".
    pub fn geometryType(&self) -> &'static str {
        "Point"
    }

    /// `dimension()` — 0.
    pub fn dimension(&self) -> i32 {
        0
    }

    /// `boundingBox3D()` (qgspoint.cpp).
    pub fn boundingBox3D(&self) -> QgsBox3D {
        QgsBox3D::new(self.x, self.y, self.z, self.x, self.y, self.z)
    }

    /// `boundingBox()` — `boundingBox3D().toRectangle()`
    /// (qgsabstractgeometry.cpp).
    pub fn boundingBox(&self) -> QgsRectangle {
        self.boundingBox3D().toRectangle()
    }

    /// `boundingBoxIntersects(rect)` (qgspoint.cpp).
    pub fn boundingBoxIntersects(&self, rectangle: &QgsRectangle) -> bool {
        rectangle.contains_xy(self.x, self.y)
    }

    /// `boundingBoxIntersects(box3d)` (qgspoint.cpp).
    pub fn boundingBoxIntersects_3d(&self, box3d: &QgsBox3D) -> bool {
        box3d.contains(self.x, self.y, self.z)
    }

    // ------------------------------------------------------------------
    // WKT (qgspoint.cpp).
    // ------------------------------------------------------------------

    /// `asWkt()` — precision 17 (the C++ default).
    pub fn asWkt(&self) -> String {
        self.asWktPrec(17)
    }

    /// `asWkt(precision)`.
    pub fn asWktPrec(&self, precision: i32) -> String {
        let mut wkt = self.wktTypeStr();
        if self.isEmpty() {
            wkt.push_str(" EMPTY");
        } else {
            wkt.push_str(" (");
            wkt.push_str(&qgs_double_to_string(self.x, precision));
            wkt.push(' ');
            wkt.push_str(&qgs_double_to_string(self.y, precision));
            if self.is3D() {
                wkt.push(' ');
                wkt.push_str(&qgs_double_to_string(self.z, precision));
            }
            if self.isMeasure() {
                wkt.push(' ');
                wkt.push_str(&qgs_double_to_string(self.m, precision));
            }
            wkt.push(')');
        }
        wkt
    }

    /// `fromWkt(wkt)` (qgspoint.cpp) — parses a Point WKT block. The point
    /// is cleared first; a failed parse leaves it empty.
    pub fn fromWkt(&mut self, wkt: &str) -> bool {
        self.clear();

        let (wkb_type, contents) = wkt_read_block(wkt);

        if wkb_type.flat_type() != WkbType::POINT {
            return false;
        }
        self.wkb_type = wkb_type;

        // C++ `secondWithoutParentheses` — contents without parens and
        // without any whitespace.
        let stripped: String = contents
            .chars()
            .filter(|c| *c != '(' && *c != ')' && !c.is_whitespace())
            .collect();

        if contents.eq_ignore_ascii_case("EMPTY") || stripped.is_empty() {
            return true;
        }

        let coordinates: Vec<&str> = contents.split_whitespace().collect();

        // qgspoint.cpp: without this check "Point(a, b)" or
        // "Point(( 4, 3 ))" would parse as (0, 0).
        if coordinates.iter().any(|t| !is_number_token(t)) {
            return false;
        }

        if coordinates.len() < 2 {
            self.clear();
            return false;
        } else if coordinates.len() == 3 && !self.is3D() && !self.isMeasure() {
            // 3D coordinate for a 2D point: upgrade to z.
            self.wkb_type = self.wkb_type.add_z();
        } else if coordinates.len() >= 4 && (!self.is3D() || !self.isMeasure()) {
            // 4D coordinate: upgrade to z & m.
            self.wkb_type = self.wkb_type.add_z();
            self.wkb_type = self.wkb_type.add_m();
        }

        let mut idx = 0;
        self.x = coordinates[idx].parse().unwrap_or(f64::NAN);
        idx += 1;
        self.y = coordinates[idx].parse().unwrap_or(f64::NAN);
        idx += 1;
        if self.is3D() && coordinates.len() > 2 {
            self.z = coordinates[idx].parse().unwrap_or(f64::NAN);
            idx += 1;
        }
        if self.isMeasure() && coordinates.len() > 2 + self.is3D() as usize {
            self.m = coordinates[idx].parse().unwrap_or(f64::NAN);
        }

        true
    }

    // ------------------------------------------------------------------
    // WKB (qgspoint.cpp) — an endian byte, the 4-byte type code, then the
    // coordinate doubles in the writer's byte order.
    // ------------------------------------------------------------------

    /// `wkbSize()` — 1 (endian) + 4 (type) + (2 + is3D + isMeasure) * 8.
    pub fn wkbSize(&self) -> usize {
        1 + 4 + (2 + self.is3D() as usize + self.isMeasure() as usize) * 8
    }

    /// `asWkb()`.
    pub fn asWkb(&self) -> Vec<u8> {
        let mut wkb = Vec::with_capacity(self.wkbSize());
        wkb.push(native_endian_byte());
        wkb.extend_from_slice(&self.wkb_type.raw().to_ne_bytes());
        push_f64(&mut wkb, self.x);
        push_f64(&mut wkb, self.y);
        if self.is3D() {
            push_f64(&mut wkb, self.z);
        }
        if self.isMeasure() {
            push_f64(&mut wkb, self.m);
        }
        wkb
    }

    /// `fromWkb(wkb)` — reads the header and the coordinates. Returns
    /// false (after `clear()`) for a short buffer or a non-point type; a
    /// truncated buffer also returns false (C++ throws
    /// `QgsWkbException` — documented deviation).
    pub fn fromWkb(&mut self, wkb: &[u8]) -> bool {
        let type_ = read_header(wkb);
        if type_.flat_type() != WkbType::POINT {
            self.clear();
            return false;
        }
        self.wkb_type = type_;

        let swap = wkb[0] != native_endian_byte();
        let mut off = 5usize;
        let read_f64 = |off: &mut usize| -> Option<f64> {
            if *off + 8 > wkb.len() {
                return None;
            }
            let mut buf = [0u8; 8];
            buf.copy_from_slice(&wkb[*off..*off + 8]);
            *off += 8;
            let bits = if swap {
                if cfg!(target_endian = "little") {
                    u64::from_be_bytes(buf)
                } else {
                    u64::from_le_bytes(buf)
                }
            } else {
                u64::from_ne_bytes(buf)
            };
            Some(f64::from_bits(bits))
        };

        let fail = |point: &mut Self| -> bool {
            point.clear();
            false
        };
        let x = match read_f64(&mut off) {
            Some(v) => v,
            None => return fail(self),
        };
        let y = match read_f64(&mut off) {
            Some(v) => v,
            None => return fail(self),
        };
        let z = if self.is3D() {
            match read_f64(&mut off) {
                Some(v) => v,
                None => return fail(self),
            }
        } else {
            f64::NAN
        };
        let m = if self.isMeasure() {
            match read_f64(&mut off) {
                Some(v) => v,
                None => return fail(self),
            }
        } else {
            f64::NAN
        };

        self.x = x;
        self.y = y;
        self.z = z;
        self.m = m;
        true
    }
}

// ----------------------------------------------------------------------
// File-private helpers: `QgsGeometryUtils::wktReadBlock`, the
// coordinate-literal check of qgspoint.cpp and the `QgsWkbPtr` header
// read.
// ----------------------------------------------------------------------

/// `QgsGeometryUtils::wktReadBlock` (qgsgeometryutils.cpp) — split a WKT
/// string into (type, contents): the type name before the first `(` and
/// the paren-balanced coordinate body.
fn wkt_read_block(wkt: &str) -> (WkbType, String) {
    let mut contents = String::new();
    let mut working = wkt.to_string();
    let mut is_empty = false;

    if wkt.to_ascii_uppercase().contains("EMPTY") {
        let stripped: String = wkt.chars().filter(|c| !c.is_whitespace()).collect();
        if let Some(index) = stripped.find("EMPTY") {
            if index == stripped.len() - "EMPTY".len() {
                working = stripped[..index].to_string();
                contents = "EMPTY".to_string();
                is_empty = true;
            }
        }
    }

    if !is_empty {
        let opened = working.matches('(').count();
        let closed = working.matches(')').count();
        for _ in 0..opened.saturating_sub(closed) {
            working.push(')');
        }
        if closed > opened {
            working.truncate(working.len() - (closed - opened));
        }
        if let (Some(first), Some(last)) = (working.find('('), working.rfind(')')) {
            if first < last {
                contents = working[first + 1..last].to_string();
            }
        }
    }

    let type_part = match working.find('(') {
        Some(i) => working[..i].to_string(),
        None => working,
    };
    (WkbType::parse_type(&type_part), contents)
}

/// The number-literal check of qgspoint.cpp:
/// `^[+-]?(\d\.?\d*[Ee][+\-]?\d+|(\d+\.\d*|\d*\.\d+)|\d+)$`.
fn is_number_token(t: &str) -> bool {
    let bytes = t.as_bytes();
    let start = if matches!(bytes.first(), Some(b'+') | Some(b'-')) {
        1
    } else {
        0
    };
    if start >= bytes.len() {
        return false;
    }
    let rest = &bytes[start..];
    matches_exp(rest) || matches_fixed(rest) || matches_leading_dot(rest) || matches_int(rest)
}

fn is_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

/// `\d\.?\d*[Ee][+\-]?\d+`
fn matches_exp(rest: &[u8]) -> bool {
    let mut i = 0;
    let mut digits = 0;
    while i < rest.len() && is_digit(rest[i]) {
        i += 1;
        digits += 1;
    }
    if digits == 0 {
        return false;
    }
    if i < rest.len() && rest[i] == b'.' {
        i += 1;
    }
    while i < rest.len() && is_digit(rest[i]) {
        i += 1;
    }
    if i >= rest.len() || (rest[i] != b'E' && rest[i] != b'e') {
        return false;
    }
    i += 1;
    if i < rest.len() && (rest[i] == b'+' || rest[i] == b'-') {
        i += 1;
    }
    let mut exp_digits = 0;
    while i < rest.len() && is_digit(rest[i]) {
        i += 1;
        exp_digits += 1;
    }
    exp_digits > 0 && i == rest.len()
}

/// `\d+\.\d*`
fn matches_fixed(rest: &[u8]) -> bool {
    let mut i = 0;
    while i < rest.len() && is_digit(rest[i]) {
        i += 1;
    }
    i > 0 && i < rest.len() && rest[i] == b'.' && rest[i + 1..].iter().all(|&b| is_digit(b))
}

/// `\d*\.\d+`
fn matches_leading_dot(rest: &[u8]) -> bool {
    let mut i = 0;
    while i < rest.len() && is_digit(rest[i]) {
        i += 1;
    }
    i < rest.len()
        && rest[i] == b'.'
        && i + 1 < rest.len()
        && rest[i + 1..].iter().all(|&b| is_digit(b))
}

/// `\d+`
fn matches_int(rest: &[u8]) -> bool {
    !rest.is_empty() && rest.iter().all(|&b| is_digit(b))
}

/// `QgsApplication::endian()` — 'L' on little-endian hosts, 'N' otherwise
/// (the byte written at the start of a WKB buffer).
fn native_endian_byte() -> u8 {
    if cfg!(target_endian = "little") {
        b'L'
    } else {
        b'N'
    }
}

fn push_f64(buf: &mut Vec<u8>, v: f64) {
    buf.extend_from_slice(&v.to_ne_bytes());
}

/// `QgsWkbPtr::readHeader` — the type code; Unknown for a short buffer.
fn read_header(wkb: &[u8]) -> WkbType {
    if wkb.len() < 5 {
        return WkbType::UNKNOWN;
    }
    let swap = wkb[0] != native_endian_byte();
    let mut buf = [0u8; 4];
    buf.copy_from_slice(&wkb[1..5]);
    let code = if swap {
        if cfg!(target_endian = "little") {
            u32::from_be_bytes(buf)
        } else {
            u32::from_le_bytes(buf)
        }
    } else {
        u32::from_ne_bytes(buf)
    };
    WkbType(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_inference() {
        assert_eq!(QgsPoint::new().wkbType(), WkbType::POINT);
        assert_eq!(
            QgsPoint::coords(1.0, 2.0, f64::NAN, f64::NAN, WkbType::UNKNOWN).wkbType(),
            WkbType::POINT
        );
        assert_eq!(
            QgsPoint::coords(1.0, 2.0, 3.0, f64::NAN, WkbType::UNKNOWN).wkbType(),
            WkbType::POINT_Z
        );
        assert_eq!(
            QgsPoint::coords(1.0, 2.0, f64::NAN, 5.0, WkbType::UNKNOWN).wkbType(),
            WkbType::POINT_M
        );
        assert_eq!(
            QgsPoint::coords(1.0, 2.0, 3.0, 5.0, WkbType::UNKNOWN).wkbType(),
            WkbType::POINT_ZM
        );
    }

    #[test]
    fn wkt_roundtrip() {
        let p = QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, -4.0);
        let wkt = p.asWkt();
        let mut q = QgsPoint::new();
        assert!(q.fromWkt(&wkt));
        assert_eq!(q, p);
    }

    #[test]
    fn wkb_roundtrip() {
        let p = QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, -4.0);
        let wkb = p.asWkb();
        assert_eq!(wkb.len(), p.wkbSize());
        let mut q = QgsPoint::new();
        assert!(q.fromWkb(&wkb));
        assert_eq!(q, p);
    }

    #[test]
    fn wkb_exact_bytes() {
        // Little-endian layout (CI targets x86-64 linux/windows). Locks the
        // exact bytes: an endian byte, the QGIS type code, then the
        // coordinate doubles — so a stray/missing byte is caught, which a
        // round-trip alone would not.
        let p = QgsPoint::xy(1.0, 2.0);
        assert_eq!(
            p.asWkb(),
            vec![
                0x4c, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40,
            ]
        );
        let z = QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, -4.0);
        assert_eq!(
            z.asWkb(),
            vec![
                0x4c, 0xb9, 0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08,
                0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0xc0,
            ]
        );
    }

    #[test]
    fn wkt_number_literal_check() {
        for ok in [
            "1", "1.", ".5", "1.5", "+1", "-3.12", "1e5", "1.2e-3", "1E+5",
        ] {
            assert!(is_number_token(ok), "{ok} should parse");
        }
        for bad in ["", "+", "1e", "1e5.2", "1,2", "a", "1 2", "1..2", "-"] {
            assert!(!is_number_token(bad), "{bad} should not parse");
        }
    }
}
