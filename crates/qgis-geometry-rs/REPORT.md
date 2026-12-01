# Gate 报告 — qgis-geometry-rs(QGIS 3.44 几何内核单元)

## 1. 结论

| 门禁 | 结果 |
| --- | --- |
| `cargo fmt --check` | ✅ 通过 |
| `cargo clippy --all-targets -- -D warnings` | ✅ 通过(0 警告) |
| `cargo test` | ✅ 97/97 通过(17 单元 + 1 语料回放 + 23 矩形套件 + 56 点套件移植) |
| `cases.jsonl` 回放 | ✅ 159/159 用例匹配(61 S0 + 98 S1) |
| `unsafe` | ✅ 无(`#![forbid(unsafe_code)]` 在 crate 根强制) |
| 外部依赖 | ✅ 零(仅 std) |

## 2. 移植覆盖

**已移植(行为 1:1 验证)**

- `QgsRectangle`:构造(自动归一化/不归一化)、set/setXY、setNull、四边界读写、
  normalize、width/height/area/perimeter、center、scale/scale_xy/scaled、grow、
  include、buffered、intersect/intersects、contains(矩形/点/坐标)、
  combineExtentWith(矩形/点/坐标)、distance(到边界)、±QgsVector 偏移、
  isEmpty/isNull/isMaximal/isFinite、invert、snappedToGrid、
  fromCenterAndSize、fromWkt(矩形子集)、asWktCoordinates/asWktPolygon/
  toString/asPolygon、`operator==`。
- `QgsPointXY`:构造与空语义(QGIS 3.10 起默认点为 empty)、set/setX/setY、
  sqrDist/distance(及 To 变体)、compare(fuzzyEqual)、azimuth(自北顺时针)、
  multiply、±QgsVector、×/÷ 标量及赋值形式、toString、asWkt、`operator==`
  (1E-8 fuzzy + 空值规则)。
- `QgsVector`:全内联运算符(C++ `operator+/-/*/=/==` 等;`+ - -` 映射为
  `std::ops::{Add,Sub,Neg}`,`AddAssign/SubAssign` 保留 C++ 命名)、dot、
  perpVector、angle/angle_to(弧度 [0,2π))、crossProduct、toString。
- `QgsPoint`(QGIS 的 3D/4D 点;独立 struct,不建 QgsAbstractGeometry 层次):
  构造(new/xy/xyz/coords/with_type;默认全 NaN → Point 空态)、维度读写
  (x/y/z/m 与 setX/setY/setZ/setM)、is3D/isMeasure/isEmpty/wkbType
  (按 z/m 是否 NaN 推断 Point/PointZ/PointM/PointZM/Point25D)、wktTypeStr、
  clear(维度存在则 z/m 归 0 否则 NaN,类型保留)、distance/distanceTo/
  distanceSquared(2D 笛卡尔)、distance3D/distance3DSquared(2D 点 z 按 NaN 语义)、
  azimuth/inclination、project(极坐标投影,含 2D→3D 提升与方位/倾角变体)、
  addZValue/addMValue/dropZValue/dropMeasureValue(维度增减,失败不改变返回)、
  convertTo(目标维度转换,非法目标返回 false)、swapXY、boundingBox(2D)/
  boundingBox3D、transform(仿射 `transform_scale`,z/m 按维度)、
  asWkt/asWkt(precision)/fromWkt(数字正则校验 + EMPTY + 非点返回 false)、
  asWkb/fromWkb(QGIS 'L'/'N' 端字节约定 + 大小端交换 + 截断/非点返回 false)、
  wkbSize、compare(fuzzyEqual 且 wkbType 必须相同)、
  `operator+/-`(QgsPoint−QgsPoint→QgsVector、±QgsVector)、PartialEq、Default。
- `WkbType`(u32 包装):Point 家族常量(含 Point25D=0x80000001)、raw/flatType、
  hasZ/hasM/addZ/addM/dropZ/dropM。
- `QgsVertexId`:vertex/ring/feature/part 读写(点恒为单顶点)。
- `QgsBox3D`:new(自动归一化)/with_normalize、六边界读写、is2d、contains、
  isNull、toRectangle。
- `QgsPointXY` 扩展:`project`(极坐标投影)、`from_qgs_point`(empty→(0,0)+empty)。
- 数值助手:`qgsNumberNear`(NaN 双方为 NaN 即相等)、`qgsDoubleNear`
  (默认 ε=4·DBL_EPSILON)、显式容差重载、`fuzzyEqual`、`sqrDistance2D`、
  `distance2D`、`qgsDoubleToString`(含负精度分支与 QTBUG-71439 的
  `"-0"→"0"` 修正)。

**未移植(原因)**

| 项 | 原因 |
| --- | --- |
| `QgsRectangle::toRectF / asVariant / dataStream` | Qt/QVariant/QDataStream 壳,非数学行为 |
| `QgsReferencedRectangle`(测试 `referenced()`) | 依赖 CRS/PROJ,属另一个单元 |
| `fromWkt` 的完整几何路径 | C++ 原文把解析+有效性委托给 GEOS;本单元以内置迷你 WKT 解析器复现 QGIS 测试验收的子集(轴对齐 5 点闭合矩形,含 POLYGONZ / 单面 MULTIPOLYGON / GEOMETRYCOLLECTION),子集外输入一律返回 null 矩形,与 C++ 对非矩形/无效输入的行为一致 |
| `QgsGeometry` / `QgsAbstractGeometry` 系列 | GEOS 支撑的几何体,独立单元 |
| `QgsPoint::vertexIterator / coordinateSequence` | 顶点迭代器接口;点恒为单顶点,无行为价值 |
| `QgsPoint::transformWithClass / crsTransform` | 依赖 QgsCoordinateTransform/PROJ,属 CRS 单元 |
| `QgsPoint::toQPointF / exportGeometry / asVariant` | Qt/QVariant 壳,非数学行为 |
| `QgsPointXY::toQPointF / exportImport` | Qt 壳(exportImport 属 QgsReferencedPointXY,CRS 单元) |

**已知近似(1 处,已声明)**

- `QgsPointXY::toString(precision < 0)`:C++ 走 `QTextStream` 智能记法
  (12 位有效数字,大小数自动科学计数);Rust 侧用 `{:.*}`(%g 风格,
  同样按有效数字)作为最接近的标准等价。该分支不在 QGIS 录制语料内,
  不影响任何已验证断言;`precision >= 0` 分支为精确移植。

## 3. 语义保真要点(与 C++ 逐行核对过的细节)

- 默认 `QgsRectangle` 是 null 态:min=+DBL_MAX、max=−DBL_MAX;
  `isNull` 识别"全 NaN"与"成员默认值"两种形态(用 `qgsDoubleNear` 比较)。
- `center()` 保留 C++ 的操作数顺序:`xmax*0.5 + xmin*0.5`(y 为
  `ymin*0.5 + ymax*0.5`)——浮点非交换律下保持原顺序即保持原位结果。
- `scale` 无中心时中心取 `xmin + width()/2`、`ymin + height()/2`
  (不是 `(xmin+xmax)/2`)。
- `qgsDoubleToString(p<0)` 的 C++ 行为是 `round(a/10^k)*10^k` 后转
  整数打印(即舍入到 10^k 的倍数),不是"保留 k 位小数";移植与其完全
  一致(测试 `double_to_string_negative_precision` 锁定:15→"20"、1.4→"0")。
- `fromWkt` 的判定顺序:C++ 先查环点数与首尾闭合,再查 GEOS 有效性;
  本单元对简单闭合环"有效性 ≡ 闭合"成立,判定顺序保持一致
  (如 `POLYGON((0 0,1 0,1 1,0 1,0 1))` 因 y 不闭合而 null,
  4 点多边形因点数不足而 null)。
- `distance(point)` 的 `max(max(xmin−px,0), px−xmax)` 结构原样保留。
- `snappedToGrid` 对 null 矩形原样返回,spacing≤0 时不做投影。
- `QgsPoint` 的 WKB 用 QGIS 约定:首字节 `'L'`(0x4c,小端)/`'N'`(0x4e,大端),
  其后 4 字节为 QGIS 类型码(Point=1、PointZ=1001、PointM=2001、PointZM=3001、
  Point25D=0x80000001),再后为坐标 double;`asWkb`/`fromWkb` 跨端交换。
  `fromWkb` 对短缓冲/非点类型/截断坐标返回 false 并 `clear()`(C++ 抛
  `QgsWkbException`,此处以 false 表达,已声明)。
- `wkb_exact_bytes` 单测锁定 LE 字节布局——多余/错位一个字节 round-trip 抓不到,
  精确字节断言才能锁定。
- `addMValue` 只增 m(**不把 z 置 0**),`addZValue` 只增 z;`clear()` 的
  z/m 归 0 仅当该维度存在,否则 NaN——均与 C++ 逐行核对。
- `QgsPoint::operator==` 要求 `wkbType` 相同 **且** `fuzzyEqual(1e-8)`
  (同值不同维度判不等)。

## 4. 语料与用例来源

- `tests/qgis_suite.rs`:QGIS 3.44 源码树自带
  `tests/src/core/geometry/testqgsrectangle.cpp`(22 个测试方法)逐断言移植;
  其中 `asVariant/referenced/dataStream` 三个 Qt/CRS 测试方法明确排除。
- `cases.jsonl`:159 条(61 条 S0 基线 + 98 条 S1),取自 QGIS 3.44 自带
  `testqgsrectangle.cpp`、`testqgspoint.cpp`、`testqgspointxy.cpp` 的代表性
  数值(含 WKB 精确字节、WKT 舍入锚点、极坐标投影、3D 距离、维度增减、
  大小端 fromWkb 等),由 `tests/cases_replay.rs` 内置迷你 JSON 解析器回放,
  保证语料不是死文档。
- `tests/qgs_point_suite.rs`:QGIS 3.44 自带 `testqgspoint.cpp`(39 个可移植
  测试方法)+ `testqgspointxy.cpp`(12 个)逐断言移植,共 56 个 Rust 测试。

## 5. 复现

```sh
cd qgis-rs
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
