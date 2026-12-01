# QGIS → Rust 移植策略

> 事实基础见 `docs/RESEARCH.md`。Phase 0(几何内核单元)已按本策略
> 落地在 `crates/qgis-geometry-rs`,gate 全绿。

## 1. 目标定义

"把 QGIS 移植到 Rust" 的现实含义:**以 QGIS 的行为为规格,逐单元用 Rust
重写 QGIS 的功能层,使每个单元通过 rust-anything 式门禁后接入下游**。
全量 203 万行不可能一次性交付;交付物 = 可持续增长的移植工程 + 每个已
交付单元的可验证正确性 + 本路线图的执行。

## 2. 三层架构决策(核心)

按依赖栈把 QGIS 切成三层,每层用不同策略:

| 层 | 内容 | 策略 |
| --- | --- | --- |
| **A. 纯计算核** | 几何 2D/3D 数学、距离/面积/插值算法、解析器(WKT/WKB/表达式)、数据模型变换 | **原生 Rust 重写**,`forbid(unsafe_code)`,oracle = QGIS 自带 QTest 断言(Phase 0 已验证该路径) |
| **B. 原生 C 依赖栈** | GEOS、GDAL、PROJ、sqlite3/SpatiaLite、libzip、protobuf、zstd… | **保留 C 库,走 FFI**:用既有 Rust 绑定(geos、gdal/rust-gdal、proj、libsqlite3-sys)或自研薄绑定。QGIS 对这些库的调用面是 C API,移植 = 重写调用方,而非重写库 |
| **C. Qt 界面层** | `src/gui`(38.8 万行 Widgets)+ `src/app` | **两条路线,建议 B 路线**:B1 = Rust GUI(slint/egui)重写交互,工作量大;B2(推荐)= **Qt 壳 + Rust 核**:保留 C++/Qt 前端,把 core 的计算与数据路径替换为 Rust 库经 C-ABI(`extern "C"` / `#[no_mangle]` + C header)被 Qt 调用 —— 与 B 层同构,界面零重写,收益(内存安全、服务端无 Qt 依赖)同样拿到 |

关键推论:**Phase 0 之后,移植的主线是 A + B 层;C 层可以最后做、
或用壳方案规避**。QGIS Server 不需要 Qt GUI,是 Rust 化收益最大的
独立交付物。

## 3. 工具链:rust-anything 的 C++ 缺口怎么补

rust-anything 无 C++ 语言插件。按单元性质分三条路:

1. **纯数学、无 C++ 运行时状态**(Phase 0 这类)→ 原生 Rust 移植,
   QGIS 测试断言直接当录制语料(本单元已走通,`kind: native-rust`)。
2. **含 C++ 状态/RAII/模板** → 优先**重构单元边界**使纯计算部分落入
   路线 1;剩下确需 C++ 语义的,编译 QGIS 对应 .o/.so 作为 oracle,
   用 FFI façade 录制输入/输出(等价于 rust-anything 的 record 步骤,
   只是 oracle 换成了编译产物)。
3. **长期** → 给 rust-anything 补 C++ 插件(clang AST 发现单元 +
   gtest 断言提取)。这是投资项,不阻塞前两条路。

反作弊与门禁(held-out、literals、spawns 检查、fmt/clippy/test)
全部沿用,不因 C++ 缺口放宽。

## 4. 分阶段路线图

| 阶段 | 单元(示例 crate) | 规模估计 | 依赖 | 验收 |
| --- | --- | --- | --- | --- |
| **Phase 0** ✅ | `qgis-geometry-rs`(QgsRectangle/QgsPointXY/QgsVector + 数值助手) | C++ ~1,900 行 → Rust ~2,400 行 | 无 | 33 测试 + 61 语料全绿 |
| **Phase 1** | `qgis-geometry-rs` 扩:QgsPoint/QgsPoint3D、QgsGeometry 的 2D 纯数学路径、QgsWktWriter/QgsWkbWriter、表达式解析器;`qgis-crstrans-rs`(PROJ FFI 封装) | C++ ~4 万行 | geos(可选)、proj | QTest 对应文件全移植 |
| **Phase 2** | 数据模型 `qgis-model-rs`(QgsFields/QgsFeature/QgsAttributeTable 纯逻辑)+ `qgis-provider-memory-rs` + delimited-text provider | C++ ~3 万行 | sqlite3(geo package 走 FFI) | provider 读写往返测试 |
| **Phase 3** | 处理框架 `qgis-processing-rs`(算法注册/执行/参数)+ native analysis 算法 | C++ ~5 万行 | Phase 1/2 | QGIS processing 测试子集 |
| **Phase 4** | `qgis-server-rs`:REST/WMS/WFS/WCS/MapServer 端点(无 Qt) | C++ ~4.6 万行的功能子集 | Phase 2/3 + axum 等 | OGC 互操作测试 |
| **Phase 5** | GUI:B2 方案先做 C-ABI 壳(把已 Rust 化的 core 接回 Qt 前端),再评估 slint/egui 重写优先级 | — | Phase 1–3 + 法务对 GPL/Qt 例外的边界意见 | 桌面应用核心工作流 |

节奏:每阶段 = N 个单元,每单元独立过 gate 才接入;阶段之间可并行
(不同 crate 不重叠)。

## 5. 风险与对策

| 风险 | 等级 | 对策 |
| --- | --- | --- |
| 规模膨胀、收益不确定 | 高 | 门禁驱动的增量交付;每单元独立可验证;Phase 4(server)是无 GUI 依赖的最大独立收益点,优先于 Phase 5 |
| GPL-2+ 传染性 + Qt 例外条款的解释边界 | 高 | 移植代码继承 GPL-2.0-or-later(已在 crate 声明);B2 壳的 C-ABI 边界做法律复核;GDAL/GEOS/PROJ 本身是 LGPL,FFI 调用不新增传染 |
| GEOS 语义 1:1 对齐(buffer/union 的容差行为) | 中 | 优先 FFI 用 GEOS 本体(行为天然一致);仅当决定重写时才用 QGIS 测试 + GEOS 测试双 oracle |
| C++ 插件缺失阻塞复杂单元 | 中 | 单元边界重构 + 编译产物 oracle(§3);C++ 插件作为投资项 |
| 浮点语义漂移(如 Phase 0 已抓到的 `qgsDoubleToString` 负精度行为) | 低 | QGIS 断言硬编码数值 + 逐行核对 C++ 实现;每个数值助手配 NaN/±inf/-0 边界自测(已做) |
| 测试移植的人工保真(丢断言) | 低 | 移植脚本化比对:解析 C++ 测试文件的宏调用数 vs Rust 断言数,差异必须逐条说明(Phase 0 已人工全量对照) |

## 6. Phase 0 证明了什么

1. **方法论端到端可行**:清单 + 语料 + 门禁在真实 QGIS 单元上闭环;
2. **QGIS 自带测试可直接当 oracle**,无需先编译 C++ 工程
   (本机无 Qt/GEOS/GDAL 环境,纯 Rust 侧即完成全部验证);
3. **纯计算核与 Qt 壳可干净分离**,C 库调用面与数学核不纠缠;
4. **数值保真必须逐行核对**(本次抓到了 2 处直觉与 C++ 实际行为的
   偏差:`qgsDoubleToString` 负精度语义、`scale` 的上下文敏感结果),
   说明 oracle 测试比"看起来对"可靠。
