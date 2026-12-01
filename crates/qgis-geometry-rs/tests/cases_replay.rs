//! Replays `cases.jsonl` against the port — the rust-anything `diff` step
//! applied to this unit. Every line is a recorded case
//! `{"op", "args", "expected"(, "tolerance")}` drawn from QGIS 3.44's own
//! test suite (`tests/src/core/geometry/testqgsrectangle.cpp`,
//! `tests/src/core/geometry/testqgspoint.cpp`,
//! `tests/src/core/geometry/testqgspointxy.cpp`); the replay
//! must match all of them.
//!
//! A small JSON-subset parser is included so the crate stays std-only.

use qgis_geometry_rs::{
    qgs_double_near_tol, QgsPoint, QgsPointXY, QgsRectangle, QgsVector, WkbType,
};

#[derive(Debug, Clone)]
enum Val {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Val>),
    Obj(Vec<(String, Val)>),
}

impl Val {
    fn get(&self, key: &str) -> Option<&Val> {
        match self {
            Val::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

struct Parser<'a> {
    chars: &'a [char],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            chars: s.chars().collect::<Vec<char>>().leak(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_value(&mut self) -> Option<Val> {
        self.skip_ws();
        let c = self.peek()?;
        match c {
            'n' => self.parse_lit("null", Val::Null),
            't' => self.parse_lit("true", Val::Bool(true)),
            'f' => self.parse_lit("false", Val::Bool(false)),
            '"' => self.parse_string(),
            '[' => self.parse_arr(),
            '{' => self.parse_obj(),
            _ => self.parse_num(),
        }
    }

    fn parse_lit(&mut self, lit: &str, v: Val) -> Option<Val> {
        if self.chars[self.pos..].starts_with(lit.chars().collect::<Vec<char>>().as_slice()) {
            self.pos += lit.len();
            Some(v)
        } else {
            None
        }
    }

    fn parse_string(&mut self) -> Option<Val> {
        if !self.expect('"') {
            return None;
        }
        let mut s = String::new();
        loop {
            let c = self.peek()?;
            match c {
                '"' => {
                    self.pos += 1;
                    break;
                }
                '\\' => {
                    self.pos += 1;
                    match self.peek()? {
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        other => s.push(other),
                    }
                    self.pos += 1;
                }
                c => {
                    s.push(c);
                    self.pos += 1;
                }
            }
        }
        Some(Val::Str(s))
    }

    fn parse_arr(&mut self) -> Option<Val> {
        if !self.expect('[') {
            return None;
        }
        let mut items = Vec::new();
        self.skip_ws();
        if self.expect(']') {
            return Some(Val::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            if self.expect(']') {
                break;
            }
            if !self.expect(',') {
                return None;
            }
        }
        Some(Val::Arr(items))
    }

    fn parse_obj(&mut self) -> Option<Val> {
        if !self.expect('{') {
            return None;
        }
        let mut pairs = Vec::new();
        self.skip_ws();
        if self.expect('}') {
            return Some(Val::Obj(pairs));
        }
        loop {
            self.skip_ws();
            let key = match self.parse_value()? {
                Val::Str(k) => k,
                _ => return None,
            };
            self.skip_ws();
            if !self.expect(':') {
                return None;
            }
            let v = self.parse_value()?;
            pairs.push((key, v));
            self.skip_ws();
            if self.expect('}') {
                break;
            }
            if !self.expect(',') {
                return None;
            }
        }
        Some(Val::Obj(pairs))
    }

    fn parse_num(&mut self) -> Option<Val> {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
        {
            self.pos += 1;
        }
        if self.pos == start {
            return None;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().ok().map(Val::Num)
    }
}

fn parse_line(line: &str) -> Option<Val> {
    if line.trim().is_empty() {
        return None;
    }
    let mut p = Parser::new(line);
    let v = p.parse_value()?;
    p.skip_ws();
    if p.pos != p.chars.len() {
        return None;
    }
    Some(v)
}

/// A coordinate array: numbers plus the strings "inf", "-inf", "max",
/// "lowest", "nan"; `null` is the default (null) rectangle.
fn rect_from(v: Option<&Val>) -> Option<QgsRectangle> {
    match v {
        None | Some(Val::Null) => return Some(QgsRectangle::default()),
        Some(Val::Arr(_)) => {}
        Some(_) => return None,
    }
    let Some(Val::Arr(items)) = v else {
        return None;
    };
    if items.len() != 4 {
        return None;
    }
    let coords: Vec<f64> = items.iter().map(coord).collect::<Option<_>>()?;
    Some(QgsRectangle::new(
        coords[0], coords[1], coords[2], coords[3],
    ))
}

fn coord(v: &Val) -> Option<f64> {
    match v {
        Val::Num(n) => Some(*n),
        Val::Str(s) => match s.as_str() {
            "inf" => Some(f64::INFINITY),
            "-inf" => Some(f64::NEG_INFINITY),
            "max" => Some(f64::MAX),
            "lowest" => Some(f64::MIN),
            "nan" => Some(f64::NAN),
            _ => None,
        },
        _ => None,
    }
}

fn point_from(v: &Val) -> Option<QgsPointXY> {
    let Val::Arr(items) = v else {
        return None;
    };
    if items.len() != 2 {
        return None;
    }
    let x = coord(&items[0])?;
    let y = coord(&items[1])?;
    Some(QgsPointXY::new(x, y))
}

fn vec_from(v: &Val) -> Option<QgsVector> {
    point_from(v).map(|p| QgsVector::new(p.x(), p.y()))
}

/// Maps a JSON type name to a `WkbType` code (the Point family only).
fn wkb_type_from(v: &Val) -> Option<WkbType> {
    let Val::Str(s) = v else {
        return None;
    };
    Some(match s.as_str() {
        "Unknown" => WkbType::UNKNOWN,
        "Point" => WkbType::POINT,
        "PointZ" => WkbType::POINT_Z,
        "PointM" => WkbType::POINT_M,
        "PointZM" => WkbType::POINT_ZM,
        "Point25D" => WkbType::POINT_25D,
        "Polygon" => WkbType::POLYGON,
        _ => return None,
    })
}

/// A `QgsPoint` case argument: `[x, y, z, m, type]`. `z`/`m` accept numbers,
/// `"nan"`, or `null` (NaN); `type` is a name or `null` (auto-inferred).
fn point_from4(v: &Val) -> Option<QgsPoint> {
    let Val::Arr(items) = v else {
        return None;
    };
    if items.len() != 5 {
        return None;
    }
    let x = coord(&items[0])?;
    let y = coord(&items[1])?;
    let z = match &items[2] {
        Val::Null => f64::NAN,
        _ => coord(&items[2])?,
    };
    let m = match &items[3] {
        Val::Null => f64::NAN,
        _ => coord(&items[3])?,
    };
    let t = match &items[4] {
        Val::Null => WkbType::UNKNOWN,
        _ => wkb_type_from(&items[4])?,
    };
    Some(QgsPoint::coords(x, y, z, m, t))
}

/// Compares a `QgsPoint` against a 5-element expected `[x, y, z, m, type]`.
fn check_point_at(actual: QgsPoint, e: &[Val], tol: f64) -> Result<String, String> {
    if e.len() != 5 {
        return Err("expected a 5-element point array".to_string());
    }
    let coords = [actual.x(), actual.y(), actual.z(), actual.m()];
    for i in 0..4 {
        let ev = match &e[i] {
            Val::Null => f64::NAN,
            _ => coord(&e[i]).unwrap(),
        };
        if ev.is_nan() {
            if !coords[i].is_nan() {
                return Err(format!("coord {i}: expected NaN, got {}", coords[i]));
            }
        } else if !qgs_double_near_tol(coords[i], ev, tol) {
            return Err(format!(
                "coord {i}: expected {ev}, got {} (tol {tol})",
                coords[i]
            ));
        }
    }
    let et = wkb_type_from(&e[4]).unwrap();
    if actual.wkbType() != et {
        return Err(format!(
            "type: expected {}, got {}",
            et.raw(),
            actual.wkbType().raw()
        ));
    }
    Ok("ok".to_string())
}

/// Unwraps an `expected` value that must be a point array.
fn args_expect_point(e: &Option<Val>) -> Result<&[Val], String> {
    match e {
        Some(Val::Arr(items)) => Ok(items),
        _ => Err("expected a point array".to_string()),
    }
}

/// An `ok` + point result: `[ok, x, y, z, m, type]`.
fn check_point_result(
    ok: bool,
    p: QgsPoint,
    expected: &Option<Val>,
    tol: f64,
) -> Result<String, String> {
    let Val::Arr(e) = expected.as_ref().ok_or("missing expected")? else {
        return Err("expected a [ok, x, y, z, m, type] array".to_string());
    };
    if e.len() != 6 {
        return Err("expected a 6-element result array".to_string());
    }
    let Val::Bool(b) = &e[0] else {
        return Err("expected bool ok".to_string());
    };
    if *b != ok {
        return Err(format!("ok: expected {b}, got {ok}"));
    }
    check_point_at(p, &e[1..], tol)
}

/// A number whose expected value may be the string `"nan"`.
fn check_num_or_nan(actual: f64, expected: &Option<Val>, tol: f64) -> Result<String, String> {
    match expected.as_ref().ok_or("missing expected")? {
        Val::Str(s) if s == "nan" => {
            if actual.is_nan() {
                Ok("ok".to_string())
            } else {
                Err(format!("expected NaN, got {actual}"))
            }
        }
        _ => check_num(actual, expected, tol),
    }
}

fn bytes_to_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn hex_to_bytes(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// Runs one recorded case; returns an error message on mismatch.
fn run_case(case: &Val) -> Result<String, String> {
    let op = case.get("op").and_then(|v| match v {
        Val::Str(s) => Some(s.as_str()),
        _ => None,
    });
    let op = op.ok_or_else(|| "case has no op".to_string())?;
    let args = match case.get("args") {
        Some(Val::Arr(a)) => a,
        _ => return Err("case has no args array".to_string()),
    };
    let expected = case.get("expected").cloned();
    let tol = case
        .get("tolerance")
        .and_then(|v| match v {
            Val::Num(n) => Some(*n),
            _ => None,
        })
        .unwrap_or(1e-12);

    match op {
        "new" => {
            let r = rect_from(Some(&Val::Arr(args.clone())));
            let e = expected.as_ref().ok_or("missing expected")?;
            check_rect_fields(r, e)
        }
        "new_unchecked" => {
            let c: Vec<f64> = args.iter().map(coord).collect::<Option<_>>().unwrap();
            let e = expected.as_ref().ok_or("missing expected")?;
            check_rect_fields(Some(QgsRectangle::new_unchecked(c[0], c[1], c[2], c[3])), e)
        }
        "is_null" => {
            let r = rect_from(args.first()).unwrap();
            check_bool(r.isNull(), &expected)
        }
        "is_empty" => check_bool(rect_from(Some(&args[0])).unwrap().isEmpty(), &expected),
        "is_maximal" => check_bool(rect_from(Some(&args[0])).unwrap().isMaximal(), &expected),
        "is_finite" => check_bool(rect_from(Some(&args[0])).unwrap().isFinite(), &expected),
        "intersects" => {
            let a = rect_from(Some(&args[0]));
            let b = rect_from(Some(&args[1]));
            match (a, b) {
                (Some(a), Some(b)) => check_bool(a.intersects(b), &expected),
                _ => Err("intersects needs two rectangles".to_string()),
            }
        }
        "intersect" => {
            let a = rect_from(Some(&args[0])).unwrap();
            let b = rect_from(Some(&args[1])).unwrap();
            check_rect(a.intersect(b), &expected, tol)
        }
        "contains" => {
            let a = rect_from(Some(&args[0])).unwrap();
            let b = rect_from(Some(&args[1])).unwrap();
            check_bool(a.contains(b), &expected)
        }
        "contains_point" => {
            let a = rect_from(Some(&args[0])).unwrap();
            let p = point_from(&args[1]).unwrap();
            check_bool(a.contains_point(p), &expected)
        }
        "area" => check_num(rect_from(Some(&args[0])).unwrap().area(), &expected, tol),
        "perimeter" => check_num(
            rect_from(Some(&args[0])).unwrap().perimeter(),
            &expected,
            tol,
        ),
        "center" => {
            let c = rect_from(Some(&args[0])).unwrap().center();
            check_pair([c.x(), c.y()], &expected, tol)
        }
        "grow" => {
            let mut r = rect_from(Some(&args[0])).unwrap();
            r.grow(coord(&args[1]).unwrap());
            check_rect(r, &expected, tol)
        }
        "buffered" => {
            let r = rect_from(Some(&args[0])).unwrap();
            check_rect(r.buffered(coord(&args[1]).unwrap()), &expected, tol)
        }
        "distance" => {
            let r = rect_from(Some(&args[0])).unwrap();
            let p = point_from(&args[1]).unwrap();
            check_num(r.distance(p), &expected, tol)
        }
        "combine_extent_with" => {
            let mut a = rect_from(Some(&args[0])).unwrap();
            let b = rect_from(Some(&args[1])).unwrap();
            a.combineExtentWith(b);
            check_rect(a, &expected, tol)
        }
        "scale" => {
            let mut r = rect_from(Some(&args[0])).unwrap();
            let factor = coord(&args[1]).unwrap();
            let center = if args[2].is_null_variant() {
                None
            } else {
                Some(point_from(&args[2]).unwrap())
            };
            r.scale(factor, center.as_ref());
            check_rect(r, &expected, tol)
        }
        "snapped_to_grid" => {
            let r = rect_from(Some(&args[0])).unwrap();
            check_rect(r.snappedToGrid(coord(&args[1]).unwrap()), &expected, tol)
        }
        "from_center_and_size" => {
            let c = point_from(&args[0]).unwrap();
            let w = coord(&args[1]).unwrap();
            let h = coord(&args[2]).unwrap();
            check_rect(QgsRectangle::fromCenterAndSize(c, w, h), &expected, tol)
        }
        "from_wkt" => {
            let s = match &args[0] {
                Val::Str(s) => s.clone(),
                _ => return Err("from_wkt needs a string".to_string()),
            };
            check_rect(QgsRectangle::fromWkt(&s), &expected, tol)
        }
        "to_string" => {
            let r = rect_from(Some(&args[0])).unwrap();
            let p = coord(&args[1]).unwrap() as i32;
            check_str(&r.toString(p), &expected)
        }
        "as_wkt_polygon" => {
            let r = rect_from(Some(&args[0])).unwrap();
            check_str(&r.asWktPolygon(), &expected)
        }
        "as_wkt_coordinates" => {
            let r = rect_from(Some(&args[0])).unwrap();
            check_str(&r.asWktCoordinates(), &expected)
        }
        "as_polygon" => {
            let r = rect_from(Some(&args[0])).unwrap();
            check_str(&r.asPolygon(), &expected)
        }
        "invert" => {
            let mut r = rect_from(Some(&args[0])).unwrap();
            r.invert();
            check_rect(r, &expected, tol)
        }
        "pointxy_distance" => {
            let a = point_from(&args[0]).unwrap();
            let b = point_from(&args[1]).unwrap();
            check_num(a.distanceTo(b), &expected, tol)
        }
        "pointxy_azimuth" => {
            let a = point_from(&args[0]).unwrap();
            let b = point_from(&args[1]).unwrap();
            check_num(a.azimuth(b), &expected, tol)
        }
        "pointxy_as_wkt" => {
            let p = match &args[0] {
                Val::Null => QgsPointXY::default(),
                _ => point_from(&args[0]).unwrap(),
            };
            check_str(&p.asWkt(), &expected)
        }
        "vector_dot" => {
            let a = vec_from(&args[0]).unwrap();
            let b = vec_from(&args[1]).unwrap();
            check_num(a.dot(b), &expected, tol)
        }
        "vector_perp" => {
            let a = vec_from(&args[0]).unwrap();
            let p = a.perpVector();
            check_pair([p.x(), p.y()], &expected, tol)
        }
        "vector_cross" => {
            let a = vec_from(&args[0]).unwrap();
            let b = vec_from(&args[1]).unwrap();
            check_num(a.crossProduct(b), &expected, tol)
        }
        "add_vector" => {
            let r = rect_from(Some(&args[0])).unwrap();
            let v = vec_from(&args[1]).unwrap();
            check_rect(r.add_vector(v), &expected, tol)
        }
        "sub_vector" => {
            let r = rect_from(Some(&args[0])).unwrap();
            let v = vec_from(&args[1]).unwrap();
            check_rect(r.sub_vector(v), &expected, tol)
        }
        "point_new" => {
            let p = point_from4(&Val::Arr(args.clone())).unwrap();
            check_point_at(p, args_expect_point(&expected)?, tol)
        }
        "point_wkt_type" => {
            let p = point_from4(&args[0]).unwrap();
            check_str(&p.wktTypeStr(), &expected)
        }
        "point_as_wkt" => {
            let p = match &args[0] {
                Val::Null => QgsPoint::default(),
                _ => point_from4(&args[0]).unwrap(),
            };
            check_str(&p.asWkt(), &expected)
        }
        "point_as_wkt_prec" => {
            let p = point_from4(&args[0]).unwrap();
            let prec = coord(&args[1]).unwrap() as i32;
            check_str(&p.asWktPrec(prec), &expected)
        }
        "point_from_wkt" => {
            let s = match &args[0] {
                Val::Str(s) => s.clone(),
                _ => return Err("point_from_wkt needs a string".to_string()),
            };
            let mut p = QgsPoint::default();
            let ok = p.fromWkt(&s);
            match expected.as_ref() {
                Some(Val::Arr(_)) => {
                    if !ok {
                        return Err("fromWkt failed".to_string());
                    }
                    check_point_at(p, args_expect_point(&expected)?, tol)
                }
                _ => check_bool(ok, &expected),
            }
        }
        "point_project" => {
            let p = point_from4(&args[0]).unwrap();
            let d = coord(&args[1]).unwrap();
            let az = coord(&args[2]).unwrap();
            let incl = coord(&args[3]).unwrap();
            check_point_at(p.project(d, az, incl), args_expect_point(&expected)?, tol)
        }
        "point_distance3d" => {
            let p = point_from4(&args[0]).unwrap();
            let x = coord(&args[1]).unwrap();
            let y = coord(&args[2]).unwrap();
            let z = coord(&args[3]).unwrap();
            check_num_or_nan(p.distance3D(x, y, z), &expected, tol)
        }
        "point_distance3d_squared" => {
            let p = point_from4(&args[0]).unwrap();
            let x = coord(&args[1]).unwrap();
            let y = coord(&args[2]).unwrap();
            let z = coord(&args[3]).unwrap();
            check_num_or_nan(p.distanceSquared3D(x, y, z), &expected, tol)
        }
        "point_azimuth" => {
            let a = point_from4(&args[0]).unwrap();
            let b = point_from4(&args[1]).unwrap();
            check_num(a.azimuth(&b), &expected, tol)
        }
        "point_inclination" => {
            let a = point_from4(&args[0]).unwrap();
            let b = point_from4(&args[1]).unwrap();
            check_num(a.inclination(&b), &expected, tol)
        }
        "point_add_z" => {
            let mut p = point_from4(&args[0]).unwrap();
            let z = coord(&args[1]).unwrap();
            let ok = p.addZValue(z);
            check_point_result(ok, p, &expected, tol)
        }
        "point_add_m" => {
            let mut p = point_from4(&args[0]).unwrap();
            let m = coord(&args[1]).unwrap();
            let ok = p.addMValue(m);
            check_point_result(ok, p, &expected, tol)
        }
        "point_drop_z" => {
            let mut p = point_from4(&args[0]).unwrap();
            let ok = p.dropZValue();
            check_point_result(ok, p, &expected, tol)
        }
        "point_drop_m" => {
            let mut p = point_from4(&args[0]).unwrap();
            let ok = p.dropMValue();
            check_point_result(ok, p, &expected, tol)
        }
        "point_convert_to" => {
            let mut p = point_from4(&args[0]).unwrap();
            let t = wkb_type_from(&args[1]).unwrap();
            let ok = p.convertTo(t);
            check_point_result(ok, p, &expected, tol)
        }
        "point_clear" => {
            let mut p = point_from4(&args[0]).unwrap();
            p.clear();
            check_point_at(p, args_expect_point(&expected)?, tol)
        }
        "point_swap_xy" => {
            let mut p = point_from4(&args[0]).unwrap();
            p.swapXy();
            check_point_at(p, args_expect_point(&expected)?, tol)
        }
        "point_is_empty" => {
            let p = point_from4(&args[0]).unwrap();
            check_bool(p.isEmpty(), &expected)
        }
        "point_bounding_box" => {
            let p = point_from4(&args[0]).unwrap();
            check_rect(p.boundingBox(), &expected, tol)
        }
        "point_bounding_box_3d" => {
            let p = point_from4(&args[0]).unwrap();
            let b = p.boundingBox3D();
            let e = match expected.as_ref().ok_or("missing expected")? {
                Val::Arr(e) => e,
                _ => return Err("expected a 6-element array".to_string()),
            };
            if e.len() != 6 {
                return Err("expected a 6-element array".to_string());
            }
            let actual = [
                b.xMinimum(),
                b.yMinimum(),
                b.zMinimum(),
                b.xMaximum(),
                b.yMaximum(),
                b.zMaximum(),
            ];
            for (i, (a, ev)) in actual.iter().zip(e.iter()).enumerate() {
                let ev = match ev {
                    Val::Null => f64::NAN,
                    _ => coord(ev).unwrap(),
                };
                if ev.is_nan() {
                    if !a.is_nan() {
                        return Err(format!("box3d[{i}]: expected NaN, got {a}"));
                    }
                } else if !qgs_double_near_tol(*a, ev, tol) {
                    return Err(format!("box3d[{i}]: expected {ev}, got {a} (tol {tol})"));
                }
            }
            Ok("ok".to_string())
        }
        "point_as_wkb" => {
            let p = point_from4(&args[0]).unwrap();
            check_str(&bytes_to_hex(&p.asWkb()), &expected)
        }
        "point_from_wkb" => {
            let bytes = if args.is_empty() {
                Vec::new()
            } else {
                let s = match &args[0] {
                    Val::Str(s) => s.clone(),
                    _ => return Err("point_from_wkb needs a string".to_string()),
                };
                hex_to_bytes(&s).ok_or("bad hex in point_from_wkb")?
            };
            let mut p = QgsPoint::default();
            let ok = p.fromWkb(&bytes);
            match expected.as_ref() {
                Some(Val::Arr(_)) => {
                    if !ok {
                        return Err("fromWkb failed".to_string());
                    }
                    check_point_at(p, args_expect_point(&expected)?, tol)
                }
                _ => check_bool(ok, &expected),
            }
        }
        "point_compare" => {
            let a = point_from4(&args[0]).unwrap();
            let b = point_from4(&args[1]).unwrap();
            let eps = coord(&args[2]).unwrap();
            check_bool(a.fuzzyEqual(&b, eps), &expected)
        }
        "pointxy_project" => {
            let p = point_from(&args[0]).unwrap();
            let d = coord(&args[1]).unwrap();
            let az = coord(&args[2]).unwrap();
            check_pair([p.project(d, az).x(), p.project(d, az).y()], &expected, tol)
        }
        "pointxy_compare" => {
            let a = point_from(&args[0]).unwrap();
            let b = point_from(&args[1]).unwrap();
            let eps = coord(&args[2]).unwrap();
            check_bool(a.compare(b, eps), &expected)
        }
        "pointxy_string" => {
            let p = point_from(&args[0]).unwrap();
            let prec = coord(&args[1]).unwrap() as i32;
            check_str(&p.toString(prec), &expected)
        }
        "pointxy_is_empty" => {
            let p = match &args[0] {
                Val::Null => QgsPointXY::default(),
                _ => point_from(&args[0]).unwrap(),
            };
            check_bool(p.isEmpty(), &expected)
        }
        other => Err(format!("unknown op {other}")),
    }
}

impl Val {
    fn is_null_variant(&self) -> bool {
        matches!(self, Val::Null)
    }
}

fn check_bool(actual: bool, expected: &Option<Val>) -> Result<String, String> {
    let Val::Bool(e) = expected.as_ref().ok_or("missing expected")? else {
        return Err("expected a bool".to_string());
    };
    if actual == *e {
        Ok("ok".to_string())
    } else {
        Err(format!("expected {e}, got {actual}"))
    }
}

fn check_num(actual: f64, expected: &Option<Val>, tol: f64) -> Result<String, String> {
    let Val::Num(e) = expected.as_ref().ok_or("missing expected")? else {
        return Err("expected a number".to_string());
    };
    if qgs_double_near_tol(actual, *e, tol) {
        Ok("ok".to_string())
    } else {
        Err(format!("expected {e}, got {actual} (tol {tol})"))
    }
}

fn check_str(actual: &str, expected: &Option<Val>) -> Result<String, String> {
    let Val::Str(e) = expected.as_ref().ok_or("missing expected")? else {
        return Err("expected a string".to_string());
    };
    if actual == e {
        Ok("ok".to_string())
    } else {
        Err(format!("expected {e:?}, got {actual:?}"))
    }
}

fn check_pair(actual: [f64; 2], expected: &Option<Val>, tol: f64) -> Result<String, String> {
    let Val::Arr(e) = expected.as_ref().ok_or("missing expected")? else {
        return Err("expected an array".to_string());
    };
    if e.len() != 2 {
        return Err("expected a 2-element array".to_string());
    }
    let e0 = coord(&e[0]).unwrap();
    let e1 = coord(&e[1]).unwrap();
    if qgs_double_near_tol(actual[0], e0, tol) && qgs_double_near_tol(actual[1], e1, tol) {
        Ok("ok".to_string())
    } else {
        Err(format!(
            "expected [{e0}, {e1}], got [{}, {}] (tol {tol})",
            actual[0], actual[1]
        ))
    }
}

/// `expected` is either a null marker, a 4-element boundary array, or a
/// named-fields object.
fn check_rect(actual: QgsRectangle, expected: &Option<Val>, tol: f64) -> Result<String, String> {
    let expected = expected.as_ref().ok_or("missing expected")?;
    match expected {
        Val::Str(s) if s == "null" => {
            if actual.isNull() {
                Ok("ok".to_string())
            } else {
                Err(format!("expected null, got {}", actual.toString(6)))
            }
        }
        Val::Arr(e) => {
            if e.len() != 4 {
                return Err("expected a 4-element array".to_string());
            }
            let b: [f64; 4] = [
                coord(&e[0]).unwrap(),
                coord(&e[1]).unwrap(),
                coord(&e[2]).unwrap(),
                coord(&e[3]).unwrap(),
            ];
            let a: [f64; 4] = [
                actual.xMinimum(),
                actual.yMinimum(),
                actual.xMaximum(),
                actual.yMaximum(),
            ];
            for i in 0..4 {
                if !qgs_double_near_tol(a[i], b[i], tol) {
                    return Err(format!(
                        "boundary {i}: expected {}, got {} (tol {tol})",
                        b[i], a[i]
                    ));
                }
            }
            Ok("ok".to_string())
        }
        _ => check_rect_fields(Some(actual), expected),
    }
}

fn check_rect_fields(actual: Option<QgsRectangle>, expected: &Val) -> Result<String, String> {
    let r = actual.ok_or("got null rectangle")?;
    let Val::Obj(_) = expected else {
        return Err("expected an object".to_string());
    };
    let fields = [
        ("xMinimum", r.xMinimum()),
        ("yMinimum", r.yMinimum()),
        ("xMaximum", r.xMaximum()),
        ("yMaximum", r.yMaximum()),
    ];
    for (name, value) in fields {
        let e = match expected.get(name) {
            Some(Val::Num(n)) => *n,
            _ => return Err(format!("missing expected field {name}")),
        };
        if (value - e).abs() > 1e-12 {
            return Err(format!("field {name}: expected {e}, got {value}"));
        }
    }
    Ok("ok".to_string())
}

#[test]
fn replay_cases() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/cases.jsonl");
    let content = std::fs::read_to_string(path).expect("cases.jsonl readable");
    let mut total = 0usize;
    for (n, line) in content.lines().enumerate() {
        let case = parse_line(line).unwrap_or_else(|| panic!("line {}: bad JSON", n + 1));
        match run_case(&case) {
            Ok(_) => total += 1,
            Err(e) => panic!("line {}: {}", n + 1, e),
        }
    }
    assert!(total >= 100, "corpus unexpectedly small: {total} cases");
}
