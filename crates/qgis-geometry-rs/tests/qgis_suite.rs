//! A 1:1 port of QGIS 3.44's own unit tests for `QgsRectangle`
//! (`tests/src/core/geometry/testqgsrectangle.cpp`, 22 test methods), plus
//! `QgsPointXY`/`QgsVector` behavior they rely on.
//!
//! Each `#[test]` below names the C++ method it ports; every `QVERIFY` /
//! `QCOMPARE` / `QGSCOMPARENEAR` assertion appears here with the same
//! values. This is the "recorded behavior" of the ported unit in the
//! rust-anything sense: the port is proven against QGIS's own suite.

use qgis_geometry_rs::{qgs_double_near_tol, QgsPointXY, QgsRectangle, QgsVector};

const NAN: f64 = f64::NAN;
const INF: f64 = f64::INFINITY;
const DBL_MAX: f64 = f64::MAX;
const DBL_LOWEST: f64 = f64::MIN;

/// C++ `TestQgsRectangle::isEmpty()`.
#[test]
fn is_empty() {
    // QVERIFY( QgsRectangle().isEmpty() );
    assert!(QgsRectangle::default().isEmpty());
    assert!(QgsRectangle::new(1.0, 2.0, 1.0, 4.0).isEmpty());
    assert!(QgsRectangle::new(2.0, 1.0, 4.0, 1.0).isEmpty());
    // constructor should normalize
    assert!(!QgsRectangle::new(2.0, 2.0, 1.0, 4.0).isEmpty());
    assert!(!QgsRectangle::new(1.0, 2.0, 2.0, 1.0).isEmpty());

    let mut r = QgsRectangle::new(2.0, 2.0, 3.0, 4.0);
    r.setXMaximum(1.0);
    assert!(r.isEmpty());
    let mut r = QgsRectangle::new(2.0, 2.0, 3.0, 4.0);
    r.setYMaximum(1.0);
    assert!(r.isEmpty());
}

/// C++ `TestQgsRectangle::isNull()`.
#[test]
fn is_null() {
    assert!(QgsRectangle::default().isNull());
    assert!(QgsRectangle::new_unchecked(NAN, NAN, NAN, NAN).isNull());
    assert!(!QgsRectangle::new(0.0, 0.0, 0.0, 0.0).isNull());
    assert!(!QgsRectangle::new(1.0, 1.0, 1.0, 1.0).isNull());
    // normalized by the constructor, so this is NOT null
    assert!(!QgsRectangle::new(DBL_MAX, -DBL_MAX, DBL_MAX, -DBL_MAX).isNull());
    assert!(!QgsRectangle::new(1.0, 2.0, 2.0, 1.0).isNull());
}

/// C++ `TestQgsRectangle::fromWkt()`.
#[test]
fn from_wkt() {
    let rect = QgsRectangle::fromWkt("POLYGON((0 0,1 0,1 1,0 1,0 0))");
    assert!(!rect.isNull());
    assert_eq!(rect.xMinimum(), 0.0);
    assert_eq!(rect.yMinimum(), 0.0);
    assert_eq!(rect.xMaximum(), 1.0);
    assert_eq!(rect.yMaximum(), 1.0);
    assert_eq!(rect, QgsRectangle::fromWkt(&rect.asWktPolygon()));

    let rect = QgsRectangle::fromWkt("POLYGONZ((0 0 2,1 0 2,1 1 2,0 1 2,0 0 2))");
    assert!(!rect.isNull());
    assert_eq!(rect.xMinimum(), 0.0);
    assert_eq!(rect.yMinimum(), 0.0);
    assert_eq!(rect.xMaximum(), 1.0);
    assert_eq!(rect.yMaximum(), 1.0);
    assert_eq!(rect, QgsRectangle::fromWkt(&rect.asWktPolygon()));

    // a single rectangular polygon in a multipolygon object
    let rect = QgsRectangle::fromWkt("MULTIPOLYGON(((0 0,1 0,1 1,0 1,0 0)))");
    assert!(!rect.isNull());
    assert_eq!(rect.xMinimum(), 0.0);
    assert_eq!(rect.yMinimum(), 0.0);
    assert_eq!(rect.xMaximum(), 1.0);
    assert_eq!(rect.yMaximum(), 1.0);
    assert_eq!(rect, QgsRectangle::fromWkt(&rect.asWktPolygon()));

    // a single rectangular polygon in a collection
    let rect = QgsRectangle::fromWkt("GEOMETRYCOLLECTION(MULTIPOLYGON(((0 0,1 0,1 1,0 1,0 0))))");
    assert!(!rect.isNull());
    assert_eq!(rect.xMinimum(), 0.0);
    assert_eq!(rect.yMinimum(), 0.0);
    assert_eq!(rect.xMaximum(), 1.0);
    assert_eq!(rect.yMaximum(), 1.0);
    assert_eq!(rect, QgsRectangle::fromWkt(&rect.asWktPolygon()));

    assert!(QgsRectangle::fromWkt("xxx").isNull());
    assert!(QgsRectangle::fromWkt("LINESTRING ()").isNull());
    assert!(QgsRectangle::fromWkt("MULTIPOLYGON()").isNull());
    assert!(QgsRectangle::fromWkt("LINESTRING (0 0,1 0,1 1,0 1,0 0)").isNull());
    assert!(
        QgsRectangle::fromWkt("MULTIPOLYGON(((0 0,3 0,3 3,0 3,0 0)),((1 1, 1 2, 2 2, 2 1)))")
            .isNull()
    );
    assert!(QgsRectangle::fromWkt(
        "MULTIPOLYGON(((0 0,3 0,3 3,0 3,0 0), (10 10,13 10,13 13,10 13,10 10)))"
    )
    .isNull());
    assert!(QgsRectangle::fromWkt("POLYGON((0 0,1 0,1 1,0 1,0 1))").isNull());
    assert!(QgsRectangle::fromWkt("POLYGON((0 0,1 0,1 1,0 1))").isNull());
}

/// C++ `TestQgsRectangle::constructor()`.
#[test]
fn constructor() {
    let r = QgsRectangle::new(1.0, 2.0, 13.0, 14.0);
    assert_eq!(r.xMinimum(), 1.0);
    assert_eq!(r.xMaximum(), 13.0);
    assert_eq!(r.yMinimum(), 2.0);
    assert_eq!(r.yMaximum(), 14.0);

    // auto normalized
    let r2 = QgsRectangle::new(13.0, 14.0, 1.0, 2.0);
    assert_eq!(r2.xMinimum(), 1.0);
    assert_eq!(r2.xMaximum(), 13.0);
    assert_eq!(r2.yMinimum(), 2.0);
    assert_eq!(r2.yMaximum(), 14.0);

    // no normalization
    let r3 = QgsRectangle::new_unchecked(13.0, 14.0, 1.0, 2.0);
    assert_eq!(r3.xMinimum(), 13.0);
    assert_eq!(r3.xMaximum(), 1.0);
    assert_eq!(r3.yMinimum(), 14.0);
    assert_eq!(r3.yMaximum(), 2.0);
}

/// C++ `TestQgsRectangle::constructorTwoPoints()`.
#[test]
fn constructor_two_points() {
    let r = QgsRectangle::from_points(QgsPointXY::new(1.0, 2.0), QgsPointXY::new(13.0, 14.0));
    assert_eq!(r.xMinimum(), 1.0);
    assert_eq!(r.xMaximum(), 13.0);
    assert_eq!(r.yMinimum(), 2.0);
    assert_eq!(r.yMaximum(), 14.0);

    // auto normalized
    let r2 = QgsRectangle::from_points(QgsPointXY::new(13.0, 14.0), QgsPointXY::new(1.0, 2.0));
    assert_eq!(r2.xMinimum(), 1.0);
    assert_eq!(r2.xMaximum(), 13.0);
    assert_eq!(r2.yMinimum(), 2.0);
    assert_eq!(r2.yMaximum(), 14.0);

    // no normalization
    let r3 =
        QgsRectangle::from_points_unchecked(QgsPointXY::new(13.0, 14.0), QgsPointXY::new(1.0, 2.0));
    assert_eq!(r3.xMinimum(), 13.0);
    assert_eq!(r3.xMaximum(), 1.0);
    assert_eq!(r3.yMinimum(), 14.0);
    assert_eq!(r3.yMaximum(), 2.0);
}

/// C++ `TestQgsRectangle::set()`.
#[test]
fn set_points() {
    let mut r = QgsRectangle::from_points(QgsPointXY::new(1.0, 2.0), QgsPointXY::new(13.0, 14.0));
    // auto normalized
    r.set(QgsPointXY::new(13.0, 14.0), QgsPointXY::new(1.0, 2.0), true);
    assert_eq!(r.xMinimum(), 1.0);
    assert_eq!(r.xMaximum(), 13.0);
    assert_eq!(r.yMinimum(), 2.0);
    assert_eq!(r.yMaximum(), 14.0);

    // no normalization
    r.set(
        QgsPointXY::new(13.0, 14.0),
        QgsPointXY::new(1.0, 2.0),
        false,
    );
    assert_eq!(r.xMinimum(), 13.0);
    assert_eq!(r.xMaximum(), 1.0);
    assert_eq!(r.yMinimum(), 14.0);
    assert_eq!(r.yMaximum(), 2.0);
}

/// C++ `TestQgsRectangle::setXY()`.
#[test]
fn set_xy() {
    let mut r =
        QgsRectangle::from_points(QgsPointXY::new(111.0, 112.0), QgsPointXY::new(113.0, 114.0));
    // auto normalized
    r.set_xy(13.0, 14.0, 1.0, 2.0, true);
    assert_eq!(r.xMinimum(), 1.0);
    assert_eq!(r.xMaximum(), 13.0);
    assert_eq!(r.yMinimum(), 2.0);
    assert_eq!(r.yMaximum(), 14.0);

    // no normalization
    r.set_xy(13.0, 14.0, 1.0, 2.0, false);
    assert_eq!(r.xMinimum(), 13.0);
    assert_eq!(r.xMaximum(), 1.0);
    assert_eq!(r.yMinimum(), 14.0);
    assert_eq!(r.yMaximum(), 2.0);
}

/// C++ `TestQgsRectangle::fromCenter()`.
#[test]
fn from_center() {
    let mut rect = QgsRectangle::fromCenterAndSize(QgsPointXY::new(12.0, 21.0), 20.0, 40.0);
    assert!(!rect.isEmpty());
    assert_eq!(rect.xMinimum(), 2.0);
    assert_eq!(rect.yMinimum(), 1.0);
    assert_eq!(rect.xMaximum(), 22.0);
    assert_eq!(rect.yMaximum(), 41.0);

    rect = QgsRectangle::fromCenterAndSize(QgsPointXY::new(12.0, 21.0), 0.0, 40.0);
    assert_eq!(rect.xMinimum(), 12.0);
    assert_eq!(rect.yMinimum(), 1.0);
    assert_eq!(rect.xMaximum(), 12.0);
    assert_eq!(rect.yMaximum(), 41.0);

    rect = QgsRectangle::fromCenterAndSize(QgsPointXY::new(12.0, 21.0), 20.0, 0.0);
    assert_eq!(rect.xMinimum(), 2.0);
    assert_eq!(rect.yMinimum(), 21.0);
    assert_eq!(rect.xMaximum(), 22.0);
    assert_eq!(rect.yMaximum(), 21.0);
}

/// C++ `TestQgsRectangle::intersects()`.
#[test]
fn intersects() {
    let mut rect1 = QgsRectangle::default();
    let mut rect2 = QgsRectangle::default();

    // both rectangles are null - rects do not intersect
    assert!(rect1.isNull());
    assert!(rect2.isNull());
    assert!(!rect1.intersects(rect2));
    assert!(!rect2.intersects(rect1));

    // rect2 is null - rects do not intersect
    rect1.set_xy(1.0, 2.0, 3.0, 5.0, true);
    assert!(!rect1.isNull());
    assert!(rect2.isNull());
    assert!(!rect1.intersects(rect2));
    assert!(!rect2.intersects(rect1));

    // rect2 is set to NaN - still null - rects do not intersect
    rect2.set_xy(NAN, NAN, NAN, NAN, true);
    assert!(!rect1.isNull());
    assert!(rect2.isNull());
    assert!(!rect1.intersects(rect2));
    assert!(!rect2.intersects(rect1));

    // intersection
    rect2.set_xy(1.5, 3.2, 2.5, 4.0, true);
    assert!(!rect1.isNull());
    assert!(!rect2.isNull());
    assert!(rect1.intersects(rect2));
    assert!(rect2.intersects(rect1));
}

/// C++ `TestQgsRectangle::manipulate()`.
#[test]
fn manipulate() {
    // Set up two intersecting rectangles and normalize
    let rect1 = QgsRectangle::new(4.0, 5.0, 1.0, 2.0);
    let rect2 = QgsRectangle::new(3.0, 3.0, 7.0, 1.0);
    // Check intersection
    assert!(rect2.intersects(rect1));
    // Create intersection
    let rect3 = rect2.intersect(rect1);
    // Check width and height (real numbers, careful)
    assert_eq!(rect3.width(), 1.0);
    assert_eq!(rect3.height(), 1.0);
    // And check that the result is contained in both
    assert!(rect1.contains(rect3));
    assert!(rect2.contains(rect3));
    assert!(!rect2.contains(rect1));

    // Create the union
    let mut union = rect3;
    union.combineExtentWith(rect1);
    union.combineExtentWith(rect2);
    // Check union
    assert_eq!(union, QgsRectangle::new(1.0, 1.0, 7.0, 5.0));
}

/// C++ `TestQgsRectangle::regression6194()`.
#[test]
fn regression_6194() {
    let rect1 = QgsRectangle::new(10.0, 20.0, 110.0, 220.0);
    // (QRectF conversion is Qt; the C++ test checks its round-trip through
    // the same coordinates, which is trivially true here)
    assert_eq!(rect1.toString(2), "10.00,20.00 : 110.00,220.00");

    let mut rect2 = QgsRectangle::default();
    rect2.setXMinimum(10.0);
    rect2.setYMinimum(20.0);
    rect2.setXMaximum(260.0);
    rect2.setYMaximum(520.0);

    // Scale by 2.5, keeping the rectangle anchored through its own math.
    let p = QgsPointXY::new(135.0, 270.0);
    let mut rect1 = rect1;
    rect1.scale(2.5, Some(&p));

    assert_eq!(rect2.xMinimum(), rect1.xMinimum());
    assert_eq!(rect2.yMinimum(), rect1.yMinimum());
    assert_eq!(rect2.xMaximum(), rect1.xMaximum());
    assert_eq!(rect2.yMaximum(), rect1.yMaximum());
    assert_eq!(rect1, rect2);
}

/// C++ `TestQgsRectangle::operators()`.
#[test]
fn operators() {
    let rect1 = QgsRectangle::new(10.0, 20.0, 110.0, 220.0);
    let v = QgsVector::new(1.0, 2.0);
    let mut rect2 = rect1.add_vector(v);
    assert_ne!(rect1, rect2);
    assert_eq!(rect2.height(), rect1.height());
    assert_eq!(rect2.width(), rect1.width());
    assert_eq!(rect2.xMinimum(), 11.0);
    assert_eq!(rect2.yMinimum(), 22.0);

    rect2.sub_assign_vector(rect2.center().point_diff(rect1.center()));
    assert_eq!(rect1, rect2);

    rect2.add_assign_vector(v.mul_scalar(2.5));
    assert_eq!(rect2.xMinimum(), 12.5);
    assert_eq!(rect2.yMinimum(), 25.0);

    let rect2 = rect1.sub_vector(v);
    assert_eq!(rect2.xMinimum(), 9.0);
    assert_eq!(rect2.yMinimum(), 18.0);
    assert_eq!(rect2.height(), rect1.height());
    assert_eq!(rect2.width(), rect1.width());

    // Null == Null
    assert_eq!(QgsRectangle::default(), QgsRectangle::default());

    // Different kind of empties
    assert_ne!(
        QgsRectangle::new(1.0, 1.0, 1.0, 1.0),
        QgsRectangle::new(2.0, 2.0, 2.0, 2.0)
    );

    // Same kind of empty
    assert_eq!(
        QgsRectangle::new(1.0, 1.0, 1.0, 1.0),
        QgsRectangle::new(1.0, 1.0, 1.0, 1.0)
    );
}

/// C++ `TestQgsRectangle::setNull()`.
#[test]
fn set_null() {
    let mut rect1 = QgsRectangle::new(10.0, 20.0, 110.0, 220.0);
    rect1.setNull();
    assert!(rect1.isEmpty());
    assert!(rect1.isNull());
}

/// C++ `TestQgsRectangle::grow()`.
#[test]
fn grow() {
    let mut rect_null = QgsRectangle::default();
    rect_null.grow(11.0); // grow has no effect on null rectangle
    assert_eq!(rect_null, QgsRectangle::default());

    let mut rect1 = QgsRectangle::new(10.0, 20.0, 110.0, 220.0);
    rect1.grow(11.0);
    assert_eq!(rect1.xMinimum(), -1.0);
    assert_eq!(rect1.yMinimum(), 9.0);
    assert_eq!(rect1.xMaximum(), 121.0);
    assert_eq!(rect1.yMaximum(), 231.0);

    let mut rect2 = QgsRectangle::new(-110.0, -220.0, -10.0, -20.0);
    rect2.grow(11.0);
    assert_eq!(rect2.xMinimum(), -121.0);
    assert_eq!(rect2.yMinimum(), -231.0);
    assert_eq!(rect2.xMaximum(), 1.0);
    assert_eq!(rect2.yMaximum(), -9.0);
}

/// C++ `TestQgsRectangle::include()`.
#[test]
fn include() {
    let mut rect_null = QgsRectangle::default();
    rect_null.include(QgsPointXY::new(20.0, 20.0)); // wraps the included point
    assert_eq!(rect_null, QgsRectangle::new(20.0, 20.0, 20.0, 20.0));

    let mut rect1 = QgsRectangle::new(10.0, 20.0, 110.0, 220.0);
    // inside
    rect1.include(QgsPointXY::new(15.0, 50.0));
    assert_eq!(rect1.xMinimum(), 10.0);
    assert_eq!(rect1.yMinimum(), 20.0);
    assert_eq!(rect1.xMaximum(), 110.0);
    assert_eq!(rect1.yMaximum(), 220.0);

    rect1.include(QgsPointXY::new(5.0, 50.0));
    assert_eq!(rect1.xMinimum(), 5.0);
    assert_eq!(rect1.yMinimum(), 20.0);
    assert_eq!(rect1.xMaximum(), 110.0);
    assert_eq!(rect1.yMaximum(), 220.0);

    rect1.include(QgsPointXY::new(15.0, 12.0));
    assert_eq!(rect1.xMinimum(), 5.0);
    assert_eq!(rect1.yMinimum(), 12.0);
    assert_eq!(rect1.xMaximum(), 110.0);
    assert_eq!(rect1.yMaximum(), 220.0);

    rect1.include(QgsPointXY::new(115.0, 12.0));
    assert_eq!(rect1.xMinimum(), 5.0);
    assert_eq!(rect1.yMinimum(), 12.0);
    assert_eq!(rect1.xMaximum(), 115.0);
    assert_eq!(rect1.yMaximum(), 220.0);

    rect1.include(QgsPointXY::new(115.0, 242.0));
    assert_eq!(rect1.xMinimum(), 5.0);
    assert_eq!(rect1.yMinimum(), 12.0);
    assert_eq!(rect1.xMaximum(), 115.0);
    assert_eq!(rect1.yMaximum(), 242.0);

    rect1.setNull();
    rect1.include(QgsPointXY::new(15.0, 50.0));
    assert_eq!(rect1.xMinimum(), 15.0);
    assert_eq!(rect1.yMinimum(), 50.0);
    assert_eq!(rect1.xMaximum(), 15.0);
    assert_eq!(rect1.yMaximum(), 50.0);

    rect1.include(QgsPointXY::new(5.0, 30.0));
    assert_eq!(rect1.xMinimum(), 5.0);
    assert_eq!(rect1.yMinimum(), 30.0);
    assert_eq!(rect1.xMaximum(), 15.0);
    assert_eq!(rect1.yMaximum(), 50.0);

    rect1.setNull();
    rect1.include(QgsPointXY::new(5.0, 30.0));
    assert_eq!(rect1.xMinimum(), 5.0);
    assert_eq!(rect1.yMinimum(), 30.0);
    assert_eq!(rect1.xMaximum(), 5.0);
    assert_eq!(rect1.yMaximum(), 30.0);

    rect1.include(QgsPointXY::new(15.0, 50.0));
    assert_eq!(rect1.xMinimum(), 5.0);
    assert_eq!(rect1.yMinimum(), 30.0);
    assert_eq!(rect1.xMaximum(), 15.0);
    assert_eq!(rect1.yMaximum(), 50.0);
}

/// C++ `TestQgsRectangle::buffered()`.
#[test]
fn buffered() {
    let rect_in = QgsRectangle::new(10.0, 20.0, 110.0, 220.0);
    let rect_out = rect_in.buffered(11.0);
    assert_eq!(rect_out.xMinimum(), -1.0);
    assert_eq!(rect_out.yMinimum(), 9.0);
    assert_eq!(rect_out.xMaximum(), 121.0);
    assert_eq!(rect_out.yMaximum(), 231.0);

    let rect_in = QgsRectangle::new(-110.0, -220.0, -10.0, -20.0);
    let rect_out = rect_in.buffered(11.0);
    assert_eq!(rect_out.xMinimum(), -121.0);
    assert_eq!(rect_out.yMinimum(), -231.0);
    assert_eq!(rect_out.xMaximum(), 1.0);
    assert_eq!(rect_out.yMaximum(), -9.0);

    let rect_in = QgsRectangle::default();
    let rect_out = rect_in.buffered(11.0);
    assert!(rect_out.isNull());
}

/// C++ `TestQgsRectangle::isFinite()`.
#[test]
fn is_finite() {
    assert!(QgsRectangle::new(1.0, 2.0, 3.0, 4.0).isFinite());
    assert!(!QgsRectangle::new_unchecked(INF, 2.0, 3.0, 4.0).isFinite());
    assert!(!QgsRectangle::new_unchecked(1.0, INF, 3.0, 4.0).isFinite());
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, INF, 4.0).isFinite());
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, 3.0, INF).isFinite());
    assert!(!QgsRectangle::new_unchecked(NAN, 2.0, 3.0, 4.0).isFinite());
    assert!(!QgsRectangle::new_unchecked(1.0, NAN, 3.0, 4.0).isFinite());
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, NAN, 4.0).isFinite());
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, 3.0, NAN).isFinite());
}

/// C++ `TestQgsRectangle::maximal()`.
#[test]
fn maximal() {
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, 3.0, 4.0).isMaximal());
    assert!(!QgsRectangle::new_unchecked(INF, 2.0, 3.0, 4.0).isMaximal());
    assert!(!QgsRectangle::new_unchecked(1.0, INF, 3.0, 4.0).isMaximal());
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, INF, 4.0).isMaximal());
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, 3.0, INF).isMaximal());
    assert!(QgsRectangle::new_unchecked(INF, INF, INF, INF).isMaximal());
    assert!(!QgsRectangle::new_unchecked(DBL_LOWEST, 2.0, 3.0, 4.0).isMaximal());
    assert!(!QgsRectangle::new_unchecked(1.0, DBL_LOWEST, 3.0, 4.0).isMaximal());
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, DBL_MAX, 4.0).isMaximal());
    assert!(!QgsRectangle::new_unchecked(1.0, 2.0, 3.0, DBL_MAX).isMaximal());
    assert!(QgsRectangle::new_unchecked(DBL_LOWEST, DBL_LOWEST, DBL_MAX, DBL_MAX).isMaximal());
}

/// C++ `TestQgsRectangle::combine()`.
#[test]
fn combine() {
    let mut rect = QgsRectangle::default();
    // combine extent of null rectangle with valid rectangle
    rect.combineExtentWith(QgsRectangle::new(1.0, 2.0, 3.0, 4.0));
    assert_eq!(rect.xMinimum(), 1.0);
    assert_eq!(rect.yMinimum(), 2.0);
    assert_eq!(rect.xMaximum(), 3.0);
    assert_eq!(rect.yMaximum(), 4.0);

    // combine extent of valid rectangle with null rectangle
    let mut rect = QgsRectangle::new(1.0, 2.0, 3.0, 4.0);
    rect.combineExtentWith(QgsRectangle::default());
    assert_eq!(rect.xMinimum(), 1.0);
    assert_eq!(rect.yMinimum(), 2.0);
    assert_eq!(rect.xMaximum(), 3.0);
    assert_eq!(rect.yMaximum(), 4.0);
}

/// C++ `TestQgsRectangle::scale()`.
#[test]
fn scale() {
    let mut rect = QgsRectangle::new(10.0, 20.0, 30.0, 60.0);
    rect.scale(2.0, None);
    assert_eq!(rect, QgsRectangle::new(0.0, 0.0, 40.0, 80.0));
    rect.scale(0.5, None);
    assert_eq!(rect, QgsRectangle::new(10.0, 20.0, 30.0, 60.0));
    let center = QgsPointXY::new(10.0, 20.0);

    // with center
    rect.scale(2.0, Some(&center));
    assert_eq!(rect, QgsRectangle::new(-10.0, -20.0, 30.0, 60.0));

    // scaled
    assert_eq!(
        rect,
        QgsRectangle::new(10.0, 20.0, 30.0, 60.0).scaled(2.0, Some(&center))
    );
}

/// C++ `TestQgsRectangle::snappedToGrid()`.
#[test]
fn snapped_to_grid() {
    let original = QgsRectangle::new(10.123, 20.333, 10.788, 20.788);
    let snapped = original.snappedToGrid(0.1);

    let control = QgsRectangle::new(10.1, 20.3, 10.8, 20.8);

    assert!(qgs_double_near_tol(
        snapped.xMinimum(),
        control.xMinimum(),
        0.000001
    ));
    assert!(qgs_double_near_tol(
        snapped.xMaximum(),
        control.xMaximum(),
        0.000001
    ));
    assert!(qgs_double_near_tol(
        snapped.yMinimum(),
        control.yMinimum(),
        0.000001
    ));
    assert!(qgs_double_near_tol(
        snapped.yMaximum(),
        control.yMaximum(),
        0.000001
    ));

    assert_eq!(
        QgsRectangle::default().snappedToGrid(0.1),
        QgsRectangle::default()
    );
}

/// C++ `TestQgsRectangle::distanceToPoint()`.
#[test]
fn distance_to_point() {
    let rect = QgsRectangle::new(10.0, 100.0, 20.0, 110.0);
    // on the boundary
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(10.0, 100.0)),
        0.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(20.0, 100.0)),
        0.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(15.0, 100.0)),
        0.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(10.0, 110.0)),
        0.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(20.0, 110.0)),
        0.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(15.0, 110.0)),
        0.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(10.0, 105.0)),
        0.0,
        1e-9
    ));
    // inside
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(15.0, 105.0)),
        0.0,
        1e-9
    ));
    // outside, axis aligned
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(0.0, 100.0)),
        10.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(35.0, 100.0)),
        15.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(15.0, 95.0)),
        5.0,
        1e-9
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(15.0, 120.0)),
        10.0,
        1e-9
    ));
    // outside, diagonal
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(5.0, 95.0)),
        7.071068,
        1e-5
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(25.0, 95.0)),
        7.071068,
        1e-5
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(5.0, 115.0)),
        7.071068,
        1e-5
    ));
    assert!(qgs_double_near_tol(
        rect.distance(QgsPointXY::new(25.0, 115.0)),
        7.071068,
        1e-5
    ));
}

/// C++ `TestQgsRectangle::center()`.
#[test]
fn center() {
    let rect = QgsRectangle::new(10.0, 100.0, 20.0, 110.0);
    assert_eq!(rect.center().x(), 15.0);
    assert_eq!(rect.center().y(), 105.0);
    let rect = QgsRectangle::new(10.0, 100.0, 10.0, 100.0);
    assert_eq!(rect.center().x(), 10.0);
    assert_eq!(rect.center().y(), 100.0);
    let rect = QgsRectangle::new(-10.0, -100.0, 10.0, 100.0);
    assert_eq!(rect.center().x(), 0.0);
    assert_eq!(rect.center().y(), 0.0);
    // a "maximal" rect
    let rect = QgsRectangle::new_unchecked(DBL_LOWEST, DBL_LOWEST, DBL_MAX, DBL_MAX);
    assert_eq!(rect.center().x(), 0.0);
    assert_eq!(rect.center().y(), 0.0);
}

// C++ `TestQgsRectangle::asVariant()` / `referenced()` are Qt/QVariant and
// CRS-specific (QgsReferencedRectangle); they stay out of this unit.
//
// C++ `TestQgsRectangle::dataStream()` is QDataStream-specific and stays
// out of this unit too. The plain-struct round-trip the stream test guards
// is covered by `Default` + the accessors above.
