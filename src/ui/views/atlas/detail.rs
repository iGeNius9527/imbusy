//! A drill-down into the selected release below the spread.

use super::{
    handoffs::{exchanges, merge_queue, recovery_report},
    *,
};
use crate::{
    collab::NodeLifecycle,
    sim::{GateStatus, StoryBeatKind},
    ui::pane,
};

pub(super) fn render(
    frame: &mut Frame,
    mut area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    if area.height >= 7 && area.width >= 64 {
        pipeline(frame, row(area, 0), ctx, hits, atlas, inks);
        area.y += 1;
        area.height -= 1;
    }
    let w = area.width;
    let route_w = if w >= 116 {
        ((u32::from(w) * 28 / 100) as u16).clamp(34, 54)
    } else if w >= 65 {
        (w * 44 / 100).clamp(31, 46)
    } else {
        0
    };
    let team_w = if w >= 116 {
        ((u32::from(w) * 34 / 100) as u16).clamp(42, 61)
    } else {
        w - route_w
    };
    let team = Rect::new(area.x, area.y, team_w, area.height);
    let routes = Rect::new(area.right() - route_w, area.y, route_w, area.height);
    let report = Rect::new(team.right(), area.y, w - team_w - route_w, area.height);
    roster(frame, team, ctx, hits, atlas, inks);
    if !report.is_empty() {
        session(frame, report, ctx, hits, atlas, inks);
    }
    if !routes.is_empty() {
        exchanges(frame, routes, ctx, hits, atlas, inks);
    }
}

fn pipeline(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let theme = ctx.theme;
    let snap = ctx.snapshot;
    let accent = color(inks.tracks[atlas.active]);
    band(frame, area, theme.header_bg);
    let title = if area.width >= 103 {
        format!(
            " {:02}  {}  ",
            atlas.active + 1,
            truncate_to_width(&snap.mission.id, 18)
        )
    } else {
        format!(" {} ", truncate_to_width(&snap.mission.ticket_prefix, 4))
    };
    let w = display_width(&title) as u16;
    let label = Rect::new(area.x, area.y, w, 1);
    write(frame, label, Line::styled(title, badge(theme, accent)));
    hits.register(label, AppAction::OpenSwitcher(Some(SwitcherTab::Missions)));
    let count = snap.gates.iter().filter(|g| g.worker_count > 0).count() as u16;
    let width = (area.width - w) / count.max(1);
    let mut x = label.right();
    for gate in &snap.gates {
        let Some(idx) = gate.lead_slot.map(|s| s - 1) else {
            continue;
        };
        let separator = if x == label.right() {
            " "
        } else if gate.stage as usize == 4 && snap.num_depths < count as usize {
            " ∥ "
        } else {
            " → "
        };
        let status = match gate.status {
            GateStatus::LockedDone => ("✓".to_string(), theme.ok),
            GateStatus::BlockedOn(_) => ("·".to_string(), theme.fg_dim),
            GateStatus::UnlockingInFlight => ("↗".to_string(), theme.accent_primary),
            _ => (format!("{}%", gate.progress_pct), theme.fg_bright),
        };
        let (mark, ink) = if let Some(alert) = snap.nodes[idx].alert {
            (
                alert.symbol().to_owned(),
                crate::ui::alert_color(alert, theme),
            )
        } else {
            status
        };
        let name = gate.stage.studio_short_name(snap.mission.kind);
        let short = name.split('/').next().unwrap_or(name);
        let mut line = Line::from(Span::styled(separator, fg(theme.fg_muted)));
        if width >= 22 {
            line.push_span(Span::styled(
                format!("{}  ", gate.gate_label),
                fg(theme.fg_dim),
            ));
        }
        line.push_span(Span::styled(
            if width >= 18 { name } else { short },
            bold(ink),
        ));
        line.push_span(Span::styled(format!(" {mark}"), bold(ink)));
        let target = Rect::new(x, area.y, width, 1);
        write(frame, target, line);
        hits.register(target, AppAction::FocusPane(idx));
        x += width;
    }
}

fn roster(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let theme = ctx.theme;
    let accent = color(inks.tracks[atlas.active]);
    let all = &ctx.snapshot.nodes;
    let budget = usize::from(area.height - 1);
    let start = ctx
        .focused
        .saturating_sub(budget / 2)
        .min(all.len().saturating_sub(budget));
    let end = (start + budget).min(all.len());
    let count = if all.len() <= budget {
        format!(
            "{} agent{} ",
            all.len(),
            if all.len() == 1 { "" } else { "s" }
        )
    } else {
        format!("{}-{} / {} ", start + 1, end, all.len())
    };
    band(frame, row(area, 0), theme.panel_bg);
    two_ends(
        frame,
        row(area, 0),
        Line::styled("  TEAM", bold(accent)),
        Line::styled(count, fg(theme.fg_muted)),
    );
    let mut y = 1;
    for node in &all[start..end] {
        let rect = row(area, y);
        hits.pane_rects[node.index] = rect;
        if node.is_focused {
            band(frame, rect, theme.composer_bg);
        }
        let recovery = atlas
            .recovery
            .filter(|r| r.slot == atlas.active && r.worker == node.index);
        let (state, ink) = if let Some(job) = recovery {
            (
                format!(
                    "{} {}%",
                    if job.job.verifying() { "QA" } else { "FIX" },
                    job.job.percent()
                ),
                theme.warn,
            )
        } else if let Some(alert) = node.alert {
            (
                alert.label().to_owned(),
                crate::ui::alert_color(alert, theme),
            )
        } else {
            match node.lifecycle {
                NodeLifecycle::Blocked { blocker_slot, .. } => {
                    (format!("WAIT {:02}", blocker_slot), theme.fg_muted)
                }
                NodeLifecycle::Receiving { .. } => ("RECEIVE".to_owned(), theme.accent_secondary),
                NodeLifecycle::Working { .. } => (
                    format!(
                        "{} {:>2}%",
                        node.phase.badge(),
                        ctx.workers[node.index].task_progress_pct()
                    ),
                    accent,
                ),
                NodeLifecycle::Completed { .. } => ("✓ DONE".to_owned(), theme.ok),
            }
        };
        let slot = if node.is_focused {
            badge(theme, accent)
        } else {
            fg(theme.fg_dim)
        };
        let mut text = Line::from(Span::styled(format!(" {:02} ", node.slot_id), slot));
        if area.width >= 45 {
            text.push_span(Span::styled(
                format!(" {:<11}", node.handle),
                fg(if node.is_focused {
                    accent
                } else {
                    theme.fg_muted
                }),
            ));
        }
        text.push_span(Span::styled(
            format!(" {}", recovery.map_or(node.task.short, |r| r.delivery.file)),
            if node.is_focused {
                bold(theme.fg_bright)
            } else {
                fg(theme.fg)
            },
        ));
        let mut right = Line::default();
        if area.width >= 52 {
            let progress = recovery.map_or_else(
                || ctx.workers[node.index].task_progress_pct(),
                |r| r.job.percent() as u8,
            );
            let n = (progress as usize + 10) / 20;
            right.push_span(Span::styled("━".repeat(n), fg(ink)));
            right.push_span(Span::styled("─".repeat(5 - n), fg(theme.border_muted)));
        }
        right.push_span(Span::styled(format!(" {state:>8} "), bold(ink)));
        two_ends(frame, rect, text, right);
        y += 1;
    }
    if area.height.saturating_sub(y) >= 3 {
        y += 1;
        write(
            frame,
            row(area, y),
            Line::styled("  RECENT EVENTS", bold(theme.fg_muted)),
        );
        y += 1;
        for beat in ctx
            .snapshot
            .beats
            .iter()
            .rev()
            .take(usize::from(area.height - y))
        {
            let (action, ink) = match beat.kind {
                StoryBeatKind::StoryBegins => ("START", theme.fg_muted),
                StoryBeatKind::ChapterSealed => ("SENT", theme.accent_primary),
                StoryBeatKind::NexusEvent => ("FAILED", theme.err),
                StoryBeatKind::CheckRetry => ("RETRY", theme.warn),
                StoryBeatKind::CheckPassed => ("PASS", theme.ok),
                StoryBeatKind::MainlineWeave => ("MERGED", theme.ok),
            };
            let mut text = Line::from(Span::styled(format!("  {action:<7}"), bold(ink)));
            if area.width >= 44 {
                text.push_span(Span::styled(
                    format!("{:<12}", beat.actor_handle),
                    fg(theme.fg_muted),
                ));
            }
            text.push_span(Span::styled(beat.detail.clone(), fg(theme.fg)));
            write(frame, row(area, y), text);
            y += 1;
        }
    }
}

fn session(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let worker = &ctx.workers[ctx.focused];
    let theme = ctx.theme;
    let accent = color(inks.tracks[atlas.active]);
    band(frame, area, theme.panel_bg);
    let mode = if ctx.following { "FOLLOW" } else { "PINNED" };
    let title = Line::from(vec![
        Span::styled(format!("  {mode}   "), bold(accent)),
        Span::styled(
            format!("#{:02} {}  ", worker.slot_id, worker.role.handle),
            bold(theme.fg_bright),
        ),
    ]);
    two_ends(
        frame,
        row(area, 0),
        title,
        Line::styled(
            format!("{}  ", worker.persona().display_name),
            fg(theme.fg_muted),
        ),
    );
    let body = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
    if let Some(job) = atlas
        .recovery
        .filter(|r| r.slot == atlas.active && r.worker == ctx.focused)
    {
        recovery_report(frame, body, job, atlas, theme, inks);
    } else if ctx.following
        && atlas.scene.finale.is_some()
        && atlas.projects[atlas.active].waiting_for.is_some()
    {
        hits.register(area, AppAction::ToggleZoom);
        merge_queue(frame, body, atlas, theme, inks, hits);
        return;
    } else {
        pane::render_session(frame, body, worker, ctx.snapshot.mission, theme, false);
    }
    hits.register(area, AppAction::ToggleZoom);
}
