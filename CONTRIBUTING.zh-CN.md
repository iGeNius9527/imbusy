# 参与 imbusy 开发

[English](CONTRIBUTING.md) · [项目主页](README.zh-CN.md) · [架构设计（英文）](docs/ARCHITECTURE.md) · [扩展指南（英文）](docs/EXTENDING.md)

一个好演示能让人看清谁在工作、谁在等待，以及还缺哪一步。改清楚一条任务描述，或修好窄窗口里一列错位的文字，都是有用的贡献。

## 复现一个场景

准备好 Git 和 [rustup](https://rustup.rs/)。仓库使用 [Rust 1.100.1](rust-toolchain.toml)，包含 Clippy 和 rustfmt。下面的命令会演示仓库发现同一笔付款有两张回执，正在排查原因。

```sh
git clone https://github.com/iGeNius9527/imbusy.git
cd imbusy
rustup toolchain install --no-self-update
cargo run --release --locked -- --config config/config.example.toml --scene rush --mode explore --cue replay -n 8 --seed 42 --lang zh
```

按空格暂停，按 `b` 在看板上定位同一项任务，回车查看当前报告，`Esc` 返回。反馈问题时，请附上启动命令、版本或提交号、操作系统、终端名称、窗口列数和行数、按键顺序，并说明预期结果和实际表现。请隐去私人路径、分支名和账户信息。涉及安全问题时请参阅[安全反馈说明](SECURITY.md)。

## 从哪里开始

| 想改什么 | 可以先看 |
| --- | --- |
| 我的工作 | 从[岗位流程](src/local/workflow.rs)、[关键词匹配](src/local/recognize.rs)和[批次计数](src/local/ledger.rs)入手，试用[本地业务指南](docs/LOCAL-WORK.zh-CN.md)。 |
| 独立项目 | 复制[示例 TOML](examples/custom_mission.toml)，用 `--config` 加载。 |
| 协作场景或文件交接 | 从[场景定义](src/content/atlas/scenes.rs)选一个文件，跟到[交付状态机](src/sim/atlas/delivery.rs)。 |
| 两种展示方式 | 从[共享任务分工](src/collab/work.rs)入手，对照[看板](src/ui/views/kanban_flow.rs)和[双树联动](src/ui/views/world/explore.rs)。 |
| 世界树 | 对照[项目关系](src/collab/world.rs)和[渲染逻辑](src/ui/views/world/mod.rs)。试试[订单配置](examples/world.toml)，按英文逗号 `,` 在分流和汇合点之间跳转。 |
| 角色任务或报告 | 对照[发货角色分工](src/content/atlas/scenes/rush.rs)和[报告目录](src/agents/catalog.rs)。 |
| 视图和配色 | 参考[扩展指南](docs/EXTENDING.md)，分别检查深色和浅色主题。 |

模拟器应能离线运行。命令、补丁和测试结果只用于展示。播放进度使用可复现的模拟时钟，持续写入的历史记录要有容量上限，保留项目对 `unsafe_code` 的禁用设置。

## 提交拉取请求前

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo doc --locked --no-deps
```

- 输入测试请使用虚构的表头、仓库和任务名。在数据行、路径、分支后缀和工程清单里各放一个独特的测试值，检查它们不会出现在终端、保存的方案或导出图中。只有主动提供的显示名称可以保留原文。可参考 [Git 识别测试](tests/local_git.rs)。安装 Python 3 后运行 `make preview-work`，更新 Git 示例、设置页和盘点看板预览。
- CI 还会测试 [Cargo.toml](Cargo.toml) 声明的最低 Rust 版本。要复现这项检查，先运行 `rustup toolchain install 1.88.0 --profile minimal`，再运行 `cargo +1.88.0 test --locked --all-targets`。
- 行为有变化时补上回归测试。改动渲染或模拟逻辑后，可以运行 `cargo run --release --locked --example bench_resource`，比较单个团队和同一批多项目任务在看板、探索两种方式下的耗时。结果不含终端输出时间。
- 界面改动请在 80×24 和 144×40 下试用中英文界面。选定任务后暂停，来回切换两次展示方式，核对负责人、进度和交接对象。检查字符对齐、键盘导航，以及全屏报告与导出图里的 `DEMO` 标识。用 `make preview-world` 更新世界树预览，或用 `make preview` 更新全部 SVG，再检查差异。
- 使用虚构数据与原创布局、文案和图形。请勿把真实会话、厂商标志和产品截图放进预览。引入第三方材料时，注明来源、版本、许可与再分发条件。[打包脚本](scripts/package_release.py)会按目标平台收集许可声明。
- 命令或快捷键变更时，同步更新[中文说明](README.zh-CN.md)和[英文说明](README.md)。在拉取请求里附上复现步骤，便于他人验证。

## 许可

向 imbusy 贡献代码或其他内容，即表示同意接收者可选择按 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 许可使用你的贡献。
