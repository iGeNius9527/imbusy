//! Pure stateless input mapping (`KeyEvent` / `MouseEvent` -> [`AppAction`]).

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::{
    action::{AppAction, SwitcherTab, UiHitMap},
    layout::NavDirection,
    ui::views::collab_view_by_quick_key,
};

pub fn map_key_event(
    key: KeyEvent,
    in_help: bool,
    switcher_tab: Option<SwitcherTab>,
) -> Option<AppAction> {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('c') => return Some(AppAction::Quit),
            KeyCode::Char('p') | KeyCode::Char('k') => {
                return Some(if switcher_tab.is_some() {
                    AppAction::EscapeOrCancel
                } else {
                    AppAction::OpenSwitcher(None)
                });
            }
            _ => {}
        }
    }

    if key.code == KeyCode::Char('L') {
        return Some(AppAction::OpenLocal);
    }

    // 1. Interactive Studio Switcher modal keymap
    if let Some(tab) = switcher_tab {
        use crate::collab::DisplayMode;
        return match key.code {
            // The picker mirrors its layout: vertical rows choose the demo,
            // left and right choose a mode. Tab still opens advanced settings.
            KeyCode::Left | KeyCode::Char('w') if tab == SwitcherTab::Scenes => {
                Some(AppAction::ChooseDemoMode(DisplayMode::Kanban))
            }
            KeyCode::Right | KeyCode::Char('u') if tab == SwitcherTab::Scenes => {
                Some(AppAction::ChooseDemoMode(DisplayMode::Explore))
            }
            KeyCode::Char('b') if tab == SwitcherTab::Scenes => Some(AppAction::SwitchMode),
            KeyCode::Esc | KeyCode::Char('s') | KeyCode::Char('q') | KeyCode::Char('/') => {
                Some(AppAction::EscapeOrCancel)
            }
            KeyCode::Enter => Some(AppAction::SwitcherCommit { close: true }),
            KeyCode::Char(' ') => Some(AppAction::SwitcherCommit { close: false }),
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                Some(AppAction::SwitcherCycleTab { reverse: false })
            }
            KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => {
                Some(AppAction::SwitcherCycleTab { reverse: true })
            }
            KeyCode::Up | KeyCode::Char('k') => Some(AppAction::SwitcherMoveCursor(-1)),
            KeyCode::Down | KeyCode::Char('j') => Some(AppAction::SwitcherMoveCursor(1)),
            KeyCode::PageUp => Some(AppAction::SwitcherMoveCursor(-5)),
            KeyCode::PageDown => Some(AppAction::SwitcherMoveCursor(5)),
            KeyCode::Char(d @ '1'..='6') => {
                let idx = (d as usize) - ('1' as usize);
                Some(AppAction::SwitcherSelectTab(SwitcherTab::from_index(idx)))
            }
            KeyCode::Char('d') | KeyCode::Char('D') => Some(AppAction::ToggleThemePolarity),
            KeyCode::Char('a') | KeyCode::Char('A') if tab == SwitcherTab::AgentPersonas => {
                Some(AppAction::RandomizeAllPersonas)
            }
            _ => None,
        };
    }

    // 2. Help modal keymap
    if in_help {
        return match key.code {
            KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') | KeyCode::Enter => {
                Some(AppAction::EscapeOrCancel)
            }
            KeyCode::Char('s') | KeyCode::Char('/') => Some(AppAction::OpenSwitcher(None)),
            _ => None,
        };
    }

    // 3. Normal Workspace keymap
    match key.code {
        KeyCode::Char('q') => Some(AppAction::Quit),
        KeyCode::Char('?') | KeyCode::F(1) => Some(AppAction::ToggleHelp),
        KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Char('/') | KeyCode::F(2) => {
            Some(AppAction::OpenSwitcher(None))
        }
        KeyCode::Esc => Some(AppAction::EscapeOrCancel),
        KeyCode::Char(' ') => Some(AppAction::TogglePause),
        KeyCode::Char('I') => Some(AppAction::ToggleLanguage),
        KeyCode::Char('o') => Some(AppAction::ToggleTour),
        KeyCode::Char('x') => Some(AppAction::ToggleShowcase),
        KeyCode::Char(';') => Some(AppAction::NextAttention),
        KeyCode::Char('.') => Some(AppAction::NextCue),
        KeyCode::Char(',') => Some(AppAction::NextJunction),
        KeyCode::Char('!' | 'F') => Some(AppAction::OpenInbox),
        KeyCode::Char('<') => Some(AppAction::TraceHandoff { upstream: true }),
        KeyCode::Char('>') => Some(AppAction::TraceHandoff { upstream: false }),
        // Keep the former portfolio shortcut working for existing users.
        KeyCode::Char('a' | 'A') => {
            collab_view_by_quick_key('u').map(AppAction::QuickToggleCollabView)
        }
        KeyCode::Char('e') => Some(AppAction::OpenSwitcher(Some(SwitcherTab::Scenes))),
        KeyCode::Char('n') => Some(AppAction::CycleScene { reverse: false }),
        KeyCode::Char('N') => Some(AppAction::CycleScene { reverse: true }),
        KeyCode::Char('d') | KeyCode::Char('D') => Some(AppAction::ToggleThemePolarity),
        KeyCode::Char('t') => Some(AppAction::CycleTheme { reverse: false }),
        KeyCode::Char('T') => Some(AppAction::CycleTheme { reverse: true }),
        KeyCode::Char('b') => Some(AppAction::SwitchMode),
        KeyCode::Char('U') => Some(AppAction::ToggleWorldFocus),
        KeyCode::Char('B') => Some(AppAction::CycleCollabView { reverse: true }),
        KeyCode::Char('p') => Some(AppAction::CycleFocusedPersona { reverse: false }),
        KeyCode::Char('P') => Some(AppAction::CycleFocusedPersona { reverse: true }),
        KeyCode::Char('l') | KeyCode::Char('v') => Some(AppAction::CycleLayout { reverse: false }),
        KeyCode::Char('V') => Some(AppAction::CycleLayout { reverse: true }),
        KeyCode::Char('m') => Some(AppAction::CycleMission { reverse: false }),
        KeyCode::Char('M') => Some(AppAction::CycleMission { reverse: true }),
        KeyCode::Char('r') | KeyCode::Char('R') => Some(AppAction::RerollAgents),
        KeyCode::Char('+') | KeyCode::Char('=') => Some(AppAction::AddAgent),
        KeyCode::Char('-') | KeyCode::Char('_') => Some(AppAction::RemoveAgent),
        KeyCode::Char('z') | KeyCode::Enter => Some(AppAction::ToggleZoom),
        KeyCode::Char('c') | KeyCode::Char('C') => Some(AppAction::ToggleStealth),
        KeyCode::Char('[') => Some(AppAction::ScaleSpeed(0.75)),
        KeyCode::Char(']') => Some(AppAction::ScaleSpeed(1.35)),
        KeyCode::Tab => Some(AppAction::CycleFocus { reverse: false }),
        KeyCode::BackTab => Some(AppAction::CycleFocus { reverse: true }),
        KeyCode::Left | KeyCode::Char('h') => Some(AppAction::MoveFocusSpatial(NavDirection::Left)),
        KeyCode::Right => Some(AppAction::MoveFocusSpatial(NavDirection::Right)),
        KeyCode::Up | KeyCode::Char('k') => Some(AppAction::MoveFocusSpatial(NavDirection::Up)),
        KeyCode::Down | KeyCode::Char('j') => Some(AppAction::MoveFocusSpatial(NavDirection::Down)),
        KeyCode::PageUp => Some(AppAction::ScrollPane {
            target: None,
            delta_up: 5,
        }),
        KeyCode::PageDown => Some(AppAction::ScrollPane {
            target: None,
            delta_up: -5,
        }),
        KeyCode::End => Some(AppAction::SnapPaneToLiveTail),
        KeyCode::Char(d @ '1'..='9') => {
            let idx = (d as usize) - ('1' as usize);
            Some(AppAction::FocusPane(idx))
        }
        // Dynamic per-view quick-toggle keys declared via `CollabView::quick_toggle_key()` (`g`, `w`, ...)
        KeyCode::Char(ch) => collab_view_by_quick_key(ch).map(AppAction::QuickToggleCollabView),
        _ => None,
    }
}

pub fn map_mouse_event(
    mouse: MouseEvent,
    hit_map: &UiHitMap,
    in_help: bool,
    in_switcher: bool,
) -> Option<AppAction> {
    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            if in_switcher {
                return Some(
                    hit_map
                        .hit_test_action(mouse.column, mouse.row)
                        .unwrap_or(AppAction::EscapeOrCancel),
                );
            }
            if in_help {
                return Some(AppAction::EscapeOrCancel);
            }
            if let Some(act) = hit_map.hit_test_action(mouse.column, mouse.row) {
                return Some(act);
            }
            hit_map
                .hit_test_pane(mouse.column, mouse.row)
                .map(AppAction::FocusPane)
        }
        MouseEventKind::Down(MouseButton::Right) => {
            if in_switcher || in_help {
                Some(AppAction::EscapeOrCancel)
            } else if let Some(pane_idx) = hit_map.hit_test_pane(mouse.column, mouse.row) {
                // Right-clicking any agent pane focuses it cleanly (`s` or header pills open Switcher)
                Some(AppAction::FocusPane(pane_idx))
            } else {
                Some(AppAction::OpenSwitcher(None))
            }
        }
        MouseEventKind::ScrollUp => {
            if in_switcher {
                Some(AppAction::SwitcherMoveCursor(-1))
            } else {
                let target = hit_map.hit_test_pane(mouse.column, mouse.row);
                Some(AppAction::ScrollPane {
                    target,
                    delta_up: 3,
                })
            }
        }
        MouseEventKind::ScrollDown => {
            if in_switcher {
                Some(AppAction::SwitcherMoveCursor(1))
            } else {
                let target = hit_map.hit_test_pane(mouse.column, mouse.row);
                Some(AppAction::ScrollPane {
                    target,
                    delta_up: -3,
                })
            }
        }
        _ => None,
    }
}
