//! The wide board gives the selected card one shared inspection area.
use super::*;

pub(super) fn draw(frame: &mut Frame, r: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    let s = ctx.snapshot;
    let t = ctx.theme;
    let l = s.lang;
    let n = &s.nodes[ctx.focused];
    let a = s.assignment(n);
    let w = (u32::from(r.width) * 3 / 10) as u16;
    let left = Rect::new(r.x, r.y, w, r.height);
    let center = Rect::new(left.right(), r.y, r.width - w * 2, r.height);
    let right = Rect::new(center.right(), r.y, w, r.height);
    fill(frame, left, t.panel_bg);
    fill(frame, center, t.composer_bg);
    fill(frame, right, t.panel_bg);
    for (pane, bg) in [(center, t.composer_bg), (right, t.panel_bg)] {
        for y in 0..pane.height {
            frame.render_widget(
                Line::styled("▏", fg(t.border_muted).bg(bg)),
                Rect::new(pane.x, pane.y + y, 1, 1),
            );
        }
    }
    hits.register(center, AppAction::ToggleZoom);
    let draw_line = |frame: &mut Frame, rect: Rect, i: u16, content: Line<'static>| {
        let bordered = rect.x > r.x;
        let pad = u16::from(bordered);
        if i < rect.height && rect.width > pad + 1 {
            let prefix = if bordered { " " } else { "  " };
            let mut spans = vec![Span::raw(prefix)];
            spans.extend(content.spans);
            frame.render_widget(
                fit(Line::from(spans), (rect.width - pad - 1) as usize),
                Rect::new(rect.x + pad, rect.y + i, rect.width - pad, 1),
            );
        }
    };
    let label = |frame: &mut Frame, rect: Rect, i: u16, text: &str, style: Style| {
        draw_line(frame, rect, i, Line::styled(text.to_owned(), style));
    };
    let person = |i| l.actor(s.mission, i);
    let job = |i| l.task(s.mission, i);
    label(
        frame,
        center,
        0,
        l.pick("Current task", "当前任务"),
        strong(t.accent_primary),
    );
    let footer_rows = if r.height >= 5 { 2 } else { 0 };
    let desc_cap = r.height.saturating_sub(1 + footer_rows);
    let mut next_y = 1u16;
    for line in wrap(
        super::description(s, n),
        center.width.saturating_sub(4) as usize,
    )
    .iter()
    .take(desc_cap as usize)
    {
        label(frame, center, next_y, line, fg(t.fg_bright));
        next_y += 1;
    }
    if r.height >= 5 {
        if next_y + footer_rows < r.height {
            next_y += 1;
        }
        let blast = s.blast_radius(n.index);
        if next_y < r.height {
            let line = if s.is_action_root(n.index) && blast > 0 {
                let text = if l == crate::content::Language::Zh {
                    format!("影响 {blast} 项后续任务")
                } else {
                    format!("Blocks {blast} downstream")
                };
                Line::styled(text, strong(t.warn))
            } else {
                Line::from(vec![
                    Span::styled(
                        format!("{}: ", l.pick("Stage", "阶段")),
                        strong(t.accent_secondary),
                    ),
                    Span::styled(l.stage(s.mission, n.stage).to_owned(), fg(t.fg_muted)),
                ])
            };
            draw_line(frame, center, next_y, line);
            next_y += 1;
        }
        if next_y < r.height {
            draw_line(
                frame,
                center,
                next_y,
                Line::from(vec![
                    Span::styled(
                        format!("{}: ", l.pick("How to check", "验证")),
                        strong(t.ok),
                    ),
                    Span::styled(l.proof(s.mission).to_owned(), fg(t.fg_muted)),
                ]),
            );
        }
    }
    if let Some(repair) = s.repair_crew(n.index) {
        for (rect, id, role) in [
            (left, repair.crew[0], l.pick("Fix the problem", "修正问题")),
            (
                right,
                repair.crew[1],
                l.pick("Check the result", "复核结果"),
            ),
        ] {
            label(frame, rect, 0, role, strong(t.warn));
            label(frame, rect, 1, person(id), strong(t.fg_bright));
            label(frame, rect, 2, l.file(repair.delivery.file), fg(t.fg));
            hits.register(rect, AppAction::FocusPane(id));
        }
        return;
    }
    if let Some(j) = s.review.filter(|j| j.handoff().contains(&Some(n.index))) {
        for (i, id) in j.handoff().into_iter().enumerate() {
            let rect = [left, right][i];
            let author = (i == 0) != (j.stage == ReviewStage::Changes);
            let role = if author {
                l.pick("Author", "提交人")
            } else {
                l.pick("Reviewer", "审核人")
            };
            label(frame, rect, 0, role, strong(t.accent_secondary));
            label(
                frame,
                rect,
                1,
                id.map_or_else(|| l.pick("Auto check", "自动检查"), person),
                strong(t.fg_bright),
            );
            if let Some(id) = id {
                hits.register(rect, AppAction::FocusPane(id));
                label(frame, rect, 2, job(id), fg(t.fg));
            }
        }
        return;
    }
    if let Assignment::Intake(d) = a
        && let Some(atlas) = &s.atlas
    {
        let [(project, worker), _] = atlas.endpoints(d);
        let m = atlas.projects[project].mission;
        label(
            frame,
            left,
            0,
            l.pick("Waiting for", "等待交接"),
            strong(t.warn),
        );
        label(frame, left, 1, l.project(m), fg(t.fg_bright));
        label(frame, left, 2, l.actor(m, worker), fg(t.fg));
        hits.register(left, AppAction::FocusAssignment { project, worker });
        label(frame, right, 0, l.pick("Next", "收到后"), strong(t.ok));
        label(
            frame,
            right,
            1,
            l.pick("Check the delivery", "核对交接内容"),
            fg(t.fg_bright),
        );
        return;
    }
    if let Some(p) = s.parent(n.index) {
        let pa = s.assignment(p);
        let pct = pa.percent(p).min(100);
        let active_p = matches!(
            pa.lane(p),
            FlowLane::InProgress | FlowLane::VerifyingHandoff
        ) || (0 < pct && pct < 100);
        let status = if active_p {
            format!("{} · {pct}%", l.status(pa, p))
        } else {
            l.status(pa, p).to_owned()
        };
        label(
            frame,
            left,
            0,
            l.pick("Previous task  →", "前一步  →"),
            strong(t.accent_secondary),
        );
        label(
            frame,
            left,
            1,
            &format!("{}    {}", person(p.index), job(p.index)),
            strong(t.fg_bright),
        );
        label(frame, left, 2, &status, fg(ink(t, pa, p)));
        hits.register(left, AppAction::FocusPane(p.index));
    } else {
        label(
            frame,
            left,
            0,
            l.pick("Goal  →", "项目目标  →"),
            strong(t.accent_secondary),
        );
        for (i, line) in wrap(l.goal(s.mission), left.width.saturating_sub(4) as usize)
            .iter()
            .enumerate()
        {
            label(frame, left, i as u16 + 1, line, fg(t.fg));
        }
    }
    let children = s.downstream(n.index);
    let blast = s.blast_radius(n.index);
    let (title, title_color) = if children.is_empty() {
        (
            l.pick("Ready for review after all tasks", "全部完成后进入审核")
                .to_owned(),
            t.ok,
        )
    } else if blast > 0 {
        (
            format!(
                "{} · {}",
                l.pick("→  Next tasks", "→  后续任务"),
                children.len()
            ),
            if s.is_action_root(n.index) {
                t.warn
            } else {
                t.ok
            },
        )
    } else {
        (l.pick("→  Next tasks", "→  后续任务").to_owned(), t.ok)
    };
    label(frame, right, 0, &title, strong(title_color));
    if children.is_empty() {
        for (i, line) in wrap(l.proof(s.mission), right.width.saturating_sub(4) as usize)
            .iter()
            .enumerate()
        {
            label(frame, right, i as u16 + 1, line, fg(t.fg));
        }
    }
    for (j, c) in children.iter().take(r.height as usize - 1).enumerate() {
        let y = j as u16 + 1;
        let text = if y == r.height - 1 && children.len() > j + 1 {
            format!(
                "+{}  {}",
                children.len() - j,
                l.pick("more tasks", "项后续任务")
            )
        } else {
            format!("{}    {}", person(c.index), job(c.index))
        };
        label(frame, right, y, &text, fg(t.fg_bright));
        hits.register(row(right, y), AppAction::FocusPane(c.index));
    }
}
