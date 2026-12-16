//! Keep the foreground team live when moving between the atlas and a board.
//! Opening a modal stops the camera. Inspecting a worker also ends autoplay.

use super::{App, CollabViewHandle};
use crate::{
    collab::atlas::lead,
    content::atlas::{Cue, SCENES, Scene},
    sim::atlas::{Atlas, PROJECT_COUNT},
};

const TOUR_STOP_MS: u32 = 9_000;
const SHOWCASE_STOP_MS: u32 = 5_000;
const TURN_MS: f32 = 850.;

#[derive(Clone, Copy)]
pub(super) enum Camera {
    Manual,
    Tour(u32),
    Showcase(u32),
}

impl App {
    pub(super) fn on_map(&self) -> bool {
        self.synergy_mode.is_portfolio() && !self.zoomed
    }

    pub(super) fn select_board(&mut self, view: CollabViewHandle) {
        let keep_camera = self.on_map() && view.is_portfolio();
        self.zoomed = false;
        self.synergy_mode = view;
        if self.on_map() && self.atlas.is_none() {
            self.atlas = Some(
                self.preview_atlas
                    .take()
                    .unwrap_or_else(|| Atlas::new(&self.sim)),
            );
            self.following = true;
            self.focused = self.live_lead();
        }
        self.preview_atlas = None;
        if !keep_camera {
            self.camera = Camera::Manual;
        }
        self.turn = 0.;
        self.set_toast("VIEW", view.view().title().to_owned());
    }

    pub(super) fn live_lead(&self) -> usize {
        self.atlas
            .as_ref()
            .and_then(|atlas| {
                let (slot, worker) = atlas.recovery()?.owner(&atlas.teams(&self.sim))?;
                (slot == atlas.active()).then_some(worker)
            })
            .unwrap_or_else(|| lead(&self.sim))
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
        self.focused = self.live_lead();
        self.following = true;
        self.toast = None;
    }

    pub(super) fn next_project(&mut self, reverse: bool) {
        if let Some(atlas) = &self.atlas {
            let offset = if reverse { PROJECT_COUNT - 1 } else { 1 };
            self.select_project((atlas.active() + offset) % PROJECT_COUNT);
        }
    }

    pub(super) fn current_scene(&self) -> &'static Scene {
        self.atlas.as_ref().map_or_else(
            || Atlas::location(&self.sim.current_mission().id).0,
            |a| a.scene,
        )
    }

    /// A scene change is a fresh cast. Seed and roster size come from launch,
    /// independent of which team the camera happened to be following.
    fn load_cast(&mut self, idx: usize) {
        self.sim = self.sim.new_team(self.scene_seed, self.scene_agents, idx);
        self.atlas = Some(Atlas::new(&self.sim));
        self.preview_atlas = None;
        self.turn = if self.paused { 0. } else { 1. };
        self.following = true;
        self.focused = self.live_lead();
        self.toast = None;
    }

    pub(super) fn open_scene(&mut self, index: usize, autoplay: bool) {
        let scene = &SCENES[index % SCENES.len()];
        let idx = self
            .sim
            .missions
            .iter()
            .position(|m| m.id == scene.projects[0].id)
            .expect("built-in scene has an opening project");
        self.zoomed = false;
        if !self.synergy_mode.is_portfolio() {
            self.synergy_mode = CollabViewHandle::Atlas;
        }
        self.load_cast(idx);
        self.camera = if autoplay {
            Camera::Showcase(0)
        } else {
            Camera::Manual
        };
    }

    pub(super) fn cycle_scene(&mut self, reverse: bool, autoplay: bool) {
        let offset = if reverse { SCENES.len() - 1 } else { 1 };
        self.open_scene(self.current_scene().index() + offset, autoplay);
        if reverse {
            self.turn = -self.turn;
        }
    }

    pub(super) fn select_mission(&mut self, idx: usize) {
        let idx = idx % self.sim.missions.len();
        self.camera = Camera::Manual;
        let (scene, slot) = Atlas::location(&self.sim.missions[idx].id);
        if self.atlas.as_ref().is_some_and(|a| a.scene.id != scene.id) {
            self.load_cast(idx);
        } else {
            self.select_project(slot);
            if self.sim.select_mission(idx) {
                self.focused = if self.on_map() {
                    self.following = true;
                    lead(&self.sim)
                } else {
                    self.focused.min(self.sim.workers.len().saturating_sub(1))
                };
            }
        }
        let m = self.sim.current_mission();
        self.set_toast("MISSION", format!("{} / {}", m.company, m.repo_name));
    }

    fn return_to_map(&mut self) {
        if self.synergy_mode.is_portfolio() {
            self.zoomed = false;
        } else {
            self.select_board(CollabViewHandle::Atlas);
        }
    }

    pub(super) fn toggle_camera(&mut self, showcase: bool) {
        self.return_to_map();
        self.camera = match (self.camera, showcase) {
            (Camera::Showcase(_), true) | (Camera::Tour(_), false) => Camera::Manual,
            (_, true) => Camera::Showcase(0),
            (_, false) => Camera::Tour(0),
        };
        self.following = true;
        self.focused = self.live_lead();
    }

    /// Run the normal six-team clock up to a real event. This also works
    /// while paused and leaves every transcript available for inspection.
    pub(super) fn seek_cue(&mut self, cue: Option<Cue>) {
        self.return_to_map();
        if cue.is_none()
            && matches!(self.camera, Camera::Showcase(_))
            && self
                .atlas
                .as_ref()
                .is_some_and(|a| a.completed_at.is_some())
        {
            self.cycle_scene(false, true);
            return;
        }
        let Some(atlas) = &mut self.atlas else { return };
        // Guard a live key press against a malformed future scene. Current
        // graphs finish comfortably within three simulated minutes.
        for step in 0..=3_600 {
            if step > 0 {
                atlas.tick(&mut self.sim, 50);
            } else if cue.is_none() {
                continue;
            }
            let target = atlas.cue_target(&self.sim, cue).or_else(|| {
                if cue.is_none() && self.synergy_mode == CollabViewHandle::World {
                    atlas
                        .cue_target(&self.sim, Some(Cue::Join))
                        .or_else(|| atlas.cue_target(&self.sim, Some(Cue::Fork)))
                } else {
                    None
                }
            });
            if let Some((slot, worker)) = target {
                self.select_project(slot);
                self.turn = 0.;
                self.toast = None;
                self.following = true;
                self.focused = worker.unwrap_or_else(|| lead(&self.sim));
                if let Camera::Tour(ms) | Camera::Showcase(ms) = &mut self.camera {
                    *ms = 0;
                }
                return;
            }
        }
        self.set_toast("CUE", "No event found in the next three minutes".into());
    }

    /// Shared clock for the TUI, exported frames and headless playback.
    pub fn advance(&mut self, dt_ms: u32) -> bool {
        if self.paused || dt_ms == 0 {
            return false;
        }
        let Some(atlas) = &mut self.atlas else {
            return self.sim.tick(dt_ms);
        };
        let previous_round = atlas.round;
        atlas.tick(&mut self.sim, dt_ms);
        self.turn = self.turn.signum() * (self.turn.abs() - dt_ms as f32 / TURN_MS).max(0.);
        if self.on_map() && self.switcher.is_none() && !self.show_help {
            self.advance_camera(dt_ms, previous_round);
        }
        true
    }

    fn advance_camera(&mut self, dt_ms: u32, previous_round: u32) {
        let Some(atlas) = &self.atlas else { return };
        let order = atlas.scene.tour;
        let current = order
            .iter()
            .position(|&slot| slot == atlas.active())
            .unwrap();
        let next = |step| order[(current + step) % PROJECT_COUNT];
        match &mut self.camera {
            Camera::Manual => {}
            Camera::Tour(ms) => {
                *ms = ms.saturating_add(dt_ms);
                if *ms >= TOUR_STOP_MS {
                    *ms %= TOUR_STOP_MS;
                    self.select_project(next(1));
                }
            }
            Camera::Showcase(ms) => {
                if atlas.round != previous_round {
                    self.cycle_scene(false, true);
                    return;
                }
                *ms = ms.saturating_add(dt_ms);
                if let Some((slot, _)) = atlas
                    .recovery()
                    .and_then(|d| d.owner(&atlas.teams(&self.sim)))
                {
                    *ms = 0;
                    self.select_project(slot);
                } else if let Some(slot) =
                    atlas.scene.finale.filter(|_| atlas.completed_at.is_some())
                {
                    self.select_project(slot);
                } else if *ms >= SHOWCASE_STOP_MS {
                    *ms %= SHOWCASE_STOP_MS;
                    let slot = (1..=PROJECT_COUNT)
                        .map(next)
                        .find(|&i| !atlas.shipped[i])
                        .unwrap_or_else(|| next(1));
                    self.select_project(slot);
                }
            }
        }
        if self.following {
            self.focused = self.live_lead();
        }
    }
}
