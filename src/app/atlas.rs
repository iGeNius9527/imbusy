//! Keep the foreground team live when moving between the World Tree and a board.
//! Opening a modal stops the camera. Inspecting a worker also ends autoplay.

use super::{App, CollabViewHandle};
use crate::{
    collab::atlas::lead,
    content::atlas::{Cue, SCENES, Scene},
    sim::atlas::Atlas,
};

const TOUR_STOP_MS: u32 = 9_000;
const SHOWCASE_STOP_MS: u32 = 5_000;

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

    // Legacy tiled views show a programming transcript. A local workflow
    // has business assignments and its own report in the two main views.
    pub(super) fn supported_board(&self, view: CollabViewHandle) -> CollabViewHandle {
        if self.sim.current_mission().local.is_some()
            && !matches!(
                view,
                CollabViewHandle::Kanban | CollabViewHandle::World | CollabViewHandle::Stories
            )
        {
            CollabViewHandle::Kanban
        } else {
            view
        }
    }

    pub(super) fn select_board(&mut self, view: CollabViewHandle) {
        let view = self.supported_board(view);
        let keep_camera = self.follows_work()
            && matches!(
                view,
                CollabViewHandle::World | CollabViewHandle::Stories | CollabViewHandle::Kanban
            );
        if view != self.synergy_mode {
            self.board_filter = Default::default();
        }
        self.zoomed = false;
        self.synergy_mode = view;
        self.world_only = false;
        if self.on_map() && self.atlas.is_none() {
            self.atlas = Some(
                self.preview_atlas
                    .take()
                    .unwrap_or_else(|| Atlas::new(&self.sim)),
            );
            if self.following {
                self.focused = self.live_lead();
            }
        }
        self.preview_atlas = None;
        if !keep_camera {
            self.camera = Camera::Manual;
        }
        if self.follows_work() {
            self.toast = None;
        } else {
            self.set_toast("VIEW", view.view().title().to_owned());
        }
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
        if !atlas.focus(&mut self.sim, slot) {
            return;
        }
        self.board_filter = Default::default();
        self.focused = self.live_lead();
        self.following = true;
        self.toast = None;
    }

    pub(super) fn next_project(&mut self, reverse: bool) {
        if let Some(atlas) = &self.atlas {
            let count = atlas.scene.projects.len();
            let offset = if reverse { count - 1 } else { 1 };
            self.select_project((atlas.active() + offset) % count);
        }
    }

    pub(super) fn current_scene(&self) -> &'static Scene {
        self.atlas.as_ref().map_or_else(
            || Atlas::location(&self.sim.current_mission().id).0,
            |a| a.scene,
        )
    }

    pub(super) fn current_demo(&self) -> Option<usize> {
        let scene = self.current_scene();
        scene
            .contains(&self.sim.current_mission().id)
            .then(|| scene.index())
    }

    /// A scene change is a fresh cast. Seed and roster size come from launch,
    /// independent of which team the camera happened to be following.
    fn load_cast(&mut self, idx: usize, scene: &'static Scene) {
        self.board_filter = Default::default();
        let count = self.sim.missions[idx]
            .local
            .as_ref()
            .map_or(self.scene_agents.unwrap_or(scene.agents), |p| p.count());
        self.sim = self.sim.new_team(self.scene_seed, count, idx);
        self.synergy_mode = self.supported_board(self.synergy_mode);
        self.atlas = Some(Atlas::for_scene(&self.sim, scene));
        self.preview_atlas = None;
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
            .position(|m| m.id == scene.projects[0])
            .expect("built-in scene has an opening project");
        self.zoomed = false;
        // Choosing or advancing the demo does not change the user’s display mode.
        self.load_cast(idx, scene);
        self.camera = if autoplay {
            Camera::Showcase(0)
        } else {
            Camera::Manual
        };
    }

    pub(super) fn cycle_scene(&mut self, reverse: bool, autoplay: bool) {
        let offset = if reverse { SCENES.len() - 1 } else { 1 };
        let next = self.current_demo().map_or_else(
            || if reverse { SCENES.len() - 1 } else { 0 },
            |i| i + offset,
        );
        self.open_scene(next, autoplay);
    }

    pub(super) fn select_mission(&mut self, idx: usize) {
        let idx = idx % self.sim.missions.len();
        self.camera = Camera::Manual;
        self.board_filter = Default::default();
        let id = &self.sim.missions[idx].id;
        let (scene, slot) = self
            .atlas
            .as_ref()
            .and_then(|a| {
                a.scene
                    .projects
                    .iter()
                    .position(|&p| p == id)
                    .map(|i| (a.scene, i))
            })
            .unwrap_or_else(|| Atlas::location(id));
        if self.sim.current_mission().local.is_some()
            || self.sim.missions[idx].local.is_some()
            || self
                .atlas
                .as_ref()
                .is_some_and(|a| a.scene.id != scene.id || a.scene.projects[slot] != id)
        {
            self.zoomed = false;
            self.load_cast(idx, scene);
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
            self.select_board(CollabViewHandle::World);
        }
    }

    pub(super) fn toggle_camera(&mut self, showcase: bool) {
        if matches!(
            self.synergy_mode,
            CollabViewHandle::Kanban | CollabViewHandle::Stories
        ) {
            self.zoomed = false;
            if self.atlas.is_none() {
                self.atlas = Some(Atlas::new(&self.sim));
            }
        } else {
            self.return_to_map();
        }
        self.camera = match (self.camera, showcase) {
            (Camera::Showcase(_), true) | (Camera::Tour(_), false) => Camera::Manual,
            (_, true) => Camera::Showcase(0),
            (_, false) => Camera::Tour(0),
        };
        self.following = true;
        self.board_filter = Default::default();
        self.focused = self.live_lead();
    }

    /// Run the normal scene clock up to a real event. This also works
    /// while paused and leaves every transcript available for inspection.
    pub(super) fn seek_cue(&mut self, cue: Option<Cue>) {
        self.seek_event(cue, false);
    }

    pub(super) fn seek_event(&mut self, cue: Option<Cue>, junction: bool) {
        if self.atlas.is_none() {
            self.return_to_map();
        }
        self.zoomed = false;
        if junction
            && ![Cue::Fork, Cue::Join]
                .iter()
                .any(|c| c.available_in(self.current_scene()))
        {
            self.set_toast(
                "DEMO",
                self.lang
                    .pick(
                        "The partner demo shows splits and joins",
                        "跨公司协作示例包含分工与汇合",
                    )
                    .into(),
            );
            return;
        }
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
        self.board_filter = Default::default();
        let Some(atlas) = &mut self.atlas else { return };
        // An evidence request occurs once in each shuffled group of four
        // releases. Ordinary cues fit in a single release window.
        let windows = if cue == Some(Cue::Changes) { 8 } else { 1 };
        for step in 0..=3_600 * windows {
            if step > 0 {
                atlas.tick(&mut self.sim, 50);
            } else if cue.is_none() {
                continue;
            }
            let target = if junction {
                atlas.junction_target(&self.sim).map(|slot| (slot, None))
            } else {
                atlas.cue_target(&self.sim, cue)
            };
            if let Some((slot, worker)) = target {
                self.select_project(slot);
                self.toast = None;
                self.following = true;
                self.focused = worker.unwrap_or_else(|| lead(&self.sim));
                if let Camera::Tour(ms) | Camera::Showcase(ms) = &mut self.camera {
                    *ms = 0;
                }
                return;
            }
        }
        self.set_toast("CUE", "No matching event within the playback limit".into());
    }

    pub(super) fn clock_stopped(&self) -> bool {
        self.paused
            || self.inbox.is_some()
            || self.setup.is_some()
            || (self.zoomed && self.sim.current_mission().local.is_some())
    }

    /// Shared clock for the TUI, exported frames and headless playback.
    pub fn advance(&mut self, dt_ms: u32) -> bool {
        if self.clock_stopped() || dt_ms == 0 {
            return false;
        }
        let Some(atlas) = &mut self.atlas else {
            let changed = self.sim.tick(dt_ms);
            self.update_lead();
            return changed;
        };
        let previous_round = atlas.round;
        atlas.tick(&mut self.sim, dt_ms);
        if !self.zoomed && self.follows_work() && self.switcher.is_none() && !self.show_help {
            self.advance_camera(dt_ms, previous_round);
        }
        self.update_lead();
        true
    }

    fn advance_camera(&mut self, dt_ms: u32, previous_round: u32) {
        let Some(atlas) = &self.atlas else { return };
        let order = atlas.scene.tour;
        let current = order
            .iter()
            .position(|&slot| slot == atlas.active())
            .unwrap();
        let next = |step| order[(current + step) % order.len()];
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
                } else if let Some(slot) = atlas.junction_target(&self.sim) {
                    *ms = 0;
                    self.select_project(slot);
                } else if *ms >= SHOWCASE_STOP_MS {
                    *ms %= SHOWCASE_STOP_MS;
                    let slot = (1..=order.len())
                        .map(next)
                        .find(|&i| !atlas.shipped[i])
                        .unwrap_or_else(|| next(1));
                    self.select_project(slot);
                }
            }
        }
    }

    fn update_lead(&mut self) {
        self.ensure_visible_card();
        if self.following && self.follows_work() && self.switcher.is_none() && !self.show_help {
            self.focused = self.live_lead();
        }
    }
}
