# 更新日志

[English](CHANGELOG.md) · [快速上手](README.zh-CN.md#快速上手)

本项目采用 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 的记录格式和[语义化版本](https://semver.org/lang/zh-CN/)规则。

## [尚未发布]

### 新增

- [世界树](assets/preview-world.svg)展示六个并行项目。树根按机构归组，编号树枝显示各项目的进度和文件交接，每个光点代表一个模拟 Agent。按 `u` 打开世界树，`?` 查看图例。
- 用 `--cue fork` 查看分流，用 `--cue join` 查看输入汇合。按英文逗号 `,` 跳到下一个分流或汇合点，暂停时也可用。参见[音乐节配置](examples/world.toml)。
- [另外四个场景](assets/scenes.gif)分别演示日食观测、音乐节直播、数据库迁移和多人游戏上线。共新增 24 个项目、576 项角色任务、27 条交接路线和 8 次跨项目故障。
- 重建、重新同步、回放和回滚都有明确的负责人、复核步骤和修复清单。全屏报告分别展示故障处理进度和原任务记录。
- 用 `e` 或 `--scene` 选择场景。用 `x` 或 `--showcase` 跟随分流、汇合和故障处理直到发布。用 `o` 或 `--tour` 在同一场景内每 9 秒模拟时间切换一次团队。参见[巡演配置](examples/showcase.toml)。
- 用 `--cue` 从指定事件开始，或按 `.` 逐次跳转，暂停时也可用。鼠标点选项目或交接路线，方向键切换团队和锁定 Agent，`End` 恢复跟随。
- `--list --scene <id>` 列出交接路线和可跳转事件。`--list --mission <id>` 按开发阶段列出任务，可用 `-n` 指定团队人数。
- 按 `y` 在 `stories` 依赖树查看当前团队。超过 8 个 Agent，或 3 人以上的团队排不下时，自动收起滚动窗口并标出任务编号。选中任务后按回车看报告，按 `l` 展开分屏。
- [中文贡献指南](CONTRIBUTING.zh-CN.md)介绍场景复现、测试和分享预览时的注意事项。

### 变更

- 开发、CI 和发布构建统一使用 [Rust 1.100.1](rust-toolchain.toml)。锁文件更新了 9 个依赖，CI 和 Make 命令均使用锁定版本。
- 补丁报告恢复对 Rust 1.88.0 的兼容。CI 单独测试这个最低版本，并新增了只有新增行、没有对应删除行时的显示测试。
- 默认视图改为世界树（`world`）。双页模式 Time Atlas 已移除。旧的 `atlas` 配置和 `a` 快捷键会打开世界树。8 个独立剧本和自定义剧本仍默认打开 `stories`。初始人数对每个项目生效，运行中调整人数只影响选中的团队。
- 任务窗口改用只读报告。切换菜单、全屏报告和 SVG 导出共用同一套报告。回看历史时隐藏后续命令的结果。参见[并排审查示例](assets/preview-review.svg)。
- **旧配置需要调整。** `--personas` 和 TOML 的 `personas` 现在使用[报告 ID](README.zh-CN.md#只读任务视图)。请把产品名换成 `outline`、`patch` 等 ID，或删除筛选条件。八套配色已更新，旧主题别名仍可用。
- 二进制打包流程包含项目许可、目标平台对应的依赖许可和 Rust 标准库声明。仓库已补全 Apache 2.0 许可文本。

### Rust API

- 使用 `PersonaSpec.id`、`BuiltinPersona`、`EventFormat` 和共享渲染器接入现有报告。
- `App::advance` 推进整个会话，各团队通过 `Arc<[MissionSpec]>` 共享剧本。基准测试覆盖单团队、Meridian 定时巡览和跨场景巡演。
- `WorldTree::project` 从 `AtlasSnapshot` 提取机构归属、项目分支和交接关系。`CollabStageLayout::WorldTree` 和 `CollabStageLayout::TaskTree` 可以用整个工作区绘图。
- `CollabSnapshot::beats` 提供带时间戳的 `StoryBeat` 事件。`CollabNode::nexus_heat` 和 `pulse` 标记失败和任务状态变化。画布支持逐点设置贝塞尔曲线的笔触，并共享动画时钟。

### 修复

- 固定随机种子后，导出画面使用从零开始的模拟时钟。`make preview` 读取仓库配置，避免把个人设置带入截图。
- 锁文件选用 Serde 1.0.230，替换已撤回的 1.0.229 组件，消除按锁文件安装时的相关警告。
- 80 列终端也能看到跳转键。暂停后回到故障现场时，焦点会跟随当前修复人或复核人。

## [0.1.0] - 2026-12-08

### 新增

- 12 种模拟编程会话、三种分屏布局、键盘导航、团队人数调整和全屏报告。
- 双页协作视图和全景依赖图，展示五个阶段、文件交接动画和合并历史。
- 13 种语言和文件格式的模拟代码、差异及诊断信息。
- TOML 自定义剧本、SVG 导出、用 `--stealth` 隐藏按键提示，以及用 `--use-cwd` 显示目录和分支名。
