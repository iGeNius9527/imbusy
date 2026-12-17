//! The same selection follows an agent from a task leaf to a board card.
use super::*;
use crate::{
    collab::{NodeLifecycle, world::WorldTree},
    sim::atlas::DeliveryState,
};

pub(crate) fn focus(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    if area.is_empty() {
        return;
    }
    let t = ctx.theme;
    let s = ctx.snapshot;
    let n = &s.nodes[ctx.focused];
    let a = s.assignment(n);
    let tint = ink(t, a, n);
    let first = row(area, 0);
    fill(frame, first, t.header_bg);
    hits.register(first, AppAction::ToggleZoom);
    let mut line = Bar::new(first, hits);
    if area.width >= 103 && !ctx.stealth {
        line.text(
            if ctx.following { " FOLLOW " } else { " PIN " },
            tag(t, t.accent_primary),
        );
    }
    line.text(
        format!("  {:02}  {}  ", n.slot_id, n.handle),
        strong(t.fg_bright),
    );
    line.text(format!("{}  ", n.ticket_key), fg(t.fg_muted));
    line.text(format!(" {} ", a.status(n)), tag(t, tint));
    let action = match a {
        Assignment::Build => n.task.fitting(line.left().saturating_sub(2)),
        Assignment::Repair(r) => r.delivery.file,
        Assignment::Check(j) => {
            if j.stage == ReviewStage::Changes {
                "Add evidence for recheck"
            } else {
                "Review release evidence"
            }
        }
        Assignment::Intake(d) => d.file,
    };
    line.text(format!("  {action}"), strong(t.fg_bright));
    if line.left() >= 19 && matches!(a.lane(n), FlowLane::InProgress | FlowLane::VerifyingHandoff) {
        let value = a.percent(n).min(100);
        let k = (value / 10) as usize;
        line.text(" ".repeat(line.left() - 17), fg(t.fg));
        line.text("━".repeat(k), strong(tint));
        line.text("─".repeat(10 - k), fg(t.border_muted));
        line.text(format!(" {value:>3}%"), strong(tint));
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
        if let Some(r) = s.repair_crew(n.index) {
            line.text("  REPAIR   ", strong(t.warn));
            for (i, id) in r.crew.into_iter().enumerate() {
                if i == 1 {
                    line.text(" → ", fg(t.fg_muted));
                }
                line.link(
                    s.nodes[id].handle,
                    strong(if r.worker == id {
                        t.accent_primary
                    } else {
                        t.fg_bright
                    }),
                    AppAction::FocusPane(id),
                );
            }
            let next = if r.job.verifying() {
                if r.job.resend() {
                    "Resend the same revision"
                } else {
                    "Accept the corrected input"
                }
            } else {
                r.job.review()
            };
            line.text(format!("   next · {next}"), fg(t.fg));
        } else if matches!(a, Assignment::Intake(_)) {
            if area.height >= 3 {
                line.text("  HOLD     ", strong(t.warn));
                line.text(&s.headline, fg(t.fg_bright));
            } else {
                exchange(&mut line, s, t);
            }
        } else if let Some(j) = s.review.filter(|j| j.handoff().contains(&Some(n.index))) {
            line.text("  CHECK    ", strong(t.accent_secondary));
            release::reviewers(&mut line, s, j, t);
            let desc = if j.stage == ReviewStage::Changes {
                j.acceptance.condition
            } else {
                j.acceptance.evidence
            };
            line.text(format!("   ·   {desc}"), fg(t.fg));
        } else {
            trace(&mut line, s, n, t);
        }
        line.paint(frame);
    }
    if area.height >= 3 {
        let r = row(area, area.height - 1);
        fill(frame, r, t.panel_bg);
        let mut line = Bar::new(r, hits);
        if !exchange(&mut line, s, t) {
            line.text("  ACCEPT   ", strong(t.ok));
            line.text(s.mission.acceptance().condition, fg(t.fg_bright));
            if display_width(n.active_file) + 11 <= line.left() {
                line.text(format!("    FILE  {}", n.active_file), fg(t.fg_muted));
            }
        }
        line.paint(frame);
    }
}

fn trace(bar: &mut Bar<'_>, s: &CollabSnapshot<'_>, n: &CollabNode<'_>, t: &ThemePalette) {
    let wide = bar.r.width >= 108;
    let names = |node: &CollabNode<'_>| {
        if wide {
            format!("{} {}", node.handle, node.short_file)
        } else {
            node.handle.to_owned()
        }
    };
    bar.text("  PATH     ", strong(t.accent_primary));
    if let Some(p) = s.parent(n.index) {
        bar.link(names(p), fg(t.fg), AppAction::FocusPane(p.index));
    } else {
        bar.text("brief", fg(t.fg_muted));
    }
    bar.text(" → ", fg(t.fg_muted));
    bar.link(n.handle, strong(t.accent_primary), AppAction::ToggleZoom);
    if wide || bar.left() > display_width(n.short_file) + 23 {
        bar.text(format!(" {}", n.short_file), fg(t.fg_bright));
    }
    bar.text(" → ", fg(t.fg_muted));
    let children = s.downstream(n.index);
    if children.is_empty() {
        let label = if s.converging_to_main {
            "main ✓"
        } else if s.receiving().is_some() {
            "release on hold"
        } else {
            "release check"
        };
        bar.text(label, fg(t.fg_muted));
    } else {
        for (i, next) in children.iter().enumerate() {
            if i > 0 && (i >= 3 || bar.left() < display_width(next.handle) + 8) {
                bar.text(
                    format!(" +{}", children.len() - i),
                    strong(t.accent_primary),
                );
                break;
            }
            if i > 0 {
                bar.text(" · ", fg(t.fg_muted));
            }
            bar.link(
                next.handle,
                strong(if next.alert.is_some() { t.warn } else { t.fg }),
                AppAction::FocusPane(next.index),
            );
        }
    }
    if let NodeLifecycle::Blocked { blocker_handle, .. } = n.lifecycle {
        let msg = format!("    waiting for {blocker_handle}");
        if msg.len() < bar.left() {
            bar.text(msg, fg(t.warn));
        }
    }
}

/// Trace the same real receipt the World Tree would highlight.
fn exchange(bar: &mut Bar<'_>, s: &CollabSnapshot<'_>, t: &ThemePalette) -> bool {
    let Some(a) = s.atlas.as_ref() else {
        return false;
    };
    let tree = WorldTree::project(a);
    let Some(i) = tree.spotlight else {
        return false;
    };
    let d = a.links[i];
    let wide = bar.r.width >= 103;
    let [sender, receiver] = a.endpoints(d);
    bar.text("  FILE     ", strong(t.accent_secondary));
    let link = |bar: &mut Bar<'_>, (project, worker): (usize, usize)| {
        let p = &a.projects[project];
        let name = if wide {
            format!(
                "{}/{} {}",
                p.mission.company,
                p.mission.id,
                p.handle(worker)
            )
        } else {
            p.mission.id.clone()
        };
        bar.link(
            name,
            strong(if project == a.active {
                t.accent_primary
            } else {
                t.fg_bright
            }),
            AppAction::FocusAssignment { project, worker },
        );
    };
    link(bar, sender);
    let revision = d
        .revision
        .filter(|_| d.state != DeliveryState::Waiting)
        .map_or(String::new(), |v| format!(" v{v}"));
    bar.text(format!(" → {}{revision} → ", d.file), fg(t.fg));
    link(bar, receiver);
    let (label, ink) = crate::ui::views::world::delivery_label(d, a, t, bar.r.width < 88);
    if label.len() + 3 < bar.left() {
        bar.text(format!("   {label}"), strong(ink));
    }
    if let Some(m) = a.orders.and_then(|b| b.manifest(d)) {
        let text = format!("   {} rows / {} expected", m.records, m.expected);
        if text.len() <= bar.left() {
            bar.text(text, fg(if m.matches() { t.ok } else { t.warn }));
        }
    }
    true
}
