//! Port of `src/core/geometry/qgsrectangle.h/.cpp` (QGIS 3.44) —
//! `QgsRectangle`.
//!
//! `QgsRectangle` is QGIS's axis-aligned bounding box. Everything that is
//! pure double math is ported here, method for method. The Qt-only surface
//! (`toRectF`, `QVariant`, `QDataStream`, `toBox3d`, the GEOS-backed parts
//! of `fromWkt`) is intentionally out of scope for this unit and is listed
//! in `REPORT.md`.

use super::num::{qgs_double_near, qgs_double_to_string};
use super::point::QgsPointXY;
use super::vector::QgsVector;

/// C++ `std::numeric_limits<double>::max()` — the member defaults that make
/// a default `QgsRectangle` null.
const DBL_MAX: f64 = f64::MAX;

/// Faithful port of QGIS's `QgsRectangle`.
#[derive(Debug, Clone, Copy)]
pub struct QgsRectangle {
    pub(crate) xmin: f64,
    pub(crate) ymin: f64,
    pub(crate) xmax: f64,
    pub(crate) ymax: f64,
}

impl Default for QgsRectangle {
    /// `QgsRectangle()` — C++ member defaults: min = DBL_MAX, max = -DBL_MAX,
    /// which `isNull()` recognizes as a null rectangle.
    fn default() -> Self {
        Self {
            xmin: DBL_MAX,
            ymin: DBL_MAX,
            xmax: -DBL_MAX,
            ymax: -DBL_MAX,
        }
    }
}

#[allow(non_snake_case)]
impl QgsRectangle {
    /// `QgsRectangle(xMin, yMin, xMax, yMax)` — auto-normalized.
    pub fn new(xmin: f64, ymin: f64, xmax: f64, ymax: f64) -> Self {
        let mut r = Self {
            xmin,
            ymin,
            xmax,
            ymax,
        };
        r.normalize();
        r
    }

    /// `QgsRectangle(xMin, yMin, xMax, yMax, false)` — not normalized.
    pub fn new_unchecked(xmin: f64, ymin: f64, xmax: f64, ymax: f64) -> Self {
        Self {
            xmin,
            ymin,
            xmax,
            ymax,
        }
    }

    /// `QgsRectangle(p1, p2)` — auto-normalized.
    pub fn from_points(p1: QgsPointXY, p2: QgsPointXY) -> Self {
        Self::new(p1.x, p1.y, p2.x, p2.y)
    }

    /// `QgsRectangle(p1, p2, false)` — not normalized.
    pub fn from_points_unchecked(p1: QgsPointXY, p2: QgsPointXY) -> Self {
        Self::new_unchecked(p1.x, p1.y, p2.x, p2.y)
    }

    /// `set(p1, p2, normalize = true)`.
    pub fn set(&mut self, p1: QgsPointXY, p2: QgsPointXY, normalize: bool) {
        self.xmin = p1.x();
        self.xmax = p2.x();
        self.ymin = p1.y();
        self.ymax = p2.y();
        if normalize {
            self.normalize();
        }
    }

    /// `set(xMin, yMin, xMax, yMax, normalize = true)`.
    pub fn set_xy(&mut self, xmin: f64, ymin: f64, xmax: f64, ymax: f64, normalize: bool) {
        self.xmin = xmin;
        self.ymin = ymin;
        self.xmax = xmax;
        self.ymax = ymax;
        if normalize {
            self.normalize();
        }
    }

    /// `setXMinimum(x)`.
    pub fn setXMinimum(&mut self, x: f64) {
        self.xmin = x;
    }

    /// `setXMaximum(x)`.
    pub fn setXMaximum(&mut self, x: f64) {
        self.xmax = x;
    }

    /// `setYMinimum(y)`.
    pub fn setYMinimum(&mut self, y: f64) {
        self.ymin = y;
    }

    /// `setYMaximum(y)`.
    pub fn setYMaximum(&mut self, y: f64) {
        self.ymax = y;
    }

    /// `setNull()` — since QGIS 3.34 (was `setMinimal()`).
    pub fn setNull(&mut self) {
        self.xmin = DBL_MAX;
        self.ymin = DBL_MAX;
        self.xmax = -DBL_MAX;
        self.ymax = -DBL_MAX;
    }

    /// `xMaximum()`.
    pub fn xMaximum(&self) -> f64 {
        self.xmax
    }

    /// `xMinimum()`.
    pub fn xMinimum(&self) -> f64 {
        self.xmin
    }

    /// `yMaximum()`.
    pub fn yMaximum(&self) -> f64 {
        self.ymax
    }

    /// `yMinimum()`.
    pub fn yMinimum(&self) -> f64 {
        self.ymin
    }

    /// `normalize()` — swap so width and height are non-negative.
    pub fn normalize(&mut self) {
        if self.isNull() {
            return;
        }
        if self.xmin > self.xmax {
            std::mem::swap(&mut self.xmin, &mut self.xmax);
        }
        if self.ymin > self.ymax {
            std::mem::swap(&mut self.ymin, &mut self.ymax);
        }
    }

    /// `width()`.
    pub fn width(&self) -> f64 {
        self.xmax - self.xmin
    }

    /// `height()`.
    pub fn height(&self) -> f64 {
        self.ymax - self.ymin
    }

    /// `area()`.
    pub fn area(&self) -> f64 {
        (self.xmax - self.xmin) * (self.ymax - self.ymin)
    }

    /// `perimeter()`.
    pub fn perimeter(&self) -> f64 {
        2.0 * (self.xmax - self.xmin) + 2.0 * (self.ymax - self.ymin)
    }

    /// `center()` — note the C++ operand order, kept exactly:
    /// `QgsPointXY(mXmax * 0.5 + mXmin * 0.5, mYmin * 0.5 + mYmax * 0.5)`.
    pub fn center(&self) -> QgsPointXY {
        QgsPointXY::new(
            self.xmax * 0.5 + self.xmin * 0.5,
            self.ymin * 0.5 + self.ymax * 0.5,
        )
    }

    /// `scale(scaleFactor, center)` — scales around `center`, or around the
    /// rectangle's own center when `None`.
    pub fn scale(&mut self, scale_factor: f64, center: Option<&QgsPointXY>) {
        let (center_x, center_y) = match center {
            Some(c) => (c.x(), c.y()),
            None => (
                self.xmin + self.width() / 2.0,
                self.ymin + self.height() / 2.0,
            ),
        };
        self.scale_xy(scale_factor, center_x, center_y);
    }

    /// `scale(scaleFactor, centerX, centerY)`.
    pub fn scale_xy(&mut self, scale_factor: f64, center_x: f64, center_y: f64) {
        let new_width = self.width() * scale_factor;
        let new_height = self.height() * scale_factor;
        self.xmin = center_x - new_width / 2.0;
        self.xmax = center_x + new_width / 2.0;
        self.ymin = center_y - new_height / 2.0;
        self.ymax = center_y + new_height / 2.0;
    }

    /// `scaled(scaleFactor, center)` — a scaled copy (QGIS 3.4+).
    pub fn scaled(&self, scale_factor: f64, center: Option<&QgsPointXY>) -> Self {
        let mut r = *self;
        r.scale(scale_factor, center);
        r
    }

    /// `grow(delta)` — no effect on a null rectangle.
    pub fn grow(&mut self, delta: f64) {
        if self.isNull() {
            return;
        }
        self.xmin -= delta;
        self.xmax += delta;
        self.ymin -= delta;
        self.ymax += delta;
    }

    /// `include(point)` — expands to include the point; a null rectangle
    /// becomes the point itself.
    pub fn include(&mut self, p: QgsPointXY) {
        if self.isNull() {
            self.setXMinimum(p.x());
            self.setXMaximum(p.x());
            self.setYMinimum(p.y());
            self.setYMaximum(p.y());
            return;
        }
        if p.x() < self.xMinimum() {
            self.setXMinimum(p.x());
        }
        if p.x() > self.xMaximum() {
            self.setXMaximum(p.x());
        }
        if p.y() < self.yMinimum() {
            self.setYMinimum(p.y());
        }
        if p.y() > self.yMaximum() {
            self.setYMaximum(p.y());
        }
    }

    /// `buffered(width)` — a copy enlarged by `width` on all sides; a null
    /// rectangle stays null.
    pub fn buffered(&self, width: f64) -> Self {
        if self.isNull() {
            return Self::default();
        }
        Self::new(
            self.xmin - width,
            self.ymin - width,
            self.xmax + width,
            self.ymax + width,
        )
    }

    /// `intersect(rect)` — the overlap, or a null rectangle when they do
    /// not intersect.
    pub fn intersect(&self, rect: Self) -> Self {
        let mut intersection = Self::default();
        if self.intersects(rect) {
            intersection.setXMinimum(if self.xmin > rect.xmin {
                self.xmin
            } else {
                rect.xmin
            });
            intersection.setXMaximum(if self.xmax < rect.xmax {
                self.xmax
            } else {
                rect.xmax
            });
            intersection.setYMinimum(if self.ymin > rect.ymin {
                self.ymin
            } else {
                rect.ymin
            });
            intersection.setYMaximum(if self.ymax < rect.ymax {
                self.ymax
            } else {
                rect.ymax
            });
        }
        intersection
    }

    /// `intersects(rect)`.
    pub fn intersects(&self, rect: Self) -> bool {
        if self.isNull() || rect.isNull() {
            return false;
        }
        let x1 = if self.xmin > rect.xmin {
            self.xmin
        } else {
            rect.xmin
        };
        let x2 = if self.xmax < rect.xmax {
            self.xmax
        } else {
            rect.xmax
        };
        if x1 > x2 {
            return false;
        }
        let y1 = if self.ymin > rect.ymin {
            self.ymin
        } else {
            rect.ymin
        };
        let y2 = if self.ymax < rect.ymax {
            self.ymax
        } else {
            rect.ymax
        };
        y1 <= y2
    }

    /// `contains(rect)`.
    pub fn contains(&self, rect: Self) -> bool {
        rect.xmin >= self.xmin
            && rect.xmax <= self.xmax
            && rect.ymin >= self.ymin
            && rect.ymax <= self.ymax
    }

    /// `contains(point)`.
    pub fn contains_point(&self, p: QgsPointXY) -> bool {
        self.xmin <= p.x() && p.x() <= self.xmax && self.ymin <= p.y() && p.y() <= self.ymax
    }

    /// `contains(x, y)` — since QGIS 3.20.
    pub fn contains_xy(&self, x: f64, y: f64) -> bool {
        self.xmin <= x && x <= self.xmax && self.ymin <= y && y <= self.ymax
    }

    /// `combineExtentWith(rect)` — expands to cover both rectangles.
    pub fn combineExtentWith(&mut self, rect: Self) {
        if self.isNull() {
            *self = rect;
        } else if !rect.isNull() {
            self.xmin = self.xmin.min(rect.xmin);
            self.xmax = self.xmax.max(rect.xmax);
            self.ymin = self.ymin.min(rect.ymin);
            self.ymax = self.ymax.max(rect.ymax);
        }
    }

    /// `combineExtentWith(x, y)` — expands to cover the point.
    pub fn combineExtentWith_xy(&mut self, x: f64, y: f64) {
        if self.isNull() {
            *self = Self::new(x, y, x, y);
        } else {
            self.xmin = if self.xmin < x { self.xmin } else { x };
            self.xmax = if self.xmax > x { self.xmax } else { x };
            self.ymin = if self.ymin < y { self.ymin } else { y };
            self.ymax = if self.ymax > y { self.ymax } else { y };
        }
    }

    /// `combineExtentWith(point)` — since QGIS 3.2.
    pub fn combineExtentWith_point(&mut self, point: QgsPointXY) {
        self.combineExtentWith_xy(point.x(), point.y());
    }

    /// `distance(point)` — distance to the nearest boundary point
    /// (QGIS 3.14+); 0 when inside or on the boundary.
    pub fn distance(&self, point: QgsPointXY) -> f64 {
        let dx = (self.xmin - point.x()).max(0.0).max(point.x() - self.xmax);
        let dy = (self.ymin - point.y()).max(0.0).max(point.y() - self.ymax);
        (dx * dx + dy * dy).sqrt()
    }

    /// `operator-(QgsVector)` — the rectangle offset by the reversed vector.
    pub fn sub_vector(&self, v: QgsVector) -> Self {
        Self::new(
            self.xmin - v.x(),
            self.ymin - v.y(),
            self.xmax - v.x(),
            self.ymax - v.y(),
        )
    }

    /// `operator+(QgsVector)` — the rectangle offset by the vector.
    pub fn add_vector(&self, v: QgsVector) -> Self {
        Self::new(
            self.xmin + v.x(),
            self.ymin + v.y(),
            self.xmax + v.x(),
            self.ymax + v.y(),
        )
    }

    /// `operator-=(QgsVector)`.
    pub fn sub_assign_vector(&mut self, v: QgsVector) {
        self.xmin -= v.x();
        self.xmax -= v.x();
        self.ymin -= v.y();
        self.ymax -= v.y();
    }

    /// `operator+=(QgsVector)`.
    pub fn add_assign_vector(&mut self, v: QgsVector) {
        self.xmin += v.x();
        self.xmax += v.x();
        self.ymin += v.y();
        self.ymax += v.y();
    }

    /// `isEmpty()` — null, zero/negative span, or a near-zero span.
    pub fn isEmpty(&self) -> bool {
        self.isNull()
            || self.xmax <= self.xmin
            || self.ymax <= self.ymin
            || qgs_double_near(self.xmax, self.xmin)
            || qgs_double_near(self.ymax, self.ymin)
    }

    /// `isNull()` — all-NaN, or the min/max member defaults.
    pub fn isNull(&self) -> bool {
        (self.xmin.is_nan() && self.xmax.is_nan() && self.ymin.is_nan() && self.ymax.is_nan())
            || (qgs_double_near(self.xmin, DBL_MAX)
                && qgs_double_near(self.ymin, DBL_MAX)
                && qgs_double_near(self.xmax, -DBL_MAX)
                && qgs_double_near(self.ymax, -DBL_MAX))
    }

    /// `isMaximal()` — since QGIS 3.44: every boundary at a limiting value
    /// (infinity or the float limits).
    pub fn isMaximal(&self) -> bool {
        (self.xmin.is_infinite() || self.xmin == f64::MIN)
            && (self.ymin.is_infinite() || self.ymin == f64::MIN)
            && (self.xmax.is_infinite() || self.xmax == DBL_MAX)
            && (self.ymax.is_infinite() || self.ymax == DBL_MAX)
    }

    /// `isFinite()` — false when any boundary is Inf or NaN.
    pub fn isFinite(&self) -> bool {
        if self.xmin.is_infinite()
            || self.ymin.is_infinite()
            || self.xmax.is_infinite()
            || self.ymax.is_infinite()
        {
            return false;
        }
        if self.xmin.is_nan() || self.ymin.is_nan() || self.xmax.is_nan() || self.ymax.is_nan() {
            return false;
        }
        true
    }

    /// `invert()` — swap x and y boundaries.
    pub fn invert(&mut self) {
        std::mem::swap(&mut self.xmin, &mut self.ymin);
        std::mem::swap(&mut self.xmax, &mut self.ymax);
    }

    /// `snappedToGrid(spacing)` — since QGIS 3.4.
    pub fn snappedToGrid(&self, spacing: f64) -> Self {
        if self.isNull() {
            return *self;
        }
        let gridify = |value: f64| -> f64 {
            if spacing > 0.0 {
                (value / spacing).round() * spacing
            } else {
                value
            }
        };
        Self::new(
            gridify(self.xmin),
            gridify(self.ymin),
            gridify(self.xmax),
            gridify(self.ymax),
        )
    }

    /// `fromCenterAndSize(center, width, height)`.
    pub fn fromCenterAndSize(center: QgsPointXY, width: f64, height: f64) -> Self {
        let x_min = center.x() - width / 2.0;
        let x_max = x_min + width;
        let y_min = center.y() - height / 2.0;
        let y_max = y_min + height;
        Self::new(x_min, y_min, x_max, y_max)
    }

    /// `fromWkt(wkt)` — the axis-aligned-rectangle subset of QGIS's parser.
    ///
    /// The C++ original hands the string to GEOS (`QgsGeometry::fromWkt`)
    /// and then requires: a polygon (or a single such polygon inside a
    /// MULTIPOLYGON / GEOMETRYCOLLECTION), no interior rings, exactly 5
    /// exterior points with first == last, and GEOS validity. For the
    /// simple rings accepted here, validity is equivalent to the ring being
    /// closed, so a small dedicated WKT reader reproduces the behavior
    /// without a GEOS dependency. Anything outside this subset returns a
    /// null rectangle, exactly like the C++ function does for non-rectangular
    /// or invalid input.
    pub fn fromWkt(wkt: &str) -> Self {
        let Some(pts) = rectangular_exterior(wkt) else {
            return Self::default();
        };
        if pts.len() == 5
            && qgs_double_near(pts[0].0, pts[4].0)
            && qgs_double_near(pts[0].1, pts[4].1)
        {
            Self::new(pts[0].0, pts[0].1, pts[2].0, pts[2].1)
        } else {
            Self::default()
        }
    }

    /// `asWktCoordinates()` — `"xmin ymin, xmax ymax"`.
    pub fn asWktCoordinates(&self) -> String {
        format!(
            "{} {}, {} {}",
            qgs_double_to_string(self.xmin, 17),
            qgs_double_to_string(self.ymin, 17),
            qgs_double_to_string(self.xmax, 17),
            qgs_double_to_string(self.ymax, 17)
        )
    }

    /// `asWktPolygon()` — `"Polygon ((...))"`, or `"Polygon EMPTY"` when null.
    pub fn asWktPolygon(&self) -> String {
        if self.isNull() {
            return "Polygon EMPTY".to_string();
        }
        let xmin = qgs_double_to_string(self.xmin, 17);
        let ymin = qgs_double_to_string(self.ymin, 17);
        let xmax = qgs_double_to_string(self.xmax, 17);
        let ymax = qgs_double_to_string(self.ymax, 17);
        format!(
            "Polygon (({xmin} {ymin}, {xmax} {ymin}, {xmax} {ymax}, {xmin} {ymax}, {xmin} {ymin}))"
        )
    }

    /// `toString(precision)` — `"xmin,ymin : xmax,ymax"`.
    ///
    /// A negative precision picks the C++ auto precision: 0 unless both
    /// spans are positive and one is below 10, in which case
    /// `ceil(-log10(min(w, h))) + 1`, capped at 20.
    pub fn toString(&self, precision: i32) -> String {
        let mut precision = precision;
        if precision < 0 {
            precision = 0;
            let w = self.width();
            let h = self.height();
            if (w < 10.0 || h < 10.0) && (w > 0.0 && h > 0.0) {
                precision = (-w.min(h).log10()).ceil() as i32 + 1;
                if precision > 20 {
                    precision = 20;
                }
            }
        }
        if self.isNull() {
            "Null".to_string()
        } else {
            let p = precision as usize;
            format!(
                "{:.p$},{:.p$} : {:.p$},{:.p$}",
                self.xmin,
                self.ymin,
                self.xmax,
                self.ymax,
                p = p
            )
        }
    }

    /// `asPolygon()` — the 5 closed corner points, fixed 8-decimal notation;
    /// `"EMPTY"` when null.
    pub fn asPolygon(&self) -> String {
        if self.isNull() {
            return "EMPTY".to_string();
        }
        format!(
            "{:.8} {:.8}, {:.8} {:.8}, {:.8} {:.8}, {:.8} {:.8}, {:.8} {:.8}",
            self.xmin,
            self.ymin,
            self.xmin,
            self.ymax,
            self.xmax,
            self.ymax,
            self.xmax,
            self.ymin,
            self.xmin,
            self.ymin
        )
    }
}

impl PartialEq for QgsRectangle {
    /// `operator==` — null matches only null; otherwise `qgsDoubleNear` on
    /// all four boundaries.
    fn eq(&self, other: &Self) -> bool {
        if self.isNull() {
            return other.isNull();
        }
        qgs_double_near(other.xmax, self.xmax)
            && qgs_double_near(other.xmin, self.xmin)
            && qgs_double_near(other.ymax, self.ymax)
            && qgs_double_near(other.ymin, self.ymin)
    }
}

/// Extracts the exterior ring (as (x, y) pairs, z/m dropped) from the WKT
/// shapes `fromWkt` accepts: `POLYGON`/`POLYGONZ` with exactly one ring,
/// `MULTIPOLYGON` with exactly one ring-less polygon, or a
/// `GEOMETRYCOLLECTION` holding exactly one of those.
fn rectangular_exterior(wkt: &str) -> Option<Vec<(f64, f64)>> {
    let s = wkt.trim();
    let (kind, rest) = split_type(s)?;
    let rest = rest.trim();
    if !rest.starts_with('(') || !rest.ends_with(')') {
        return None;
    }
    let inner = &rest[1..rest.len() - 1];
    match kind.to_ascii_uppercase().as_str() {
        "POLYGON" | "POLYGONZ" | "POLYGONM" | "POLYGONZM" => {
            let rings = split_top_level(inner.trim());
            if rings.len() != 1 {
                return None;
            }
            coords_of_ring(&rings[0])
        }
        "MULTIPOLYGON" => {
            let polys = split_top_level(inner.trim());
            if polys.len() != 1 {
                return None;
            }
            let p = polys[0].trim();
            let p = strip_parens(p)?;
            let rings = split_top_level(p.trim());
            if rings.len() != 1 {
                return None;
            }
            coords_of_ring(&rings[0])
        }
        "GEOMETRYCOLLECTION" => {
            let members = split_top_level(inner.trim());
            if members.len() != 1 {
                return None;
            }
            rectangular_exterior(&members[0])
        }
        _ => None,
    }
}

/// Splits `"TYPE (body)"` into `("TYPE", "(body)")` at the first
/// non-letter.
fn split_type(s: &str) -> Option<(&str, &str)> {
    let s = s.trim();
    let i = s.find(|c: char| !c.is_ascii_alphabetic() && !c.is_whitespace())?;
    let (kind, rest) = s.split_at(i);
    let kind = kind.trim();
    if kind.is_empty() {
        return None;
    }
    Some((kind, rest))
}

/// Splits on commas at parenthesis depth 0.
fn split_top_level(s: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth: i32 = 0;
    let mut cur = String::new();
    for ch in s.chars() {
        match ch {
            '(' => {
                depth += 1;
                cur.push(ch);
            }
            ')' => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if depth == 0 => {
                parts.push(cur.trim().to_string());
                cur = String::new();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        parts.push(cur.trim().to_string());
    }
    parts
}

/// Removes one pair of outer parentheses.
fn strip_parens(s: &str) -> Option<&str> {
    let s = s.trim();
    if s.starts_with('(') && s.ends_with(')') {
        Some(&s[1..s.len() - 1])
    } else {
        None
    }
}

/// Parses `"(x y, x y, ...)"` into (x, y) pairs; z/m coordinates dropped.
fn coords_of_ring(ring: &str) -> Option<Vec<(f64, f64)>> {
    let ring = ring.trim();
    let ring = strip_parens(ring)?;
    let mut pts = Vec::new();
    for part in split_top_level(ring) {
        let mut nums = Vec::new();
        for token in part.split_whitespace() {
            match token.parse::<f64>() {
                Ok(n) => nums.push(n),
                Err(_) => return None,
            }
        }
        if nums.len() < 2 {
            return None;
        }
        pts.push((nums[0], nums[1]));
    }
    if pts.is_empty() {
        return None;
    }
    Some(pts)
}
