//! A drill-down into the selected release below the spread.

use super::*;
use crate::{
    collab::NodeLifecycle,
    sim::{GateStatus, StoryBeatKind, atlas::Delivery},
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
        (w * 42 / 100).clamp(30, 43)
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
        let (state, ink) = if let Some(alert) = node.alert {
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
            format!(" {}", node.task.short),
            if node.is_focused {
                bold(theme.fg_bright)
            } else {
                fg(theme.fg)
            },
        ));
        let mut right = Line::default();
        if area.width >= 52 {
            let progress = ctx.workers[node.index].task_progress_pct();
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
    pane::render_session(frame, body, worker, ctx.snapshot.mission, theme, false);
    hits.register(area, AppAction::ToggleZoom);
}

pub(super) fn delivery_label(
    d: Delivery,
    atlas: &AtlasSnapshot<'_>,
    theme: &ThemePalette,
) -> (String, Color) {
    let source = &atlas.projects[d.from];
    match d.state {
        DeliveryState::Waiting if source.alert.is_some() => ("BLOCKED".into(), theme.warn),
        DeliveryState::Waiting => (format!("WAIT {}", d.stage.short_name()), theme.fg_muted),
        DeliveryState::InTransit(ms) => (
            format!("SENDING {:>2}%", ms * 100 / TRANSIT_MS),
            theme.accent_primary,
        ),
        DeliveryState::Repairing(job) => {
            (format!("{} {}%", job.label(), job.percent()), theme.warn)
        }
        DeliveryState::Received => ("RECEIVED".into(), theme.ok),
        DeliveryState::Integrated => ("MERGED".into(), theme.ok),
    }
}

fn exchanges(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let theme = ctx.theme;
    let gold = color(inks.gold);
    let stride = if area.height >= 10 {
        3
    } else if area.height >= 7 {
        2
    } else {
        1
    };
    let name = if area.width >= 37 {
        "  CROSS-ORG HANDOFFS"
    } else {
        " HANDOFFS"
    };
    band(frame, row(area, 0), theme.panel_bg);
    let title = Line::styled(name, bold(gold));
    let count = atlas
        .links
        .iter()
        .filter(|d| matches!(d.state, DeliveryState::InTransit(_)))
        .count();
    two_ends(
        frame,
        row(area, 0),
        title,
        Line::styled(format!("{count} in flight  "), fg(theme.fg_muted)),
    );
    let mut y = 1;
    for d in &atlas.links {
        if y >= area.height {
            break;
        }
        let from = atlas.projects[d.from].mission;
        let to = atlas.projects[d.to].mission;
        let (status, ink) = delivery_label(*d, atlas, theme);
        let a = if stride > 1 {
            &from.id
        } else {
            &from.ticket_prefix
        };
        let b = if stride > 1 {
            &to.id
        } else {
            &to.ticket_prefix
        };
        let rect = inset(row(area, y), 1);
        let mark = if [d.from, d.to].contains(&atlas.active) {
            "◆ "
        } else {
            "  "
        };
        let mut route = Line::from(vec![
            Span::styled(mark, bold(gold)),
            Span::styled(a.to_owned(), bold(color(inks.tracks[d.from]))),
            Span::styled("  →  ", fg(theme.fg_muted)),
            Span::styled(b.to_owned(), bold(color(inks.tracks[d.to]))),
        ]);
        hits.register(
            Rect::new(rect.x, rect.y, 2 + display_width(a) as u16, 1),
            AppAction::FocusProject(d.from),
        );
        hits.register(
            Rect::new(
                rect.x + 2 + display_width(a) as u16,
                rect.y,
                rect.width.saturating_sub(2 + display_width(a) as u16),
                1,
            ),
            AppAction::FocusProject(d.to),
        );
        if stride > 1 {
            write(frame, rect, route);
            let rev = d
                .revision
                .filter(|_| area.width >= 32 && d.state != DeliveryState::Waiting)
                .map_or(String::new(), |r| format!(" v{r}"));
            route = Line::from(vec![
                Span::styled(format!("  {}", d.file), fg(theme.fg)),
                Span::styled(rev, fg(theme.fg_muted)),
            ]);
        }
        two_ends(
            frame,
            inset(row(area, y + u16::from(stride > 1)), 1),
            route,
            Line::styled(status, bold(ink)),
        );
        y += stride;
    }
    if area.height.saturating_sub(y) >= 2 {
        write(
            frame,
            row(area, y),
            Line::styled("  DELIVERY LOG", bold(theme.fg_muted)),
        );
        y += 1;
        if atlas.history.is_empty() {
            write(
                frame,
                row(area, y),
                Line::styled("  Waiting for the first export", fg(theme.fg_muted)),
            );
        }
        for item in atlas
            .history
            .iter()
            .rev()
            .take(usize::from(area.height - y))
        {
            let d = item.delivery;
            let time = item.at_ms / 1000;
            let (verb, ink) = match d.state {
                DeliveryState::InTransit(_) => ("Sent", theme.accent_primary),
                DeliveryState::Repairing(job) => (job.label(), theme.warn),
                DeliveryState::Received => ("Received", theme.ok),
                DeliveryState::Integrated => ("Merged", theme.ok),
                DeliveryState::Waiting => continue,
            };
            let line = Line::from(vec![
                Span::styled(
                    format!("  {:02}:{:02}  ", time / 60, time % 60),
                    fg(theme.fg_muted),
                ),
                Span::styled(format!("{verb:<9}"), fg(ink)),
                Span::styled(
                    format!("{} v{}", d.file, d.revision.unwrap_or_default()),
                    fg(theme.fg),
                ),
            ]);
            write(frame, row(area, y), line);
            y += 1;
        }
    }
}
