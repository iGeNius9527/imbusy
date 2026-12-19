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
    let l = s.lang;
    let name = |i| l.actor(s.mission, i);
    let mut lines = Vec::with_capacity(h + 10);
    let mut targets = Vec::new();
    let rule = || {
        Line::styled(
            format!(" {}", "─".repeat(w.saturating_sub(2))),
            fg(palette.rule),
        )
    };
    lines.push(Line::from(vec![
        Span::styled(" ◆ ", gold),
        Span::styled(format!("{}  ", name(n.index)), strong(t.fg_bright)),
        Span::styled(format!(" {} ", l.status(a, n)), tag(t, tint)),
    ]));
    lines.push(Line::styled(
        format!("   {}", l.assignment(s.mission, n.index, a)),
        strong(t.fg_bright),
    ));
    for text in crate::ui::team::wrap(crate::ui::team::description(s, n), w.saturating_sub(4))
        .into_iter()
        .take(3)
    {
        lines.push(Line::styled(format!("   {text}"), fg(t.fg)));
    }
    if matches!(a, Assignment::Build) && s.mission.is_software() {
        lines.push(Line::styled(
            format!("   {}", n.active_file),
            fg(t.accent_secondary),
        ));
        if n.diff_added > 0 || n.diff_removed > 0 {
            lines.push(Line::from(vec![
                Span::raw("   "),
                Span::styled(format!("+{}", n.diff_added), fg(t.ok)),
                Span::raw("  "),
                Span::styled(format!("−{}", n.diff_removed), fg(t.err)),
            ]));
        }
    }
    let blast = s.blast_radius(n.index);
    if blast > 0 && s.is_action_root(n.index) {
        lines.push(Line::styled(
            format!(
                "   {} {blast} {}",
                l.pick("Blocks", "影响"),
                l.pick("tasks", "项后续任务")
            ),
            strong(t.warn),
        ));
    }
    lines.push(rule());
    let person = |id: usize, mark: &str| {
        Line::from(vec![
            Span::styled(format!(" {mark} "), gold),
            Span::styled(
                format!("{}  ", name(id)),
                strong(if s.nodes[id].alert.is_some() {
                    t.warn
                } else {
                    t.accent_primary
                }),
            ),
            Span::styled(l.task(s.mission, id).to_owned(), fg(t.fg)),
        ])
    };
    if let Some(repair) = s.repair_crew(n.index) {
        lines.push(Line::styled(
            format!(
                " {}  ·  {}",
                l.file(repair.delivery.file),
                l.pick("Correction", "修正与复核")
            ),
            gold,
        ));
        for (id, role) in repair
            .crew
            .into_iter()
            .zip([l.pick("Fix", "修正"), l.pick("Verify", "复核")])
        {
            targets.push((lines.len(), AppAction::FocusPane(id)));
            lines.push(Line::styled(
                format!(
                    "   {}  {role}  {}",
                    if repair.worker == id { "▸" } else { " " },
                    name(id)
                ),
                strong(t.fg_bright),
            ));
        }
    } else if let Assignment::Intake(d) = a
        && let Some(atlas) = &s.atlas
    {
        let (project, worker) = atlas.endpoints(d)[0];
        let from = atlas.projects[project].mission;
        lines.push(Line::styled(
            format!(" {}", l.pick("Waiting for", "等待交接")),
            gold,
        ));
        targets.push((lines.len(), AppAction::FocusAssignment { project, worker }));
        lines.push(Line::styled(
            format!("   {}  ·  {}", l.project(from), l.actor(from, worker)),
            strong(t.fg_bright),
        ));
        let (ready, required) = atlas.inputs(d.to);
        lines.push(Line::styled(
            format!("   {ready}/{required} {}", l.pick("received", "项已收到")),
            fg(t.fg),
        ));
    } else if let Some(check) = s.review.filter(|j| j.handoff().contains(&Some(n.index))) {
        lines.push(Line::styled(format!(" {}", l.review(check.stage)), gold));
        for (i, key) in [
            (Some(check.author), l.pick("Author", "提交人")),
            (check.reviewer, l.pick("Reviewer", "审核人")),
        ] {
            let who = i.map_or_else(
                || l.pick("Auto check", "自动检查"),
                |v| {
                    targets.push((lines.len(), AppAction::FocusPane(v)));
                    name(v)
                },
            );
            lines.push(Line::styled(format!("   {key}  {who}"), fg(t.fg_bright)));
        }
        let other = if check.stage == crate::sim::ReviewStage::Changes {
            l.rule(s.mission)
        } else {
            l.proof(s.mission)
        };
        for text in crate::ui::team::wrap(other, w - 4) {
            lines.push(Line::styled(format!("   {text}"), fg(t.fg)));
        }
    } else {
        if let Some(p) = s.parent(n.index) {
            lines.push(Line::styled(
                format!(" {}", l.pick("Previous task", "前一步")),
                gold,
            ));
            targets.push((lines.len(), AppAction::FocusPane(p.index)));
            lines.push(person(p.index, "←"));
        }
        let children = s.downstream(n.index);
        let count = children.len();
        if count > 0 {
            let text = if matches!(n.lifecycle, NodeLifecycle::Completed { .. }) {
                l.pick("Handed to", "已交给")
            } else {
                l.pick("Next tasks", "后续任务")
            };
            lines.push(Line::styled(format!(" {text}  ·  {count}"), gold));
            let cap = h.saturating_sub(lines.len() + 6).clamp(1, 10);
            for c in children.iter().take(cap) {
                targets.push((lines.len(), AppAction::FocusPane(c.index)));
                lines.push(person(c.index, "→"));
            }
            if count > cap {
                targets.push((lines.len(), AppAction::FocusPane(children[cap].index)));
                lines.push(Line::styled(
                    format!("   +{} {}", count - cap, l.pick("more tasks", "项后续任务")),
                    fg(t.fg_muted),
                ));
            }
        } else if h >= 17 {
            lines.push(Line::styled(
                format!(" {}", l.pick("Acceptance", "验收标准")),
                gold,
            ));
            for text in crate::ui::team::wrap(l.rule(s.mission), w - 4) {
                lines.push(Line::styled(format!("   {text}"), fg(t.fg)));
            }
        }
    }
    lines.push(rule());
    lines.push(Line::styled(
        format!(" {}", l.pick("Activity", "最近动态")),
        gold,
    ));
    for beat in s.beats.iter().rev() {
        if lines.len() >= h {
            break;
        }
        let (line, target) = crate::ui::team::activity(s, beat, t);
        if let Some(action) = target {
            targets.push((lines.len(), action));
        }
        lines.push(line);
        if let Some(AppAction::FocusPane(id)) = target
            && h >= 22
        {
            let text = match beat.kind {
                StoryBeatKind::Review(crate::sim::ReviewStage::Changes) => l.proof(s.mission),
                StoryBeatKind::Review(_) => l.rule(s.mission),
                _ => l.task(s.mission, id),
            };
            targets.push((lines.len(), AppAction::FocusPane(id)));
            lines.push(Line::styled(format!("    {text}"), fg(t.fg_muted)));
        }
    }
    for (i, line) in lines.into_iter().take(h).enumerate() {
        frame.render_widget(fit(line, w), row(r, i as u16));
    }
    if let Some(hits) = hits {
        for (y, target) in targets.into_iter().filter(|(y, _)| *y < h) {
            hits.register(row(r, y as u16), target);
        }
    }
}
