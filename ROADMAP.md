# qgis-rs Roadmap — 远期迭代计划(0.1.x)

> 制定日期:2026-12-01。事实基础见 `docs/RESEARCH.md`,策略见 `docs/STRATEGY.md`。
> 当前基线:**v0.1.0** = Phase 0 几何内核单元(`qgis-geometry-rs`),gate 全绿。

## 1. 远期愿景

以 QGIS 3.44 的行为为规格,按 rust-anything 单元化方法论把 QGIS 的
**功能层(core/providers/analysis/server)逐步移植到 Rust**,每单元独立
过门禁(fmt + clippy `-D warnings` + 全量测试 + 语料回放)才接入下游,
最终交付:

- 一个可独立运行的 **Rust 版 QGIS Server**(无 Qt 依赖,最大独立收益点);
- 一套 **Rust 计算核库**(几何/坐标变换/数据模型/处理框架),可经 C-ABI
  被 Qt 前端消费("Qt 壳 + Rust 核");
- 可选的 **Rust 原生 GUI** 评估结论(slint/egui spike)。

**不做的事**:不重写 GEOS/GDAL/PROJ 等 C 库(FFI 保留);不复制 QGIS
源码文本进本仓库;不在许可证允许范围外分发。

## 2. 版本号规则(0.1.x)

- 版本形如 **`0.1.N`**:`N` = 累计交付的移植单元序号,每次 sprint 交付
  一个过门禁的单元即 `N+1` 并发布 tag。
- `0.1.0` 已是几何内核基线;后续按 §4 的 sprint 表逐个递增。
- 预发布:每个 sprint 的收尾提交打 `0.1.N-rc` 标签;门禁全绿后转正。
- **1.0 候选标准**(满足后另行评审,不占用 0.1.x 序号):
  1. §4 中 S1–S12 全部交付(server 可用);
  2. 累计语料 ≥ 5,000 条且 100% 回放匹配;
  3. 内存安全审计与性能基准报告(对 C++ 基线,关键路径无 >2× 退化)。

## 3. 通用验收(每个 sprint 的 DoD)

1. 新增 crate/模块通过 `cargo fmt --check`、`clippy --all-targets -- -D warnings`、`cargo test` 全绿;
2. 语料来源 = QGIS 自带 QTest 文件的断言 1:1 移植,`cases.jsonl` 增量回放通过;
3. 该单元 `rust-anything.json` + `REPORT.md` 更新(覆盖/未覆盖/近似逐项声明);
4. `NOTICE.md` 的模块→上游来源映射表追加新模块;
5. 发布 `0.1.N` tag,附 CHANGELOG 条目。

## 4. 版本与 Sprint 迭代计划

Sprint 长 2 周(周一→周日),自 2026-12-07 起;S0 为本周收尾(至 12-06)。
语料文件名为已核对的 QGIS 3.44 源树路径(`tests/src/core/…`),
个别在 sprint 启动时按目录再确认。

### S0 — 仓库与基线(2026-12-01 → 12-06)→ **v0.1.0**
- 内容:git 仓库初始化;LICENSE(GPL v2 全文,上游 COPYING 原样)+ NOTICE
  (上游归属与来源映射);CI(GitHub Actions:fmt/clippy/test,矩阵
  stable);CHANGELOG.md;本 roadmap。
- 交付:远程仓库首个 tag `v0.1.0`。

### S1 — 点与序列化(12-07 → 12-20)→ **v0.1.1**
- 单元:`qgis-geometry-rs` 扩展:`QgsPoint`/`QgsPoint3D`(含 3D 距离、
  投影成员语义)、WKT/WKB 写入器(`qgsWktWriter` 路径)、WKB 读取器。
- 语料:`tests/src/core/geometry/testqgspoint.cpp`、`testqgspointxy.cpp`、
  `testqgsrectangle.cpp`(已移植)补充、`tests/src/core/testqgsgeometryimport.cpp`。
- 退出:点类型全套运算符/距离/WKT/WKB 往返测试全绿。

### S2 — 坐标参考系统与变换(12-21 → 01-03)→ **v0.1.2**
- 单元:新 crate `qgis-crstrans-rs`:`QgsCoordinateReferenceSystem`
  解析/存储(EPSG/WKT/Proj4)、`QgsCoordinateTransform` + `QgsProjectTransformContext`,
  **PROJ 走 FFI**(proj-sys 或自研薄绑定,unsafe 只留在绑定层)。
- 语料:`tests/src/core/testqgscoordinatereferencesystem.cpp`、
  `testqgscoordinatetransform.cpp`。
- 退出:常用 EPSG 代码的解析/转换与 QGIS 断言一致;FFI 层无 unsafe 泄漏。

### S3 — 几何 2D 核心(01-04 → 01-17)→ **v0.1.3**
- 单元:`qgis-geometry-rs` 扩展:`QgsGeometryUtils` 纯数学路径、
  LineString/MultiLineString 的 2D 距离/插值/长度、QgsGeometry 的
  boundingBox/length/interpolate 等不依赖 GEOS 的方法。
- 语料:`tests/src/core/geometry/testqgsgeometryutils.cpp`、
  `testqgsgeometryutilsbase.cpp`、`testqgslinestring.cpp`、
  `testqgsgeometry.cpp`(纯数学子集,GEOS 依赖方法列入 out_of_scope)。
- 退出:几何 2D 纯数学方法全绿;GEOS 边界清单在 REPORT 中固化。

### S4 — 表达式引擎(01-18 → 01-31)→ **v0.1.4**
- 单元:新 crate `qgis-expression-rs`:词法/语法/求值(字段引用、
  运算符、内建函数子集),纯 Rust 无 GEOS 依赖部分优先。
- 语料:`tests/src/core/testqgsexpression.cpp`(最大子集)、
  `testqgsexpressioncontext.cpp`。
- 退出:表达式求值断言全绿(几何函数依赖 GEOS 的条目声明为 Phase 依赖)。

### S5 — 数据模型(02-01 → 02-14)→ **v0.1.5**
- 单元:新 crate `qgis-model-rs`:`QgsFields`/`QgsField`、`QgsFeature`、
  `QgsAttributeTable`、类型系统(QgsVariantType 语义)。
- 语料:`tests/src/core/testqgsfields.cpp`、`testqgsfeature.cpp`。
- 退出:字段/要素构造、类型转换、比较语义全绿。

### S6 — 内存 provider 与矢量图层(02-15 → 02-28)→ **v0.1.6**
- 单元:新 crate `qgis-provider-memory-rs` + `qgis-vectorlayer-rs` 核心
  (QgsVectorLayer 无渲染部分:加载、查询、编辑事务基础)。
- 语料:`tests/src/core/testqgsvectorlayer.cpp`(内存数据源子集)、
  `testqgsfeaturerequest.cpp`。
- 退出:内存图层 add/update/delete/查询往返全绿。

### S7 — 分隔文本 provider(03-01 → 03-14)→ **v0.1.7**
- 单元:`qgis-provider-delimitedtext-rs`:CSV/分隔文本解析(纯 Rust)、
  编码/分隔符/几何字段的解析决策树。
- 语料:QGIS delimited-text provider 测试目录(启动时确认文件集)。
- 退出:真实样例 CSV 的解析与 QGIS 断言一致(含编码与异常行)。

### S8 — GeoPackage/SQLite provider(03-15 → 03-28)→ **v0.1.8**
- 单元:`qgis-provider-sqlite-rs`:sqlite3 FFI(libsqlite3-sys)+ SpatiaLite
  方言子集;或评估 GDAL FFI 路线(二选一,启动时决策并记录)。
- 语料:对应 provider 测试目录(启动时确认)。
- 退出:GeoPackage 读写往返全绿;FFI 门禁通过。

### S9 — 处理框架内核(03-29 → 04-11)→ **v0.1.9**
- 单元:新 crate `qgis-processing-rs`:算法注册/参数模型/执行管线
  (QgsProcessingAlgorithm 抽象),不含具体算法。
- 语料:QGIS processing 测试目录(启动时确认文件集)。
- 退出:注册/参数校验/执行语义全绿,算法可插拔。

### S10 — 分析算法(04-12 → 04-25)→ **v0.1.10**
- 单元:`qgis-analysis-rs`:`QgsDistanceArea`(椭球/平面距离面积,
  依赖 S2 CRS)、buffer/simplify 等 native 算法。
- 语料:`tests/src/core/testqgsdistancearea.cpp` + 对应算法测试。
- 退出:距离/面积断言(含椭球模式)全绿。

### S11 — 地图渲染核心(04-26 → 05-09)→ **v0.1.11**
- 单元:新 crate `qgis-renderer-rs`:`QgsMapRenderer` 的 headless 管线
  (坐标变换→图层过滤→几何栅格化决策),图像缓冲用纯 Rust 像素格式。
- 语料:渲染相关 core 测试(启动时确认;像素级对比用例单独录制)。
- 退出:headless 渲染管线在样例图层上产出可验证输出。

### S12 — 服务端:REST/WMS/WFS/MapServer(05-10 → 05-23)→ **v0.1.12**
- 单元:新 crate `qgis-server-rs`:HTTP 服务(axum)+ WMS GetMap/
  GetFeatureInfo、WFS GetFeature、MapServer 兼容端点、REST API 子集。
- 语料:QGIS server 测试目录 + OGC 互操作用例(新增录制)。
- 退出:端点级断言全绿;这是**首个独立可部署的 Rust 交付物**。

### S13 — 服务端:WCS/WPS 与互操作(05-24 → 06-06)→ **v0.1.13**
- 单元:`qgis-server-rs` 扩展:WCS/WPS 端点、服务元数据、鉴权子集。
- 语料:server 测试目录剩余部分 + OGC 互操作。
- 退出:server 功能面对齐 QGIS Server 3.44 的 core 子集。

### S14 — C-ABI 门面(06-07 → 06-20)→ **v0.1.14**
- 单元:新 crate `qgis-ffi`:把已 Rust 化的 core 暴露为稳定 C-ABI
  (C header 自动生成),供 Qt 壳集成;ABI 冻结规范。
- 语料:FFI 往返测试(经 C 测试桩)。
- 退出:Qt/C++ 测试桩可链接并调用 Rust core,全绿。

### S15 — GUI 评估 spike(06-21 → 07-04)→ **v0.1.15**
- 单元:slint/egui 两个 1 周 spike:矢量图层展示 + 属性表交互;
  法务对 GPL/Qt 例外边界的书面意见(分发形态决策)。
- 交付:《GUI 路线决策书》(选定 B2 Qt 壳 或 B1 Rust GUI,含依据)。

### S16 — 桌面试点(07-05 → 07-18)→ **v0.1.16**
- 单元:按 S15 决策执行:加载 GeoPackage/CSV → 地图展示 → 属性查询的
  端到端最小桌面流程(Rust GUI 或 Qt 壳 + C-ABI)。
- 退出:端到端流程演示通过,无 crash/悬挂。

### S17 — 稳定性与性能(07-19 → 08-01)→ **v0.1.17**
- 单元:miri(可行模块)、内存审计、benchmark 套件(几何/变换/查询
  对 C++ 基线)、CI 加固(nightly/跨平台)。
- 退出:性能报告发布;关键路径无 >2× 退化,退化项有说明。

### S18 — 文档与发布工程(08-02 → 08-15)→ **v0.1.18**
- 单元:用户文档(迁移指南/与 QGIS 行为差异清单)、发布流水线
  (crates.io + 二进制包 + 校验和)、CHANGELOG 汇总。
- 退出:发布流水线演练通过。

### S19 — 1.0 候选评审(08-16 → 08-29)→ **v0.1.19 / 1.0 评审**
- 内容:对照 §2 的 1.0 候选标准逐项验收;满足则进入 1.0 RC 流程
  (新 tag 序列,另行立项),不满足则顺延并公布差距清单。

## 5. 里程碑汇总

| 里程碑 | 版本 | 日期 | 标志 |
| --- | --- | --- | --- |
| M0 仓库基线 | v0.1.0 | 2026-12-06 | 首个 tag,CI 在线 |
| M1 几何完备 | v0.1.3 | 2027-01-17 | 点/线/面 2D 纯数学 + CRS/变换 |
| M2 数据面 | v0.1.6 | 2027-02-28 | 数据模型 + 内存矢量图层 |
| M3 多源 provider | v0.1.8 | 2027-03-28 | CSV + GeoPackage 可读可写 |
| M4 处理与分析 | v0.1.10 | 2027-04-25 | 处理框架 + 距离/面积 |
| **M5 Rust 版 QGIS Server** | **v0.1.12** | **2027-05-23** | **首个独立可部署交付物** |
| M6 GUI 决策 | v0.1.15 | 2027-07-04 | GUI 路线决策书 |
| M7 1.0 候选 | v0.1.19 | 2027-08-29 | 1.0 标准评审 |

## 6. 风险与合规清单

| 项 | 对策 |
| --- | --- |
| **GPL-2.0-or-later 合规** | LICENSE=上游 COPYING 原样;NOTICE 记录上游归属与逐模块来源映射(随 sprint 维护);移植 crate 均声明 GPL-2.0-or-later;FFI 库(LGPL 系)动态链接并随二进制附其许可证;二进制分发义务(S3.1 源码提供)在 M5 前制定方案 |
| Qt 例外条款解释边界 | S15 法务意见前,GUI 壳方案不对外分发;仅源码级集成 |
| 语料保真(丢断言) | 每个 sprint 启动时解析 QTest 文件的宏调用数,与 Rust 断言数对账,差异逐条说明并写入 REPORT |
| 单元边界漂移 | `rust-anything.json` 的 `out_of_scope` 是契约:新增越界必须先改清单再改代码 |
| 进度风险(单人吞吐) | 每 sprint 目标 = 1 个单元;连续两个 sprint 未交付即缩减单元范围(保留 gate 不放宽) |
| 性能倒退 | S17 基准门禁:关键路径 >2× 退化视为未通过 |
