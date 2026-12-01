# 深度研究结论:QGIS 3.44 与 rust-anything

> 研究语料:`D:/forEverthing/QGIS-release-3_44.zip`(已解压到
> `D:/forEverthing/_qgis_src/QGIS-release-3_44`)与 `D:/forEverthing/rust-anything`。
> 本文是 QGIS→Rust 移植(`docs/STRATEGY.md`)的事实基础。

## 1. QGIS 3.44 规模与结构

### 1.1 代码规模(实测)

| 指标 | 数值 |
| --- | --- |
| C/C++ 总行数 | **2,033,920 行**(6,417 个文件) |
| `src/core` | 784,194 行 —— 数据模型 + 几何 + 处理框架,无 GUI 依赖(依赖 Qt 核心库 + GEOS/GDAL/PROJ 等 C 库) |
| `src/gui` | 387,941 行 —— Qt Widgets 界面 |
| `src/app` | 173,648 行 —— 桌面应用入口与装配 |
| `src/providers` | 156,229 行 —— 数据源(Memory/PostGIS/GeoPackage/GDAL…) |
| `src/analysis` | 119,150 行 —— 距离/面积/插值/网络分析(native + GRASS) |
| `src/3d` | 48,049 行 —— Qt Quick 3D |
| `src/server` | 46,342 行 —— 服务端(REST/MapServer/WMS/WFS/WCS) |
| 其余(tests/python/tools/…) | ~220,000 行 |

### 1.2 架构分层(与移植直接相关)

```
┌─────────────────────────────────────────────────────────┐
│ app (桌面装配) / gui (Qt Widgets) / 3d (Qt Quick)      │  ← Qt 界面层
├─────────────────────────────────────────────────────────┤
│ providers / analysis / processing / server              │  ← 功能层,依赖 core + C 库
├─────────────────────────────────────────────────────────┤
│ core:数据模型(QgsFeature/QgsFields/…)+ 几何          │  ← 移植主战场
│   几何又分两层:                                        │
│   ① 纯数学核:QgsPointXY/QgsVector/QgsRectangle/       │
│      QgsGeometry 的 2D 运算 —— 纯 double,可原生移植    │
│   ② GEOS 壳:QgsAbstractGeometry 的拓扑运算            │
│      (intersects/union/buffer/…)委托 GEOS C API        │
├─────────────────────────────────────────────────────────┤
│ C 依赖栈:Qt5/Qt6, GEOS, GDAL, PROJ, sqlite3,          │  ← FFI 层
│ SpatiaLite, spatialindex, libzip, protobuf,            │
│ zlib/zstd, exiv2, OpenCL, PDAL, MDAL, Postgres,        │
│ ODBC, GRASS; 构建期 FLEX/BISON                        │
└─────────────────────────────────────────────────────────┘
```

关键观察:

1. **Qt 不是均匀依赖**。`src/core` 大量使用 `QString/QVariant/QList/QDebug`,
   但**几何数学本身不触碰 Qt 对象**(QgsPointXY/QgsVector/QgsRectangle 的
   全部计算是裸 double;Qt 只出现在序列化/toString/调试路径)。这意味着
   "剥 Qt 壳、留数学核"是可行的、且 QGIS 自己的测试就是现成的 oracle。
2. **GEOS 是第二层壳**。`QgsGeometry` 的拓扑/有效性运算通过 GEOS C API;
   纯 Rust 几何(如 `geo` crate)可以替代,但那是**重写决策**而非移植,
   风险与许可都不同,应单独成单元并明确策略。
3. **core 是移植主战场**:78.4 万行里约 1/3~1/2 是可识别的纯计算
   (几何、投影数学、分析算法、解析器),其余是数据模型与 Qt 粘合。

### 1.3 测试基础设施

QGIS 自带 QTest 套件:`tests/src/core/geometry/testqgsrectangle.cpp`
等数百个测试文件,断言用 `QVERIFY/QCOMPARE/QGSCOMPARENEAR` 宏,
**数值全部硬编码** —— 这正是 rust-anything 需要的"录制行为"语料来源,
无需自行设计用例。

## 2. rust-anything 方法论

### 2.1 工作流

```
analyze  → 按单元发现源文件的可移植单元(函数/类边界)
bridge   → 每个单元一个 <unit>-rs crate:
             src/lib.rs    绑定/公开 API 层
             src/port.rs   移植体(纯 Rust,forbid unsafe)
             rust-anything.json  清单(schema rust-anything/bridge@1)
record   → 从原实现录制行为 → cases.jsonl
diff     → 原实现 vs 移植体逐用例对比
gate     → fmt + clippy -D warnings + cargo test + 全部用例匹配
           (含 held-out / literals / spawns 反作弊检查)
enable   → 通过门禁的单元方可接入下游
```

### 2.2 已验证先例

- **c-libc-rs**:C 的 libc 子集,9 个函数全部用例匹配;
- **ffmpeg-rs**(`libavutil`):10 个单元、**226,447 条用例全匹配**;
  移植代码继承上游许可证(LGPL/GPL 先例,与本项目的 GPL 处境同构);
- 其他:colorsys、Go path、ESLint(~10k 用例)等。

### 2.3 对本项目的适用性判断

| 维度 | 评估 |
| --- | --- |
| 单元化 | ✅ 天然契合:QGIS 头文件边界清晰,类即单元 |
| 录制语料 | ✅ QGIS 自带数百个 QTest 文件,数值硬编码,直接可转 |
| oracle | ✅ 无需跑 C++ 二进制:测试断言本身就是规格 |
| C++ 语言插件 | ⚠️ **缺失**:rust-anything 现有语言插件覆盖 TS/JS/Python/Go/Ruby/Java/C/C#/PHP,**无 C++**。应对:本单元为纯数学无 C++ 状态,直接以原生 Rust 移植 + QGIS 测试作 oracle(`kind: native-rust`);对含 C++ 状态/模板/RAII 的后续单元,路线 B(见策略)需要为 rust-anything 补 C++ 插件,或把 C++ 编译产物当 oracle 走 FFI 录制 |
| unsafe 边界 | ✅ 纯计算单元零 unsafe;FFI 单元(geos/gdal)unsafe 只留在绑定层,移植体维持 forbid |

## 3. 差距清单(研究 → 移植之间)

1. **规模**:203 万行 vs 单会话/单团队可持续吞吐 —— 必须单元化、可验证地
   渐进交付,每个单元独立 gate。
2. **C++ 插件缺失**:见上。
3. **Qt 剥离**:序列化/调试路径(toString 的 QString、QDataStream、
   QVariant)要么用纯 Rust 等价重写(本报告单元已做),要么声明为
   未移植并记录 —— 二者都已在 `REPORT.md` 中固化。
4. **GEOS 边界**:QgsGeometry 拓扑运算 = FFI(geos crate)或重写(geo
   crate)的路线选择,属 Phase 1 决策。
5. **许可**:GPL-2+ 传染性 + Qt 例外条款;移植代码必须 GPL,纯 FFI 外壳
   与 UI 壳的独立性需在 Phase 5 明确法律边界(建议法务复核)。
