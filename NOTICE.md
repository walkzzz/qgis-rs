# NOTICE — 许可证与上游归属

**本项目(qgis-rs)是 QGIS 的衍生作品,以 GPL-2.0-or-later 许可证发布。**

## 上游项目

- **项目**:QGIS 3.44(桌面地理信息系统)
- **版本**:final-3_44_0 发布源码(`QGIS-release-3_44`)
- **版权**:Copyright (C) QGIS 及 PyQGIS 贡献者(详见上游 `AUTHORS.md`)
- **仓库**:https://github.com/qgis/QGIS
- **上游许可证**:GPL v2 或任何更高版本(上游根目录 `COPYING` 文件)

本仓库的 `LICENSE` 文件即上游 `COPYING`(GPL v2 全文)的原样副本。

## 本项目的许可声明

1. 本仓库中全部 Rust 代码移植自 QGIS 3.44 源码,属于 QGIS 的**衍生作品**,
   整体适用 **GPL-2.0-or-later**。各 crate 的 `Cargo.toml` 已声明
   `license = "GPL-2.0-or-later"`。
2. 移植是**行为级忠实重写**:Rust 代码与 C++ 源逐语义对应(方法名保留
   QGIS 的 camelCase 以便对照),各 crate 的 `REPORT.md` 与
   `rust-anything.json` 记录了逐文件的来源映射与未覆盖清单。
3. 通过 FFI 链接的外部库(GEOS、GDAL、PROJ、sqlite3 等)各有其自身
   许可证(LGPL-2.1 为主),动态链接不改变本项目的 GPL 义务;
   分发二进制时需随附这些库的许可证文本。
4. 测试断言语料移植自 QGIS 自带 QTest 套件,同样适用上游许可证。
5. 任何对本项目的修改与再分发,必须保留本 NOTICE、LICENSE 及
   crate 内的来源映射文件(`REPORT.md`、`rust-anything.json`)。

## 模块 → 上游来源映射(S0 + S1)

| 本仓库文件 | 上游文件(QGIS 3.44) |
| --- | --- |
| `crates/qgis-geometry-rs/src/port/rectangle.rs` | `src/core/geometry/qgsrectangle.h/.cpp` |
| `crates/qgis-geometry-rs/src/port/point.rs` | `src/core/qgspointxy.h/.cpp` |
| `crates/qgis-geometry-rs/src/port/vector.rs` | `src/core/qgsvector.h` |
| `crates/qgis-geometry-rs/src/port/num.rs` | `src/core/qgis.h`(数值助手)、`src/core/geometry/qgsgeometryutils_base.h` |
| `crates/qgis-geometry-rs/tests/qgis_suite.rs` | `tests/src/core/geometry/testqgsrectangle.cpp` |
| `crates/qgis-geometry-rs/src/port/qgspoint.rs` | `src/core/geometry/qgspoint.h/.cpp`(WKB 头部语义含 `src/core/geometry/qgswkbptr.h`) |
| `crates/qgis-geometry-rs/src/port/wkbtype.rs` | `src/core/geometry/qgswkbtypes.h/.cpp` |
| `crates/qgis-geometry-rs/src/port/vertex_id.rs` | `src/core/geometry/qgsvertexid.h` |
| `crates/qgis-geometry-rs/src/port/box3d.rs` | `src/core/geometry/qgsbox3d.h/.cpp` |
| `crates/qgis-geometry-rs/tests/qgs_point_suite.rs` | `tests/src/core/geometry/testqgspoint.cpp`、`tests/src/core/geometry/testqgspointxy.cpp` |
| `crates/qgis-geometry-rs/cases.jsonl` | 取自上述 QTest 文件的硬编码断言值 |

后续阶段的映射随各 crate 的 `REPORT.md` 同步维护。
