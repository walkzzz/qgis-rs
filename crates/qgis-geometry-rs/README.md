# qgis-geometry-rs

QGIS 3.44 纯数学几何内核的 Rust 移植,是 `qgis-rs` 工作区的第一个移植单元,
按 [rust-anything](../../docs/STRATEGY.md) 的方法论组织:`rust-anything.json` 清单 +
`cases.jsonl` 录制语料 + record/diff/gate 闭环。

## 移植内容

| Rust | C++ 来源 (QGIS 3.44) |
| --- | --- |
| `QgsRectangle` | `src/core/geometry/qgsrectangle.h/.cpp` — 轴线对齐包围盒,全部纯 double 数学方法(约 40 个) |
| `QgsPointXY` | `src/core/qgspointxy.h/.cpp` — 严格 2D 点,比较/距离/方位角/WKT |
| `QgsVector` | `src/core/qgsvector.h` — 2D 向量,运算符全部内联 |
| `qgs_double_near` / `qgs_double_to_string` / `fuzzy_equal` 等 | `src/core/qgis.h`、`src/core/geometry/qgsgeometryutils_base.h` |

公开 API 保留 QGIS 的 camelCase 方法名,与 C++ 头文件逐方法可对照;
`#![forbid(unsafe_code)]` 在 crate 根,移植体零 unsafe。

## 验证(gate)

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test        # 33 个测试全绿
```

- `tests/qgis_suite.rs` — **QGIS 自带单元测试**
  (`tests/src/core/geometry/testqgsrectangle.cpp`,22 个测试方法)的 1:1 移植,
  每条 `QVERIFY/QCOMPARE/QGSCOMPARENEAR` 断言原样保留;
- `tests/cases_replay.rs` — 回放 `cases.jsonl` 的 61 条录制用例;
- crate 内单元自测 9 个(NaN 语义、`qgsDoubleToString` 边界等)。

## 明确不移植的部分(见 `REPORT.md`)

Qt 壳(`QVariant`/`QDataStream`/`toRectF`/`toBox3d`)、CRS 依赖
(`QgsReferencedRectangle`)、以及 `fromWkt` 中委托给 GEOS 的完整几何解析
(本单元用内置迷你 WKT 解析器覆盖了 QGIS 测试所验收的矩形子集,行为 1:1)。

## 许可证

QGIS 为 **GPL-2.0-or-later**;本 crate 是其衍生作品,继承同一许可证。
