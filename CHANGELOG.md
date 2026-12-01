# CHANGELOG

格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/);
版本规则见 `ROADMAP.md` §2(0.1.x)。

## [0.1.1] — 2026-12-01

### Added
- S1 `QgsPoint`(QGIS 3.44 的 3D/4D 点;独立 struct,不建 QgsAbstractGeometry 层次):
  - 构造(x/y/z/m 任意组合、wkbType 推断 Point/PointZ/PointM/PointZM/Point25D)、
    维度读写、isEmpty/wktTypeStr/clear(维度存在则归 0 否则 NaN,类型保留)
  - 2D/3D 距离(distance/distanceSquared/distance3D/distanceSquared3D 及 To 变体,
    2D 点 z 按 NaN 语义)、azimuth/inclination、`project` 极坐标投影
    (含 2D→3D 提升与方位/倾角变体)
  - 维度操作:`addZValue`/`addMValue`(只增对应维,不改另一维)/
    `dropZValue`/`dropMValue`/`convertTo`(非法目标返回 false 不改变)/`swapXy`
  - WKT:`asWkt`/`asWktPrec`/`fromWkt`(数字正则校验 + EMPTY + 非点返回 false);
    WKB:`asWkb`/`fromWkb`/`wkbSize`(QGIS 'L'/'N' 端字节约定 + 大小端交换,
    短缓冲/非点/截断返回 false 并 clear,C++ 抛异常处以 false 表达)
  - `boundingBox`/`boundingBox3D`(2D 点 z=NaN 与 C++ 一致)、`transform_vertices`/
    `transform_scale`(仿射,z/m 按维度)、顶点接口桩(点恒为单顶点,
    `moveVertex` 无视 vertex id、`nextVertex` 负 id 归零)
  - `operator+/-`(QgsPoint−QgsPoint→QgsVector、±QgsVector)与 `PartialEq`
    (wkbType 必须相同 + fuzzyEqual 1e-8)
- `WkbType`(u32 包装;Point 家族常量含 Point25D=0x80000001;
  raw/flatType/hasZ/hasM/addZ/addM/dropZ/dropM)、`QgsVertexId`、
  `QgsBox3D`(自动归一化、is2d、contains、isNull、toRectangle)
- `QgsPointXY` 扩展:`project`(极坐标)、`from_qgs_point`(empty→(0,0)+empty);
  `QgsPointXY`/`QgsVector` 补齐 `std::ops` 运算符与 `Default`(对齐 C++ 内联运算符)
- 验证:`testqgspoint.cpp`(39 个可移植测试方法)+ `testqgspointxy.cpp`
  (12 个)逐断言移植,新增 `qgs_point_suite.rs`(56 个 Rust 测试);
  新增 `wkb_exact_bytes` 单测锁定 WKB 精确字节布局(round-trip 抓不到多余/错位字节);
  `cases.jsonl` 扩至 159 条(S1 新增 98 条:构造推断、WKT 舍入锚点、投影、
  3D 距离、方位/倾角、维度增减、转换、WKB 精确字节、大小端解析、fuzzy 比较),
  回放全绿;gate 总测试 97 个,0 失败。

## [0.1.0] — 2026-12-01

### Added
- 工作区骨架与首个移植单元 `qgis-geometry-rs`(QGIS 3.44 几何内核,
  纯 IEEE-754 数学,零 unsafe、零外部依赖,GPL-2.0-or-later):
  - `QgsRectangle` ~40 个方法(归一化构造、scale/grow/include/buffered/
    intersect/contains/combineExtentWith/distance/snappedToGrid/
    isNull/isMaximal/isFinite/fromWkt 矩形子集/WKT 与字符串序列化)
  - `QgsPointXY`(QGIS 3.10 空语义、距离/方位角/fuzzy 比较/WKT)
  - `QgsVector`(全部内联运算符、点积/叉积/垂直向量/角度)
  - 数值助手 `qgsNumberNear/qgsDoubleNear/qgsDoubleToString/fuzzyEqual/
    sqrDistance2D/distance2D`(含 NaN/±inf/-0 边界语义)
- 验证体系:QGIS 自带 `testqgsrectangle.cpp` 22 个测试方法的 1:1 移植
  (23 个 Rust 测试)、`cases.jsonl` 61 条录制语料 + 回放测试;
  gate = `cargo fmt --check` + `clippy --all-targets -- -D warnings` +
  `cargo test`,全部通过。
- 文档:`docs/RESEARCH.md`(两项目深度研究)、`docs/STRATEGY.md`
  (三层架构与分阶段策略)、`ROADMAP.md`(0.1.x 版本规则 + S0–S19
  sprint 计划)、各 crate `REPORT.md`(覆盖/未覆盖/近似声明)。
- 许可证:`LICENSE`(上游 QGIS `COPYING` GPL v2 全文原样副本)+
  `NOTICE.md`(上游归属与模块→来源映射)。
