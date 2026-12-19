//! The selected person, their live work and the actual next handoff.
use super::*;
use crate::{collab::world::WorldTree, sim::atlas::Delivery};

pub(crate) fn focus(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    if area.is_empty() {
        return;
    }
    let t = ctx.theme;
    let s = ctx.snapshot;
    let l = s.lang;
    let n = &s.nodes[ctx.focused];
    let a = s.assignment(n);
    let tint = ink(t, a, n);
    let first = row(area, 0);
    fill(frame, first, t.header_bg);
    hits.register(first, AppAction::ToggleZoom);
    let mut line = Bar::new(first, hits);
    if ctx.zoomed
        && let Some(book) = s.atlas.as_ref().and_then(|a| a.ledger)
    {
        let now = book.latest().second;
        line.text(
            format!(
                " {} {:02}:{:02} ",
                l.pick("Task at", "当前任务"),
                now / 60,
                now % 60
            ),
            tag(t, t.accent_primary),
        );
    } else if !ctx.stealth && area.width >= 64 {
        let mode = if ctx.following {
            l.pick("Follow", "跟随")
        } else {
            l.pick("Pinned", "固定")
        };
        line.text(format!(" {mode} "), tag(t, t.accent_primary));
    }
    line.text(
        format!("  {}  ", l.actor(s.mission, n.index)),
        strong(t.fg_bright),
    );
    line.text(format!(" {} ", l.status(a, n)), tag(t, tint));
    let active = matches!(a.lane(n), FlowLane::InProgress | FlowLane::VerifyingHandoff);
    let desc = super::description(s, n);
    let job = if area.height < 6 && line.left() >= display_width(desc) + if active { 10 } else { 2 }
    {
        desc
    } else {
        l.assignment(s.mission, n.index, a)
    };
    line.text(format!("  {job}"), strong(t.fg_bright));
    if active && line.left() >= 7 {
        let pct = a.percent(n).min(100);
        let len = line.left().saturating_sub(9).min(15);
        let done = len * pct as usize / 100;
        line.text(" ".repeat(line.left().saturating_sub(len + 6)), fg(t.fg));
        line.text("━".repeat(done), strong(tint));
        line.text("─".repeat(len - done), fg(t.border_muted));
        line.text(format!(" {pct:>3}%"), strong(tint));
    } else if area.height >= 6 && line.left() >= 22 && !ctx.stealth && !ctx.zoomed {
        let label = l.pick("Enter  View report  ", "Enter  查看详情  ");
        line.text(" ".repeat(line.left() - display_width(label)), fg(t.fg));
        line.text(label, fg(t.fg_muted));
    }
    line.paint(frame);
    if area.height >= 6 {
        super::handoff::draw(
            frame,
            Rect::new(area.x, area.y + 1, area.width, area.height - 2),
            ctx,
            hits,
        );
    } else if area.height >= 2 {
        let r = row(area, 1);
        fill(frame, r, t.panel_bg);
        let mut line = Bar::new(r, hits);
        if let Some(repair) = s.repair_crew(n.index) {
            line.text(
                format!("  {}   ", l.file(repair.delivery.file)),
                strong(t.warn),
            );
            for (i, id) in repair.crew.into_iter().enumerate() {
                if i == 1 {
                    line.text(" → ", fg(t.fg_muted));
                }
                line.link(
                    l.actor(s.mission, id),
                    strong(if repair.worker == id {
                        t.accent_primary
                    } else {
                        t.fg_bright
                    }),
                    AppAction::FocusPane(id),
                );
            }
            line.text(format!("  ·  {}", l.issue(repair.delivery.file)), fg(t.fg));
        } else if let Assignment::Intake(d) = a {
            route(&mut line, s, d, t);
        } else if let Some(j) = s.review.filter(|j| j.handoff().contains(&Some(n.index))) {
            line.text(
                format!("  {}   ", l.review(j.stage)),
                strong(t.accent_secondary),
            );
            release::reviewers(&mut line, s, j, t);
            line.text(format!("   ·   {}", l.proof(s.mission)), fg(t.fg));
        } else {
            trace(&mut line, s, n, t);
        }
        line.paint(frame);
    }
    if area.height >= 3 {
        let r = row(area, area.height - 1);
        fill(frame, r, t.panel_bg);
        let mut line = Bar::new(r, hits);
        let delivery = s
            .atlas
            .as_ref()
            .and_then(|a| WorldTree::project(a).spotlight.map(|i| a.links[i]));
        if let Some(d) =
            delivery.filter(|_| area.height >= 6 || !matches!(a, Assignment::Intake(_)))
        {
            route(&mut line, s, d, t);
        } else {
            line.text(
                format!("  {}   ", l.pick("Acceptance", "验收标准")),
                strong(t.ok),
            );
            line.text(l.rule(s.mission), fg(t.fg_bright));
            if s.mission.is_software() && !ctx.zoomed {
                let base = format!("    {}  {}", l.pick("File", "文件"), n.active_file);
                let has_diff = n.diff_added + n.diff_removed > 0;
                let diff_w = if has_diff {
                    display_width(&format!("  +{} −{}", n.diff_added, n.diff_removed))
                } else {
                    0
                };
                if display_width(&base) + diff_w <= line.left() {
                    line.text(base, fg(t.fg_muted));
                    if has_diff {
                        line.text(format!("  +{}", n.diff_added), fg(t.ok));
                        line.text(format!(" −{}", n.diff_removed), fg(t.err));
                    }
                } else if display_width(&base) <= line.left() {
                    line.text(base, fg(t.fg_muted));
                }
            }
        }
        line.paint(frame);
    }
}

fn trace(bar: &mut Bar<'_>, s: &CollabSnapshot<'_>, n: &CollabNode<'_>, t: &ThemePalette) {
    let l = s.lang;
    let name = |i| l.actor(s.mission, i);
    bar.text(
        format!("  {}  ", l.pick("Handoff", "任务交接")),
        strong(t.accent_secondary),
    );
    let prev = s.parent(n.index);
    let children = s.downstream(n.index);
    let long = children.len() <= 2 && bar.r.width >= 96;
    let label = |i| {
        if long {
            format!("{} · {}", name(i), l.task(s.mission, i))
        } else {
            name(i).to_owned()
        }
    };
    if let Some(p) = prev {
        bar.link(label(p.index), fg(t.fg), AppAction::FocusPane(p.index));
        bar.text(" → ", fg(t.fg_muted));
    } else {
        bar.text(l.pick("Start → ", "开始 → "), fg(t.fg_muted));
    }
    bar.link(
        label(n.index),
        strong(t.accent_primary),
        AppAction::FocusPane(n.index),
    );
    bar.text(" → ", fg(t.fg_muted));
    if children.is_empty() {
        bar.text(l.pick("Review", "审核"), fg(t.fg));
    }
    for (i, c) in children.iter().enumerate() {
        let text = label(c.index);
        if bar.left() < display_width(&text) + 6 {
            bar.link(
                format!(" +{}", children.len() - i),
                fg(t.fg_muted),
                AppAction::FocusPane(c.index),
            );
            break;
        }
        bar.link(
            format!("{text}  "),
            fg(t.fg_bright),
            AppAction::FocusPane(c.index),
        );
    }
}

pub(super) fn route(bar: &mut Bar<'_>, s: &CollabSnapshot<'_>, d: Delivery, t: &ThemePalette) {
    let Some(a) = &s.atlas else {
        return;
    };
    let l = s.lang;
    let [sender, receiver] = a.endpoints(d);
    let (label, tint) = crate::ui::views::world::route_status(l, d, a, t);
    let wide = bar.left() >= 59;
    let link = |bar: &mut Bar<'_>, (project, worker): (usize, usize)| {
        let p = &a.projects[project];
        let text = if wide {
            format!("{} · {}", l.project(p.mission), l.actor(p.mission, worker))
        } else {
            l.project(p.mission).to_owned()
        };
        bar.link(
            text,
            strong(if project == a.active {
                t.accent_primary
            } else {
                t.fg_bright
            }),
            AppAction::FocusAssignment { project, worker },
        );
    };
    bar.text("  ", fg(t.fg));
    link(bar, sender);
    bar.text(format!(" → {} → ", l.file(d.file)), fg(t.fg));
    link(bar, receiver);
    if display_width(&label) + 3 < bar.left() {
        bar.text(format!("   {label}"), strong(tint));
    }
    // A manifest is known at dispatch, but it has not been received yet.
    if !matches!(d.state, crate::sim::atlas::DeliveryState::InTransit(_))
        && let Some(m) = a.orders.and_then(|b| b.manifest(d))
    {
        let text = format!(
            "   {} {}  /  {} {}",
            l.pick("Received", "收到"),
            m.records,
            l.pick("expected", "应有"),
            m.expected
        );
        if display_width(&text) <= bar.left() {
            bar.text(text, fg(if m.matches() { t.ok } else { t.warn }));
        }
    }
}
