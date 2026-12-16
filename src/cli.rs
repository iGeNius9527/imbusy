//! Pure declarative CLI argument definition (`clap` derive).
//!
//! Kept intentionally decoupled from view, layout, theme, and persona enums: all pluggable names
//! (`--board`, `--layout`, `--theme`, `--mission`, `--personas`) are validated dynamically against
//! their respective registries in [`crate::config::ResolvedConfig`].

use std::path::PathBuf;

use clap::Parser;

/// `imbusy` — Zero-token multi-agent coding TUI theater & pluggable collaboration UI lab.
#[derive(Debug, Clone, Parser)]
#[command(
    name = "imbusy",
    version,
    about = "Offline multi-agent terminal simulator",
    long_about = "Watch six projects exchange releases in the time atlas, or follow one team in read-only reports, dependency graphs and shared boards. All work is simulated locally. No external agents run."
)]
pub struct CliArgs {
    /// Pin the initial number of simulated agents per project.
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

    /// Collaboration view (`atlas`, `stories`, `book`, `observatory`, `kanban`, `issues`, `workflow`, `dock`, `minimal`).
    #[arg(
        short = 'b',
        long = "board",
        visible_alias = "synergy",
        visible_alias = "view"
    )]
    pub board: Option<String>,

    /// Select a six-project scene (meridian, eclipse, festival, cutover, skyward).
    #[arg(long)]
    pub scene: Option<String>,

    /// Start at a handoff, incident, rebuild, resync, rollback, replay or release.
    #[arg(long)]
    pub cue: Option<String>,

    /// Follow incident owners and play the next scene after each release.
    #[arg(long, conflicts_with = "tour")]
    pub showcase: bool,

    /// Tour the Time Atlas, following each project for nine simulated seconds.
    #[arg(long)]
    pub tour: bool,

    /// Color theme (`ink`, `light`, `plum`, `mist`, `graphite`, `lagoon`, `ember`, `slate`).
    #[arg(short = 't', long = "theme")]
    pub theme: Option<String>,

    /// Initial project (e.g. `tidal-core`, `night-rail`, `nebula-db`).
    #[arg(short = 'm', long = "mission")]
    pub mission: Option<String>,

    /// Comma-separated report IDs to include (e.g. `outline,panel,steps,compact,sidebar`).
    #[arg(long = "personas", value_delimiter = ',')]
    pub personas: Vec<String>,

    /// Simulation streaming speed multiplier (`0.25` .. `4.0`).
    #[arg(long = "speed")]
    pub speed: Option<f32>,

    /// Target maximum redraw rate in frames per second (`4` .. `60`, default: `20`).
    #[arg(long = "fps")]
    pub fps: Option<u16>,

    /// Ultra-low-power screensaver mode (8 FPS, gentler token cadence).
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

    /// Deterministic 64-bit PRNG seed for reproducible layouts & simulations.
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

    /// List task reports, collaboration views, layouts, themes, scenes and missions.
    #[arg(long = "list")]
    pub list: bool,
}
