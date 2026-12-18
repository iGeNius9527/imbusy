//! Pure read-only presentation context passed into `src/ui/` renderers.
//!
//! Keeps the entire `src/ui/` layer 100% decoupled from [`crate::app::App`] while sharing a
//! single per-frame [`CollabSnapshot`] across Header, Collaboration View, Footer, and Overlays.

use crate::{
    action::{SwitchToast, SwitcherTab},
    collab::{CollabSnapshot, CollabView},
    content::MissionSpec,
    layout::{BUILTIN_LAYOUTS, LayoutMode},
    sim::AgentWorker,
    theme::ThemePalette,
};

/// Extra quick-action entries appended after [`BUILTIN_LAYOUTS`] inside [`SwitcherTab::LayoutAndSwarm`].
pub const SWARM_QUICK_ACTIONS_COUNT: usize = 7;

pub fn total_items_for_tab(tab: SwitcherTab, mission_count: usize) -> usize {
    match tab {
        SwitcherTab::CollabViews => crate::ui::views::BUILTIN_COLLAB_VIEWS.len(),
        SwitcherTab::Themes => crate::theme::ALL_THEMES.len(),
        SwitcherTab::Scenes => crate::content::atlas::SCENES.len(),
        SwitcherTab::Missions => mission_count.max(1),
        SwitcherTab::AgentPersonas => crate::agents::ALL_PERSONAS.len(),
        SwitcherTab::LayoutAndSwarm => BUILTIN_LAYOUTS.len() + SWARM_QUICK_ACTIONS_COUNT,
    }
}

/// Read-only view model for the floating In-App Studio Switcher modal.
#[derive(Debug, Clone, Copy)]
pub struct SwitcherModalView<'a> {
    pub active_tab: SwitcherTab,
    pub cursor: usize,
    pub committed_view_idx: usize,
    pub committed_theme_idx: usize,
    pub committed_mission_idx: usize,
    pub committed_scene_idx: Option<usize>,
    pub demo_mode: crate::collab::DisplayMode,
    pub committed_persona_idx: usize,
    pub committed_layout_idx: usize,
    pub focused_slot_id: usize,
    pub focused_role_handle: &'a str,
}

/// Complete read-only frame state consumed by [`crate::ui::render_workspace`].
pub struct UiFrameContext<'a> {
    pub snapshot: &'a CollabSnapshot<'a>,
    pub workers: &'a [AgentWorker],
    pub missions: &'a [MissionSpec],
    pub mission_idx: usize,
    pub collab_view: &'static dyn CollabView,
    pub view_idx: usize,
    pub scene_agents: Option<usize>,
    pub world_only: bool,
    pub board_filter: crate::collab::board::BoardFilter,
    pub layout: LayoutMode,
    pub layout_seed: u64,
    pub theme: &'static ThemePalette,
    pub theme_idx: usize,
    pub focused: usize,
    pub zoomed: bool,
    pub sample: usize,
    pub paused: bool,
    pub touring: bool,
    pub showcasing: bool,
    pub following: bool,
    pub stealth: bool,
    pub speed: f32,
    pub show_help: bool,
    pub switcher: Option<SwitcherModalView<'a>>,
    pub inbox: Option<&'a crate::collab::inbox::Inbox>,
    pub toast: Option<&'a SwitchToast>,
}
