# 更新日志

[English](CHANGELOG.md) · [快速上手](README.zh-CN.md#快速上手)

本项目采用 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 的记录格式和[语义化版本](https://semver.org/lang/zh-CN/)规则。

## [尚未发布]

### 新增

- 在 Git 根目录启动会打开[匿名开发小组](assets/preview-git-zh.svg)。按 `L` 调整工作类型，按 `Enter` 查看模拟补丁、测试结果和下一步交接。没有仓库也能用 `--profile software`。
- 按 `L` 或运行 `imbusy --setup --lang zh` 打开[我的工作](docs/LOCAL-WORK.zh-CN.md)。可选岗位、按 `h` 粘贴表头、按 `v` 改批量和单位，也可改任务名。在预览里用 `s` 保存、`p` 取用。
- `--local` 从表头或文件夹内的名称推荐岗位，`--profile` 直接指定岗位，`--tasks` 显示文本或 Markdown 清单里的名称。发布包附带中英文虚构样例。
- 在按批次模拟的看板或探索里按 `Enter` [查看折线读数](assets/preview-readings-zh.png)，了解两条线的负责人、计算方式和本批最近 90 秒的模拟变化。

- 同一批任务支持两种展示方式。按 `w` 看[看板](assets/preview-kanban-zh.svg)，按 `u` 看[探索](assets/preview-explore-zh.svg)，按 `b` 在同一任务上切换。世界树和故事树同屏联动，80 列终端使用紧凑布局。
- 用 `f` 筛选卡片，`!` 跨项目搜索，`<` 和 `>` 追踪上下游，`End` 恢复跟随当前进度。按 `U` 或 `y` 单看一棵树。
- 按 `;`（暂停时也有效）可跨项目跳到下一个待处理根因、待核对项或阻塞下游的关键任务。顶栏新增可点击的待办提示（`! N 项待处理` / `◇ N 项待核对`），看板和探索提供 `; 下一待办` / `; 待办` 快捷标签，`!` / `F` 查找任务新增可点击的状态筛选（`全部`、`待处理`、`待核对`、`进行中`，可用 `Ctrl+F` 轮换），并展示文件范围与下游影响（`解锁 N 项`）。
- 看板（`w`）卡片新增文件范围、模拟增删行数（`+added −removed`）、上游等待进度（`等待 <负责人> · <pct>%`）、下游影响范围（`影响 N 项`）、进度条阶段标签（中文界面下使用两字中文标签，如 `测试`）以及项目目标完成度条。宽屏任务检视栏使用 `▏` 分隔，在底部台账行（`验收标准`、`文件`与增删行数）上方显示 `影响 N 项后续任务`（根因阻塞项）或 `阶段:`、`验证:`、上游任务实时进度百分比和 `后续任务 · N`。
- 探索（`u`）升级世界树项目牌：增加左侧色条、`已完成/总数` 占比或 `!` 标记，以及带 `╸` 前沿的阶段着色进度条。修复或告警中的项目节点增加脉冲警示环，传送中的交付绘制三点方向彗尾，总览栏增加阶段符号与 `; 待办` 标签，单项目侧栏展示可点击的待办脉搏。故事树为关键节点和已完成任务附加 `★<pct>%` 与 `✓` 尾部徽章，其详情台账在根因阻塞项上显示模拟增删行数和下游影响（`影响 N 项后续任务`）。
- 用 `e` 或 `--scene` 和 `--mode` 分别选择示例和展示方式。用 `--lang zh` 或 `I` 切换中文姓名、任务、菜单和帮助。可以试试[轮播配置](examples/showcase.toml)或[发货示例](examples/world.toml)。
- 审查时可以要求补充测试依据。发货时按订单核对库存、付款回执和快递单号。不同轮次的检查和返工随种子变化。按 `,` 跳到分流或汇合，按 `.` 逐个查看事件。
- `--list --scene <id>` 列出当前示例支持的事件，`--list --mission <id>` 列出任务分工和验收标准。[贡献指南](CONTRIBUTING.zh-CN.md)说明如何复现预览和验证改动。

### 变更

- `BoardFilter::Attention` 保留根因与被动阻塞任务的完整成员集合，同时将根因待处理卡片排在被动阻塞卡片之前。
- `--use-cwd` 现在和 `--local .` 一样匹配当前文件夹，界面不再带入真实目录名和分支名。用 `--no-auto-git` 或 `auto_git = false` 跳过启动识别。详见[本地输入和隐私说明](docs/LOCAL-WORK.zh-CN.md)。
- **示例迁移。** 保留 `simple`、`software`、`parallel`、`handoff` 和 `rush` 五个示例。请用 `--list` 查看新目录，替换旧脚本和 TOML 中的场景与项目 ID。在 Git 根目录以外，默认打开 `rush` 的探索模式，软件开发示例默认打开看板。未手动指定时，团队人数随示例调整。
- 移除双页 Time Atlas 视图。旧别名 `atlas` 和快捷键 `a` 进入世界树。专用布局仍可用 `--board` 选择。配置文件中使用 `mode` 或 `board` 之一。
- 任务窗口使用只读报告。请将 `--personas` 或 TOML `personas` 中原先的产品名换成 `outline`、`patch` 等[报告 ID](README.zh-CN.md#只读任务视图)。旧配色别名仍然可用。
- 开发、持续集成和发布构建使用 [Rust 1.100.1](rust-toolchain.toml) 和锁定的依赖。持续集成另测 Rust 1.88.0。发布包附带项目许可、目标平台的依赖声明和 Rust 标准库声明。

### Rust API

- `ResolvedConfig::launch_in` 在指定目录执行启动识别。`ResolvedConfig::load` 保留显式选择，不随宿主仓库改变。本地岗位新增 `Profile::Software`。
- `App::advance` 推进模拟，`Atlas::for_scene` 创建指定示例的团队。`AtlasSnapshot` 和 `CollabSnapshot` 提供项目、分工和交接信息，以及共享的待办辅助方法（`is_action_root`、`blast_radius`、`upstream_progress`、`triage_summary`、`actionable_projects`）。`InboxFilter`、`AppAction::NextAttention` 与 `AppAction::InboxFilter` 支持跨项目待办跳转和状态筛选。`DisplayMode` 选择主展示方式。
- 报告使用 `PersonaSpec.id`、`BuiltinPersona`、`EventFormat` 和共享渲染器。基准测试覆盖单个团队以及同一批多项目任务的两种展示方式。

### 修复

- 回看日志时隐藏后续命令的结果。全屏报告保留当前返工或审查任务。切换展示方式时保留所选团队与任务。
- 固定种子导出时模拟时钟从零开始。`make preview` 使用仓库配置。SVG 和终端画布按实际列宽处理中文等宽字符。
- 恢复 Rust 1.88.0 对补丁报告的构建支持。锁文件用 Serde 1.0.230 替换 1.0.229。

## [0.1.0] - 2026-12-08

### 新增

- 12 种模拟编程会话、三种分屏布局、键盘导航、团队人数调整和全屏报告。
- 双页协作视图和全景依赖图，展示五个阶段、文件交接动画和合并历史。
- 13 种语言和文件格式的模拟代码、差异及诊断信息。
- TOML 自定义剧本、SVG 导出、用 `--stealth` 隐藏按键提示，以及用 `--use-cwd` 显示目录和分支名。
