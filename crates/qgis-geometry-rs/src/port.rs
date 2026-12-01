//! The port itself. Split by the QGIS source file it ports:
//!
//! - [`num`] — `qgis.h` numeric tolerance/formatting helpers and
//!   `QgsGeometryUtilsBase` math (2D and 3D)
//! - [`vector`] — `src/core/qgsvector.h` (`QgsVector`)
//! - [`point`] — `src/core/qgspointxy.h/.cpp` (`QgsPointXY`)
//! - [`qgspoint`] — `src/core/geometry/qgspoint.h/.cpp` (`QgsPoint`)
//! - [`rectangle`] — `src/core/geometry/qgsrectangle.h/.cpp` (`QgsRectangle`)
//! - [`box3d`] — `src/core/geometry/qgsbox3d.h/.cpp` (`QgsBox3D`, subset)
//! - [`vertex_id`] — `src/core/qgsvertexid.h` (`QgsVertexId`)
//! - [`wkbtype`] — `Qgis::WkbType` codes + `QgsWkbTypes` helpers (point scope)
//!
//! `#![forbid(unsafe_code)]` lives at the crate root (`lib.rs`): nothing in
//! this port needs it, and a future unit must not add it silently.

pub mod box3d;
pub mod num;
pub mod point;
pub mod qgspoint;
pub mod rectangle;
pub mod vector;
pub mod vertex_id;
pub mod wkbtype;
