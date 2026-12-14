//! Stateful session controller for the 5-Tab In-App Studio Switcher Modal.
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
    pub committed_persona_idx: usize,
    pub committed_layout_idx: usize,
    pub target_worker_idx: usize,
}

impl SwitcherSession {
    pub fn open(
        tab: SwitcherTab,
        view_idx: usize,
        theme_idx: usize,
        mission_idx: usize,
        persona_idx: usize,
        layout_idx: usize,
        target_worker_idx: usize,
    ) -> Self {
        let mut session = Self {
            active_tab: tab,
            cursor: 0,
            committed_view_idx: view_idx,
            committed_theme_idx: theme_idx,
            committed_mission_idx: mission_idx,
            committed_persona_idx: persona_idx,
            committed_layout_idx: layout_idx,
            target_worker_idx,
        };
        session.cursor = session.default_cursor_for_tab(tab);
        session
    }

    pub fn default_cursor_for_tab(&self, tab: SwitcherTab) -> usize {
        match tab {
            SwitcherTab::CollabViews => self.committed_view_idx,
            SwitcherTab::Themes => self.committed_theme_idx,
            SwitcherTab::Missions => self.committed_mission_idx,
            SwitcherTab::AgentPersonas => self.committed_persona_idx,
            SwitcherTab::LayoutAndSwarm => self.committed_layout_idx,
        }
    }

    pub fn switch_tab(&mut self, next_tab: SwitcherTab) {
        self.active_tab = next_tab;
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
