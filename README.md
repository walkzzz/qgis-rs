# qgis-rs — QGIS → Rust 移植

把桌面 GIS 系统 QGIS 3.44(约 203 万行 C++)按
[rust-anything](https://github.com/) 的单元化方法论(每个单元一个
`<unit>-rs` crate,`rust-anything.json` 清单 + `cases.jsonl` 录制语料 +
fmt/clippy/test 门禁)逐单元移植到 Rust 的工程。

## 当前状态

| 阶段 | 内容 | 状态 |
| --- | --- | --- |
| Phase 0 | 几何内核单元 `qgis-geometry-rs`:`QgsRectangle` / `QgsPointXY` / `QgsVector` + 数值助手,纯 IEEE-754 数学 | ✅ 完成,gate 全绿(33 测试 + 61 语料) |
| Phase 1 | 纯计算核扩展(几何 2D 运算、数据模型、PROJ FFI) | ⏳ 计划见 `docs/STRATEGY.md` |
| Phase 2+ | provider / processing / server / GUI | ⏳ 计划见 `docs/STRATEGY.md` |

## 目录

```
qgis-rs/
├── Cargo.toml                      # workspace
├── LICENSE                         # GPL-2.0 全文(上游 QGIS COPYING 原样副本)
├── NOTICE.md                       # 上游归属 + 模块→来源映射
├── ROADMAP.md                      # 远期路线:0.1.x 版本规则 + S0–S19 sprint 计划
├── CHANGELOG.md
├── crates/
│   └── qgis-geometry-rs/           # Phase 0 移植单元
│       ├── rust-anything.json      # 单元清单(schema rust-anything/bridge@1)
│       ├── cases.jsonl             # 61 条录制用例
│       ├── REPORT.md               # gate 报告(覆盖/未覆盖/近似)
│       ├── src/
│       │   ├── lib.rs              # 公开 API 层(forbid unsafe)
│       │   └── port/{num,point,vector,rectangle}.rs  # 移植体,按 C++ 源文件分模块
│       └── tests/
│           ├── qgis_suite.rs       # QGIS 自带测试的 1:1 移植(22 个方法)
│           └── cases_replay.rs     # 语料回放(record/diff 的 diff 侧)
└── docs/
    ├── RESEARCH.md                 # 两个项目的深度研究结论
    └── STRATEGY.md                 # QGIS→Rust 移植策略与路线图
```

## 快速验证

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

## 许可证

QGIS 是 **GPL-2.0-or-later**;各移植 crate 是其衍生作品,继承同一许可证
(与 ffmpeg-rs 先例一致)。
