<div align="center">

# imbusy

**你负责摸鱼，终端负责看起来很忙。消耗 0 个 Token。**

[English](README.md) · [快速上手](#快速上手) · [我的工作](#我的工作) · [演示场景](#演示场景) · [快捷键](#常用快捷键) · [参与贡献](CONTRIBUTING.zh-CN.md)

</div>

**imbusy** 是一款离线运行的终端屏保，模拟多位智能助手协同工作。谁在修问题、谁在等交接、什么时候能发货，都能在屏幕上看清。可以播放内置示例，也可以用自己熟悉的任务名称。进度和数量均为模拟数据。无需 API 密钥，不调用大模型，也不连接项目管理系统。

![从修复重复下单到跨公司发货，在看板与探索之间切换](assets/scenes.gif)

[任务看板](assets/preview-kanban-zh.svg) · [探索模式下的同一项任务](assets/preview-explore-zh.svg) · [四家公司协同发货](assets/preview-rush-zh.svg)

## 快速上手

安装 Git 和 [Rust 与 Cargo](https://rustup.rs/)。源码构建支持 Rust 1.88.0 及以上版本。

```sh
cargo install --locked --git https://github.com/iGeNius9527/imbusy.git imbusy
imbusy --scene software --mode kanban --seed 42 --lang zh
```

顾客连点两次下单按钮，系统生成了两笔订单。在「开发中」找到**程浩**的「修复重复下单」卡片。按 `Space` 暂停，再按 `b`，看看这张卡片在树上的位置。按 `>` 顺着任务往后走，谁还在等程浩修好这个问题？再按一次 `b`，就能在看板上找到刚选中的任务。

### 同一批任务，两种展示方式

| 按键 | 展示方式 | 怎么看 |
| --- | --- | --- |
| `w` | **看板** | 从「待开始」看到「开发中」「测试与审查」和「已完成」。无需逐个打开日志，卡片即可显示任务类型、负责人、受阻原因、文件范围、模拟增删行数、上游等待进度及下游影响（`影响 N 项`）。按 `f` 筛选未完成、需处理或待核对的任务。 |
| `u` | **探索** | 左侧**世界树**展示公司、项目进度牌、阻塞光晕与传送轨迹。选择一个项目，右侧**故事树**同步显示负责人、依赖关系、关键任务、核对节点与验收检查。 |

按 `b` 或点击顶部的模式名称即可切换。两种视图共用同一时钟、项目、选中任务和进度。顶部待办提示（`! N 项待处理` / `◇ N 项待核对`）与两种视图保持同步：按 `;` 可直接跳到跨项目的下一个待处理或待核对任务，按 `!` 可搜索并按状态筛选。建议使用 **144 × 40** 左右的终端。缩到 **80 × 24** 时，左侧改用紧凑的项目层级，为右侧任务树留出空间。按 `Enter` 可展开单个任务的详细报告。

### 我的工作

**在 Git 项目里**，进入含 `.git` 的目录，运行 `imbusy --lang zh`，就会打开一个 8 人小组的[软件开发看板](assets/preview-git-zh.svg)。比如，检测到 `Cargo.toml` 和 `fix/…` 分支时，会演示 Rust 项目修复重复导入的问题。按 `Enter` 查看示例补丁、模拟测试和下游交接。按 `L` 后用 `←` / `→` 切换任务类型。

界面只展示 Rust、测试目录、持续集成等通用线索。项目名、分支、文件路径、代码和测试结果都来自演示模板。程序不会运行 Git 命令。用 `--no-auto-git` 跳过自动识别，或用 `--profile software` 直接看通用开发示例，无需读取仓库。

```sh
imbusy --lang zh --setup --local .
imbusy --lang zh --profile software --mode explore
imbusy --lang zh --no-auto-git
```

**想演示仓库里的一班工作**，按 **大写 `L`** 或运行 `imbusy --setup --lang zh`。用 `↑` / `↓` 选岗位，按 `v` 输入本批数量，例如 `80 箱`，然后回车。按 `0` 改标题，按 `1` 到 `5` 改任务名。预览满意后按 `Enter` 开始。按 `e` 随时回到五个演示场景。

[设置一个小组](assets/preview-setup-zh.svg) · [库存盘点看板](assets/preview-work-zh.svg) · [查看折线读数](assets/preview-readings-zh.png)

比如小周清点了 **120 个库位**，小雨已核对 **40 个**，还剩 **80 个**待复核。在看板或树上按 `Enter`，用 `←` / `→` 回看每个时刻，能看到两条线各自对应的任务、负责人和计算方式。

```sh
imbusy --lang zh --profile warehouse --volume 120
imbusy --lang zh --setup --local examples/stock.zh-CN.csv
imbusy --lang zh --profile packing --tasks examples/packing.zh-CN.txt --mode explore
```

在「我的工作」里按 **`h`** 粘贴一行表头，或按 **`o`** 粘贴表格或文件夹路径。程序在本机匹配关键词，推荐岗位，界面隐藏原始名称、路径和表中数字。按 **`T`** 则会**直接显示清单里的标题和任务名**。可以先拿仓库附带的[空白盘点表头](examples/stock.zh-CN.csv)和[打包清单](examples/packing.zh-CN.txt)试用。详见[文件识别、保存与隐私说明](docs/LOCAL-WORK.zh-CN.md)。

### 演示场景

按 `e` 打开选择器，用 `↑` 或 `↓` 选示例，按 `←` 选看板，按 `→` 选探索。也可以用 `w` 或 `u` 直接选择展示方式。按 `Enter` 确认，按 `Esc` 取消。换示例会启动对应的模拟，只换展示方式会保留原进度。

| 示例 | 演示内容 | 项目数 × 每组人数 |
| --- | --- | ---: |
| `simple` · 店铺促销短片 | 写周末优惠文案、画分镜、剪短片，三人接力完成。 | 1 × 3 |
| `software` · 订单系统升级 | 复现重复下单，修复重试逻辑，补回归测试，审查后上线。 | 1 × 8 |
| `parallel` · 开店准备 | 接单、库存和通知团队各自准备，互不等待。 | 3 × 5 |
| `handoff` · 接单与备货 | 销售交出订单清单，库存团队按单留货。 | 2 × 5 |
| `rush` · 从下单到发货 | 商店、银行、仓储公司和快递公司共同完成打包、揽件和通知。 | 6 × 8 |

在 Git 根目录以外，默认打开「从下单到发货」的探索模式。手动选择的场景始终优先。`--scene software` 会打开内置「订单系统」看板。五个示例都支持两种展示方式。用 `-n` 指定**每个项目**的人数，范围为 1 至 24。

```sh
imbusy --list --lang zh
imbusy --list --mission order-service --lang zh
imbusy --list --scene rush --lang zh
imbusy --scene rush --mode explore --cue fork --seed 42 --lang zh
imbusy --scene rush --mode kanban --cue replay -n 24 --seed 42 --lang zh
imbusy --showcase --mode explore --seed 42 --lang zh
```

**跟着一批订单走一遍。** 在[分头处理](assets/preview-world.svg)时，商店把商品清单发给库存团队，把应付金额发给银行。等[两份结果汇合](assets/preview-join.svg)，仓库只打包有货且已付款的订单。[一笔付款收到两张回执](assets/preview-rush-zh.svg)时，先去重，再核对，之后才能继续打包。用种子 `42` 开始，首批 1,200 笔订单中，1,130 笔备好了货，1,153 笔付了款，同时满足这两个条件的有 1,086 笔。

在软件开发示例里加上 `--cue changes` 可以直接看[审查员要求补充测试依据](assets/preview-review.svg)。后续轮次的检查和返工会变化。固定种子、示例和人数即可重现同一过程。

## 常用快捷键

| 按键 | 作用 |
| --- | --- |
| `L` | 打开「我的工作」预览或编辑一个小组。在预览里按 `s` 保存方案，按 `p` 取用 |
| `e` · `n` / `N` | 选择示例与展示方式，或切换到下一个 / 上一个示例 |
| `w` / `u` · `b` | 看板 / 探索，或在两者间切换 |
| `f` | 从探索打开看板，在看板里轮换筛选条件，也可以直接点击筛选项 |
| `;` | 跨项目跳到下一个待处理问题、待核对项或阻塞下游的关键任务，暂停时也有效 |
| `!` 或 `F` | 跨项目搜索人名、任务或文件，支持点击状态筛选（`全部`、`待处理`、`待核对`、`进行中`，`Ctrl+F` 轮换），并显示文件范围与下游影响（`解锁 N 项`）。`Enter` 定位，`Esc` 取消 |
| `←` `→` / `↑` `↓` | 在看板上换列、选卡片，在探索里换项目、选负责人 |
| `PgUp` / `PgDn` | 在两种模式下切到上一个 / 下一个项目，在详情中翻阅日志 |
| `Tab` / `Shift+Tab` | 选择下一个 / 上一个任务 |
| `<` / `>` | 追溯上游 / 跟进下游 |
| `Enter` 或 `z` · `End` | 打开或关闭任务报告。`End` 恢复跟随当前进展 |
| `U` / `y` · `u` | 单看世界树 / 故事树，之后恢复双树同屏 |
| `Space` · `.` / `,` | 暂停或继续。跳到下一件事 / 下次分流或汇合，暂停时也有效 |
| `x` / `o` | 轮播五个示例 / 巡看当前示例的各个项目。再按一次停止 |
| `I` · `?` · `q` | 切换中英文、显示帮助或从主界面退出 |

<details>
<summary>更多操作与兼容选项</summary>

按 `s` 打开高级设置。`l` 平铺报告，`p` / `P` 更换当前报告样式，`PgUp` / `PgDn` 翻阅日志。按 `c` 切换界面装饰，`d` 切换明暗，`t` / `T` 更换主题，`[` / `]` 调整速度。按 `+` / `-` 调整当前团队人数，`r` 重新生成当前团队。按 `I` 或用 `--lang zh` 启动中文界面。技术日志和部分高级设置保留英文。

主视图用 `--mode kanban` 或 `--mode explore`。需要专用布局时，可改用 `--board` 并指定 `--list` 中的视图 ID。比如 `--mission order-service --board stories` 可以单看订单团队。按 `B` 逆向切换完整视图列表。

</details>

## 从源码构建

在仓库目录下，[rustup](https://rustup.rs/) 会选择 [Rust 1.100.1](rust-toolchain.toml)，与持续集成和发布构建保持一致。第一次构建可能需要下载工具链，全局默认版本保持不变。

```sh
git clone https://github.com/iGeNius9527/imbusy.git
cd imbusy
cargo build --release --locked
cargo run --release --locked -- --scene software --mode kanban --seed 42 --lang zh
```

macOS 和 Linux 的可执行文件为 `./target/release/imbusy`，Windows 为 `.\target\release\imbusy.exe`。可以直接运行，也可以用 `cargo install --locked --path .` 安装到 Cargo 的可执行文件目录。

### 自定义演示或导出画面

从仓库根目录试试[图书馆自定义项目](examples/custom_mission.toml)、[五个示例轮播](examples/showcase.toml)和[订单交接](examples/world.toml)。最后两条命令会分别导出同一时刻的看板和探索画面，然后退出。

```sh
cargo run --release --locked -- --config examples/custom_mission.toml --lang zh
cargo run --release --locked -- --config examples/showcase.toml --seed 42 --lang zh
cargo run --release --locked -- --config examples/world.toml --mode kanban --seed 42 --width 154 --height 44 --advance-ms 1100 --dump-svg kanban.svg --lang zh
cargo run --release --locked -- --config examples/world.toml --mode explore --seed 42 --width 154 --height 44 --advance-ms 1100 --dump-svg explore.svg --lang zh
```

指定 `--seed` 后，模拟时钟从 `00:00:00` 开始。用 `--advance-ms` 可重复截取同一时刻。更多选项见[配置示例](config/config.example.toml)和 `imbusy --help`。未指定 `--config` 时，程序会查找 `$XDG_CONFIG_HOME/imbusy/config.toml`，若未设置该变量则查找 `$HOME/.config/imbusy/config.toml`。在默认配置中设置 `auto_git = false` 可关闭启动识别。显式传入 `--config` 时，只有设置了 `auto_git = true` 才会自动匹配 Git。`--use-cwd` 与 `--local .` 一样，也会匹配普通文件夹。

## 只读任务视图

<details>
<summary><b>展开查看 12 种编程视图和 4 种创作视图</b></summary>

[12 种编程视图同屏](assets/preview-agents.svg) · [看板上的代码审查](assets/preview-review.svg)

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

`store-video` 还支持文稿、图像、分镜和音轨四种创作视图，分别使用 `script`、`image`、`video` 和 `audio`。

</details>

## 参与贡献与开源协议

[贡献指南](CONTRIBUTING.zh-CN.md) · [更新日志](CHANGELOG.zh-CN.md) · [架构设计（英文）](docs/ARCHITECTURE.md) · [添加任务和视图（英文）](docs/EXTENDING.md) · [安全问题反馈（英文）](SECURITY.md)

内置示例中的团队和事件均为虚构。本项目独立开发，与第三方编程工具厂商无关联。你可以选择 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 协议使用本项目。第三方组件沿用其各自的许可条款。
