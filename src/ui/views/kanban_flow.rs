//! A ticket board with one stable column per state. The only open
//! transcript belongs to the worker the viewer explicitly inspects.
mod cards;
mod notes;

use crate::{
    action::{AppAction, UiHitMap},
    agents::chrome::fit,
    collab::{
        CollabNode, CollabPerspective, CollabSnapshot, CollabStageLayout, CollabView, FlowLane,
        board::Board, work::Assignment,
    },
    sim::TaskAlert,
    theme::ThemePalette,
    ui::{
        context::UiFrameContext,
        team::{self, fg, fill, ink, row, strong, tag},
    },
    util::display_width,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::Color,
    text::{Line, Span},
};

pub struct KanbanFlowView;

impl CollabView for KanbanFlowView {
    fn id(&self) -> &'static str {
        "kanban"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["flow", "kanban-flow", "sprint"]
    }
    fn quick_toggle_key(&self) -> Option<char> {
        Some('w')
    }
    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::TaskCentric
    }
    fn short_label(&self) -> &'static str {
        "kanban"
    }
    fn topology_tag(&self) -> &'static str {
        "Full board"
    }
    fn title(&self) -> &'static str {
        "Sprint Kanban Flow"
    }
    fn description(&self) -> &'static str {
        "Trace queued work, active owners, release checks and completed tasks"
    }
    fn stage_layout(&self, _: Rect, _: usize) -> CollabStageLayout {
        CollabStageLayout::TaskBoard
    }
    fn render(
        &self,
        frame: &mut Frame,
        r: Rect,
        s: &CollabSnapshot<'_>,
        _: &[Rect],
        t: &ThemePalette,
    ) {
        draw(frame, r, s, t, &mut UiHitMap::default());
    }
}

pub(crate) fn render_focused(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
) {
    let lines = match area.height {
        0..=6 => 0,
        7..=13 => 1,
        14..=21 => 2,
        29.. if area.width >= 106 => (area.height / 5).clamp(6, 9),
        _ => 3,
    };
    let board = Rect::new(area.x, area.y, area.width, area.height - lines);
    draw(frame, board, ctx.snapshot, ctx.theme, hits);
    team::focus(
        frame,
        Rect::new(area.x, board.bottom(), area.width, lines),
        ctx,
        hits,
    );
}

fn draw(
    frame: &mut Frame,
    area: Rect,
    s: &CollabSnapshot<'_>,
    t: &ThemePalette,
    hits: &mut UiHitMap,
) {
    if area.height < 2 || area.width < 12 {
        return;
    }
    let lanes = Board::project(s);
    let w = area.width as usize;
    let l = s.lang;
    let mut title = Line::styled(
        format!("  {}   ", l.pick("Goal", "项目目标")),
        strong(t.accent_primary),
    );
    let ready = lanes.lanes[3].len();
    let count = format!("{ready}/{} {} ", s.nodes.len(), l.pick("done", "已完成"));
    let space = w.saturating_sub(title.width() + display_width(&count) + 2);
    let goal = if let Some(a) = s
        .atlas
        .as_ref()
        .filter(|a| a.completed_at.is_some() && a.projects.len() == 1)
    {
        l.outcome(a.scene)
    } else {
        l.goal(s.mission)
    };
    if space >= 10 {
        title.push_span(Span::styled(
            crate::ui::truncate_to_width(goal, space),
            fg(t.fg_bright),
        ));
    }
    paint_pair(
        frame,
        row(area, 0),
        title,
        Line::styled(count, strong(t.ok)),
    );
    let body = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
    if body.width < 72 || body.height < 6 {
        compact(frame, body, s, t, hits, &lanes);
        return;
    }
    let mut x = body.x;
    for (i, tickets) in lanes.lanes.iter().enumerate() {
        let gap = u16::from(i < 3);
        let span = (body.right() - x) / (4 - i as u16);
        let r = Rect::new(x, body.y, span - gap, body.height);
        x += span;
        let mut lane = Lane {
            snapshot: s,
            t,
            hits,
            number: i,
            tint: hue(t, i),
            shared_input: None,
        };
        lane.draw(frame, r, tickets);
    }
}

fn paint_pair(frame: &mut Frame, r: Rect, left: Line<'static>, right: Line<'static>) {
    // A styled Line paints its entire rectangle, including alignment padding.
    // Separate the rectangles so a status cannot recolor the selected title.
    let w = right.width().min(r.width as usize) as u16;
    let room = r.width.saturating_sub(w + u16::from(w > 0));
    frame.render_widget(fit(left, room as usize), Rect::new(r.x, r.y, room, 1));
    frame.render_widget(fit(right, w as usize), Rect::new(r.right() - w, r.y, w, 1));
}

fn hue(t: &ThemePalette, i: usize) -> Color {
    [t.warn, t.accent_primary, t.accent_secondary, t.ok][i]
}
/// Only vertical space limits the number of cards. Every ticket is reachable
/// with Tab or the arrow keys. The focused one always stays inside the window.
fn window(visible: usize, items: &[usize], s: &CollabSnapshot<'_>) -> usize {
    let pos = items
        .iter()
        .position(|&i| s.nodes[i].is_focused)
        .unwrap_or(0);
    pos.saturating_sub(visible / 2)
        .min(items.len().saturating_sub(visible))
}

fn compact(
    frame: &mut Frame,
    r: Rect,
    s: &CollabSnapshot<'_>,
    t: &ThemePalette,
    hits: &mut UiHitMap,
    b: &Board,
) {
    let tickets = b.lanes.iter().flatten().copied().collect::<Vec<_>>();
    let height = r.height as usize;
    let start = window(height, &tickets, s);
    for (y, &idx) in tickets.iter().skip(start).take(height).enumerate() {
        let rect = row(r, y as u16);
        let n = &s.nodes[idx];
        let a = s.assignment(n);
        let tint = ink(t, a, n);
        let l = s.lang;
        let mut line = Line::from(vec![
            Span::styled(
                if n.is_focused { "▸ " } else { "  " },
                if n.is_focused {
                    tag(t, tint)
                } else {
                    fg(t.fg_muted)
                },
            ),
            Span::styled(format!("{}  ", l.status(a, n)), strong(tint)),
        ]);
        if r.width >= 33 {
            line.push_span(Span::styled(
                format!("{}  ", l.actor(s.mission, n.index)),
                fg(t.fg_muted),
            ));
        }
        line.push_span(Span::styled(
            l.assignment(s.mission, n.index, a),
            strong(t.fg_bright),
        ));
        if n.is_focused {
            fill(frame, rect, t.header_bg);
        }
        frame.render_widget(fit(line, r.width as usize), rect);
        hits.register(rect, AppAction::FocusPane(idx));
    }
}

struct Lane<'a, 'b> {
    snapshot: &'a CollabSnapshot<'a>,
    t: &'a ThemePalette,
    hits: &'b mut UiHitMap,
    number: usize,
    tint: Color,
    shared_input: Option<usize>,
}

impl Lane<'_, '_> {
    fn draw(&mut self, frame: &mut Frame, r: Rect, tickets: &[usize]) {
        let t = self.t;
        let count = tickets.len();
        let head = row(r, 0);
        fill(frame, head, self.tint);
        let l = self.snapshot.lang;
        let software = self.snapshot.mission.id == "order-service";
        let label = match (self.number, software, r.width) {
            (0, ..) => l.pick("To do", "待开始"),
            (1, true, _) => l.pick("In development", "开发中"),
            (1, _, _) => l.pick("In progress", "进行中"),
            (2, true, 24..) => l.pick("Testing & review", "测试与审查"),
            (2, _, 24..) => l.pick("Checks & handoff", "核对与交接"),
            (2, ..) => l.pick("Checking", "核对中"),
            _ => l.pick("Done", "已完成"),
        };
        let mut left = Line::styled(format!(" {label}"), tag(t, self.tint));
        // A whole fan-out can wait on one person's output. Name them once,
        // and use the extra line on each card for that recipient's own work.
        let s = self.snapshot;
        if self.number == 0
            && count >= 3
            && let Some(p) = s.parent(tickets[0])
            && left.width() + display_width(l.actor(s.mission, p.index)) + 8 <= r.width as usize
            && tickets.iter().all(|&i| {
                let node = &s.nodes[i];
                node.alert.is_none()
                    && matches!(s.assignment(node), Assignment::Build)
                    && s.parent(i).is_some_and(|n| n.index == p.index)
            })
        {
            self.shared_input = Some(p.index);
            left.push_span(Span::styled(
                format!("  ← {}", l.actor(s.mission, p.index)),
                tag(t, self.tint),
            ));
        }
        paint_pair(
            frame,
            head,
            left,
            Line::styled(format!(" {count} "), tag(t, self.tint)),
        );
        if let Some(idx) = self.shared_input.or_else(|| tickets.first().copied()) {
            self.hits.register(head, AppAction::FocusPane(idx));
        }
        let space = r.height as usize - 1;
        let paged = count > space;
        let cap = space - usize::from(paged);
        let begin = window(cap, tickets, self.snapshot);
        let step = (cap / count.max(1)).clamp(1, 7);
        let height = step - usize::from(step >= 5);
        let mut y = r.y + 1;
        for (i, &id) in tickets.iter().skip(begin).take(cap).enumerate() {
            let cell = Rect::new(r.x, y, r.width, height as u16);
            self.card(
                frame,
                cell,
                &self.snapshot.nodes[id],
                (i + begin).is_multiple_of(2),
            );
            self.hits.register(cell, AppAction::FocusPane(id));
            y += step as u16;
        }
        if paged {
            let last = row(r, r.height - 1);
            let label = format!(" {}–{} / {count}  ↓", begin + 1, begin + cap);
            frame.render_widget(
                fit(Line::styled(label, strong(self.tint)), r.width as usize),
                last,
            );
            self.hits
                .register(last, AppAction::FocusPane(tickets[(begin + cap) % count]));
        } else {
            let y = y + u16::from(y > r.y + 1 && step < 5);
            if y + 2 <= r.bottom() {
                self.notes(
                    frame,
                    Rect::new(r.x, y, r.width, r.bottom() - y),
                    count == 0,
                );
            }
        }
    }
}
