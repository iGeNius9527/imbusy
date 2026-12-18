//! Shared controls and handoffs for the task tree, Kanban and task reports.
//! Each piece of text registers the same object it names as its mouse target.
mod detail;
mod handoff;
mod release;
pub(crate) mod setup;
pub(crate) mod shift;
pub(crate) mod software;

pub(crate) use detail::focus;
pub(crate) use release::{header, review_report, status};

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
            Span::styled(ctx.snapshot.lang.project(p.mission).to_owned(), style),
        ]);
        let extra = if width >= 21 && p.phase() != ProjectPhase::Working {
            format!(" {}", ctx.snapshot.lang.phase(p.phase()))
        } else {
            format!(" {}%", (100. * p.progress).round())
        };
        if tab.width() + display_width(&extra) < width as usize {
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
    use crate::action::SwitcherTab;
    let t = ctx.theme;
    let l = ctx.snapshot.lang;
    fill(frame, r, t.footer_bg);
    if ctx.stealth {
        frame.render_widget(
            fit(
                Line::styled(
                    format!("  {}", l.goal(ctx.snapshot.mission)),
                    fg(t.fg_muted),
                ),
                r.width as usize,
            ),
            r,
        );
        return;
    }
    let world = ctx.collab_view.id() == "world";
    let board = ctx.collab_view.id() == "kanban";
    let view =
        |ch| AppAction::QuickToggleCollabView(collab_view_by_quick_key(ch).unwrap_or_default());
    let trace = !world
        || !ctx.world_only
        || ctx
            .snapshot
            .atlas
            .as_ref()
            .is_some_and(|a| !a.links.is_empty());
    let step = AppAction::CycleFocus { reverse: false };
    let mut keys = Vec::new();
    if board || (world && ctx.snapshot.mission.local.is_none()) {
        keys.push((
            "←→",
            if world {
                l.pick("project", "项目")
            } else {
                l.pick("column", "换列")
            },
            AppAction::MoveFocusSpatial(NavDirection::Right),
            2,
        ));
    }
    keys.push((
        "↑↓",
        if board {
            l.pick("card", "卡片")
        } else {
            l.pick("agent", "选人")
        },
        AppAction::MoveFocusSpatial(NavDirection::Down),
        3,
    ));
    if board {
        if ctx
            .snapshot
            .atlas
            .as_ref()
            .is_some_and(|a| a.projects.len() > 1)
        {
            keys.push((
                "Pg↑↓",
                l.pick("project", "项目"),
                AppAction::CycleProject { reverse: false },
                4,
            ));
        }
        keys.push(("Tab", l.pick("next", "下一个"), step, 8));
    }
    if trace {
        keys.push((
            "<>",
            l.pick("trace", "交接"),
            AppAction::TraceHandoff { upstream: false },
            5,
        ));
    }
    keys.extend([
        ("Enter", l.pick("report", "详情"), AppAction::ToggleZoom, 0),
        ("!", l.pick("find", "查找"), AppAction::OpenInbox, 4),
        (
            "End",
            l.pick("follow", "跟随"),
            AppAction::SnapPaneToLiveTail,
            8,
        ),
        (
            "e",
            l.pick("demos", "示例"),
            AppAction::OpenSwitcher(Some(SwitcherTab::Scenes)),
            1,
        ),
    ]);
    keys.push((
        "b",
        if board {
            l.pick("explore", "探索")
        } else {
            l.pick("board", "看板")
        },
        AppAction::SwitchMode,
        2,
    ));
    if world {
        keys.push((
            "U",
            if ctx.world_only {
                l.pick("both", "双树")
            } else {
                l.pick("world", "世界树")
            },
            AppAction::ToggleWorldFocus,
            6,
        ));
        keys.push(("y", l.pick("story", "故事树"), view('y'), 6));
    } else if !board {
        keys.push(("u", l.pick("both", "双树"), view('u'), 4));
    }
    if ctx.snapshot.mission.local.is_some() || (!world && r.width < 94) {
        keys.push(("L", l.pick("my work", "我的工作"), AppAction::OpenLocal, 1));
    } else {
        keys.push((
            "x",
            if ctx.showcasing {
                l.pick("stop", "停止")
            } else {
                l.pick("auto", "轮播")
            },
            AppAction::ToggleShowcase,
            7,
        ));
    }
    if world {
        keys.push((".", l.pick("event", "事件"), AppAction::NextCue, 7));
    }
    keys.extend([
        (
            "Space",
            if ctx.paused {
                l.pick("play", "继续")
            } else {
                l.pick("pause", "暂停")
            },
            AppAction::TogglePause,
            6,
        ),
        ("I", l.pick("中文", "EN"), AppAction::ToggleLanguage, 2),
        ("?", l.pick("help", "帮助"), AppAction::ToggleHelp, 0),
        ("q", l.pick("quit", "退出"), AppAction::Quit, 1),
    ]);
    let width = |k: &str, v: &str| display_width(k) + display_width(v) + 1;
    let budget = r.width as usize;
    let mut needed: usize = keys.iter().map(|(k, v, _, _)| width(k, v) + 1).sum();
    while needed > budget && !keys.is_empty() {
        let idx = keys.iter().enumerate().max_by_key(|(_, k)| k.3).unwrap().0;
        let (k, v, _, _) = keys.remove(idx);
        needed -= width(k, v) + 1;
    }
    let extra = budget.saturating_sub(needed) / keys.len().max(1);
    let gap = " ".repeat(1 + extra.min(2));
    let mut bar = Bar::new(r, hits);
    bar.text(" ", fg(t.fg));
    for (key, label, action, _) in keys {
        let back = match key {
            "←→" => Some(("←", "→", AppAction::MoveFocusSpatial(NavDirection::Left))),
            "↑↓" => Some(("↑", "↓", AppAction::MoveFocusSpatial(NavDirection::Up))),
            "Pg↑↓" => Some(("Pg↑", "↓", AppAction::CycleProject { reverse: true })),
            "<>" => Some(("<", ">", AppAction::TraceHandoff { upstream: true })),
            _ => None,
        };
        if let Some((left, right, prev)) = back {
            bar.link(left, strong(t.accent_primary), prev);
            bar.link(right, strong(t.accent_primary), action);
        } else {
            bar.link(key, strong(t.accent_primary), action);
        }
        bar.link(format!(" {label}"), fg(t.fg), action);
        if gap.len() <= bar.left() {
            bar.text(gap.clone(), fg(t.fg));
        }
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
        // CJK sentences and filenames may have no spaces at all.
        for ch in word.chars() {
            let size = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
            if !buf.is_empty() && display_width(&buf) + size > w {
                lines.push(std::mem::take(&mut buf));
            }
            buf.push(ch);
        }
    }
    if !buf.is_empty() {
        lines.push(buf);
    }
    lines
}

pub(crate) fn description<'a>(s: &CollabSnapshot<'a>, n: &CollabNode<'_>) -> &'a str {
    let l = s.lang;
    match s.assignment(n) {
        Assignment::Repair(r) => l.issue(r.delivery.file),
        Assignment::Check(j) if j.stage == ReviewStage::Changes => l.proof(s.mission),
        Assignment::Check(_) => l.rule(s.mission),
        Assignment::Intake(d) => l.file(d.file),
        Assignment::Build => match n.alert {
            Some(
                crate::sim::TaskAlert::Failed(detail) | crate::sim::TaskAlert::Retrying(detail),
            ) => l.problem(detail),
            _ => l.explanation(s.mission, n.index),
        },
    }
}

pub(crate) fn activity(
    s: &CollabSnapshot<'_>,
    beat: &crate::sim::StoryBeat,
    t: &ThemePalette,
) -> (Line<'static>, Option<AppAction>) {
    use crate::sim::StoryBeatKind::*;
    let l = s.lang;
    let (event, color) = match beat.kind {
        StoryBegins => (l.pick("Started", "开始"), t.fg_muted),
        ChapterSealed => (l.pick("Handed off", "交接"), t.ok),
        NexusEvent => (l.pick("Failed", "未通过"), t.err),
        CheckRetry => (l.pick("Retry", "重试"), t.warn),
        CheckPassed => (l.pick("Passed", "已通过"), t.ok),
        Review(stage) => (l.review(stage), t.accent_secondary),
        MainlineWeave => (l.pick("Delivered", "已交付"), t.ok),
    };
    let clock = beat
        .clock_hms
        .strip_prefix("00:")
        .unwrap_or(&beat.clock_hms);
    let mut line = Line::from(vec![
        Span::styled(format!(" {clock}  "), fg(t.fg_muted)),
        Span::styled(event, strong(color)),
    ]);
    let actor = s.nodes.iter().find(|n| n.handle == beat.actor_handle);
    if let Some(n) = actor {
        line.push_span(Span::styled(
            format!("  {}", l.actor(s.mission, n.index)),
            fg(t.fg_bright),
        ));
    }
    (line, actor.map(|n| AppAction::FocusPane(n.index)))
}
