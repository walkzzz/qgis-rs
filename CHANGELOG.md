# CHANGELOG

格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/);
版本规则见 `ROADMAP.md` §2(0.1.x)。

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
