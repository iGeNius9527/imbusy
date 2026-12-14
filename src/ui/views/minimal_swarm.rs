use ratatui::{Frame, layout::Rect};

use crate::{
    collab::{CollabPerspective, CollabSnapshot, CollabStageLayout, CollabView},
    theme::ThemePalette,
};

/// **Experiment 5 — Minimal Wall-to-Wall Agent Swarm (`minimal`)**:
/// Dedicates 100% of the stage to the `2..=20` tiled task reports
/// while keeping the top Timeline Rail and bottom Causal Status Ribbon active.
pub struct MinimalSwarmView;

impl CollabView for MinimalSwarmView {
    fn id(&self) -> &'static str {
        "minimal"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["hide", "swarm", "agents-only"]
    }

    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::TerminalSwarm
    }

    fn short_label(&self) -> &'static str {
        "minimal"
    }

    fn topology_tag(&self) -> &'static str {
        "Agents Only"
    }

    fn title(&self) -> &'static str {
        "Minimal Wall-to-Wall Swarm"
    }

    fn description(&self) -> &'static str {
        "100% viewport dedicated to split task reports with zero side panels"
    }

    fn stage_layout(&self, _stage_rect: Rect, _agent_count: usize) -> CollabStageLayout {
        CollabStageLayout::AgentsOnly
    }

    fn render(
        &self,
        _frame: &mut Frame,
        _collab_rect: Rect,
        _snapshot: &CollabSnapshot<'_>,
        _agent_pane_rects: &[Rect],
        _theme: &ThemePalette,
    ) {
    }
}
