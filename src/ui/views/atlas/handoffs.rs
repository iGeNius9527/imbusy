//! Incoming files, cross-team recovery work and the delivery history.

use super::*;
use crate::sim::atlas::Delivery;

/// When all local work is done, the most useful report is what is still
/// missing upstream. Each row opens the sender's live project.
pub(super) fn merge_queue(
    frame: &mut Frame,
    area: Rect,
    atlas: &AtlasSnapshot<'_>,
    theme: &ThemePalette,
    inks: &Inks,
    hits: &mut UiHitMap,
) {
    let (ready, total) = atlas.inputs(atlas.active);
    if area.is_empty() {
        return;
    }
    let header = Line::from(vec![
        Span::styled(" HOLD ", badge(theme, theme.warn)),
        Span::styled(
            format!("  {ready}/{total} inputs received"),
            bold(theme.fg_bright),
        ),
    ]);
    write(frame, row(area, 0), header);
    let mut y = 1;
    let extra = area.height as usize >= total * 2 + 2;
    for d in atlas.links.iter().filter(|d| d.to == atlas.active) {
        if y >= area.height {
            break;
        }
        let source = &atlas.projects[d.from];
        let rect = inset(row(area, y), 1);
        let (state, ink) = delivery_label(*d, atlas, theme, rect.width < 38);
        let mark = if d.state == DeliveryState::Received {
            "✓ "
        } else {
            "◇ "
        };
        let file = Line::from(vec![
            Span::styled(mark, bold(ink)),
            Span::styled(d.file, bold(theme.fg_bright)),
        ]);
        two_ends(frame, rect, file, Line::styled(state, bold(ink)));
        hits.register(rect, AppAction::FocusProject(d.from));
        y += 1;
        if extra {
            let rect = inset(row(area, y), 1);
            let detail = if let Some(link) = source.waiting_for {
                format!("needs {}", link.file)
            } else if let Some(v) = d.revision.filter(|_| d.state != DeliveryState::Waiting) {
                format!("revision {v}")
            } else {
                format!("{}  {}%", source.task.short, pct(source))
            };
            let sender = Line::from(vec![
                Span::styled(
                    format!("  {}  ", source.mission.id),
                    bold(color(inks.tracks[d.from])),
                ),
                Span::styled(detail, fg(theme.fg_muted)),
            ]);
            write(frame, rect, sender);
            hits.register(rect, AppAction::FocusProject(d.from));
            y += 1;
        }
    }
    if area.height.saturating_sub(y) >= 3 {
        y += 1;
        write(
            frame,
            row(area, y),
            Line::styled("  AFTER MERGE", bold(theme.fg_muted)),
        );
        y += 1;
        if atlas.scene.finale == Some(atlas.active) {
            write(
                frame,
                row(area, y),
                Line::styled(format!("  {}", atlas.scene.outcome), fg(theme.fg)),
            );
        }
        for link in atlas.links.iter().filter(|d| d.from == atlas.active) {
            if y >= area.height {
                break;
            }
            let next = Line::from(vec![
                Span::styled(format!("  {}  →  ", link.file), fg(theme.fg)),
                Span::styled(
                    atlas.projects[link.to].mission.id.clone(),
                    bold(color(inks.tracks[link.to])),
                ),
            ]);
            write(frame, row(area, y), next);
            hits.register(row(area, y), AppAction::FocusProject(link.to));
            y += 1;
        }
    }
}

pub(super) fn recovery_report(
    frame: &mut Frame,
    area: Rect,
    recovery: crate::collab::atlas::RecoverySummary,
    atlas: &AtlasSnapshot<'_>,
    theme: &ThemePalette,
    inks: &Inks,
) {
    let d = recovery.delivery;
    let r = recovery.job;
    let percent = r.percent();
    let from = atlas.projects[d.from].mission;
    let to = atlas.projects[d.to].mission;
    let bar = area.width.saturating_sub(9) as usize;
    let fill = bar * percent as usize / 100;
    let mut lines = vec![
        Line::from(vec![
            Span::styled(format!(" {} ", r.label()), badge(theme, theme.warn)),
            Span::styled(
                format!("  {} v{}", d.file, d.revision.unwrap_or_default()),
                bold(theme.fg_bright),
            ),
        ]),
        Line::from(vec![
            Span::styled(format!("  {}", from.id), bold(color(inks.tracks[d.from]))),
            Span::styled("  →  ", fg(theme.fg_muted)),
            Span::styled(to.id.clone(), bold(color(inks.tracks[d.to]))),
        ]),
        Line::styled(format!("  {}", r.incident.failure), fg(theme.warn)),
        Line::default(),
        Line::from(vec![
            Span::styled(format!("  {}", "━".repeat(fill)), bold(theme.warn)),
            Span::styled("─".repeat(bar - fill), fg(theme.border_muted)),
            Span::styled(format!(" {percent:>2}%"), bold(theme.warn)),
        ]),
    ];
    let next = if r.resend() {
        "Resend and await receipt"
    } else {
        "Accept the validated input"
    };
    let step = usize::from(r.verifying());
    for (i, action) in [r.incident.action, r.review(), next]
        .into_iter()
        .enumerate()
    {
        let (marker, color) = if i < step {
            ("✓", theme.ok)
        } else if i == step {
            ("▸", theme.fg_bright)
        } else {
            ("·", theme.fg_muted)
        };
        lines.push(Line::styled(
            format!("  {marker} {action}"),
            if i == step { bold(color) } else { fg(color) },
        ));
    }
    if area.height >= 10 {
        lines.push(Line::default());
        let (ready, n) = atlas.inputs(d.to);
        lines.push(Line::styled(
            format!("  Merge held   {ready}/{n} inputs ready"),
            fg(theme.accent_secondary),
        ));
    }
    for (i, line) in lines.into_iter().take(area.height as usize).enumerate() {
        write(frame, row(area, i as u16), line);
    }
}

pub(super) fn delivery_label(
    d: Delivery,
    atlas: &AtlasSnapshot<'_>,
    theme: &ThemePalette,
    compact: bool,
) -> (String, Color) {
    let source = &atlas.projects[d.from];
    match d.state {
        DeliveryState::Waiting
            if atlas.links.iter().any(|l| l.to == d.from) && !atlas.shipped[d.from] =>
        {
            let (got, n) = atlas.inputs(d.from);
            let status = if got < n {
                format!("WAIT {got}/{n}")
            } else {
                "WAIT MERGE".into()
            };
            (status, theme.fg_muted)
        }
        DeliveryState::Waiting if source.alert.is_some() => ("BLOCKED".into(), theme.warn),
        DeliveryState::Waiting => {
            let gate = d.stage.short_name();
            let label = if compact {
                gate.split('/').next().unwrap_or(gate)
            } else {
                gate
            };
            (format!("WAIT {label}"), theme.fg_muted)
        }
        DeliveryState::InTransit(ms) => (
            format!(
                "{} {:>2}%",
                if d.attempt > 1 {
                    "RETRY"
                } else if compact {
                    "TX"
                } else {
                    "SENDING"
                },
                ms * 100 / TRANSIT_MS
            ),
            theme.accent_primary,
        ),
        DeliveryState::Repairing(job) => {
            let label = if compact && job.label() == "ROLLBACK" {
                "ROLL"
            } else {
                job.label()
            };
            (format!("{label} {}%", job.percent()), theme.warn)
        }
        DeliveryState::Received => ("RECEIVED".into(), theme.ok),
        DeliveryState::Integrated => ("MERGED".into(), theme.ok),
    }
}

pub(super) fn exchanges(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let theme = ctx.theme;
    let gold = color(inks.gold);
    let capacity = area.height.saturating_sub(1) as usize;
    let stride = (capacity / atlas.links.len().max(1)).clamp(1, 3) as u16;
    let name = if atlas.scene.finale.is_some() && area.width >= 34 {
        "  DELIVERIES"
    } else if area.width >= 37 {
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
    let mut routes = atlas.links.iter().collect::<Vec<_>>();
    if routes.len() > capacity {
        // On short terminals keep faults and the selected project's inputs in view.
        routes.sort_by_key(|d| {
            (
                d.repair().is_none(),
                ![d.from, d.to].contains(&atlas.active),
                !matches!(d.state, DeliveryState::InTransit(_)),
                d.state == DeliveryState::Integrated,
            )
        });
    }
    for d in routes {
        if y >= area.height {
            break;
        }
        let from = atlas.projects[d.from].mission;
        let to = atlas.projects[d.to].mission;
        let rect = inset(row(area, y), 1);
        let compact = stride == 1 && rect.width < 39;
        let (status, ink) = delivery_label(*d, atlas, theme, compact);
        if stride == 1 {
            let mut route = Line::from(vec![
                Span::styled(from.ticket_prefix.clone(), bold(color(inks.tracks[d.from]))),
                Span::styled("→", fg(theme.fg_muted)),
                Span::styled(to.ticket_prefix.clone(), bold(color(inks.tracks[d.to]))),
                Span::styled(
                    format!(" {}", d.file),
                    if [d.from, d.to].contains(&atlas.active) {
                        bold(theme.fg_bright)
                    } else {
                        fg(theme.fg)
                    },
                ),
            ]);
            if !compact && let Some(v) = d.revision.filter(|_| d.state != DeliveryState::Waiting) {
                route.push_span(Span::styled(format!(" v{v}"), fg(theme.fg_muted)));
            }
            two_ends(frame, rect, route, Line::styled(status, bold(ink)));
            hits.register(rect, AppAction::FocusProject(d.to));
            hits.register(
                Rect::new(rect.x, rect.y, 3, 1),
                AppAction::FocusProject(d.from),
            );
            y += 1;
            continue;
        }
        let (a, b) = (&from.id, &to.id);
        let mark = if [d.from, d.to].contains(&atlas.active) {
            "◆ "
        } else {
            "  "
        };
        let route = Line::from(vec![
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
        write(frame, rect, route);
        let rev = d
            .revision
            .filter(|_| area.width >= 32 && d.state != DeliveryState::Waiting)
            .map_or(String::new(), |r| format!(" v{r}"));
        let payload = Line::from(vec![
            Span::styled(format!("  {}", d.file), fg(theme.fg)),
            Span::styled(rev, fg(theme.fg_muted)),
        ]);
        let file_row = inset(row(area, y + 1), 1);
        hits.register(file_row, AppAction::FocusProject(d.to));
        two_ends(frame, file_row, payload, Line::styled(status, bold(ink)));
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
                DeliveryState::InTransit(_) if d.attempt > 1 => ("Resent", theme.accent_primary),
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
