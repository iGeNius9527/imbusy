//! One local shift in the existing catalog. Previewing has no side effects
//! on the running team, clock, selected task or the playback camera.
use super::{App, AppAction, Atlas, Camera, CollabViewHandle, DisplayMode, Simulation};
use crate::local::{Command, Field, Plan, Profile, Setup};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

impl App {
    pub(super) fn open_local(&mut self) {
        if self.setup.is_some() {
            return;
        }
        let mode = self
            .switcher
            .as_ref()
            .filter(|s| s.active_tab == crate::action::SwitcherTab::Scenes)
            .map(|s| s.demo_mode);
        if self.switcher.is_some() {
            self.cancel_switcher_preview();
        }
        self.show_help = false;
        self.inbox = None;
        self.toast = None;
        let plan = self
            .sim
            .missions
            .iter()
            .find_map(|m| m.local.as_deref())
            .cloned()
            .unwrap_or_else(|| Plan::new(Profile::Warehouse));
        let mode = mode.unwrap_or_else(|| self.synergy_mode.display_mode());
        self.setup = Some(Setup::new(plan, mode));
        self.hit_map.clear_for_frame(self.sim.workers.len());
    }

    pub(super) fn local_command(&mut self, cmd: Command) {
        let Some(editor) = &mut self.setup else {
            return;
        };
        if editor.field().is_some() || !matches!(cmd, Command::Accept | Command::Cancel) {
            editor.update(cmd, self.lang);
            return;
        }
        let Some(editor) = self.setup.take() else {
            return;
        };
        self.hit_map.clear_for_frame(self.sim.workers.len());
        if cmd == Command::Cancel {
            return;
        }
        let view = match editor.mode {
            DisplayMode::Kanban => CollabViewHandle::Kanban,
            DisplayMode::Explore => CollabViewHandle::World,
        };
        if self.sim.current_mission().local.as_deref() != Some(&editor.plan) {
            let count = editor.plan.count();
            let mut missions = self.sim.missions.to_vec();
            missions.retain(|m| m.local.is_none());
            let index = missions.len();
            missions.push(editor.plan.mission());
            self.sim = Simulation::new(
                Some(self.scene_seed),
                count,
                missions,
                index,
                self.sim.allowed_personas.clone(),
            );
            self.atlas = Some(Atlas::new(&self.sim));
            self.scene_agents = None;
            self.camera = Camera::Manual;
            self.following = true;
            self.focused = self.live_lead();
            self.board_filter = Default::default();
        }
        self.select_board(view);
    }

    pub(super) fn paste(&mut self, text: &str) {
        if let Some(editor) = &mut self.setup {
            if editor.field().is_none() {
                let first = text.split(['\r', '\n']).next().unwrap_or_default();
                let field = if first.contains('\t') {
                    Field::Headings
                } else {
                    Field::Source
                };
                editor.update(Command::Edit(field), self.lang);
            }
            editor.input(text, self.lang);
            self.dirty = true;
        } else if let Some(list) = &mut self.inbox {
            for c in text.chars().filter(|v| !v.is_control()) {
                if list.query.len() >= 128 {
                    break;
                }
                list.query.push(c);
            }
            list.filter();
            self.dirty = true;
        }
    }

    pub(super) fn setup_key(&mut self, key: KeyEvent) {
        use KeyCode::*;
        self.dirty = true;
        let Some(editor) = &mut self.setup else {
            return;
        };
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let cmd = match key.code {
            Char('c') if ctrl => return self.dispatch(AppAction::Quit),
            Esc => Command::Cancel,
            Enter => Command::Accept,
            code if editor.field().is_some() => {
                match code {
                    Tab if editor.field() == Some(Field::Headings) => editor.input("\t", self.lang),
                    Backspace => editor.backspace(),
                    Char('u') if ctrl => editor.clear(),
                    Char(ch) if !ctrl && !ch.is_control() => {
                        editor.input(&ch.to_string(), self.lang)
                    }
                    _ => (),
                }
                return;
            }
            Char('q' | 'L') => Command::Cancel,
            Up | Char('k') => Command::Select(editor.next(true)),
            Down | Char('j') => Command::Select(editor.next(false)),
            Left | Char('-') => Command::Adjust(-1),
            Right | Char('+' | '=') => Command::Adjust(1),
            Char('v') => Command::Edit(Field::Volume),
            Char('0') => Command::Edit(Field::Title),
            Char(c @ '1'..='5') => {
                Command::Edit(Field::Task(editor.first + (c as usize - '1' as usize)))
            }
            Char('s') => Command::Edit(Field::Save),
            Char('p') => Command::Recall,
            // A terminal without bracketed paste may deliver a dropped
            // absolute path as individual keystrokes.
            Char(ch @ ('/' | '~' | '.' | '"' | '\'' | '\\')) => {
                self.paste(&ch.to_string());
                return;
            }
            Char('o') => Command::Edit(Field::Source),
            Char('h') => Command::Edit(Field::Headings),
            Char('T') => Command::Edit(Field::Checklist),
            Char('r') => Command::Reset,
            Tab | PageDown | PageUp => Command::Page,
            Char('b') => Command::Mode(match editor.mode {
                DisplayMode::Kanban => DisplayMode::Explore,
                DisplayMode::Explore => DisplayMode::Kanban,
            }),
            Char('w') => Command::Mode(DisplayMode::Kanban),
            Char('u') => Command::Mode(DisplayMode::Explore),
            Char('I') => return self.dispatch(AppAction::ToggleLanguage),
            _ => return,
        };
        self.dispatch(AppAction::Local(cmd));
    }

    pub(super) fn setup_mouse(&mut self, mouse: MouseEvent) {
        use MouseEventKind::*;
        let Some(editor) = &self.setup else { return };
        let cmd = match mouse.kind {
            Down(MouseButton::Left) => {
                match self.hit_map.hit_test_action(mouse.column, mouse.row) {
                    Some(AppAction::Local(cmd)) => cmd,
                    Some(AppAction::ToggleLanguage) if editor.field().is_none() => {
                        return self.dispatch(AppAction::ToggleLanguage);
                    }
                    _ => return,
                }
            }
            Down(MouseButton::Right) => Command::Cancel,
            ScrollUp | ScrollDown => Command::Select(editor.next(mouse.kind == ScrollUp)),
            _ => return,
        };
        self.dispatch(AppAction::Local(cmd))
    }
}
