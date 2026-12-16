<div align="center">

# imbusy

**你负责摸鱼，终端负责看起来很忙。消耗 0 个 Token。**

[English](README.md) · [快速上手](#快速上手) · [演示场景](#演示场景) · [快捷键](#常用快捷键) · [参与贡献](CONTRIBUTING.zh-CN.md)

</div>

**imbusy** 是一款离线终端屏保，模拟多支编程 Agent 团队并行开发。看它们写补丁、排查失败的测试，在六个项目之间交接文件。无需 API Key，不调用大模型，也不会执行屏幕里的命令或真的发布项目。

![时间之书的四个场景。多个团队重建日食图像、同步音乐节字幕、回滚数据库迁移，再重放一段联机游戏。](assets/scenes.gif)

四个舞台准备开演。音频、灯光都已就绪，直播却卡在 **99%**。原来字幕慢了 8 帧。按下英文句号 `.`，看看下一棒交给谁。

[看洋流交接动画](assets/atlas.gif) · [放大看时间之书](assets/preview-atlas.svg) · [看 20 个窗口一起忙](assets/preview-swarm20.svg) · [看看浅色主题](assets/preview-kanban-light.svg)

## 快速上手

安装 Git 和 [Rust 工具链](https://rustup.rs/)（Rust 1.88 或更高版本，含 Cargo），在任意目录运行下面两条命令。第一条从 GitHub 安装当前版本，第二条让 **48 个模拟 Agent** 开始巡演。

```sh
cargo install --locked --git https://github.com/iGeNius9527/imbusy.git imbusy
imbusy --showcase -n 8 --seed 42
```

已经克隆仓库的话，也可以[从源码直接运行](#从源码构建)。构建完成后即可离线使用。程序界面目前为英文。建议选择真彩色终端和支持盲文点阵的等宽字体。**80×24** 能看全六支团队和最多七条交接路线。**144×40** 还能同屏查看选中 Agent 的报告与修复清单。

| 先试试这几步 | 按键 |
| --- | --- |
| 暂停，再跳到下一次故障或发布 | 空格，再按 `.` |
| 选一个场景，从头开始 | `e` 打开菜单，`↑` `↓` 选择，回车确认 |
| 选团队，打开一个 Agent 的报告 | `←` `→` 选团队，`↑` `↓` 选人，回车查看 |
| 返回总览，或从主界面退出 | `Esc` 返回，`q` 退出 |

### 演示场景

`--showcase` 从日全食开始。镜头先跟着处理故障的 Agent，再转向复核人，等六支团队全部交付后才进入下一场。按 `x` 停止或继续巡演。想直接看预览里的音乐节，运行 `imbusy --scene festival --cue resync`，从字幕慢了 8 帧的那一刻开始。

| 场景 | 看哪段协作 | 直接进现场 |
| --- | --- | --- |
| `eclipse` 追逐日全食 | 12 座观测站合成日冕图。重建损坏的曝光文件，再排查 07 号站的拼接缝 | `imbusy --scene eclipse --cue rebuild` |
| `festival` 午夜返场 | 四个舞台共享节拍。音频、灯光和字幕三路汇合，再补回缺失的第 218 段 | `imbusy --scene festival --cue resync` |
| `cutover` 最后一次写入 | 64 个分片迁移时发现键冲突。试读延迟达 920 毫秒，切换组撤回两份输入再复核 | `imbusy --scene cutover --cue rollback` |
| `skyward` 浮空群岛 | 联机两端的世界状态不一致，从第 6144 步重放，校准大厅时钟后开放 128 人联机 | `imbusy --scene skyward --cue replay` |
| `meridian` 海陆星图 | 浮标数据交给海图和码头团队，夜车独立发版，天文馆等待新星表 | `imbusy --scene meridian --cue handoff` |

五个场景共 **30 个项目**。前四个场景各有 4 家机构、6 支团队和两次跨项目故障。它们的 24 个项目各有 24 项不同的角色任务，共 **576 项**。用 `-n 24` 看满编的 144 个 Agent，或用 `-n 1` 看每个团队如何由一个 Agent 兼顾修复和复核。

前四个场景可用 `--cue incident` 直达首次跨项目故障。五个场景都支持用 `--cue release` 跳到最终交付。跳转会推进模拟时钟，保留沿途的交接版本和任务记录。按 `e` 浏览场景，再按 `Esc` 可保留当前进度。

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

启动时指定 `--board stories` 等单团队视图，只运行一个项目。8 个独立剧本和自定义剧本默认打开依赖树。在时间之书里选中这些剧本时，会占用 Meridian 中 `night-rail` 的独立位置。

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

`--eco` 将刷新率限制在 8 FPS 并放慢播放。`--stealth` 隐藏快捷键，同时保留 `DEMO` 标识。公开演示建议使用内置场景。`--use-cwd` 可能在屏幕和 SVG 截图中显示当前目录名和 Git 分支。分享前请检查配置里的 `use_cwd` 和自定义名称。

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

在仓库根目录试试[自定义剧本](examples/custom_mission.toml)或[巡演配置](examples/showcase.toml)。后两条命令分别捕捉切主回滚和洋流数据穿过书脊的瞬间，将画面写入指定的 SVG 文件后退出。

```sh
cargo run --release --locked -- --config examples/custom_mission.toml
cargo run --release --locked -- --config examples/showcase.toml --scene cutover --cue rollback --seed 42 --width 144 --height 40 --dump-svg rollback.svg
cargo run --release --locked -- --tour -n 8 --seed 42 --width 144 --height 40 --advance-ms 8050 --dump-svg busy.svg
```

需要复现截图时，用 `--seed` 固定随机种子。模拟时钟会从 `00:00:00` 开始，再用 `--advance-ms` 推进到指定时刻。

常用设置见[配置模板](config/config.example.toml)。用 `--config <路径>` 指定 TOML 文件。省略时，程序会查找 `$XDG_CONFIG_HOME/imbusy/config.toml`。未设置 `XDG_CONFIG_HOME` 时，会查找 `$HOME/.config/imbusy/config.toml`。运行 `imbusy --help` 查看全部参数。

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

[贡献指南](CONTRIBUTING.zh-CN.md) · [更新日志](CHANGELOG.zh-CN.md) · [架构设计（英文）](docs/ARCHITECTURE.md) · [添加任务和视图（英文）](docs/EXTENDING.md) · [安全问题反馈（英文）](SECURITY.md)

画面中的团队和事件均为虚构。本项目独立开发，与第三方编程工具厂商无关联。你可以选择 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 协议使用本项目。第三方组件沿用其各自的许可条款。
