<div align="center">

# imbusy

**你负责摸鱼，终端负责看起来很忙。消耗 0 个 Token。**

[English](README.md) · [快速上手](#快速上手) · [从源码构建](#从源码构建) · [常用快捷键](#常用快捷键)

</div>

把 `imbusy` 放到副屏上，去接杯水。走之前，四个舞台准备同时开演。回来时音频和灯光已经就位，直播却卡在 **99%**。原来字幕慢了 8 帧，三支团队正在等下一个重拍。

**你真正要做的需求，依然安稳地躺在待办里。**

![日全食底片重建、音乐节字幕同步、数据库回滚和浮空岛联机回放的 20 秒终端实录剪辑](assets/scenes.gif)

`imbusy` 是个离线终端屏保。屏幕上的代码、命令、测试和文件交接都由本地剧本模拟。**无需 API Key，不调用大模型，消耗 0 个 Token。** 它不会执行演示里的命令，也不会修改你的项目。

[看洋流交接动画](assets/atlas.gif) · [放大看时间之书](assets/preview-atlas.svg) · [看 20 个窗口一起忙](assets/preview-swarm20.svg) · [看看浅色主题](assets/preview-kanban-light.svg)

## 快速上手

安装 [Rust 和 Cargo](https://rustup.rs/)（Rust 1.88 或更高版本），在仓库根目录运行以下命令。

```sh
cargo run --release --locked -- --showcase -n 8 --seed 42
```

要在任意目录使用下面的 `imbusy` 命令，可先运行 `cargo install --locked --path .`。构建完成后可以离线运行。建议使用真彩色终端和支持盲文点阵的等宽字体。**80×24** 能看全六个项目和最多七条交接路线。**144×40** 还能同时查看代码、修复清单和交接状态。

### 五个场景，选一场开演

`--showcase` 从日全食开始，镜头会跟着故障负责人和复核人走。六个项目全部交付后，才会翻到下一场。想慢慢看，按空格暂停，再按英文句号 `.` 跳到下一个故障或发布。按 `Enter` 查看当前任务报告，`Esc` 返回，`q` 退出。

| 场景 | 看哪段协作 | 直接进现场 |
| --- | --- | --- |
| `eclipse` 追逐日全食 | 12 座观测站合成日冕图。重建损坏的曝光文件，再排查 07 号站的拼接缝 | `imbusy --scene eclipse --cue rebuild` |
| `festival` 午夜返场 | 四个舞台共享节拍。音频、灯光和字幕三路汇合，再补回缺失的第 218 段 | `imbusy --scene festival --cue resync` |
| `cutover` 最后一次写入 | 64 个分片迁移时发现键冲突。试读延迟达 920 毫秒，切换组撤回两份输入再复核 | `imbusy --scene cutover --cue rollback` |
| `skyward` 浮空群岛 | 联机两端的世界状态不一致，从第 6144 步重放，校准大厅时钟后开放 128 人联机 | `imbusy --scene skyward --cue replay` |
| `meridian` 海陆星图 | 浮标数据交给海图和码头团队，夜车独立发版，天文馆等待新星表 | `imbusy --scene meridian --cue handoff` |

五个场景共 **30 个项目**。前四个场景各有 4 家机构、6 支团队和两次跨项目故障。它们的 24 个项目各有 24 项不同的角色任务，共 **576 项**。用 `-n 24` 看满编的 144 个 Agent，或用 `-n 1` 看每个团队如何由一个 Agent 兼顾修复和复核。另有 8 个独立剧本，运行 `imbusy --list` 查看全部。

按 `e` 浏览场景，按回车从头开始，按 `Esc` 保留当前进度。回到总览后，用左右方向键切换团队。指定 `--cue incident` 可直达首次跨项目故障，`--cue release` 可看最终交付。跳转会推进模拟时钟，保留沿途的交接版本和任务记录。也可以直接加载[巡演配置](examples/showcase.toml)。

### 跟着一个文件翻页

直接运行 `imbusy` 会打开 **Time Atlas（时间之书）** 的 Meridian 场景。只想在这一场里看各项目进展，可以开启定时翻页。

```sh
imbusy --tour -n 8 --seed 42
```

每个项目 8 个 Agent，一共 48 个。默认人数在 2 到 20 之间随机选取，`-n` 指定每个项目的初始人数。`o` 开关定时翻页，每 9 秒模拟时间换一个项目。按 `←` `→` 手动接管，按 `↑` `↓` 锁定 Agent，回车看完整报告。

先看左上角的 **Current vectors**。经度跨过 180° 时，洋流方向翻转，测试失败。右页的地图团队已经做完自己的任务，进度却停在 **99% HOLD**。等重试通过，跟着金色光点穿过书脊。翻到右页后，`currents.bin` 到达，接收方才能合并。

| 左页 · Meridian | 交付内容 | 右页 · 合作方 |
| --- | --- | --- |
| `tidal-core` 融合浮标读数 | `currents.bin` 洋流矢量 | Pelagos 的 `reef-atlas` 拼接海底测绘图 |
| `tidal-core` 发布潮汐表 | `tides.csv` 潮汐窗口 | Pelagos 的 `port-flow` 安排泊位和吊机 |
| `star-vault` 从玻璃底片重建星表 | `stars.arrow` 星表 | Parallax 的 `lumen-dome` 同步 12 台天文馆投影仪 |
| `night-rail` 编排跨时区夜车 | 独立发布 | 其他项目阻塞时照常推进 |

彩色线束表示各组 Agent 的进度。实线是已完成的部分，虚线是后续工作。单击项目名或交接路线两端可以切换团队。按 `y` 进入当前团队的依赖树，按 `a` 回到总览，其他团队一直在后台推进。

### 只围观一个团队

```sh
imbusy -n 10 --board stories --mission nebula-db --seed 42
```

留意 [**Batch writes**](assets/imbusy.gif)。日志回放时校验和对不上，这个任务会变红，5 个下游任务跟着阻塞。按空格暂停，按 `w` 查看看板，或按 `i` 查看工单。再按空格，观察[自动重试](assets/preview-retry.svg)。没受牵连的任务会继续推进。

启动时指定 `--board stories` 等单团队视图，只运行一个项目。单独指定旧剧本或自定义剧本也会沿用依赖树。在时间之书里选择这类剧本时，它会替换 `night-rail` 所在的独立位置。

## 今天想显得有多忙？

```sh
# 20 个窗口铺满屏幕，工位上只坐了你一个人
imbusy -n 20 --layout grid --board minimal --eco

# 左边看任务交接，右边看代码差异
imbusy -n 2 --layout grid --board minimal --personas patch,sidebar --mission nebula-db --seed 9

# 发布会快到了，临时拉个团队剪片子
imbusy --mission lumina-film --board workflow --theme light

# 列出全部场景，再看迁移路线和切换组的 24 项任务
imbusy --list
imbusy --list --scene cutover
imbusy --list --mission zone-flip -n 24
```

`--eco` 把刷新率限制在 8 FPS，适合在副屏常驻。加上 `--use-cwd` 可以用当前目录名和 Git 分支做演示标签。分享屏幕前，请留意这些名称是否适合公开。用 `--stealth` 隐藏快捷键时，仍会保留 `DEMO` 标识。

<details>
<summary><b>展开查看 9 种协作视图和截图</b></summary>

同一批任务可以从不同角度看。切换依赖树、看板或工单时，刚才的事故还在现场。

| 视图 | 能看到什么 |
| --- | --- |
| [`atlas`](assets/preview-atlas.svg) | 时间之书，六个并行项目、三到四家机构和跨团队交付 |
| [`stories`](assets/preview.svg) | 从接单到合并的任务依赖树 |
| [`book`](assets/preview-book.svg) | 左右两页任务，中间显示交接进度 |
| [`observatory`](assets/preview-observatory.svg) | 整个团队的依赖关系全景图 |
| [`kanban`](assets/preview-kanban-light.svg) | 工单在四列看板上流转 |
| [`issues`](assets/preview-retry.svg) | 优先级、负责人和阻塞来源 |
| `workflow` | 各阶段的输入、输出和传递过程 |
| `dock` | 任务分屏和右侧进度栏 |
| [`minimal`](assets/preview-swarm20.svg) | 把整个屏幕留给任务窗口 |

</details>

## 常用快捷键

| 按键 | 作用 |
| --- | --- |
| 空格 | 暂停或继续 |
| `e` 或 `s` 再按 `6` | 选场景，回车从头开始，`Esc` 返回 |
| `x` / `o` | 跟随事故跨场景巡演，或在当前场景内定时翻页。再按一次停止 |
| `n` / `N` | 从头开始下一场或上一场 |
| `.` | 跳到下一次故障或发布，Meridian 中跳到下一次交接。暂停时也可用 |
| `a` | 打开时间之书或切回依赖树 |
| `←` `→` / `↑` `↓` | 在时间之书中切换项目或锁定 Agent，其他视图里移动焦点 |
| `Tab` / `Shift+Tab` | 切换到下一个或上一个 Agent |
| `z` 或回车 | 放大当前任务或还原分屏 |
| `y` / `w` / `i` / `f` | 依赖树、看板、工单、工作流 |
| `b` / `B` | 正向或反向切换全部 9 种视图 |
| `s` | 打开切换菜单，方向键预览，回车确认，`Esc` 取消 |
| `p` / `P` | 切换当前窗口的任务报告 |
| `m` / `l` | 切换项目剧本或分屏布局。在总览按 `l` 会展开当前团队 |
| `+` / `-` / `r` | 给当前项目加人、减人或随机重组团队 |
| `d` / `t` | 切换深浅色或轮换主题 |
| `[` / `]` | 放慢或加快演示 |
| `PgUp` / `PgDn` / `End` | 翻阅日志或回到最新记录。在总览按 `End` 恢复跟随关键任务 |
| `?` / `q` | 查看帮助或从主界面退出 |

也可以用鼠标点选窗口，滚轮翻看记录。只想盯着一个任务时，先按 `z` 再按 `c`。反过来按 `c`、`z` 即可恢复分屏。

## 从源码构建

准备好 Git、Rust 1.88+ 和 Cargo，在终端运行以下命令。

```sh
git clone https://github.com/iGeNius9527/imbusy.git
cd imbusy
cargo build --release --locked
cargo run --release --locked -- --showcase -n 8 --seed 42
```

macOS 和 Linux 的可执行文件在 `./target/release/imbusy`，Windows 在 `.\target\release\imbusy.exe`。可以直接运行，也可以在仓库根目录执行 `cargo install --locked --path .`，将 `imbusy` 安装到 Cargo 的可执行文件目录。

### 自定义剧本和导出截图

在仓库根目录试试[自定义剧本](examples/custom_mission.toml)，或直接导出 SVG 截图。后两条命令分别捕捉切主回滚和洋流数据穿过书脊的瞬间，直接写入 SVG。

```sh
cargo run --release --locked -- --config examples/custom_mission.toml
cargo run --release --locked -- --config examples/showcase.toml --scene cutover --cue rollback --seed 42 --width 144 --height 40 --dump-svg rollback.svg
cargo run --release --locked -- --tour -n 8 --seed 42 --width 144 --height 40 --advance-ms 8050 --dump-svg busy.svg
```

常用设置见[配置模板](config/config.example.toml)。`--dump-svg` 会写入指定路径。运行 `imbusy --help` 查看全部参数。

## 只读任务视图

<details>
<summary><b>展开查看 12 种编程视图和 4 种创作视图</b></summary>

[12 种编程视图同屏](assets/preview-agents.svg) · [代码修改前后对照](assets/preview-review.svg)

按 `s` 再按 `4`，为当前窗口选择任务报告。启动时用 `--personas outline,patch,queue` 可以限定初始选项。

| 视图 ID | 主要用途 |
| --- | --- |
| `outline` | 查看记录中的文件读取、修改和命令次数。 |
| `panel` | 核对交付文件、负责人、分支和增删行数。 |
| `steps` | 跟踪接收、计划、执行、验证和交付五个阶段。 |
| `compact` | 用一行显示阶段、文件和改动，为日志留出空间。 |
| `sidebar` | 宽屏下在左侧固定任务、负责人、交接信息和文件。 |
| `journal` | 按编号追踪操作和本轮任务用时。 |
| `cards` | 查看最近一条命令，区分通过、失败和等待结果。 |
| `queue` | 追踪上游交付来源和当前输出文件。 |
| `rail` | 用小图查看最近 16 条事件的类别。 |
| `patch` | 宽屏并排查看修改前后的代码，窄屏自动改为单栏。 |
| `shell` | 从精简日志中查阅模拟命令及输出。 |
| `thread` | 跟踪负责人之间的交接和当前依赖阶段。 |

`lumina-film` 和 `nova-keynote` 还支持文稿、图像、分镜和音轨四种创作视图，分别使用 `script`、`image`、`video` 和 `audio`。

</details>

## 参与贡献与开源协议

[贡献指南](CONTRIBUTING.md) · [架构设计](docs/ARCHITECTURE.md) · [添加任务和视图](docs/EXTENDING.md) · [界面与发布审查](docs/AGENT-REVIEW.zh-CN.md)

本项目独立开发，与第三方编程工具厂商无关联。你可以选择 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 协议使用本项目。第三方组件沿用其各自的许可条款。
