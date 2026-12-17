//! Pin an assignment without advancing time. Search uses a frozen index so
//! status changes cannot move a row under the pointer while typing.
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::{App, AppAction, Camera, CollabSnapshot, CollabViewHandle};
use crate::collab::{atlas::AtlasSnapshot, world::WorldTree};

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
                        AppAction::InboxSelect(_) | AppAction::EscapeOrCancel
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
