//! Pure declarative CLI argument definition (`clap` derive).
//!
//! Kept intentionally decoupled from view, layout, theme, and persona enums: all pluggable names
//! (`--board`, `--layout`, `--theme`, `--mission`, `--personas`) are validated dynamically against
//! their respective registries in [`crate::config::ResolvedConfig`].

use std::path::PathBuf;

use clap::Parser;

/// Two ways to read the same live work. The lower-level --board option
/// remains available for focused reports and existing scripts.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, serde::Deserialize, serde::Serialize,
)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    Kanban,
    Explore,
}

impl DisplayMode {
    pub fn board(self) -> &'static str {
        match self {
            Self::Kanban => "kanban",
            Self::Explore => "world",
        }
    }
}

/// Command-line options for the offline multi-agent terminal simulator.
#[derive(Debug, Clone, Parser)]
#[command(
    name = "imbusy",
    version,
    about = "Offline multi-agent terminal simulator",
    long_about = "Follow a simulated team from assignment to delivery. Try --scene software for a development board or --showcase --seed 42 to tour all five demos. Everything runs offline."
)]
pub struct CliArgs {
    /// Language for the demo boards, task names and project descriptions.
    #[arg(long, value_enum, ignore_case = true)]
    pub lang: Option<crate::content::Language>,

    /// Set the initial number of simulated agents per project (1 to 24).
    #[arg(short = 'n', long = "agents")]
    pub agents: Option<usize>,

    /// Minimum random task panes opened on startup / re-roll (default: 2).
    #[arg(long = "min-agents", default_value_t = 2)]
    pub min_agents: usize,

    /// Maximum random task panes opened on startup / re-roll (default: 20).
    #[arg(long = "max-agents", default_value_t = 20)]
    pub max_agents: usize,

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

    /// Adopt current working directory name (and git branch if present) as the simulated repo.
    #[arg(long = "use-cwd")]
    pub use_cwd: bool,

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
