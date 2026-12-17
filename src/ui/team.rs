//! Shared controls and handoffs for the task tree, Kanban and task reports.
//! Each piece of text registers the same object it names as its mouse target.
mod detail;
mod handoff;
mod release;

pub(crate) use detail::focus;
pub(crate) use release::{review_report, status};

use crate::{
    action::{AppAction, UiHitMap},
    agents::chrome::fit,
    collab::{
        CollabNode, CollabSnapshot, FlowLane,
        work::{Assignment, ProjectPhase},
    },
    layout::NavDirection,
    sim::ReviewStage,
    theme::ThemePalette,
    ui::{context::UiFrameContext, views::collab_view_by_quick_key},
    util::display_width,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Block,
};

pub(crate) fn fg(ink: Color) -> Style {
    Style::default().fg(ink)
}
pub(crate) fn strong(ink: Color) -> Style {
    fg(ink).add_modifier(Modifier::BOLD)
}
pub(crate) fn tag(t: &ThemePalette, ink: Color) -> Style {
    strong(t.pill_fg_on(ink)).bg(ink)
}
pub(crate) fn row(area: Rect, i: u16) -> Rect {
    Rect::new(area.x, area.y + i, area.width, 1)
}
pub(crate) fn fill(frame: &mut Frame, area: Rect, bg: Color) {
    frame.render_widget(Block::default().style(Style::default().bg(bg)), area);
}

pub(crate) fn ink(t: &ThemePalette, a: Assignment, n: &CollabNode<'_>) -> Color {
    match a {
        Assignment::Repair(_) | Assignment::Intake(_) => t.warn,
        Assignment::Check(j) if j.stage == ReviewStage::Changes => t.warn,
        Assignment::Check(_) => t.accent_secondary,
        Assignment::Build => {
            if let Some(alert) = n.alert {
                crate::ui::alert_color(alert, t)
            } else {
                match n.lane {
                    FlowLane::Blocked => t.fg_muted,
                    FlowLane::InProgress => t.accent_primary,
                    FlowLane::VerifyingHandoff => t.accent_secondary,
                    FlowLane::MergedDone => t.ok,
                }
            }
        }
    }
}

struct Bar<'a> {
    r: Rect,
    line: Line<'static>,
    hits: &'a mut UiHitMap,
}

impl<'a> Bar<'a> {
    fn new(r: Rect, hits: &'a mut UiHitMap) -> Self {
        Self {
            r,
            line: Line::default(),
            hits,
        }
    }
    fn left(&self) -> usize {
        (self.r.width as usize).saturating_sub(self.line.width())
    }
    fn text(&mut self, s: impl Into<String>, style: Style) {
        self.line.push_span(Span::styled(s.into(), style));
    }
    fn link(&mut self, s: impl Into<String>, style: Style, action: AppAction) {
        let text = s.into();
        let w = display_width(&text).min(self.left()) as u16;
        if w > 0 {
            let x = self.r.x + self.line.width() as u16;
            self.hits.register(Rect::new(x, self.r.y, w, 1), action);
            self.text(text, style);
        }
    }
    fn paint(self, frame: &mut Frame) {
        frame.render_widget(fit(self.line, self.r.width as usize), self.r);
    }
}

/// The strip never changes the active team's size, seed or simulation clock.
pub(crate) fn projects(frame: &mut Frame, r: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    let Some(atlas) = &ctx.snapshot.atlas else {
        return;
    };
    let t = ctx.theme;
    let n = atlas.projects.len() as u16;
    let mut x = r.x;
    for (i, p) in atlas.projects.iter().enumerate() {
        let width = (r.right() - x) / (n - i as u16);
        let cell = Rect::new(x, r.y, width, 1);
        x += width;
        let (icon, color) = match p.phase() {
            ProjectPhase::Working => ("●", t.accent_primary),
            ProjectPhase::Review => ("◇", t.accent_secondary),
            ProjectPhase::Fix => ("!", t.warn),
            ProjectPhase::Waiting => ("◷", t.fg_muted),
            ProjectPhase::Shipped => ("✓", t.ok),
        };
        let selected = atlas.active == i;
        let bg = if selected {
            t.accent_primary
        } else if i % 2 == 0 {
            t.composer_bg
        } else {
            t.panel_bg
        };
        let style = if selected {
            tag(t, bg)
        } else {
            fg(t.fg).bg(bg)
        };
        let mut tab = Line::from(vec![
            Span::styled(
                format!("{icon} "),
                if selected {
                    style
                } else {
                    strong(color).bg(bg)
                },
            ),
            Span::styled(p.mission.id.clone(), style),
        ]);
        let extra = if width >= 21 {
            match p.phase() {
                ProjectPhase::Review => " review".into(),
                ProjectPhase::Fix => " fix".into(),
                ProjectPhase::Waiting => " hold".into(),
                ProjectPhase::Shipped => " main".into(),
                _ => format!(" {}%", (100. * p.progress).round()),
            }
        } else {
            format!(" {}%", (100. * p.progress).round())
        };
        if tab.width() + extra.len() < width as usize {
            tab.push_span(Span::styled(
                extra,
                if selected { style } else { fg(color).bg(bg) },
            ));
        }
        fill(frame, cell, bg);
        frame.render_widget(fit(tab, width as usize).centered(), cell);
        hits.register(cell, AppAction::FocusProject(i));
    }
}

pub(crate) fn footer(frame: &mut Frame, r: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    let t = ctx.theme;
    fill(frame, r, t.footer_bg);
    if ctx.stealth {
        frame.render_widget(
            fit(
                Line::styled(format!("  {}", ctx.snapshot.headline), fg(t.fg_muted)),
                r.width as usize,
            ),
            r,
        );
        return;
    }
    let view =
        |key| AppAction::QuickToggleCollabView(collab_view_by_quick_key(key).unwrap_or_default());
    let kanban = ctx.collab_view.id() == "kanban";
    let mut bar = Bar::new(r, hits);
    let gap = match r.width {
        151.. => "   ",
        132.. => "  ",
        _ => " ",
    };
    let keys = [
        (
            "←→",
            "lane",
            AppAction::MoveFocusSpatial(NavDirection::Right),
            102,
        ),
        (
            "↑↓",
            "move",
            AppAction::MoveFocusSpatial(NavDirection::Down),
            117,
        ),
        if kanban {
            ("Tab", "card", AppAction::CycleFocus { reverse: false }, 56)
        } else {
            ("↑↓", "agent", AppAction::CycleFocus { reverse: false }, 56)
        },
        (
            "<>",
            "trace",
            AppAction::TraceHandoff { upstream: false },
            44,
        ),
        ("Enter", "report", AppAction::ToggleZoom, 20),
        ("!", "inbox", AppAction::OpenInbox, 29),
        ("End", "follow", AppAction::SnapPaneToLiveTail, 89),
        ("u", "world", view('u'), 56),
        if kanban {
            ("y", "tree", view('y'), 72)
        } else {
            ("w", "board", view('w'), 72)
        },
        (
            "Space",
            if ctx.paused { "play" } else { "pause" },
            AppAction::TogglePause,
            82,
        ),
        ("s", "menu", AppAction::OpenSwitcher(None), 110),
        ("?", "help", AppAction::ToggleHelp, 36),
        ("q", "quit", AppAction::Quit, 55),
    ];
    bar.text(" ", fg(t.fg));
    for (key, label, action, min) in keys {
        if !kanban && matches!(action, AppAction::MoveFocusSpatial(_)) {
            continue;
        }
        if r.width < min || display_width(key) + label.len() + 1 > bar.left() {
            continue;
        }
        if let Some(reverse) = match key {
            "←→" => Some(AppAction::MoveFocusSpatial(NavDirection::Left)),
            "↑↓" if kanban => Some(AppAction::MoveFocusSpatial(NavDirection::Up)),
            "↑↓" => Some(AppAction::CycleFocus { reverse: true }),
            "<>" => Some(AppAction::TraceHandoff { upstream: true }),
            _ => None,
        } {
            bar.link(
                key.chars().next().unwrap().to_string(),
                strong(t.accent_primary),
                reverse,
            );
            bar.link(
                key.chars().last().unwrap().to_string(),
                strong(t.accent_primary),
                action,
            );
        } else {
            bar.link(key, strong(t.accent_primary), action);
        }
        bar.link(format!(" {label}"), fg(t.fg), action);
        if gap.len() <= bar.left() {
            bar.text(gap, fg(t.fg));
        }
    }
    if let Some(toast) = ctx.toast
        && bar.left() > toast.value.len() + 4
    {
        let pad = bar.left() - display_width(&toast.value) - 2;
        bar.text(" ".repeat(pad), fg(t.fg_muted));
        bar.text(toast.value.clone(), strong(t.accent_secondary));
    }
    bar.paint(frame);
}

pub(crate) fn wrap(text: &str, w: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut buf = String::new();
    for word in text.split_whitespace() {
        if !buf.is_empty() {
            if display_width(&buf) + 1 + display_width(word) > w {
                lines.push(std::mem::take(&mut buf));
            } else {
                buf.push(' ');
            }
        }
        buf.push_str(word);
    }
    if !buf.is_empty() {
        lines.push(buf);
    }
    lines
}
