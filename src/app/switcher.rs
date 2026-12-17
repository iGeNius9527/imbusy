//! Stateful session controller for the In-App Studio Switcher Modal.
//!
//! Manages live non-destructive background preview as the user browses Views, Themes,
//! Task Reports, and Tiling Layouts, with clean rollback on `Esc` and commit on `Enter`/`Space`.

use crate::{action::SwitcherTab, ui::context::total_items_for_tab};

#[derive(Debug, Clone)]
pub struct SwitcherSession {
    pub active_tab: SwitcherTab,
    pub cursor: usize,
    pub committed_view_idx: usize,
    pub committed_theme_idx: usize,
    pub committed_mission_idx: usize,
    pub committed_scene_idx: Option<usize>,
    pub demo_mode: crate::collab::DisplayMode,
    pub committed_persona_idx: usize,
    pub committed_layout_idx: usize,
    pub target_worker_idx: usize,
}

impl SwitcherSession {
    pub fn open(tab: SwitcherTab, app: &super::App) -> Self {
        let focused = app.focused.min(app.sim.workers.len() - 1);
        let mut session = Self {
            active_tab: tab,
            cursor: 0,
            committed_view_idx: app.synergy_mode.index(),
            committed_theme_idx: app.theme_idx,
            committed_mission_idx: app.sim.mission_idx,
            committed_scene_idx: app.current_demo(),
            demo_mode: app.synergy_mode.display_mode(),
            committed_persona_idx: app.sim.workers[focused].persona_idx,
            committed_layout_idx: app.layout_mode.index(),
            target_worker_idx: focused,
        };
        session.cursor = session.default_cursor_for_tab(tab);
        session
    }

    pub fn default_cursor_for_tab(&self, tab: SwitcherTab) -> usize {
        match tab {
            SwitcherTab::CollabViews => self.committed_view_idx,
            SwitcherTab::Themes => self.committed_theme_idx,
            SwitcherTab::Scenes => self.committed_scene_idx.unwrap_or(0),
            SwitcherTab::Missions => self.committed_mission_idx,
            SwitcherTab::AgentPersonas => self.committed_persona_idx,
            SwitcherTab::LayoutAndSwarm => self.committed_layout_idx,
        }
    }

    pub fn switch_tab(&mut self, next_tab: SwitcherTab) {
        self.active_tab = next_tab;
        if next_tab == SwitcherTab::Scenes {
            self.demo_mode =
                super::CollabViewHandle::from_index(self.committed_view_idx).display_mode();
        }
        self.cursor = self.default_cursor_for_tab(next_tab);
    }

    pub fn move_cursor(&mut self, delta: i32, mission_count: usize) {
        let total = total_items_for_tab(self.active_tab, mission_count);
        if total == 0 {
            self.cursor = 0;
            return;
        }
        let cur = self.cursor as i32;
        let next = (cur + delta).rem_euclid(total as i32) as usize;
        self.cursor = next;
    }
}
