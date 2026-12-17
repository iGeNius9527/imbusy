//! One readable assignment and the recent project history. Rows link to the
//! named colleague, even when several parallel tasks have a common parent.
use super::*;
use crate::{
    agents::chrome::fit,
    sim::StoryBeatKind,
    ui::team::{fg, ink, row, strong, tag},
};

pub(super) fn draw(
    frame: &mut Frame,
    rect: Rect,
    s: &CollabSnapshot<'_>,
    palette: &StoryInk,
    t: &ThemePalette,
    hits: Option<&mut UiHitMap>,
) {
    let border = Block::default()
        .borders(Borders::LEFT)
        .border_style(fg(palette.rule))
        .style(fg(palette.text).bg(palette.panel_bg));
    let r = border.inner(rect);
    frame.render_widget(border, rect);
    let w = r.width as usize;
    let h = r.height as usize;
    let Some(n) = s.nodes.iter().find(|n| n.is_focused) else {
        return;
    };
    let a = s.assignment(n);
    let tint = ink(t, a, n);
    let gold = strong(StoryInk::c(palette.gold));
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(h + 10);
    let mut targets = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(" ◆ ", gold),
        Span::styled(format!("{}  ", n.ticket_key), strong(t.fg_bright)),
        Span::styled(format!(" {} ", a.status(n)), tag(t, tint)),
    ]));
    lines.push(Line::styled(
        format!("   {}  ·  {}", n.handle, a.task(n)),
        strong(t.fg_bright),
    ));
    let detail = match a {
        Assignment::Repair(r) => r.job.incident.failure,
        Assignment::Check(j) => j.action(),
        Assignment::Intake(d) => d.file,
        Assignment::Build => n.alert.map_or(n.task.title, |alert| alert.detail()),
    };
    for text in crate::ui::team::wrap(detail, w.saturating_sub(4))
        .into_iter()
        .take(3)
    {
        lines.push(Line::styled(format!("   {text}"), fg(t.fg)));
    }
    if matches!(a, Assignment::Build) {
        lines.push(Line::styled(
            format!("   {}", n.active_file),
            fg(t.accent_secondary),
        ));
    }
    let rule = || Line::styled(format!(" {}", "─".repeat(w - 2)), fg(palette.rule));
    lines.push(rule());
    let person = |peer: &CollabNode<'_>, mark: &str| {
        Line::from(vec![
            Span::styled(format!(" {mark} "), gold),
            Span::styled(format!("{:02} ", peer.slot_id), fg(t.fg_muted)),
            Span::styled(
                format!("{:<12} ", peer.handle),
                strong(if peer.alert.is_some() {
                    t.warn
                } else {
                    t.accent_primary
                }),
            ),
            Span::styled(peer.task.short, fg(t.fg)),
        ])
    };
    if let Some(r) = s.repair_crew(n.index) {
        lines.push(Line::styled(" REPAIR AND VERIFY", gold));
        for (idx, task) in r
            .crew
            .into_iter()
            .zip([r.job.incident.action, r.job.review()])
        {
            targets.push((lines.len(), idx));
            lines.push(Line::styled(
                format!(
                    "   {}  {}",
                    if idx == r.worker { "▸" } else { "·" },
                    s.nodes[idx].handle
                ),
                strong(if idx == r.worker {
                    t.accent_primary
                } else {
                    t.fg
                }),
            ));
            lines.push(Line::styled(format!("      {task}"), fg(t.fg)));
        }
    } else if let Assignment::Intake(d) = a
        && let Some(atlas) = s.atlas.as_ref()
    {
        lines.push(Line::styled(" WAITING FOR", gold));
        let from = &atlas.projects[d.from];
        lines.push(Line::styled(
            format!(
                "   {}  {}",
                from.mission.id,
                from.handle(atlas.endpoints(d)[0].1)
            ),
            strong(t.fg_bright),
        ));
        let (ready, required) = atlas.inputs(d.to);
        lines.push(Line::styled(
            format!("   {ready}/{required} inputs accepted"),
            fg(t.fg),
        ));
    } else if let Some(check) = s.review.filter(|j| j.handoff().contains(&Some(n.index))) {
        lines.push(Line::styled(" RELEASE REVIEW", gold));
        for (i, key) in [(Some(check.author), "Author"), (check.reviewer, "Review")] {
            let who = i.map_or("CI", |v| {
                targets.push((lines.len(), v));
                s.nodes[v].handle
            });
            lines.push(Line::styled(format!("   {key:<10} {who}"), fg(t.fg_bright)));
        }
        let other = if check.action() == check.acceptance.condition {
            check.acceptance.evidence
        } else {
            check.acceptance.condition
        };
        for text in crate::ui::team::wrap(other, w - 4) {
            lines.push(Line::styled(format!("   {text}"), fg(t.fg)));
        }
    } else {
        if let Some(p) = s.parent(n.index) {
            lines.push(Line::styled(" INPUT FROM", gold));
            targets.push((lines.len(), p.index));
            lines.push(person(p, "←"));
            if h >= 20 {
                lines.push(Line::styled(
                    format!("      {}", p.active_file),
                    fg(t.fg_muted),
                ));
            }
        }
        let children = s.downstream(n.index);
        let count = children.len();
        if count > 0 {
            let released = matches!(n.lifecycle, NodeLifecycle::Completed { .. });
            let label = if released { "SENT TO" } else { "UNLOCKS" };
            lines.push(Line::styled(format!(" {label}  ·  {count}"), gold));
            let cap = h.saturating_sub(lines.len() + 7).clamp(1, 10);
            for child in children.iter().take(cap) {
                targets.push((lines.len(), child.index));
                lines.push(person(child, "→"));
            }
            if count > cap {
                lines.push(Line::styled(
                    format!("   +{} more in the tree", count - cap),
                    fg(t.fg_muted),
                ));
            }
        } else if h >= 17 {
            lines.push(Line::styled(" ACCEPTANCE", gold));
            for text in crate::ui::team::wrap(s.mission.acceptance().condition, w - 4) {
                lines.push(Line::styled(format!("   {text}"), fg(t.fg)));
            }
        }
    }
    lines.push(rule());
    lines.push(Line::styled(" ACTIVITY LOG", gold));
    for beat in s.beats.iter().rev() {
        if lines.len() >= h {
            break;
        }
        let (icon, color, text) = match beat.kind {
            StoryBeatKind::StoryBegins => {
                ("◆", t.fg_muted, format!("Sprint {} opened", beat.count))
            }
            StoryBeatKind::ChapterSealed => (
                "✓",
                t.ok,
                format!(
                    "{} → {} {}",
                    beat.actor_handle,
                    beat.count,
                    if beat.count == 1 { "task" } else { "tasks" }
                ),
            ),
            StoryBeatKind::NexusEvent => ("!", t.err, format!("FAILED  {}", beat.actor_handle)),
            StoryBeatKind::CheckRetry => ("↻", t.warn, format!("RETRY  {}", beat.actor_handle)),
            StoryBeatKind::CheckPassed => ("✓", t.ok, format!("PASSED  {}", beat.actor_handle)),
            StoryBeatKind::Review(stage) => (
                "◆",
                t.accent_secondary,
                format!("{} v{}  {}", stage.label(), beat.count, beat.actor_handle),
            ),
            StoryBeatKind::MainlineWeave => ("✓", t.ok, format!("v{} → main", beat.actor_slot)),
        };
        if let Some(peer) = s.nodes.iter().find(|peer| peer.handle == beat.actor_handle) {
            targets.push((lines.len(), peer.index));
        }
        lines.push(Line::from(vec![
            Span::styled(format!(" {}  ", beat.clock_hms), fg(t.fg_muted)),
            Span::styled(format!("{icon} "), strong(color)),
            Span::styled(text, fg(t.fg_bright)),
        ]));
        let text = if beat.kind == StoryBeatKind::NexusEvent {
            t.err
        } else {
            t.fg_muted
        };
        let cap = if h >= 25 { 2 } else { 1 };
        for detail in crate::ui::team::wrap(&beat.detail, w - 5)
            .into_iter()
            .take(cap)
        {
            lines.push(Line::styled(format!("    {detail}"), fg(text)));
        }
    }
    for (i, line) in lines.into_iter().take(h).enumerate() {
        frame.render_widget(fit(line, w), row(r, i as u16));
    }
    if let Some(hits) = hits {
        for (y, peer) in targets.into_iter().filter(|(y, _)| *y < h) {
            hits.register(row(r, y as u16), AppAction::FocusPane(peer));
        }
    }
}
