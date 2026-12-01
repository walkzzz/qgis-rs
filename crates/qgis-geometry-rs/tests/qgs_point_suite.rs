//! 1:1 port of the QGIS 3.44 test corpus:
//! - `tests/src/core/geometry/testqgspoint.cpp` (51 methods, 44 ported)
//! - `tests/src/core/geometry/testqgspointxy.cpp` (19 methods, 12 ported)
//!
//! Excluded (documented in `REPORT.md`):
//! - `vertexIterator` — C++ template iterator idiom, no Rust equivalent
//! - `coordinateSequence` — `QgsCoordinateSequence` (separate module)
//! - `transformWithClass` — abstract geometry transformer framework
//! - `crsTransform` — PROJ/S2 coordinate engine
//! - `toQPointF` and the Qt-typed constructor parts — Qt types
//! - `exportImport` — Qt DOM serialization + nlohmann json number formatting
//! - `asVariant` / `referenced` — Qt meta-object system
//! - `cast` — adapted: the abstract geometry hierarchy is not ported; the
//!   corresponding guarantee is that Point-family WKT keeps the type within
//!   the Point family.

use qgis_geometry_rs::{
    QgsBox3D, QgsPoint, QgsPointXY, QgsRectangle, QgsVector, QgsVertexId, WkbType,
};

#[test]
fn constructorv2() {
    let mut pt = QgsPoint::new();
    let mut error = String::new();

    assert!(pt.isEmpty());
    assert_eq!(pt.wkbType(), WkbType::POINT);
    assert_eq!(pt.asWkt(), "Point EMPTY");
    assert!(pt.isValid(&mut error));

    pt.setX(1.0);

    assert!(pt.isEmpty());
    assert_eq!(pt.wkbType(), WkbType::POINT);
    assert_eq!(pt.asWkt(), "Point EMPTY");
    assert!(pt.isValid(&mut error));

    pt.setY(2.0);

    assert!(!pt.isEmpty());
    assert_eq!(pt.wkbType(), WkbType::POINT);
    assert_eq!(pt.asWkt(), "Point (1 2)");
}

#[test]
fn constructor() {
    let pt1 = QgsPoint::xy(5.0, 6.0);

    assert_eq!(pt1.x(), 5.0);
    assert_eq!(pt1.y(), 6.0);
    assert!(!pt1.isEmpty());
    assert!(!pt1.is3D());
    assert!(!pt1.isMeasure());
    assert_eq!(pt1.wkbType(), WkbType::POINT);
    assert_eq!(pt1.wktTypeStr(), "Point");

    let pt_xy = QgsPointXY::default();
    let pt2 = QgsPoint::from_point_xy(pt_xy);

    assert!(pt2.x().is_nan());
    assert!(pt2.y().is_nan());
    assert!(pt2.isEmpty());
    assert!(!pt2.is3D());
    assert!(!pt2.isMeasure());
    assert_eq!(pt2.wkbType(), WkbType::POINT);

    let pt3 = QgsPoint::from_point_xy(QgsPointXY::new(3.0, 4.0));

    assert_eq!(pt3.x(), 3.0);
    assert_eq!(pt3.y(), 4.0);
    assert!(!pt3.isEmpty());
    assert!(!pt3.is3D());
    assert!(!pt3.isMeasure());
    assert_eq!(pt3.wkbType(), WkbType::POINT);

    // C++: QgsPoint pt4( QPointF( 7.0, 9.0 ) ); — Qt type, the port takes
    // the equivalent 2D source `QgsPointXY`.
    let pt4 = QgsPoint::from_point_xy(QgsPointXY::new(7.0, 9.0));

    assert_eq!(pt4.x(), 7.0);
    assert_eq!(pt4.y(), 9.0);
    assert!(!pt4.isEmpty());
    assert!(!pt4.is3D());
    assert!(!pt4.isMeasure());
    assert_eq!(pt4.wkbType(), WkbType::POINT);

    let pt5 = QgsPoint::with_type(WkbType::POINT, 11.0, 13.0, f64::NAN, f64::NAN);

    assert_eq!(pt5.x(), 11.0);
    assert_eq!(pt5.y(), 13.0);
    assert!(!pt5.isEmpty());
    assert!(!pt5.is3D());
    assert!(!pt5.isMeasure());
    assert_eq!(pt5.wkbType(), WkbType::POINT);

    let pt6 = QgsPoint::with_type(WkbType::POINT, f64::NAN, f64::NAN, f64::NAN, f64::NAN);

    assert!(!pt6.is3D());
    assert!(!pt6.isMeasure());
}

#[test]
fn constructor_z() {
    let pt1 = QgsPoint::with_type(WkbType::POINT_Z, 11.0, 13.0, 15.0, f64::NAN);

    assert_eq!(pt1.x(), 11.0);
    assert_eq!(pt1.y(), 13.0);
    assert_eq!(pt1.z(), 15.0);
    assert!(!pt1.isEmpty());
    assert!(pt1.is3D());
    assert!(!pt1.isMeasure());
    assert_eq!(pt1.wkbType(), WkbType::POINT_Z);
    assert_eq!(pt1.wktTypeStr(), "Point Z");

    let pt2 = QgsPoint::with_type(WkbType::POINT_Z, 11.0, 13.0, 17.0, 18.0);

    assert_eq!(pt2.x(), 11.0);
    assert_eq!(pt2.y(), 13.0);
    assert!(pt2.m().is_nan());
    assert_eq!(pt2.z(), 17.0);
    assert_eq!(pt2.wkbType(), WkbType::POINT_Z);

    let pt3 = QgsPoint::with_type(WkbType::POINT_Z, f64::NAN, f64::NAN, f64::NAN, f64::NAN);

    assert!(pt3.is3D());
    assert!(!pt3.isMeasure());
}

#[test]
fn constructor_m() {
    let pt1 = QgsPoint::with_type(WkbType::POINT_M, 11.0, 13.0, 0.0, 17.0);

    assert_eq!(pt1.x(), 11.0);
    assert_eq!(pt1.y(), 13.0);
    assert_eq!(pt1.m(), 17.0);
    assert!(!pt1.isEmpty());
    assert!(!pt1.is3D());
    assert!(pt1.isMeasure());
    assert_eq!(pt1.wkbType(), WkbType::POINT_M);
    assert_eq!(pt1.wktTypeStr(), "Point M");

    let pt2 = QgsPoint::with_type(WkbType::POINT_M, 11.0, 13.0, 15.0, 17.0);

    assert_eq!(pt2.x(), 11.0);
    assert_eq!(pt2.y(), 13.0);
    assert!(pt2.z().is_nan());
    assert_eq!(pt2.m(), 17.0);
    assert_eq!(pt2.wkbType(), WkbType::POINT_M);

    let pt3 = QgsPoint::with_type(WkbType::POINT_M, f64::NAN, f64::NAN, f64::NAN, f64::NAN);

    assert!(!pt3.is3D());
    assert!(pt3.isMeasure());
}

#[test]
fn constructor_zm() {
    let pt1 = QgsPoint::with_type(WkbType::POINT_ZM, 11.0, 13.0, 0.0, 17.0);

    assert_eq!(pt1.x(), 11.0);
    assert_eq!(pt1.y(), 13.0);
    assert_eq!(pt1.m(), 17.0);
    assert!(!pt1.isEmpty());
    assert!(pt1.is3D());
    assert!(pt1.isMeasure());
    assert_eq!(pt1.wkbType(), WkbType::POINT_ZM);
    assert_eq!(pt1.wktTypeStr(), "Point ZM");

    let pt2 = QgsPoint::with_type(WkbType::POINT_ZM, f64::NAN, f64::NAN, f64::NAN, f64::NAN);

    assert!(pt2.is3D());
    assert!(pt2.isMeasure());

    // The C++ `#if 0` case (a nonsense WKB type tripping the release-
    // stripped assert) is not ported: the fromWkt/fromWkb paths reject
    // non-point types instead.
}

#[test]
fn constructor_25d() {
    let pt = QgsPoint::with_type(WkbType::POINT_25D, 21.0, 23.0, 25.0, f64::NAN);

    assert_eq!(pt.x(), 21.0);
    assert_eq!(pt.y(), 23.0);
    assert_eq!(pt.z(), 25.0);
    assert!(!pt.isEmpty());
    assert!(pt.is3D());
    assert!(!pt.isMeasure());
    assert_eq!(pt.wkbType(), WkbType::POINT_25D);
}

#[test]
fn clear() {
    let mut pt = QgsPoint::xy(5.0, 6.0);

    pt.clear();
    assert_eq!(pt.wkbType(), WkbType::POINT);
    assert!(pt.x().is_nan());
    assert!(pt.y().is_nan());
}

#[test]
fn clone() {
    let pt = QgsPoint::with_type(WkbType::POINT_ZM, 9.0, 3.0, 13.0, 23.0);

    // Rust's `Copy` is the port of C++'s `pt.clone()`.
    let clone = pt;
    assert_eq!(pt, clone);
}

#[test]
fn assignment() {
    let pt1 = QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, -4.0);
    let mut pt2 = QgsPoint::xy(6.0, 7.0);
    assert_ne!(pt2, pt1);

    pt2 = pt1;
    assert_eq!(pt2, pt1);
}

#[test]
fn equality() {
    let mut pt1 = QgsPoint::new();
    let mut pt2 = QgsPoint::new();

    assert!(pt1.isEmpty());
    assert!(pt2.isEmpty());
    assert_eq!(pt2, pt1);

    pt1.setX(1.0);
    pt2.setY(1.0);

    assert!(pt1.isEmpty());
    assert!(pt2.isEmpty());
    assert_ne!(pt2, pt1);

    pt1.setY(1.0);
    pt2.setX(1.0);

    assert!(!pt1.isEmpty());
    assert!(!pt2.isEmpty());
    assert_eq!(pt2, pt1);

    // Test when X/Y/Z/M dimensions set at NaN

    // Y
    pt1.setY(f64::NAN);

    assert!(pt1.isEmpty());
    assert!(!pt2.isEmpty());
    assert_ne!(pt2, pt1);

    pt2.setY(f64::NAN);

    assert!(pt1.isEmpty());
    assert!(pt2.isEmpty());
    assert_eq!(pt2, pt1);

    pt1.setY(1.0);
    pt2.setY(1.0);

    // Z
    pt1.addZValue(f64::NAN);
    pt2.addZValue(1.0);

    assert!(!pt1.isEmpty());
    assert!(!pt2.isEmpty());
    assert_ne!(pt2, pt1);

    pt2.setZ(f64::NAN);
    assert_eq!(pt2, pt1);

    // M
    pt1.addMValue(f64::NAN);
    pt2.addMValue(1.0);
    assert_ne!(pt2, pt1);

    pt2.setM(f64::NAN);
    assert_eq!(pt2, pt1);

    assert_eq!(
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN),
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT_Z, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN),
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT, 1.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN),
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 2.0 / 3.0, f64::NAN, f64::NAN),
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN)
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 3.0, 4.0, 1.0 / 3.0, f64::NAN),
        QgsPoint::with_type(WkbType::POINT_Z, 3.0, 4.0, 1.0 / 3.0, f64::NAN)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT_Z, 3.0, 4.0, 1.0 / 3.0, f64::NAN),
        QgsPoint::with_type(WkbType::POINT_ZM, 3.0, 4.0, 1.0 / 3.0, f64::NAN)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT_Z, 3.0, 4.0, 2.0 / 3.0, f64::NAN),
        QgsPoint::with_type(WkbType::POINT_Z, 3.0, 4.0, 1.0 / 3.0, f64::NAN)
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_M, 3.0, 4.0, 0.0, 1.0 / 3.0),
        QgsPoint::with_type(WkbType::POINT_M, 3.0, 4.0, 0.0, 1.0 / 3.0)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT_M, 3.0, 4.0, 0.0, 1.0 / 3.0),
        QgsPoint::with_type(WkbType::POINT_Z, 3.0, 4.0, 0.0, f64::NAN)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT_M, 3.0, 4.0, 0.0, 1.0 / 3.0),
        QgsPoint::with_type(WkbType::POINT_M, 3.0, 4.0, 0.0, 2.0 / 3.0)
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_ZM, 3.0, 4.0, 2.0 / 3.0, 1.0 / 3.0),
        QgsPoint::with_type(WkbType::POINT_ZM, 3.0, 4.0, 2.0 / 3.0, 1.0 / 3.0)
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_25D, 3.0, 4.0, 2.0 / 3.0, f64::NAN),
        QgsPoint::with_type(WkbType::POINT_25D, 3.0, 4.0, 2.0 / 3.0, f64::NAN)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT_25D, 3.0, 4.0, 2.0 / 3.0, f64::NAN),
        QgsPoint::with_type(WkbType::POINT_Z, 3.0, 4.0, 2.0 / 3.0, f64::NAN)
    );

    // test inequality operator
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN),
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN)
    );
    assert_ne!(
        QgsPoint::with_type(WkbType::POINT, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN),
        QgsPoint::with_type(WkbType::POINT_Z, 2.0 / 3.0, 1.0 / 3.0, f64::NAN, f64::NAN)
    );

    // C++: QgsLineString ls; pt1 != ls — excluded (LineString out of scope).
}

#[test]
fn operators() {
    let mut pt1 = QgsPoint::xy(1.0, 2.0);
    let pt2 = QgsPoint::xy(3.0, 5.0);

    assert_eq!(pt2 - pt1, QgsVector::new(2.0, 3.0));
    assert_eq!(pt1 - pt2, QgsVector::new(-2.0, -3.0));

    assert_eq!(pt1 + QgsVector::new(3.0, 5.0), QgsPoint::xy(4.0, 7.0));

    pt1 += QgsVector::new(3.0, 5.0);
    assert_eq!(pt1, QgsPoint::xy(4.0, 7.0));

    assert_eq!(pt1 - QgsVector::new(3.0, 5.0), QgsPoint::xy(1.0, 2.0));

    pt1 -= QgsVector::new(3.0, 5.0);
    assert_eq!(pt1, QgsPoint::xy(1.0, 2.0));
}

#[test]
fn add_dimension() {
    // addZValue
    let mut pt = QgsPoint::xy(1.0, 2.0);
    assert!(pt.addZValue(5.0));
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 5.0, f64::NAN)
    );
    assert!(!pt.addZValue(6.0));

    // addMValue
    let mut pt = QgsPoint::xy(1.0, 2.0);
    assert!(pt.addMValue(5.0));
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_M, 1.0, 2.0, 0.0, 5.0)
    );
    assert!(!pt.addMValue(6.0));
}

#[test]
fn drop_dimension() {
    // dropZ
    let mut pt = QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 3.0, f64::NAN);
    assert!(pt.dropZValue());
    assert_eq!(pt, QgsPoint::xy(1.0, 2.0));
    assert!(!pt.dropZValue());

    let mut pt = QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, 4.0);
    assert!(pt.dropZValue());
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_M, 1.0, 2.0, 0.0, 4.0)
    );
    assert!(!pt.dropZValue());

    let mut pt = QgsPoint::with_type(WkbType::POINT_25D, 1.0, 2.0, 3.0, f64::NAN);
    assert!(pt.dropZValue());
    assert_eq!(pt, QgsPoint::xy(1.0, 2.0));
    assert!(!pt.dropZValue());

    // dropM
    let mut pt = QgsPoint::with_type(WkbType::POINT_M, 1.0, 2.0, 0.0, 3.0);
    assert!(pt.dropMValue());
    assert_eq!(pt, QgsPoint::xy(1.0, 2.0));
    assert!(!pt.dropMValue());

    let mut pt = QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, 4.0);
    assert!(pt.dropMValue());
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 3.0, 0.0)
    );
    assert!(!pt.dropMValue());
}

#[test]
fn swap_xy() {
    let mut pt = QgsPoint::coords(1.1, 2.2, 3.3, 4.4, WkbType::POINT_ZM);
    pt.swapXy();

    assert_eq!(pt.x(), 2.2);
    assert_eq!(pt.y(), 1.1);
    assert_eq!(pt.z(), 3.3);
    assert_eq!(pt.m(), 4.4);
    assert_eq!(pt.wkbType(), WkbType::POINT_ZM);
}

#[test]
fn setters_getters() {
    let mut pt_zm = QgsPoint::with_type(WkbType::POINT_ZM, f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    let mut pt = QgsPoint::new();

    // x
    pt_zm.setX(5.0);
    assert_eq!(pt_zm.x(), 5.0);
    assert_eq!(*pt_zm.rx(), 5.0);

    *pt_zm.rx() = 9.0;
    assert_eq!(pt_zm.x(), 9.0);

    // y
    pt_zm.setY(7.0);
    assert_eq!(pt_zm.y(), 7.0);
    assert_eq!(*pt_zm.ry(), 7.0);

    *pt_zm.ry() = 3.0;
    assert_eq!(pt_zm.y(), 3.0);

    // z
    pt_zm.setZ(17.0);
    assert!(pt_zm.is3D());
    assert_eq!(pt_zm.z(), 17.0);
    assert_eq!(*pt_zm.rz(), 17.0);

    *pt_zm.rz() = 13.0;
    assert_eq!(pt_zm.z(), 13.0);

    pt.setZ(5.0);
    assert_eq!(pt.wkbType(), WkbType::POINT);
    assert!(pt.z().is_nan());

    // m
    pt_zm.setM(27.0);
    assert_eq!(pt_zm.m(), 27.0);
    assert_eq!(*pt_zm.rm(), 27.0);

    *pt_zm.rm() = 23.0;
    assert_eq!(pt_zm.m(), 23.0);

    pt.setM(9.0);
    assert_eq!(pt.wkbType(), WkbType::POINT);
    assert!(pt.m().is_nan());

    // other checks
    assert_eq!(pt_zm.geometryType(), "Point");
    assert_eq!(pt_zm.dimension(), 0);
}

#[test]
fn next_vertex() {
    let pt1 = QgsPoint::xy(3.0, 4.0);
    let mut pt2 = QgsPoint::new();
    let mut v = QgsVertexId::new(0, 0, -1);

    assert!(pt1.nextVertex(&mut v, &mut pt2));
    assert_eq!(pt2, pt1);
    assert_eq!(v, QgsVertexId::new(0, 0, 0));

    // no more vertices
    assert!(!pt1.nextVertex(&mut v, &mut pt2));

    v = QgsVertexId::new(0, 1, -1); // test that ring number is maintained
    assert!(pt1.nextVertex(&mut v, &mut pt2));
    assert_eq!(pt2, pt1);
    assert_eq!(v, QgsVertexId::new(0, 1, 0));

    v = QgsVertexId::new(1, 0, -1); // test that part number is maintained
    assert!(pt1.nextVertex(&mut v, &mut pt2));
    assert_eq!(pt2, pt1);
    assert_eq!(v, QgsVertexId::new(1, 0, 0));
}

#[test]
fn vertex_at() {
    let pt = QgsPoint::xy(3.0, 4.0);

    // will always be same as point
    assert_eq!(pt.vertexAt(QgsVertexId::default()), pt);
    assert_eq!(pt.vertexAt(QgsVertexId::new(0, 0, 0)), pt);
}

#[test]
fn vertex_number_from_vertex_id() {
    let pt = QgsPoint::xy(1.0, 2.0);

    assert_eq!(pt.vertexNumberFromVertexId(QgsVertexId::new(0, 0, -1)), -1);
    assert_eq!(pt.vertexNumberFromVertexId(QgsVertexId::new(0, 0, 1)), -1);
    assert_eq!(pt.vertexNumberFromVertexId(QgsVertexId::new(0, 0, 0)), 0);
}

#[test]
fn adjacent_vertices() {
    // both should be invalid
    let pt = QgsPoint::xy(3.0, 4.0);

    let v = QgsVertexId::new(1, 0, 0);
    let mut prev = QgsVertexId::new(1, 2, 3); // start with something
    let mut next = QgsVertexId::new(4, 5, 6);

    pt.adjacentVertices(v, &mut prev, &mut next);
    assert_eq!(prev, QgsVertexId::default());
    assert_eq!(next, QgsVertexId::default());
}

#[test]
fn insert_delete_vertex() {
    // low level editing
    // insertVertex should have no effect
    let mut pt = QgsPoint::with_type(WkbType::POINT_ZM, 3.0, 4.0, 6.0, 7.0);

    pt.insertVertex(QgsVertexId::new(1, 2, 3), QgsPoint::xy(6.0, 7.0));
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_ZM, 3.0, 4.0, 6.0, 7.0)
    );

    // deleteVertex - should do nothing, but not crash
    let mut pt = QgsPoint::xy(2.0, 3.0);
    pt.deleteVertex(QgsVertexId::new(0, 0, 0));
    assert_eq!(pt, QgsPoint::xy(2.0, 3.0));
}

#[test]
fn move_vertex() {
    let mut pt = QgsPoint::with_type(WkbType::POINT_ZM, 3.0, 4.0, 6.0, 7.0);

    pt.moveVertex(
        QgsVertexId::new(0, 0, 0),
        &QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, 4.0),
    );
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, 4.0)
    );

    // invalid vertex id, should not crash
    pt.moveVertex(
        QgsVertexId::new(1, 2, 3),
        &QgsPoint::with_type(WkbType::POINT_ZM, 2.0, 3.0, 1.0, 2.0),
    );
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_ZM, 2.0, 3.0, 1.0, 2.0)
    );

    // move PointZM using Point
    pt.moveVertex(
        QgsVertexId::new(0, 0, 0),
        &QgsPoint::with_type(WkbType::POINT, 11.0, 12.0, f64::NAN, f64::NAN),
    );
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_ZM, 11.0, 12.0, 1.0, 2.0)
    );

    // move PointZM using PointZ
    pt.moveVertex(
        QgsVertexId::new(0, 0, 0),
        &QgsPoint::with_type(WkbType::POINT_Z, 21.0, 22.0, 23.0, f64::NAN),
    );
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_ZM, 21.0, 22.0, 23.0, 2.0)
    );

    // move PointZM using PointM
    pt.moveVertex(
        QgsVertexId::new(0, 0, 0),
        &QgsPoint::with_type(WkbType::POINT_M, 31.0, 32.0, 0.0, 43.0),
    );
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_ZM, 31.0, 32.0, 23.0, 43.0)
    );

    // move Point using PointZM (z/m should be ignored)
    let mut pt = QgsPoint::xy(3.0, 4.0);
    pt.moveVertex(
        QgsVertexId::new(0, 0, 0),
        &QgsPoint::with_type(WkbType::POINT_ZM, 2.0, 3.0, 1.0, 2.0),
    );
    assert_eq!(pt, QgsPoint::xy(2.0, 3.0));
}

#[test]
fn vertex_angle() {
    let pt = QgsPoint::xy(3.0, 4.0);

    // undefined, but check that it doesn't crash
    let _ = pt.vertexAngle(QgsVertexId::default());
}

#[test]
fn remove_duplicate_nodes() {
    let mut pt = QgsPoint::xy(1.0, 2.0);

    assert!(!pt.removeDuplicateNodes());
    assert_eq!(pt.x(), 1.0);
    assert_eq!(pt.y(), 2.0);
}

#[test]
fn project() {
    // C++'s two-argument `project(distance, azimuth)` uses the default
    // inclination 90; the port passes it explicitly.

    // 2D
    let pt = QgsPoint::xy(1.0, 2.0);

    assert_eq!(pt.project(1.0, 0.0, 90.0), QgsPoint::xy(1.0, 3.0));
    assert_eq!(
        pt.project(1.0, 0.0, 0.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, f64::NAN, f64::NAN)
    );
    assert_eq!(pt.project(1.5, 90.0, 90.0), QgsPoint::xy(2.5, 2.0));
    assert_eq!(pt.project(1.5, 90.0, 90.0), QgsPoint::xy(2.5, 2.0)); // stay Point
    assert_eq!(pt.project(2.0, 180.0, 90.0), QgsPoint::xy(1.0, 0.0));
    assert_eq!(pt.project(5.0, 270.0, 90.0), QgsPoint::xy(-4.0, 2.0));
    assert_eq!(pt.project(6.0, 360.0, 90.0), QgsPoint::xy(1.0, 8.0));
    assert_eq!(pt.project(5.0, 450.0, 90.0), QgsPoint::xy(6.0, 2.0));
    assert_eq!(pt.project(5.0, 450.0, 450.0), QgsPoint::xy(6.0, 2.0)); // stay Point
    assert_eq!(pt.project(-1.0, 0.0, 90.0), QgsPoint::xy(1.0, 1.0));
    assert_eq!(pt.project(1.5, -90.0, 90.0), QgsPoint::xy(-0.5, 2.0));

    // PointZ
    let mut pt = pt;
    pt.addZValue(0.0);

    assert_eq!(
        pt.project(1.0, 0.0, 0.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 1.0, f64::NAN)
    );
    assert_eq!(
        pt.project(2.0, 180.0, 180.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, -2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(5.0, 270.0, 270.0),
        QgsPoint::with_type(WkbType::POINT_Z, 6.0, 2.0, 0.0, f64::NAN)
    );
    assert_eq!(
        pt.project(6.0, 360.0, 360.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 6.0, f64::NAN)
    );
    assert_eq!(
        pt.project(-1.0, 0.0, 0.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, -1.0, f64::NAN)
    );
    assert_eq!(
        pt.project(1.5, -90.0, -90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 2.5, 2.0, 0.0, f64::NAN)
    );

    // PointM
    pt.dropZValue();
    pt.addMValue(5.0);

    assert_eq!(
        pt.project(1.0, 0.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_M, 1.0, 3.0, 0.0, 5.0)
    );
    assert_eq!(
        pt.project(5.0, 450.0, 450.0),
        QgsPoint::with_type(WkbType::POINT_M, 6.0, 2.0, 0.0, 5.0)
    );

    // PointZM
    pt.addZValue(0.0);
    assert_eq!(
        pt.project(1.0, 0.0, 0.0),
        QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 1.0, 5.0)
    );

    // 3D
    let pt = QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 2.0, f64::NAN);

    assert_eq!(
        pt.project(1.0, 0.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 3.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(1.0, 0.0, 0.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 3.0, f64::NAN)
    );
    assert_eq!(
        pt.project(1.5, 90.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 2.5, 2.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(1.5, 90.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 2.5, 2.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(2.0, 180.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 0.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(2.0, 180.0, 180.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 0.0, f64::NAN)
    );
    assert_eq!(
        pt.project(5.0, 270.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, -4.0, 2.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(5.0, 270.0, 270.0),
        QgsPoint::with_type(WkbType::POINT_Z, 6.0, 2.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(6.0, 360.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 8.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(6.0, 360.0, 360.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 8.0, f64::NAN)
    );
    assert_eq!(
        pt.project(5.0, 450.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 6.0, 2.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(5.0, 450.0, 450.0),
        QgsPoint::with_type(WkbType::POINT_Z, 6.0, 2.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(-1.0, 0.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(-1.0, 0.0, 0.0),
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 1.0, f64::NAN)
    );
    assert_eq!(
        pt.project(1.5, -90.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_Z, -0.5, 2.0, 2.0, f64::NAN)
    );
    assert_eq!(
        pt.project(1.5, -90.0, -90.0),
        QgsPoint::with_type(WkbType::POINT_Z, 2.5, 2.0, 2.0, f64::NAN)
    );

    // PointM (now PointZM)
    let mut pt = pt;
    pt.addMValue(5.0);

    assert_eq!(
        pt.project(1.0, 0.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 3.0, 2.0, 5.0)
    );
    assert_eq!(
        pt.project(1.0, 0.0, 0.0),
        QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, 5.0)
    );
    assert_eq!(
        pt.project(5.0, 450.0, 90.0),
        QgsPoint::with_type(WkbType::POINT_ZM, 6.0, 2.0, 2.0, 5.0)
    );
    assert_eq!(
        pt.project(5.0, 450.0, 450.0),
        QgsPoint::with_type(WkbType::POINT_ZM, 6.0, 2.0, 2.0, 5.0)
    );
}

#[test]
fn closest_segment() {
    let pt = QgsPoint::xy(3.0, 4.0);
    let mut closest = QgsPoint::new();
    let mut after = QgsVertexId::default();
    let mut left_of = 0i32;

    // return error - points have no segments
    assert!(
        pt.closestSegment(
            &QgsPoint::xy(4.0, 6.0),
            &mut closest,
            &mut after,
            Some(&mut left_of)
        ) < 0.0
    );
    assert_eq!(left_of, 0);
}

#[test]
fn counts() {
    let pt = QgsPoint::xy(2.0, 3.0);

    assert_eq!(pt.vertexCount(), 1);
    assert_eq!(pt.ringCount(), 1);
    assert_eq!(pt.partCount(), 1);
    assert_eq!(pt.nCoordinates(), 1);
}

#[test]
fn measures() {
    // and other abstract geometry methods

    let pt = QgsPoint::xy(2.0, 3.0);

    assert_eq!(pt.length(), 0.0);
    assert_eq!(pt.perimeter(), 0.0);
    assert_eq!(pt.area(), 0.0);
    assert_eq!(pt.centroid(), pt);
    assert!(!pt.hasCurvedSegments());

    let segmented = pt.segmentize();
    assert_eq!(segmented, pt);
}

#[test]
fn distance() {
    assert_eq!(
        QgsPoint::xy(1.0, 2.0).distanceTo(&QgsPoint::xy(2.0, 2.0)),
        1.0
    );
    assert_eq!(QgsPoint::xy(1.0, 2.0).distance(2.0, 2.0), 1.0);
    assert_eq!(
        QgsPoint::xy(1.0, 2.0).distanceTo(&QgsPoint::xy(3.0, 2.0)),
        2.0
    );
    assert_eq!(QgsPoint::xy(1.0, 2.0).distance(3.0, 2.0), 2.0);
    assert_eq!(
        QgsPoint::xy(1.0, 2.0).distanceTo(&QgsPoint::xy(1.0, 3.0)),
        1.0
    );
    assert_eq!(QgsPoint::xy(1.0, 2.0).distance(1.0, 3.0), 1.0);
    assert_eq!(
        QgsPoint::xy(1.0, 2.0).distanceTo(&QgsPoint::xy(1.0, 4.0)),
        2.0
    );
    assert_eq!(QgsPoint::xy(1.0, 2.0).distance(1.0, 4.0), 2.0);
    assert_eq!(
        QgsPoint::xy(1.0, -2.0).distanceTo(&QgsPoint::xy(1.0, -4.0)),
        2.0
    );
    assert_eq!(QgsPoint::xy(1.0, -2.0).distance(1.0, -4.0), 2.0);

    assert_eq!(
        QgsPoint::xy(1.0, 2.0).distanceSquaredTo(&QgsPoint::xy(2.0, 2.0)),
        1.0
    );
    assert_eq!(QgsPoint::xy(1.0, 2.0).distanceSquared(2.0, 2.0), 1.0);
    assert_eq!(
        QgsPoint::xy(1.0, 2.0).distanceSquaredTo(&QgsPoint::xy(3.0, 2.0)),
        4.0
    );
    assert_eq!(QgsPoint::xy(1.0, 2.0).distanceSquared(3.0, 2.0), 4.0);
    assert_eq!(
        QgsPoint::xy(1.0, 2.0).distanceSquaredTo(&QgsPoint::xy(1.0, 3.0)),
        1.0
    );
    assert_eq!(QgsPoint::xy(1.0, 2.0).distanceSquared(1.0, 3.0), 1.0);
    assert_eq!(
        QgsPoint::xy(1.0, 2.0).distanceSquaredTo(&QgsPoint::xy(1.0, 4.0)),
        4.0
    );
    assert_eq!(QgsPoint::xy(1.0, 2.0).distanceSquared(1.0, 4.0), 4.0);
    assert_eq!(
        QgsPoint::xy(1.0, -2.0).distanceSquaredTo(&QgsPoint::xy(1.0, -4.0)),
        4.0
    );
    assert_eq!(QgsPoint::xy(1.0, -2.0).distanceSquared(1.0, -4.0), 4.0);
}

#[test]
fn distance_3d() {
    assert_eq!(
        QgsPoint::xy(0.0, 0.0).distanceSquared3DTo(&QgsPoint::xy(1.0, 1.0)),
        2.0
    );
    assert!(QgsPoint::xy(0.0, 0.0)
        .distanceSquared3D(1.0, 1.0, 0.0)
        .is_nan());
    assert!(QgsPoint::xy(0.0, 0.0)
        .distanceSquared3DTo(&QgsPoint::with_type(WkbType::POINT_Z, 2.0, 2.0, 2.0, 0.0))
        .is_nan());
    assert!(QgsPoint::xy(0.0, 0.0)
        .distanceSquared3D(2.0, 2.0, 2.0)
        .is_nan());
    assert!(QgsPoint::with_type(WkbType::POINT_Z, 2.0, 2.0, 2.0, 0.0)
        .distanceSquared3DTo(&QgsPoint::xy(1.0, 1.0))
        .is_nan());
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 2.0, 2.0, 2.0, 0.0).distanceSquared3D(1.0, 1.0, 0.0),
        6.0
    );
    assert!(QgsPoint::with_type(WkbType::POINT_Z, -2.0, -2.0, -2.0, 0.0)
        .distanceSquared3DTo(&QgsPoint::xy(0.0, 0.0))
        .is_nan());
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, -2.0, -2.0, -2.0, 0.0)
            .distanceSquared3D(0.0, 0.0, 0.0),
        12.0
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, -2.0, -2.0, -2.0, 0.0)
            .distanceSquared3DTo(&QgsPoint::with_type(WkbType::POINT_Z, 2.0, 2.0, 2.0, 0.0)),
        48.0
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, -2.0, -2.0, -2.0, 0.0)
            .distanceSquared3D(2.0, 2.0, 2.0),
        48.0
    );

    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, 2.0, 0.0)
            .distance3DTo(&QgsPoint::with_type(WkbType::POINT_Z, 1.0, 3.0, 2.0, 0.0)),
        2.0
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, 2.0, 0.0).distance3D(1.0, 3.0, 2.0),
        2.0
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, 2.0, 0.0)
            .distance3DTo(&QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, 4.0, 0.0)),
        2.0
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, 2.0, 0.0).distance3D(1.0, 1.0, 4.0),
        2.0
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, -2.0, 0.0)
            .distance3DTo(&QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, -4.0, 0.0)),
        2.0
    );
    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, -2.0, 0.0).distance3D(1.0, 1.0, -4.0),
        2.0
    );
}

#[test]
fn segment_length() {
    let pt = QgsPoint::xy(1.0, 2.0);

    assert_eq!(pt.segmentLength(QgsVertexId::default()), 0.0);
    assert_eq!(pt.segmentLength(QgsVertexId::new(-1, 0, 0)), 0.0);
    assert_eq!(pt.segmentLength(QgsVertexId::new(-1, 0, 1)), 0.0);
    assert_eq!(pt.segmentLength(QgsVertexId::new(-1, 0, -1)), 0.0);
    assert_eq!(pt.segmentLength(QgsVertexId::new(0, 0, 0)), 0.0);
}

#[test]
fn azimuth() {
    let pt = QgsPoint::xy(1.0, 2.0);
    assert_eq!(pt.azimuth(&QgsPoint::xy(1.0, 2.0)), 0.0);
    assert_eq!(pt.azimuth(&QgsPoint::xy(1.0, 3.0)), 0.0);
    assert_eq!(pt.azimuth(&QgsPoint::xy(2.0, 2.0)), 90.0);
    assert_eq!(pt.azimuth(&QgsPoint::xy(1.0, 0.0)), 180.0);
    assert_eq!(pt.azimuth(&QgsPoint::xy(0.0, 2.0)), -90.0);
}

#[test]
fn inclination() {
    assert_eq!(
        QgsPoint::xy(1.0, 2.0).inclination(&QgsPoint::xy(1.0, 2.0)),
        90.0
    );

    assert_eq!(
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, 2.0, 0.0)
            .inclination(&QgsPoint::with_type(WkbType::POINT_Z, 1.0, 1.0, 2.0, 0.0)),
        90.0
    );

    let base = QgsPoint::xyz(1.0, 2.0, 2.0);
    assert_eq!(base.inclination(&base.project(5.0, 90.0, 90.0)), 90.0);
    assert_eq!(base.inclination(&base.project(5.0, 90.0, -90.0)), 90.0);
    assert_eq!(base.inclination(&base.project(5.0, 90.0, 0.0)), 0.0);
    assert_eq!(base.inclination(&base.project(5.0, 90.0, 180.0)), 180.0);
    assert_eq!(base.inclination(&base.project(5.0, 90.0, -180.0)), 180.0);
    assert_eq!(base.inclination(&base.project(5.0, 90.0, 720.0)), 0.0);
    assert_eq!(base.inclination(&base.project(5.0, 90.0, 45.0)), 45.0);
    assert_eq!(base.inclination(&base.project(5.0, 90.0, 135.0)), 135.0);
}

#[test]
fn boundary() {
    let pt = QgsPoint::xy(1.0, 2.0);
    assert!(pt.boundary().is_none());
}

#[test]
fn bounding_box() {
    let mut pt = QgsPoint::xy(1.0, 2.0);

    assert_eq!(pt.boundingBox(), QgsRectangle::new(1.0, 2.0, 1.0, 2.0));

    // modify points and test that bounding box is updated accordingly
    pt.setX(3.0);
    assert_eq!(pt.boundingBox(), QgsRectangle::new(3.0, 2.0, 3.0, 2.0));

    pt.setY(6.0);
    assert_eq!(pt.boundingBox(), QgsRectangle::new(3.0, 6.0, 3.0, 6.0));

    *pt.rx() = 4.0;
    assert_eq!(pt.boundingBox(), QgsRectangle::new(4.0, 6.0, 4.0, 6.0));

    *pt.ry() = 9.0;
    assert_eq!(pt.boundingBox(), QgsRectangle::new(4.0, 9.0, 4.0, 9.0));

    pt.moveVertex(QgsVertexId::new(0, 0, 0), &QgsPoint::xy(11.0, 13.0));
    assert_eq!(pt.boundingBox(), QgsRectangle::new(11.0, 13.0, 11.0, 13.0));

    let pt = QgsPoint::xy(21.0, 23.0);
    assert_eq!(pt.boundingBox(), QgsRectangle::new(21.0, 23.0, 21.0, 23.0));
}

#[test]
fn bounding_box_3d() {
    let mut pt = QgsPoint::xyz(1.0, 2.0, 3.0);

    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(1.0, 2.0, 3.0, 1.0, 2.0, 3.0)
    );

    // modify points and test that bounding box is updated accordingly
    pt.setX(4.0);
    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(4.0, 2.0, 3.0, 4.0, 2.0, 3.0)
    );

    pt.setY(6.0);
    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(4.0, 6.0, 3.0, 4.0, 6.0, 3.0)
    );

    pt.setZ(-2.0);
    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(4.0, 6.0, -2.0, 4.0, 6.0, -2.0)
    );

    *pt.rx() = 4.0;
    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(4.0, 6.0, -2.0, 4.0, 6.0, -2.0)
    );

    *pt.ry() = 9.0;
    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(4.0, 9.0, -2.0, 4.0, 9.0, -2.0)
    );

    *pt.rz() = 7.0;
    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(4.0, 9.0, 7.0, 4.0, 9.0, 7.0)
    );

    pt.moveVertex(QgsVertexId::new(0, 0, 0), &QgsPoint::xyz(11.0, 13.0, 15.0));
    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(11.0, 13.0, 15.0, 11.0, 13.0, 15.0)
    );

    let pt = QgsPoint::xyz(21.0, 23.0, 25.0);
    assert_eq!(
        pt.boundingBox3D(),
        QgsBox3D::new(21.0, 23.0, 25.0, 21.0, 23.0, 25.0)
    );
}

#[test]
fn bounding_box_intersects() {
    // 2d
    assert!(QgsPoint::xy(1.0, 2.0).boundingBoxIntersects(&QgsRectangle::new(0.0, 0.5, 1.5, 3.0)));
    assert!(!QgsPoint::xy(1.0, 2.0).boundingBoxIntersects(&QgsRectangle::new(3.0, 0.5, 3.5, 3.0)));
    assert!(!QgsPoint::new().boundingBoxIntersects(&QgsRectangle::new(0.0, 0.5, 3.5, 3.0)));

    // 3d
    assert!(QgsPoint::xyz(1.0, 2.0, 3.0)
        .boundingBoxIntersects_3d(&QgsBox3D::new(0.0, 0.5, 1.5, 3.0, 2.5, 4.2)));
    assert!(!QgsPoint::xyz(1.0, 2.0, 3.0)
        .boundingBoxIntersects_3d(&QgsBox3D::new(3.0, 0.5, 1.5, 3.5, 2.5, 4.5)));
    assert!(!QgsPoint::new().boundingBoxIntersects_3d(&QgsBox3D::new(0.0, 0.5, 1.5, 3.5, 2.5, 4.5)));
}

#[test]
fn filter_vertices() {
    let mut pt = QgsPoint::coords(1.1, 2.2, 3.3, 4.4, WkbType::POINT_ZM);
    pt.filterVertices(|_p: &QgsPoint| false);
    assert_eq!(pt.x(), 1.1);
    assert_eq!(pt.y(), 2.2);
    assert_eq!(pt.z(), 3.3);
    assert_eq!(pt.m(), 4.4);
    assert_eq!(pt.wkbType(), WkbType::POINT_ZM);
}

#[test]
fn transform_vertices() {
    let mut pt = QgsPoint::coords(1.1, 2.2, 3.3, 4.4, WkbType::POINT_ZM);

    pt.transformVertices(|p| {
        QgsPoint::coords(
            p.x() + 2.0,
            p.y() + 3.0,
            p.z() + 1.0,
            p.m() + 8.0,
            WkbType::UNKNOWN,
        )
    });

    assert_eq!(pt.x(), 3.1);
    assert_eq!(pt.y(), 5.2);
    assert_eq!(pt.z(), 4.3);
    assert_eq!(pt.m(), 12.4);
    assert_eq!(pt.wkbType(), WkbType::POINT_ZM);

    // no dimensionality change allowed
    pt.transformVertices(|p| QgsPoint::xy(p.x() + 2.0, p.y() + 3.0));

    assert_eq!(pt.x(), 5.1);
    assert_eq!(pt.y(), 8.2);
    assert!(pt.z().is_nan());
    assert!(pt.m().is_nan());
    assert_eq!(pt.wkbType(), WkbType::POINT_ZM);

    let mut pt = QgsPoint::xy(2.0, 3.0);
    pt.transformVertices(|p| {
        QgsPoint::coords(p.x() + 2.0, p.y() + 3.0, 7.0, 8.0, WkbType::UNKNOWN)
    });

    assert_eq!(pt.x(), 4.0);
    assert_eq!(pt.y(), 6.0);
    assert!(pt.z().is_nan());
    assert!(pt.m().is_nan());
    assert_eq!(pt.wkbType(), WkbType::POINT);
}

#[test]
fn q_transform() {
    // C++ uses `QTransform::fromScale(2, 3)`; the port exposes the same
    // affine mapping through `transform_scale` (scale 2/3, identity z/m).
    let mut pt = QgsPoint::with_type(WkbType::POINT_ZM, 10.0, 20.0, 30.0, 40.0);

    pt.transform_scale(2.0, 3.0, 0.0, 1.0, 0.0, 1.0);
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_ZM, 20.0, 60.0, 30.0, 40.0)
    );

    pt.transform_scale(1.0, 1.0, 11.0, 2.0, 3.0, 4.0);
    assert_eq!(
        pt,
        QgsPoint::with_type(WkbType::POINT_ZM, 20.0, 60.0, 71.0, 163.0)
    );
}

#[test]
fn convert_to() {
    let mut pt = QgsPoint::xy(1.0, 2.0);

    assert!(pt.convertTo(WkbType::POINT));
    assert_eq!(pt.wkbType(), WkbType::POINT);

    assert!(pt.convertTo(WkbType::POINT_Z));
    assert_eq!(pt.wkbType(), WkbType::POINT_Z);

    pt.setZ(5.0);

    assert!(pt.convertTo(WkbType::POINT_25D));
    assert_eq!(pt.wkbType(), WkbType::POINT_25D);
    assert_eq!(pt.z(), 5.0);

    assert!(pt.convertTo(WkbType::POINT_ZM));
    assert_eq!(pt.wkbType(), WkbType::POINT_ZM);
    assert_eq!(pt.z(), 5.0);

    pt.setM(9.0);

    assert!(pt.convertTo(WkbType::POINT_M));
    assert_eq!(pt.wkbType(), WkbType::POINT_M);
    assert!(pt.z().is_nan());
    assert_eq!(pt.m(), 9.0);

    assert!(pt.convertTo(WkbType::POINT));
    assert_eq!(pt.wkbType(), WkbType::POINT);
    assert!(pt.z().is_nan());
    assert!(pt.m().is_nan());

    assert!(!pt.convertTo(WkbType::POLYGON));
}

#[test]
fn to_curve_type() {
    let pt = QgsPoint::with_type(WkbType::POINT_ZM, 9.0, 3.0, 13.0, 23.0);

    let clone = pt.toCurveType();
    assert_eq!(pt, clone);
}

#[test]
fn to_from_wkb() {
    let pt1 = QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, -4.0);

    let wkb = pt1.asWkb();
    assert_eq!(wkb.len(), pt1.wkbSize());

    let mut pt2 = QgsPoint::new();
    assert!(pt2.fromWkb(&wkb));

    assert_eq!(pt2, pt1);

    // bad WKB - check for no crash
    let mut pt2 = QgsPoint::xy(1.0, 2.0);
    // C++: QgsConstWkbPtr nullPtr( nullptr, 0 ) → an empty buffer.
    assert!(!pt2.fromWkb(&[]));
    assert_eq!(pt2.wkbType(), WkbType::POINT);

    // C++: an empty QgsLineString WKB — the 5-byte header with type code
    // 2 (LineString, little-endian).
    let wkb_line = [b'L', 0x02, 0x00, 0x00, 0x00];
    let mut pt2 = QgsPoint::xy(1.0, 2.0);
    assert!(!pt2.fromWkb(&wkb_line));
    assert_eq!(pt2.wkbType(), WkbType::POINT);
}

#[test]
fn to_from_wkt() {
    let pt1 = QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, -4.0);

    let wkt = pt1.asWkt();
    assert!(!wkt.is_empty());

    let mut pt2 = QgsPoint::new();

    assert!(pt2.fromWkt(&wkt));
    assert_eq!(pt2, pt1);

    assert!(pt2.fromWkt("Point(1 2 3)"));
    assert_eq!(
        pt2,
        QgsPoint::with_type(WkbType::POINT_Z, 1.0, 2.0, 3.0, f64::NAN)
    );

    assert!(pt2.fromWkt("Point(1 2 3 4)"));
    assert_eq!(
        pt2,
        QgsPoint::with_type(WkbType::POINT_ZM, 1.0, 2.0, 3.0, 4.0)
    );

    // bad WKT
    assert!(!pt2.fromWkt("Polygon()"));
    assert!(!pt2.fromWkt("Point(1 )"));

    // with rounding
    assert_eq!(
        QgsPoint::xy(12345.678, 12345.678).asWktPrec(1),
        "Point (12345.7 12345.7)"
    );
    assert_eq!(
        QgsPoint::xy(12345.678, 12345.678).asWktPrec(2),
        "Point (12345.68 12345.68)"
    );
    assert_eq!(
        QgsPoint::xy(12345.678, 12345.678).asWktPrec(0),
        "Point (12346 12346)"
    );
    assert_eq!(
        QgsPoint::xy(12345.678, 12345.678).asWktPrec(-1),
        "Point (12350 12350)"
    );
    assert_eq!(
        QgsPoint::xy(12345.678, 12345.678).asWktPrec(-2),
        "Point (12300 12300)"
    );
    assert_eq!(
        QgsPoint::xy(12345.678, 12345.678).asWktPrec(-3),
        "Point (12000 12000)"
    );
}

#[test]
fn cast() {
    // C++'s cast() exercises the abstract hierarchy
    // (`qgsgeometry_cast<QgsPoint>`); the port has no abstract geometry
    // layer. The corresponding guarantee: values produced from
    // Point-family WKT keep a Point-family type.
    let mc1 = QgsPoint::new();
    assert_eq!(mc1.wkbType().flat_type(), WkbType::POINT);

    let mut mc2 = QgsPoint::new();
    assert!(mc2.fromWkt("PointZ(1 2 3)"));
    assert_eq!(mc2.wkbType().flat_type(), WkbType::POINT);

    assert!(mc2.fromWkt("PointM(1 2 3)"));
    assert_eq!(mc2.wkbType().flat_type(), WkbType::POINT);

    assert!(mc2.fromWkt("PointZM(1 2 3 4)"));
    assert_eq!(mc2.wkbType().flat_type(), WkbType::POINT);
}

// ----------------------------------------------------------------------
// testqgspointxy.cpp (19 methods, 12 ported). Excluded: `toQPointF` (Qt
// types), `asVariant`/`referenced` (Qt meta-object system), `initTestCase`
// (QApplication setup).
// ----------------------------------------------------------------------

#[test]
fn pointxy_equality() {
    let point1 = QgsPointXY::new(5.0, 9.0);
    let point2 = QgsPointXY::new(5.0, 9.0);
    assert_eq!(point1, point2);
    let point3 = QgsPointXY::new(5.0, 6.0);
    assert_ne!(point3, point1);
    let point4 = QgsPointXY::new(8.0, 9.0);
    assert_ne!(point4, point1);
    assert_ne!(point4, point3);

    assert_ne!(QgsPointXY::default(), point1);
    assert_ne!(QgsPointXY::default(), QgsPointXY::new(0.0, 0.0));
    assert_ne!(point1, QgsPointXY::default());
    assert_ne!(QgsPointXY::new(0.0, 0.0), QgsPointXY::default());
}

#[test]
fn pointxy_getters_setters() {
    let mut point = QgsPointXY::default();
    point.setX(1.0);
    assert_eq!(point.x(), 1.0);
    point.setY(2.0);
    assert_eq!(point.y(), 2.0);
    point.set(3.0, 4.0);
    assert_eq!(point.x(), 3.0);
    assert_eq!(point.y(), 4.0);
}

#[test]
fn pointxy_constructors() {
    let point1 = QgsPointXY::new(20.0, -20.0);
    assert_eq!(point1.x(), 20.0);
    assert_eq!(point1.y(), -20.0);
    // C++ `const QgsPointXY &point2( point1 )` — Rust's Copy.
    let point2 = point1;
    assert_eq!(point2, point1);

    // C++'s `QgsPointXY( QPointF )` / `QgsPointXY( QPoint )` constructors
    // take Qt types; the port's non-Qt 2D source is `from_qgs_point`.
    let from_point = QgsPointXY::from_qgs_point(&QgsPoint::xy(20.0, -20.0));
    assert_eq!(from_point.x(), 20.0);
    assert_eq!(from_point.y(), -20.0);
}

#[test]
fn pointxy_operators() {
    let mut p = QgsPointXY::new(1.0, 2.0);
    assert_eq!(p - QgsVector::new(3.0, 5.0), QgsPointXY::new(-2.0, -3.0));
    p -= QgsVector::new(3.0, 5.0);
    assert_eq!(p, QgsPointXY::new(-2.0, -3.0));

    p = QgsPointXY::new(1.0, 2.0);
    assert_eq!(p + QgsVector::new(3.0, 5.0), QgsPointXY::new(4.0, 7.0));
    p += QgsVector::new(3.0, 5.0);
    assert_eq!(p, QgsPointXY::new(4.0, 7.0));

    p = QgsPointXY::new(1.0, 2.0);
    assert_eq!(p * 3.0, QgsPointXY::new(3.0, 6.0));
    p *= 3.0;
    assert_eq!(p, QgsPointXY::new(3.0, 6.0));

    assert_eq!(p / 3.0, QgsPointXY::new(1.0, 2.0));
    p /= 3.0;
    assert_eq!(p, QgsPointXY::new(1.0, 2.0));
}

#[test]
fn pointxy_to_string() {
    let point1 = QgsPointXY::new(20.0, -20.0);
    assert_eq!(point1.toString(2), "20.00,-20.00");
    assert_eq!(QgsPointXY::default().toString(2), "0.00,0.00");
}

#[test]
fn pointxy_as_wkt() {
    assert_eq!(QgsPointXY::default().asWkt(), "POINT EMPTY");
    let point1 = QgsPointXY::new(20.0, -20.0);
    assert_eq!(point1.asWkt(), "POINT(20 -20)");
}

#[test]
fn pointxy_sqr_dist() {
    assert_eq!(
        QgsPointXY::new(1.0, 2.0).sqrDistTo(QgsPointXY::new(2.0, 2.0)),
        1.0
    );
    assert_eq!(QgsPointXY::new(1.0, 2.0).sqrDist(2.0, 2.0), 1.0);
    assert_eq!(
        QgsPointXY::new(1.0, 2.0).sqrDistTo(QgsPointXY::new(3.0, 2.0)),
        4.0
    );
    assert_eq!(QgsPointXY::new(1.0, 2.0).sqrDist(3.0, 2.0), 4.0);
    assert_eq!(
        QgsPointXY::new(1.0, 2.0).sqrDistTo(QgsPointXY::new(1.0, 3.0)),
        1.0
    );
    assert_eq!(QgsPointXY::new(1.0, 2.0).sqrDist(1.0, 3.0), 1.0);
    assert_eq!(
        QgsPointXY::new(1.0, 2.0).sqrDistTo(QgsPointXY::new(1.0, 4.0)),
        4.0
    );
    assert_eq!(QgsPointXY::new(1.0, 2.0).sqrDist(1.0, 4.0), 4.0);
    assert_eq!(
        QgsPointXY::new(1.0, -2.0).sqrDistTo(QgsPointXY::new(1.0, -4.0)),
        4.0
    );
    assert_eq!(QgsPointXY::new(1.0, -2.0).sqrDist(1.0, -4.0), 4.0);
}

#[test]
fn pointxy_distance() {
    assert_eq!(
        QgsPointXY::new(1.0, 2.0).distanceTo(QgsPointXY::new(2.0, 2.0)),
        1.0
    );
    assert_eq!(QgsPointXY::new(1.0, 2.0).distance(2.0, 2.0), 1.0);
    assert_eq!(
        QgsPointXY::new(1.0, 2.0).distanceTo(QgsPointXY::new(3.0, 2.0)),
        2.0
    );
    assert_eq!(QgsPointXY::new(1.0, 2.0).distance(3.0, 2.0), 2.0);
    assert_eq!(
        QgsPointXY::new(1.0, 2.0).distanceTo(QgsPointXY::new(1.0, 3.0)),
        1.0
    );
    assert_eq!(QgsPointXY::new(1.0, 2.0).distance(1.0, 3.0), 1.0);
    assert_eq!(
        QgsPointXY::new(1.0, 2.0).distanceTo(QgsPointXY::new(1.0, 4.0)),
        2.0
    );
    assert_eq!(QgsPointXY::new(1.0, 2.0).distance(1.0, 4.0), 2.0);
    assert_eq!(
        QgsPointXY::new(1.0, -2.0).distanceTo(QgsPointXY::new(1.0, -4.0)),
        2.0
    );
    assert_eq!(QgsPointXY::new(1.0, -2.0).distance(1.0, -4.0), 2.0);
}

#[test]
fn pointxy_compare() {
    let point1 = QgsPointXY::new(5.000000000001, 9.0);
    let point2 = QgsPointXY::new(5.0, 8.999999999999999);
    assert!(point1.compare(point2, 1e-8));
    let point3 = QgsPointXY::new(5.0, 6.0);
    // C++ default epsilon: `4 * DBL_EPSILON`.
    assert!(!point3.compare(point1, 4.0 * f64::EPSILON));
    let point4 = QgsPointXY::new(10.0 / 3.0, 12.0 / 7.0);
    assert!(point4.compare(QgsPointXY::new(10.0 / 3.0, 12.0 / 7.0), 4.0 * f64::EPSILON));
}

#[test]
fn pointxy_project() {
    let p = QgsPointXY::new(1.0, 2.0);
    assert!(p
        .project(1.0, 0.0)
        .compare(QgsPointXY::new(1.0, 3.0), 1e-10));
    assert!(p
        .project(1.5, 90.0)
        .compare(QgsPointXY::new(2.5, 2.0), 1e-10));
    assert!(p
        .project(2.0, 180.0)
        .compare(QgsPointXY::new(1.0, 0.0), 1e-10));
    assert!(p
        .project(5.0, 270.0)
        .compare(QgsPointXY::new(-4.0, 2.0), 1e-10));
    assert!(p
        .project(6.0, 360.0)
        .compare(QgsPointXY::new(1.0, 8.0), 1e-10));
    assert!(p
        .project(5.0, 450.0)
        .compare(QgsPointXY::new(6.0, 2.0), 1e-10));
    assert!(p
        .project(-1.0, 0.0)
        .compare(QgsPointXY::new(1.0, 1.0), 1e-10));
    assert!(p
        .project(1.5, -90.0)
        .compare(QgsPointXY::new(-0.5, 2.0), 1e-10));
}

#[test]
fn pointxy_vector() {
    // equality
    assert_eq!(QgsVector::new(1.0, 2.0), QgsVector::new(1.0, 2.0));
    assert_ne!(QgsVector::new(1.0, 2.0), QgsVector::new(3.0, 2.0));
    assert_ne!(QgsVector::new(1.0, 2.0), QgsVector::new(1.0, 3.0));

    // constructors, x(), y() accessors
    let v1 = QgsVector::default();
    assert_eq!(v1.x(), 0.0);
    assert_eq!(v1.y(), 0.0);
    let v2 = QgsVector::new(1.0, 2.0);
    assert_eq!(v2.x(), 1.0);
    assert_eq!(v2.y(), 2.0);

    // operator- (unary)
    assert_eq!((-v2).x(), -1.0);
    assert_eq!((-v2).y(), -2.0);

    // operator*
    assert_eq!((v2 * 2.0).x(), 2.0);
    assert_eq!((v2 * 2.0).y(), 4.0);

    // operator/
    assert_eq!((v2 / 2.0).x(), 0.5);
    assert_eq!((v2 / 2.0).y(), 1.0);

    // QgsVector * QgsVector
    assert_eq!(v2 * v2, 5.0);

    // length
    assert_eq!(v1.length(), 0.0);
    assert!((v2.length() - 5.0f64.sqrt()).abs() < 1e-9);
    assert_eq!(v2.lengthSquared(), 5.0);

    // perpVector
    assert_eq!(QgsVector::new(2.0, 3.0).perpVector().x(), -3.0);
    assert_eq!(QgsVector::new(2.0, 3.0).perpVector().y(), 2.0);

    // angle
    assert!((QgsVector::new(0.0, 1.0).angle() - std::f64::consts::FRAC_PI_2).abs() < 1e-7);
    assert!((QgsVector::new(1.0, 0.0).angle()).abs() < 1e-7);
    assert!((QgsVector::new(-1.0, 0.0).angle() - std::f64::consts::PI).abs() < 1e-7);
    assert!((QgsVector::new(0.0, -1.0).angle() - 3.0 * std::f64::consts::FRAC_PI_2).abs() < 1e-7);
    assert!((QgsVector::new(0.0, 0.0).angle()).abs() < 1e-7);

    assert!((QgsVector::new(0.0, 1.0).angle_to(QgsVector::new(0.0, 1.0))).abs() < 1e-7);
    assert!(
        (QgsVector::new(1.0, 0.0).angle_to(QgsVector::new(0.0, 1.0)) - std::f64::consts::FRAC_PI_2)
            .abs()
            < 1e-7
    );
    assert!(
        (QgsVector::new(0.0, 1.0).angle_to(QgsVector::new(-1.0, 0.0))
            - std::f64::consts::FRAC_PI_2)
            .abs()
            < 1e-7
    );
    assert!(
        (QgsVector::new(1.0, 0.0).angle_to(QgsVector::new(-1.0, 0.0)) - std::f64::consts::PI).abs()
            < 1e-7
    );
    assert!(
        (QgsVector::new(-1.0, 0.0).angle_to(QgsVector::new(0.0, 0.0)) + std::f64::consts::PI).abs()
            < 1e-7
    );

    // rotateBy
    assert!(
        (QgsVector::new(0.0, 1.0)
            .rotateBy(std::f64::consts::FRAC_PI_2)
            .x()
            + 1.0)
            .abs()
            < 1e-7
    );
    assert!(
        (QgsVector::new(0.0, 1.0)
            .rotateBy(std::f64::consts::FRAC_PI_2)
            .y())
        .abs()
            < 1e-7
    );
    assert!((QgsVector::new(0.0, 1.0).rotateBy(std::f64::consts::PI).x()).abs() < 1e-7);
    assert!((QgsVector::new(0.0, 1.0).rotateBy(std::f64::consts::PI).y() + 1.0).abs() < 1e-7);

    // normalized
    assert_eq!(QgsVector::new(0.0, 2.0).normalized().x(), 0.0);
    assert_eq!(QgsVector::new(0.0, 2.0).normalized().y(), 1.0);
    assert_eq!(QgsVector::new(2.0, 0.0).normalized().x(), 1.0);
    assert_eq!(QgsVector::new(2.0, 0.0).normalized().y(), 0.0);

    // operator +, -
    let mut v1 = QgsVector::new(1.0, 3.0);
    let v2 = QgsVector::new(2.0, 5.0);
    let mut v3 = v1 + v2;
    assert_eq!(v3.x(), 3.0);
    assert_eq!(v3.y(), 8.0);
    v3 = v1 - v2;
    assert_eq!(v3.x(), -1.0);
    assert_eq!(v3.y(), -2.0);
    // operator +=, -=
    v1 += v2;
    assert_eq!(v1.x(), 3.0);
    assert_eq!(v1.y(), 8.0);
    v1 -= v2;
    assert_eq!(v1.x(), 1.0);
    assert_eq!(v1.y(), 3.0);

    // 2d cross product
    assert_eq!(
        QgsVector::new(1.0, 3.0).crossProduct(QgsVector::new(6.0, 9.0)),
        -9.0
    );
}

#[test]
fn pointxy_is_empty() {
    let mut point_empty = QgsPointXY::default();
    assert!(point_empty.isEmpty());
    assert_eq!(point_empty.x(), 0.0);
    assert_eq!(point_empty.y(), 0.0);
    point_empty.setX(7.0);
    assert!(!point_empty.isEmpty());
    assert_eq!(point_empty.x(), 7.0);
    assert_eq!(point_empty.y(), 0.0);
    point_empty = QgsPointXY::default();
    assert!(point_empty.isEmpty());
    assert_eq!(point_empty.x(), 0.0);
    assert_eq!(point_empty.y(), 0.0);
    point_empty.setY(4.0);
    assert!(!point_empty.isEmpty());
    assert_eq!(point_empty.x(), 0.0);
    assert_eq!(point_empty.y(), 4.0);

    assert!(QgsPointXY::from_qgs_point(&QgsPoint::new()).isEmpty());
    // C++: `QgsPointXY( QPoint() )` / `QgsPointXY( QPointF() )` — Qt-typed,
    // they "can't" be empty; a coordinate-constructed point has the same
    // guarantee.
    assert!(!QgsPointXY::new(0.0, 0.0).isEmpty());
}
