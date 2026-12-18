//! Pure declarative CLI argument definition (`clap` derive).
//!
//! Kept intentionally decoupled from view, layout, theme, and persona enums: all pluggable names
//! (`--board`, `--layout`, `--theme`, `--mission`, `--personas`) are validated dynamically against
//! their respective registries in [`crate::config::ResolvedConfig`].

use std::path::PathBuf;

use clap::Parser;

pub use crate::collab::DisplayMode;

/// Command-line options for the offline multi-agent terminal simulator.
#[derive(Debug, Clone, Parser)]
#[command(
    name = "imbusy",
    version,
    about = "Offline multi-agent terminal simulator",
    long_about = "Pick a demo with --scene and a display with --mode. Try --scene software --mode kanban or --scene rush --mode explore. Press b to switch views on the same task, or e to choose a demo. At a Git root, start with an anonymous software project. Press L for My work, use --local PATH to select a source or --no-auto-git to skip startup detection. Everything runs offline."
)]
pub struct CliArgs {
    /// Language for the demo boards, task names and project descriptions.
    #[arg(long, value_enum, ignore_case = true)]
    pub lang: Option<crate::content::Language>,

    /// Open the My Work editor with editable roles, quantities and tasks.
    #[arg(long, conflicts_with_all=["scene","mission","cue","showcase","tour","use_cwd","board","list"])]
    pub setup: bool,

    /// Choose a team from a Git project, table header or folder names. Original labels stay hidden.
    #[arg(long, value_name="PATH", conflicts_with_all=["scene","mission","cue","showcase","tour","use_cwd","board"])]
    pub local: Option<PathBuf>,

    /// Choose or override a local work profile. No file is needed.
    #[arg(long, value_enum, ignore_case=true, conflicts_with_all=["scene","mission","cue","showcase","tour","use_cwd","board"])]
    pub profile: Option<crate::local::Profile>,

    /// Display your own short task names from a UTF-8 TXT or Markdown list (one per line).
    #[arg(long, value_name="PATH", conflicts_with_all=["scene","mission","cue","showcase","tour","use_cwd","board","agents","min_agents","max_agents"])]
    pub tasks: Option<PathBuf>,

    /// Simulated items per batch for a local work profile (1 to 99999).
    #[arg(long, value_name="COUNT", value_parser=clap::value_parser!(u32).range(1..=99999))]
    pub volume: Option<u32>,

    /// Display a custom unit such as boxes or pallets for the simulated batch.
    #[arg(long, value_name = "NAME")]
    pub unit: Option<String>,

    /// Set the initial number of simulated agents per project (1 to 24).
    #[arg(short = 'n', long = "agents")]
    pub agents: Option<usize>,

    /// Override the demo team size with a random range. Minimum defaults to 2.
    #[arg(long = "min-agents")]
    pub min_agents: Option<usize>,

    /// Maximum number of agents for a random team. Defaults to 20.
    #[arg(long = "max-agents")]
    pub max_agents: Option<usize>,

    /// Multi-pane tiling strategy (`bento`, `grid`, `spotlight`, or any registered strategy).
    #[arg(short = 'l', long = "layout")]
    pub layout: Option<String>,

    /// Show status columns or linked World and Story trees. Press b to switch.
    #[arg(long, value_enum, ignore_case = true, conflicts_with = "board")]
    pub mode: Option<DisplayMode>,

    /// Focused view for compatibility (`world`, `stories`, `book`, `observatory`, `kanban`, `issues`, `workflow`, `dock`, `minimal`).
    #[arg(
        short = 'b',
        long = "board",
        visible_alias = "synergy",
        visible_alias = "view"
    )]
    pub board: Option<String>,

    /// Choose a demo (simple, software, parallel, handoff or rush).
    #[arg(long)]
    pub scene: Option<String>,

    /// Start at a handoff, fork, join, incident, rebuild, replay, review, changes or release.
    #[arg(long)]
    pub cue: Option<String>,

    /// Follow forks, joins and repairs, then play the next scene after release.
    #[arg(long, conflicts_with = "tour")]
    pub showcase: bool,

    /// Tour the portfolio, following each project for nine simulated seconds.
    #[arg(long)]
    pub tour: bool,

    /// Color theme (`ink`, `light`, `plum`, `mist`, `graphite`, `lagoon`, `ember`, `slate`).
    #[arg(short = 't', long = "theme")]
    pub theme: Option<String>,

    /// Initial project (e.g. `order-service`, `order-hub`, `store-video`).
    #[arg(short = 'm', long = "mission")]
    pub mission: Option<String>,

    /// Comma-separated report IDs to include (e.g. `outline,panel,steps,compact,sidebar`).
    #[arg(long = "personas", value_delimiter = ',')]
    pub personas: Vec<String>,

    /// Initial simulation speed multiplier (0.2 to 5.0).
    #[arg(long = "speed")]
    pub speed: Option<f32>,

    /// Target maximum redraw rate in frames per second (`4` .. `60`, default: `20`).
    #[arg(long = "fps")]
    pub fps: Option<u16>,

    /// Cap rendering at 8 FPS and slow down playback.
    #[arg(long = "eco")]
    pub eco: bool,

    /// Hide workspace shortcuts while keeping the simulation label.
    #[arg(long = "stealth")]
    pub stealth: bool,

    /// Match the current folder as a local source, including Git projects. Names stay private.
    #[arg(long = "use-cwd")]
    pub use_cwd: bool,

    /// Skip automatic Git detection at startup. You can still select a folder with --local.
    #[arg(long, conflicts_with = "use_cwd")]
    pub no_auto_git: bool,

    /// Path to an optional TOML configuration file (custom missions, defaults, report filters).
    #[arg(short = 'c', long = "config")]
    pub config: Option<PathBuf>,

    /// Fix the random seed and start the simulation clock at 00:00:00 for repeatable exports.
    #[arg(long = "seed")]
    pub seed: Option<u64>,

    /// Render a single headless SVG terminal screenshot to `<PATH>` and exit.
    #[arg(long = "dump-svg")]
    pub dump_svg: Option<PathBuf>,

    /// Advance simulation by `<MS>` milliseconds before `--dump-svg` (e.g. `2800` to capture fan-out bursts).
    #[arg(long = "advance-ms", default_value_t = 0)]
    pub advance_ms: u32,

    /// Viewport width in columns when using `--dump-svg` (default: 176).
    #[arg(long = "width", default_value_t = 176)]
    pub width: u16,

    /// Viewport height in rows when using `--dump-svg` (default: 48).
    #[arg(long = "height", default_value_t = 48)]
    pub height: u16,

    /// List the catalog. Try --list --scene handoff or --list --mission order-service.
    #[arg(long = "list")]
    pub list: bool,
}
