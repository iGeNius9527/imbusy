use ratatui::{Frame, layout::Rect};

use crate::theme::ThemePalette;

use super::CollabSnapshot;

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

/// Declares how a [`CollabView`] shares the terminal stage with the selected team.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollabStageLayout {
    /// Full-window World Tree with one branch per project, without tiled logs.
    WorldTree,
    /// The dependency tree occupies the stage. One line identifies the focused task.
    TaskTree,
    /// Four full-height ticket lanes and one handoff, without tiled logs.
    TaskBoard,
    /// Open-Book split: `Left Agent Terminals │ Center Collaboration Spine │ Right Agent Terminals`.
    CenterSpine { width: u16 },
    /// Widescreen top collaboration deck (`height` rows) above tiled live task panes.
    TopDeck { height: u16 },
    /// Left tiled task panes alongside a right-docked collaboration sidebar (`width` cols).
    RightDock { width: u16 },
    /// Dedicates 100% of the stage to wall-to-wall tiled task panes.
    AgentsOnly,
}

/// High-level multi-agent management mental model embodied by a [`CollabView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CollabPerspective {
    /// Concurrent projects and the artifacts they exchange.
    Portfolio,
    /// Task dependencies, logical distance and convergence on the main branch.
    #[default]
    StoryTree,
    /// Task management (tickets, priorities, blockers, deliverables).
    TaskCentric,
    /// Processing stages with typed inputs and outputs.
    WorkflowCentric,
    /// Pure wall-to-wall terminal viewport without an orchestration overlay.
    TerminalSwarm,
}

impl CollabPerspective {
    pub fn badge(self) -> &'static str {
        match self {
            Self::Portfolio => "Projects",
            Self::StoryTree => "Story-Tree",
            Self::TaskCentric => "Issues",
            Self::WorkflowCentric => "Workflow",
            Self::TerminalSwarm => "Swarm",
        }
    }
}

/// Pluggable Multi-Agent Collaboration UI Experiment interface.
///
/// Any visualization paradigm—Temporal Story-Tree Looms, Issue Lists, Agile Kanban
/// Sprint Flow boards, Multi-Modal Node/Port Workflows, or Swimlanes—implements this single trait
/// against the normalized [`CollabSnapshot`] without modifying `src/sim/` or `src/agents/`.
pub trait CollabView: Sync {
    /// Stable CLI / TOML identifier (e.g. `"book"`, `"observatory"`, `"kanban"`, `"issues"`, `"workflow"`).
    fn id(&self) -> &'static str;

    /// Optional CLI / TOML aliases (e.g. `&["auto", "loom"]`, `&["dag", "panorama"]`).
    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }

    /// Optional single-key quick-toggle shortcut (e.g. `Some('g')`, `Some('w')`, `Some('i')`, `Some('f')`).
    fn quick_toggle_key(&self) -> Option<char> {
        None
    }

    /// Management mental model (`StoryTree`, `TaskCentric`, `WorkflowCentric`, `TerminalSwarm`).
    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::StoryTree
    }

    /// Short human-readable badge shown in status bars (e.g. `"book-spine"`, `"kanban-flow"`).
    fn short_label(&self) -> &'static str;

    /// Stage topology badge displayed in `--list` and the In-App Switcher (e.g. `"Center Spine"`, `"Top Deck"`).
    fn topology_tag(&self) -> &'static str {
        "Stage"
    }

    /// Display title for `--list`, `?` help catalog, and the In-App Switcher.
    fn title(&self) -> &'static str;

    /// Concise 1-line summary of this collaboration UI paradigm.
    fn description(&self) -> &'static str;

    /// Negotiates how `stage_rect` is split between this collaboration view and `agent_count` terminals.
    fn stage_layout(&self, stage_rect: Rect, agent_count: usize) -> CollabStageLayout;

    /// Renders this collaboration visualization into `collab_rect` using the pure `CollabSnapshot`.
    fn render(
        &self,
        frame: &mut Frame,
        collab_rect: Rect,
        snapshot: &CollabSnapshot<'_>,
        agent_pane_rects: &[Rect],
        theme: &ThemePalette,
    );
}
