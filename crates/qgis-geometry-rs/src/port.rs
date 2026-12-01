//! The port itself. Split by the QGIS source file it ports:
//!
//! - [`num`] — `qgis.h` numeric tolerance/formatting helpers and
//!   `QgsGeometryUtilsBase` 2D math
//! - [`vector`] — `src/core/qgsvector.h` (`QgsVector`)
//! - [`point`] — `src/core/qgspointxy.h/.cpp` (`QgsPointXY`)
//! - [`rectangle`] — `src/core/geometry/qgsrectangle.h/.cpp` (`QgsRectangle`)
//!
//! `#![forbid(unsafe_code)]` lives at the crate root (`lib.rs`): nothing in
//! this port needs it, and a future unit must not add it silently.

pub mod num;
pub mod point;
pub mod rectangle;
pub mod vector;
