use ratatui::{Frame, layout::Rect};

use crate::{
    collab::{CollabSnapshot, CollabStageLayout, CollabView},
    theme::ThemePalette,
    ui::views::loom_spine::render_vertical_spine_panel,
};

/// **Experiment 4 — Right-Docked Ops Sidebar (`dock`)**:
/// Dedicates the entire left side to a unified multi-agent terminal grid while mounting
/// the Causal Gate Matrix, Vector Loom & Trigger Chronicle as a right-hand dock.
pub struct RightDockView;

impl CollabView for RightDockView {
    fn id(&self) -> &'static str {
        "dock"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["show", "sidebar", "right-dock"]
    }

    fn short_label(&self) -> &'static str {
        "right-dock"
    }

    fn topology_tag(&self) -> &'static str {
        "Right Dock"
    }

    fn title(&self) -> &'static str {
        "Right-Docked Ops Sidebar"
    }

    fn description(&self) -> &'static str {
        "Full-left task report grid paired with a right-docked Chrono-Loom sidebar"
    }

    fn stage_layout(&self, stage_rect: Rect, _agent_count: usize) -> CollabStageLayout {
        if stage_rect.width >= 90 {
            let width = 40u16.min(stage_rect.width * 35 / 100).max(28);
            CollabStageLayout::RightDock { width }
        } else {
            CollabStageLayout::AgentsOnly
        }
    }

    fn render(
        &self,
        frame: &mut Frame,
        collab_rect: Rect,
        snapshot: &CollabSnapshot<'_>,
        agent_pane_rects: &[Rect],
        theme: &ThemePalette,
    ) {
        render_vertical_spine_panel(frame, collab_rect, snapshot, agent_pane_rects, theme);
    }
}
