//! Keep the foreground team live when moving between the atlas and a board.
//! Opening a modal or inspecting a worker stops the camera, never the teams.

use super::{App, CollabViewHandle};
use crate::{
    collab::atlas::lead,
    sim::atlas::{Atlas, PROJECT_COUNT},
};

const TOUR_STOP_MS: u32 = 9_000;
// Visit both ocean data consumers after their publisher, then the
// independent rail project, then the two astronomy teams.
const TOUR: [usize; PROJECT_COUNT] = [0, 3, 4, 1, 2, 5];
const TURN_MS: f32 = 850.;

impl App {
    pub(super) fn on_map(&self) -> bool {
        self.synergy_mode == CollabViewHandle::Atlas && !self.zoomed
    }

    pub(super) fn select_board(&mut self, view: CollabViewHandle) {
        self.zoomed = false;
        self.synergy_mode = view;
        if self.on_map() && self.atlas.is_none() {
            self.atlas = Some(
                self.preview_atlas
                    .take()
                    .unwrap_or_else(|| Atlas::new(&self.sim)),
            );
            self.following = true;
            self.focused = lead(&self.sim);
        }
        self.preview_atlas = None;
        self.tour_ms = None;
        self.turn = 0.;
        self.set_toast("VIEW", view.view().title().to_owned());
    }

    pub(super) fn select_project(&mut self, slot: usize) {
        let Some(atlas) = &mut self.atlas else { return };
        let old = atlas.active();
        if !atlas.focus(&mut self.sim, slot) {
            return;
        }
        self.turn = if self.paused || !self.on_map() {
            0.
        } else if (slot + PROJECT_COUNT - old) % PROJECT_COUNT > PROJECT_COUNT / 2 {
            -1.
        } else {
            1.
        };
        self.focused = lead(&self.sim);
        self.following = true;
        self.toast = None;
    }

    pub(super) fn next_project(&mut self, reverse: bool) {
        if let Some(atlas) = &self.atlas {
            let offset = if reverse { PROJECT_COUNT - 1 } else { 1 };
            self.select_project((atlas.active() + offset) % PROJECT_COUNT);
        }
    }

    pub(super) fn select_mission(&mut self, idx: usize) {
        let idx = idx % self.sim.missions.len();
        self.tour_ms = None;
        let (scene, slot) = Atlas::location(&self.sim.missions[idx].id);
        let switching = self.atlas.as_ref().is_some_and(|a| a.scene.id != scene.id);
        if !switching {
            self.select_project(slot);
        }
        if self.sim.select_mission(idx) {
            if switching {
                self.atlas = Some(Atlas::new(&self.sim));
            }
            self.focused = if self.on_map() {
                self.following = true;
                lead(&self.sim)
            } else {
                self.focused.min(self.sim.workers.len().saturating_sub(1))
            };
        }
        let m = self.sim.current_mission();
        self.set_toast("MISSION", format!("{} / {}", m.company, m.repo_name));
    }

    pub(super) fn toggle_tour(&mut self) {
        if !self.on_map() {
            self.select_board(CollabViewHandle::Atlas);
        }
        self.tour_ms = self.tour_ms.is_none().then_some(0);
        self.following = true;
        self.focused = lead(&self.sim);
    }

    /// Shared clock for the TUI, exported frames and headless playback.
    pub fn advance(&mut self, dt_ms: u32) -> bool {
        if self.paused || dt_ms == 0 {
            return false;
        }
        let Some(atlas) = &mut self.atlas else {
            return self.sim.tick(dt_ms);
        };
        atlas.tick(&mut self.sim, dt_ms);
        let active = atlas.active();
        self.turn = self.turn.signum() * (self.turn.abs() - dt_ms as f32 / TURN_MS).max(0.);
        if self.on_map() && self.switcher.is_none() && !self.show_help {
            if let Some(ms) = &mut self.tour_ms {
                *ms = ms.saturating_add(dt_ms);
                if *ms >= TOUR_STOP_MS {
                    *ms %= TOUR_STOP_MS;
                    let index = TOUR.iter().position(|&p| p == active).unwrap();
                    self.select_project(TOUR[(index + 1) % TOUR.len()]);
                }
            }
            if self.following {
                self.focused = lead(&self.sim);
            }
        }
        true
    }
}
