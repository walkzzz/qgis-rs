//! `qgis-geometry-rs` — the Rust port of the pure-math geometry kernel of
//! QGIS 3.44 (`QgsPointXY`, `QgsVector`, `QgsRectangle`).
//!
//! This crate is the first unit of the QGIS → Rust port. It ports, line for
//! line, the computation that QGIS performs on axis-aligned bounding boxes
//! and 2D points — the part of `src/core` that is pure IEEE-754 double math
//! and carries no Qt, GEOS, GDAL or PROJ state.
//!
//! Provenance: QGIS 3.44 release sources (`QGIS-release-3_44`),
//! `src/core/qgspointxy.h/.cpp`, `src/core/qgsvector.h`,
//! `src/core/geometry/qgsrectangle.h/.cpp`, `src/core/qgis.h`
//! (`qgsNumberNear`, `qgsDoubleNear`, `qgsDoubleToString`), and
//! `src/core/geometry/qgsgeometryutils_base.h` (`fuzzyEqual`,
//! `sqrDistance2D`, `distance2D`). QGIS is GPL-2-or-later; this port is a
//! derivative work and carries the same license.
//!
//! The public API keeps QGIS's own method names (camelCase) so the port can
//! be audited against the C++ header and against QGIS's own test suite
//! (`tests/src/core/geometry/testqgsrectangle.cpp`), which
//! `tests/qgis_suite.rs` ports one assertion at a time.
#![forbid(unsafe_code)]

mod port;

pub use port::box3d::QgsBox3D;
pub use port::num::*;
pub use port::point::QgsPointXY;
pub use port::qgspoint::QgsPoint;
pub use port::rectangle::QgsRectangle;
pub use port::vector::QgsVector;
pub use port::vertex_id::QgsVertexId;
pub use port::wkbtype::WkbType;
