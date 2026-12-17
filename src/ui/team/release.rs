//! Show the same gates that the simulation checks before it can merge.
use super::*;
use crate::sim::{GateStatus, ReleaseReview};

pub(crate) fn status(frame: &mut Frame, r: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    use GateStatus::*;
    let s = ctx.snapshot;
    let t = ctx.theme;
    let wide = r.width >= 108;
    fill(frame, r, t.panel_bg);
    let mut bar = Bar::new(r, hits);
    if ctx.paused {
        bar.text(" PAUSED ", tag(t, t.warn));
    }
    if let Some(j) = s.review {
        let tint = if j.stage == ReviewStage::Changes {
            t.warn
        } else {
            t.accent_secondary
        };
        bar.text(format!(" {} ", j.stage.label()), tag(t, tint));
        bar.text(" ", fg(t.fg));
        reviewers(&mut bar, s, j, t);
        bar.text(format!("   {}%  ", j.percent()), strong(tint));
        bar.text(j.action(), fg(t.fg_bright));
        bar.paint(frame);
        return;
    }
    if wide {
        bar.text("  PIPELINE   ", strong(t.fg_bright));
    } else {
        bar.text(" ", fg(t.fg));
    }
    let mut depth = None;
    for gate in &s.gates {
        let Some(n) = s
            .nodes
            .iter()
            .find(|n| n.stage == gate.stage && n.is_wave_gatekeeper)
        else {
            continue;
        };
        let (value, color) = match gate.status {
            Absent => continue,
            LockedDone => ("✓".to_owned(), t.ok),
            ActiveGate | TailFinishing => (format!("{}%", gate.progress_pct), t.accent_primary),
            UnlockingInFlight => ("↳".into(), t.accent_secondary),
            BlockedOn(_) => ("·".into(), t.fg_muted),
        };
        if let Some(prev) = depth {
            let arrow = if prev == n.topological_depth {
                "+"
            } else {
                "→"
            };
            bar.text(
                if wide {
                    format!("  {arrow}  ")
                } else {
                    format!(" {arrow} ")
                },
                fg(t.fg_muted),
            );
        }
        depth = Some(n.topological_depth);
        let stage = n.stage.studio_short_name(s.mission.kind);
        let name = if wide {
            stage
        } else {
            stage.split('/').next().unwrap_or(stage)
        };
        bar.link(
            format!("{name} {value}"),
            strong(color),
            AppAction::FocusPane(n.index),
        );
    }
    if let Some(a) = &s.atlas {
        let (got, count) = a.inputs(a.active);
        if count > 0 && bar.left() >= 25 {
            bar.text(
                format!("  │  IN {got}/{count}"),
                fg(if got == count { t.ok } else { t.fg_muted }),
            );
        }
    }
    if bar.left() >= 11 {
        let (text, color) = if s.converging_to_main {
            ("  → MAIN ✓", t.ok)
        } else {
            ("  → REVIEW", t.fg_muted)
        };
        bar.text(text, strong(color));
    }
    if bar.left() >= 17 {
        bar.text(
            format!("   {}/{} tasks", s.done_count, s.nodes.len()),
            fg(t.fg),
        );
    }
    bar.paint(frame);
}

pub(super) fn reviewers(
    bar: &mut Bar<'_>,
    s: &CollabSnapshot<'_>,
    j: ReleaseReview,
    t: &ThemePalette,
) {
    for (index, id) in j.handoff().into_iter().enumerate() {
        if index == 1 {
            bar.text(" → ", fg(t.fg_muted));
        }
        if let Some(i) = id {
            bar.link(
                s.nodes[i].handle,
                strong(if index == 1 {
                    t.accent_primary
                } else {
                    t.fg_bright
                }),
                AppAction::FocusPane(i),
            );
        } else {
            bar.text("CI", strong(t.fg_bright));
        }
    }
}

/// The check applies to the whole release. Keep the pinned worker's own log
/// below it, including when looking back at the other side of a request.
pub(crate) fn review_report(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    j: ReleaseReview,
) {
    let s = ctx.snapshot;
    let t = ctx.theme;
    let h = if area.height >= 17 { 4 } else { 1 };
    let head = Rect::new(area.x, area.y, area.width, h);
    fill(frame, head, t.panel_bg);
    let mut bar = Bar::new(row(head, 0), hits);
    if ctx.stealth || area.height < 17 {
        bar.text(" DEMO ", tag(t, t.accent_primary));
        bar.text(
            format!("  {} v{}   ", j.stage.label(), j.revision),
            strong(t.warn),
        );
        reviewers(&mut bar, s, j, t);
        bar.text(format!("    {}%", j.percent()), strong(t.accent_secondary));
    } else {
        let n = &s.nodes[ctx.focused];
        bar.text(" RELEASE REVIEW ", tag(t, t.accent_secondary));
        bar.text(
            format!("   {}   {}   ", n.ticket_key, n.handle),
            strong(t.fg_bright),
        );
        bar.text(n.task.short, fg(t.fg));
    }
    bar.paint(frame);
    if h == 4 {
        for (i, (name, desc)) in [
            ("RULE", j.acceptance.condition),
            ("EVIDENCE", j.acceptance.evidence),
            (
                "NEXT",
                match j.stage {
                    ReviewStage::Changes => {
                        "Return evidence for another check. Merge remains on hold."
                    }
                    ReviewStage::Recheck => {
                        "Compare the new evidence with the original requirement."
                    }
                    _ => "Approve the release or return it to the author.",
                },
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let line = Line::from(vec![
                Span::styled(format!("  {name:<10}"), strong(t.fg_muted)),
                Span::styled(
                    desc,
                    if desc == j.action() {
                        strong(t.fg_bright)
                    } else {
                        fg(t.fg)
                    },
                ),
            ]);
            frame.render_widget(fit(line, area.width as usize), row(head, i as u16 + 1));
        }
    }
    let log = Rect::new(area.x, head.bottom(), area.width, area.height - h);
    crate::ui::pane::render_session(
        frame,
        log,
        &ctx.workers[ctx.focused],
        s.mission,
        t,
        ctx.stealth,
    );
}
