//! Expanded incident report and file delivery states.
use super::*;
use crate::sim::atlas::Delivery;

fn recovery_report(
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
        atlas
            .orders
            .and_then(|b| b.manifest(d))
            .map(|m| {
                Line::styled(
                    format!("  {} rows / {} expected", m.records, m.expected),
                    bold(theme.warn),
                )
            })
            .unwrap_or_default(),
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

pub(crate) fn delivery_label(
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
        DeliveryState::Received if !d.accepted(atlas.orders) => ("CHECK".into(), theme.warn),
        DeliveryState::Received => ("RECEIVED".into(), theme.ok),
        DeliveryState::Integrated => ("MERGED".into(), theme.ok),
    }
}

/// The current partner job and the pinned engineer's local record have
/// separate lifetimes. Show both when a delivery fails after a local merge.
pub(crate) fn render_zoom_recovery(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    atlas: &AtlasSnapshot<'_>,
    response: crate::collab::atlas::RecoverySummary,
) {
    let theme = ctx.theme;
    let inks = Inks::new(theme, atlas.scene.motif);
    let (job, transcript) = if area.width >= 100 && area.height >= 14 {
        let w = (u32::from(area.width) * 2 / 5).clamp(42, 62) as u16;
        (
            Rect::new(area.x, area.y, w, area.height),
            Rect::new(area.x + w, area.y, area.width - w, area.height),
        )
    } else {
        let h = area.height.min(10);
        (
            Rect::new(area.x, area.y, area.width, h),
            Rect::new(area.x, area.y + h, area.width, area.height - h),
        )
    };
    band(frame, job, theme.panel_bg);
    let title = Line::from(vec![
        Span::styled(" DEMO ", badge(theme, color(inks.gold))),
        Span::styled(
            format!(" INCIDENT   {}", response.handle),
            bold(theme.fg_bright),
        ),
    ]);
    write(frame, row(job, 0), title);
    let body = Rect::new(job.x, job.y + 1, job.width, job.height - 1);
    recovery_report(frame, body, response, atlas, theme, &inks);
    if body.height >= 16 {
        let target = atlas.projects[response.delivery.to].mission;
        write(
            frame,
            row(body, 11),
            Line::styled(
                format!("  INPUTS TO {}", target.id.to_uppercase()),
                bold(theme.fg_muted),
            ),
        );
        for (i, d) in atlas
            .links
            .iter()
            .filter(|d| d.to == response.delivery.to)
            .enumerate()
        {
            let (status, ink) = delivery_label(*d, atlas, theme, false);
            let from = &atlas.projects[d.from].mission.id;
            two_ends(
                frame,
                inset(row(body, 12 + i as u16), 1),
                Line::styled(format!(" {from}  {}", d.file), fg(theme.fg)),
                Line::styled(status, bold(ink)),
            );
        }
    }
    if transcript.height >= 2 {
        let worker = &ctx.workers[ctx.focused];
        let title = format!(
            "  LOCAL TASK   {}  /  {}",
            worker.role.handle, worker.task.title
        );
        write(
            frame,
            row(transcript, 0),
            Line::styled(title, bold(theme.accent_secondary)),
        );
        let log = Rect::new(
            transcript.x,
            transcript.y + 1,
            transcript.width,
            transcript.height - 1,
        );
        crate::ui::pane::render_session(frame, log, worker, ctx.snapshot.mission, theme, false);
    }
}
