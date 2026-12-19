//! Pin an assignment without advancing time. Search uses a frozen index so
//! status changes cannot move a row under the pointer while typing.
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::{App, AppAction, Camera, CollabSnapshot, CollabViewHandle};
use crate::{
    collab::{FlowLane, atlas::AtlasSnapshot, world::WorldTree},
    content::Language,
};

impl App {
    pub(super) fn follows_work(&self) -> bool {
        !self.zoomed
            && matches!(
                self.synergy_mode,
                CollabViewHandle::World | CollabViewHandle::Stories | CollabViewHandle::Kanban
            )
    }

    pub(super) fn pin_assignment(&mut self, project: usize, worker: usize) {
        if let Some(atlas) = &self.atlas {
            if atlas
                .teams(&self.sim)
                .get(project)
                .is_none_or(|s| worker >= s.workers.len())
            {
                return;
            }
            self.select_project(project);
        } else if worker >= self.sim.workers.len() {
            return;
        }
        self.board_filter = Default::default();
        self.following = false;
        self.camera = Camera::Manual;
        self.focused = worker;
        self.toast = None;
    }

    pub(super) fn trace(&mut self, upstream: bool) {
        if self.on_map()
            && let Some(atlas) = &self.atlas
            && !atlas.links.is_empty()
        {
            let snap = AtlasSnapshot::capture(atlas, &self.sim);
            let graph = WorldTree::project(&snap);
            let relevant = |i: usize| {
                let d = snap.links[i];
                if upstream { d.to } else { d.from }
            };
            let link = graph
                .spotlight
                .filter(|&i| relevant(i) == snap.active)
                .or_else(|| (0..snap.links.len()).find(|&i| relevant(i) == snap.active));
            if let Some(link) = link {
                let d = snap.links[link];
                let (slot, idx) = snap.endpoints(d)[usize::from(!upstream)];
                let message = format!(
                    "{}  →  {}  →  {}    ·    {}",
                    self.lang.project(snap.projects[d.from].mission),
                    self.lang.file(d.file),
                    self.lang.project(snap.projects[d.to].mission),
                    self.lang.pick("Enter report", "Enter 详情")
                );
                self.pin_assignment(slot, idx);
                self.set_toast(self.lang.pick("HANDOFF", "交接"), message);
                return;
            }
        } else {
            let mut snap = CollabSnapshot::capture(&self.sim, self.focused);
            snap.atlas = self
                .atlas
                .as_ref()
                .map(|a| AtlasSnapshot::capture(a, &self.sim));
            if let Some(worker) = snap.neighbor(self.focused, upstream) {
                self.pin_assignment(self.atlas.as_ref().map_or(0, |a| a.active()), worker);
                return;
            }
        }
        let text = if upstream {
            self.lang.pick("No previous handoff", "没有上一步交接")
        } else {
            self.lang.pick("No next handoff", "没有下一步交接")
        };
        self.set_toast(self.lang.pick("HANDOFF", "交接"), text.to_owned());
    }

    pub(super) fn next_attention(&mut self) {
        let lang = self.lang;
        let current_project = self.atlas.as_ref().map_or(0, |a| a.active());
        let mut tiers: [Vec<(usize, usize, String)>; 3] = Default::default();
        let mut push_team = |project: usize, snap: CollabSnapshot<'_>| {
            for node in &snap.nodes {
                let worker = node.index;
                let tier = if snap.is_action_root(worker) {
                    Some(0)
                } else if snap.assignment(node).lane(node) == FlowLane::VerifyingHandoff {
                    Some(1)
                } else if node.is_key_gate() && snap.blast_radius(worker) > 0 {
                    Some(2)
                } else {
                    None
                };
                if let Some(t) = tier {
                    let duty = snap.assignment(node);
                    let title = lang.project(snap.mission);
                    let actor = lang.actor(snap.mission, worker);
                    let status = lang.status(duty, node);
                    let impact = snap.blast_radius(worker);
                    let summary = if impact > 0 {
                        match lang {
                            Language::En => {
                                format!("{title} · {actor} · {status} · Unblocks {impact}")
                            }
                            Language::Zh => {
                                format!("{title} · {actor} · {status} · 解锁 {impact} 项")
                            }
                        }
                    } else {
                        format!("{title} · {actor} · {status}")
                    };
                    tiers[t].push((project, worker, summary));
                }
            }
        };
        if let Some(atlas) = &self.atlas {
            for (project, team) in atlas.teams(&self.sim).into_iter().enumerate() {
                let mut portfolio = AtlasSnapshot::capture(atlas, &self.sim);
                portfolio.active = project;
                let mut snap = CollabSnapshot::capture(team, 0);
                snap.atlas = Some(portfolio);
                push_team(project, snap);
            }
        } else {
            let snap = CollabSnapshot::capture(&self.sim, self.focused);
            push_team(0, snap);
        }
        let Some(candidates) = tiers.into_iter().find(|list| !list.is_empty()) else {
            self.set_toast(
                lang.pick("TRIAGE", "待办定位"),
                lang.pick("All tasks done or clear", "当前没有待介入的任务")
                    .to_owned(),
            );
            return;
        };
        let current = (current_project, self.focused);
        let (project, worker, message) = candidates
            .iter()
            .find(|(p, w, _)| (*p, *w) > current)
            .unwrap_or(&candidates[0])
            .clone();
        self.pin_assignment(project, worker);
        self.set_toast(lang.pick("TRIAGE", "待办定位"), message);
    }

    pub(super) fn inbox_key(&mut self, key: KeyEvent) {
        let Some(list) = &mut self.inbox else { return };
        self.dirty = true;
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc | KeyCode::Char('!') => self.inbox = None,
            KeyCode::Char('c') if control => self.dispatch(AppAction::Quit),
            KeyCode::Enter => {
                let row = list.cursor;
                self.dispatch(AppAction::InboxSelect(row));
            }
            KeyCode::Up | KeyCode::BackTab => list.move_by(-1),
            KeyCode::Down | KeyCode::Tab => list.move_by(1),
            KeyCode::PageUp => list.move_by(-8),
            KeyCode::PageDown => list.move_by(8),
            KeyCode::Home => list.cursor = 0,
            KeyCode::End => list.cursor = list.results().saturating_sub(1),
            KeyCode::Backspace => {
                list.query.pop();
                list.filter();
            }
            KeyCode::Char('f') if control => {
                list.set_mode(list.mode.next());
            }
            KeyCode::Char('u') if control => {
                list.query.clear();
                list.filter();
            }
            KeyCode::Char(c) if !control && !c.is_control() && list.query.len() < 128 => {
                list.query.push(c);
                list.filter();
            }
            _ => {}
        }
    }

    pub(super) fn inbox_mouse(&mut self, mouse: MouseEvent) {
        let Some(list) = &mut self.inbox else { return };
        self.dirty = true;
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(action) = self.hit_map.hit_test_action(mouse.column, mouse.row)
                    && matches!(
                        action,
                        AppAction::InboxSelect(_)
                            | AppAction::InboxFilter(_)
                            | AppAction::EscapeOrCancel
                    )
                {
                    self.dispatch(action);
                }
            }
            MouseEventKind::Down(MouseButton::Right) => self.inbox = None,
            MouseEventKind::ScrollUp => list.move_by(-1),
            MouseEventKind::ScrollDown => list.move_by(1),
            _ => {}
        }
    }
}
