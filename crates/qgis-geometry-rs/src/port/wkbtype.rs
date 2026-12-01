//! Port of QGIS 3.44 `src/core/qgis.h` (the `Qgis::WkbType` code) and the
//! `QgsWkbTypes` helpers in `src/core/geometry/qgswkbtypes.h/.cpp`.
//!
//! QGIS encodes dimensionality arithmetically: Z = +1000, M = +2000 and
//! 25D = +0x80000000 on top of the flat base code (Point = 1, LineString =
//! 2, ...). The C++ helpers are explicit switch statements over every enum
//! value; the functions below compute the identical result from that
//! encoding (equivalent for every QGIS-defined code).

/// `Qgis::WkbType` type code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WkbType(pub u32);

impl WkbType {
    /// `Qgis::WkbType::Unknown`.
    pub const UNKNOWN: Self = Self(0);
    /// `Qgis::WkbType::Point`.
    pub const POINT: Self = Self(1);
    /// `Qgis::WkbType::LineString`.
    pub const LINESTRING: Self = Self(2);
    /// `Qgis::WkbType::Polygon`.
    pub const POLYGON: Self = Self(3);
    /// `Qgis::WkbType::MultiPoint`.
    pub const MULTIPPOINT: Self = Self(4);
    /// `Qgis::WkbType::MultiLineString`.
    pub const MULTILINESTRING: Self = Self(5);
    /// `Qgis::WkbType::MultiPolygon`.
    pub const MULTIPOLYGON: Self = Self(6);
    /// `Qgis::WkbType::GeometryCollection`.
    pub const GEOMETRYCOLLECTION: Self = Self(7);
    /// `Qgis::WkbType::PointZ` (1 + 1000).
    pub const POINT_Z: Self = Self(1001);
    /// `Qgis::WkbType::PointM` (1 + 2000).
    pub const POINT_M: Self = Self(2001);
    /// `Qgis::WkbType::PointZM` (1 + 3000).
    pub const POINT_ZM: Self = Self(3001);
    /// `Qgis::WkbType::Point25D` (1 + 0x80000000).
    pub const POINT_25D: Self = Self(0x8000_0001);

    /// Raw numeric code (`static_cast<unsigned int>(type)` in C++).
    pub fn raw(self) -> u32 {
        self.0
    }

    /// `QgsWkbTypes::flatType(type)` — the WKB type minus any Z or M
    /// dimensions (e.g. PointZM → Point).
    pub fn flat_type(self) -> Self {
        match self.0 {
            0 => Self::UNKNOWN,
            1..=7 => self,
            1000..=3999 => {
                let base = self.0 % 1000;
                if (1..=7).contains(&base) {
                    Self(base)
                } else {
                    Self::UNKNOWN
                }
            }
            0x8000_0001..=0x8000_0007 => Self(self.0 - 0x8000_0000),
            _ => Self::UNKNOWN,
        }
    }

    /// `QgsWkbTypes::hasZ(type)`.
    pub fn has_z(self) -> bool {
        if self == Self::POINT_25D {
            return true;
        }
        let c = self.0;
        if !(1000..=3999).contains(&c) {
            return false;
        }
        let k = (c - c % 1000) / 1000;
        k == 1 || k == 3
    }

    /// `QgsWkbTypes::hasM(type)`.
    pub fn has_m(self) -> bool {
        let c = self.0;
        if !(1000..=3999).contains(&c) {
            return false;
        }
        let k = (c - c % 1000) / 1000;
        k == 2 || k == 3
    }

    /// `QgsWkbTypes::addZ(type)`.
    pub fn add_z(self) -> Self {
        if self.has_z() || self == Self::UNKNOWN {
            return self;
        }
        let flat = self.flat_type().raw();
        if self.has_m() {
            Self(flat + 3000)
        } else {
            Self(flat + 1000)
        }
    }

    /// `QgsWkbTypes::addM(type)`.
    pub fn add_m(self) -> Self {
        if self.has_m() || self == Self::UNKNOWN {
            return self;
        }
        if self == Self::POINT_25D {
            return Self::POINT_ZM;
        }
        let flat = self.flat_type().raw();
        if self.has_z() {
            Self(flat + 3000)
        } else {
            Self(flat + 2000)
        }
    }

    /// `QgsWkbTypes::dropZ(type)`.
    pub fn drop_z(self) -> Self {
        if !self.has_z() {
            return self;
        }
        let flat = self.flat_type();
        if self.has_m() {
            flat.add_m()
        } else {
            flat
        }
    }

    /// `QgsWkbTypes::dropM(type)`.
    pub fn drop_m(self) -> Self {
        if !self.has_m() {
            return self;
        }
        let flat = self.flat_type();
        if self.has_z() {
            flat.add_z()
        } else {
            flat
        }
    }

    /// `QgsWkbTypes::zmType(type, hasZ, hasM)` — flat type plus the
    /// requested dimensions.
    pub fn zm_type(type_: Self, has_z: bool, has_m: bool) -> Self {
        let mut t = type_.flat_type();
        if has_z {
            t = Self(t.raw() + 1000);
        }
        if has_m {
            t = Self(t.raw() + 2000);
        }
        t
    }

    /// `QgsWkbTypes::parseType(wktStr)` — match the WKT type name (the part
    /// before the first `(`, with all whitespace removed, compared
    /// case-insensitively) against the known names.
    pub fn parse_type(name: &str) -> Self {
        let compact: String = name.split_whitespace().collect::<Vec<_>>().join("");
        match compact.to_ascii_lowercase().as_str() {
            "point" => Self::POINT,
            "pointz" => Self::POINT_Z,
            "pointm" => Self::POINT_M,
            "pointzm" => Self::POINT_ZM,
            "point25d" => Self::POINT_25D,
            "linestring" => Self::LINESTRING,
            "polygon" => Self::POLYGON,
            "multipoint" => Self::MULTIPPOINT,
            "multiline" => Self::MULTILINESTRING,
            "multipolygon" => Self::MULTIPOLYGON,
            "geometrycollection" => Self::GEOMETRYCOLLECTION,
            _ => Self::UNKNOWN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_and_flags() {
        assert_eq!(WkbType::POINT_Z.flat_type(), WkbType::POINT);
        assert_eq!(WkbType::POINT_ZM.flat_type(), WkbType::POINT);
        assert_eq!(WkbType::POINT_25D.flat_type(), WkbType::POINT);
        assert!(WkbType::POINT_Z.has_z());
        assert!(!WkbType::POINT_Z.has_m());
        assert!(WkbType::POINT_M.has_m());
        assert!(!WkbType::POINT_M.has_z());
        assert!(WkbType::POINT_ZM.has_z() && WkbType::POINT_ZM.has_m());
    }

    #[test]
    fn add_drop() {
        assert_eq!(WkbType::POINT.add_z(), WkbType::POINT_Z);
        assert_eq!(WkbType::POINT.add_m(), WkbType::POINT_M);
        assert_eq!(WkbType::POINT_Z.add_m(), WkbType::POINT_ZM);
        assert_eq!(WkbType::POINT_M.add_z(), WkbType::POINT_ZM);
        assert_eq!(WkbType::POINT_ZM.drop_z(), WkbType::POINT_M);
        assert_eq!(WkbType::POINT_ZM.drop_m(), WkbType::POINT_Z);
        assert_eq!(WkbType::POINT_Z.drop_z(), WkbType::POINT);
        assert_eq!(WkbType::POINT_25D.add_m(), WkbType::POINT_ZM);
        assert_eq!(WkbType::POINT_25D.drop_z(), WkbType::POINT);
    }

    #[test]
    fn parse_type_names() {
        assert_eq!(WkbType::parse_type("POINT Z"), WkbType::POINT_Z);
        assert_eq!(WkbType::parse_type("pointzm"), WkbType::POINT_ZM);
        assert_eq!(WkbType::parse_type("Polygon"), WkbType::POLYGON);
        assert_eq!(WkbType::parse_type("Nope"), WkbType::UNKNOWN);
    }
}
