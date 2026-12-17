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
    hits.register(center, AppAction::ToggleZoom);
    let mut label = |r: Rect, i: u16, text: &str, style: Style| {
        if i < r.height {
            frame.render_widget(
                fit(
                    Line::styled(format!("  {text}"), style),
                    r.width as usize - 1,
                ),
                row(r, i),
            );
        }
    };
    let person = |i| l.actor(s.mission, i);
    let job = |i| l.task(s.mission, i);
    label(
        center,
        0,
        l.pick("Current task", "当前任务"),
        strong(t.accent_primary),
    );
    for (i, line) in wrap(super::description(s, n), center.width as usize - 4)
        .iter()
        .enumerate()
    {
        label(center, 1 + i as u16, line, fg(t.fg_bright));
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
            label(rect, 0, role, strong(t.warn));
            label(rect, 1, person(id), strong(t.fg_bright));
            label(rect, 2, l.file(repair.delivery.file), fg(t.fg));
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
            label(rect, 0, role, strong(t.accent_secondary));
            label(
                rect,
                1,
                id.map_or_else(|| l.pick("Auto check", "自动检查"), person),
                strong(t.fg_bright),
            );
            if let Some(id) = id {
                hits.register(rect, AppAction::FocusPane(id));
                label(rect, 2, job(id), fg(t.fg));
            }
        }
        return;
    }
    if let Assignment::Intake(d) = a
        && let Some(atlas) = &s.atlas
    {
        let [(project, worker), _] = atlas.endpoints(d);
        let m = atlas.projects[project].mission;
        label(left, 0, l.pick("Waiting for", "等待交接"), strong(t.warn));
        label(left, 1, l.project(m), fg(t.fg_bright));
        label(left, 2, l.actor(m, worker), fg(t.fg));
        hits.register(left, AppAction::FocusAssignment { project, worker });
        label(right, 0, l.pick("Next", "收到后"), strong(t.ok));
        label(
            right,
            1,
            l.pick("Check the delivery", "核对交接内容"),
            fg(t.fg_bright),
        );
        return;
    }
    if let Some(p) = s.parent(n.index) {
        label(
            left,
            0,
            l.pick("Previous task  →", "前一步  →"),
            strong(t.accent_secondary),
        );
        label(
            left,
            1,
            &format!("{}    {}", person(p.index), job(p.index)),
            strong(t.fg_bright),
        );
        label(
            left,
            2,
            l.status(s.assignment(p), p),
            fg(ink(t, s.assignment(p), p)),
        );
        hits.register(left, AppAction::FocusPane(p.index));
    } else {
        label(
            left,
            0,
            l.pick("Goal  →", "项目目标  →"),
            strong(t.accent_secondary),
        );
        for (i, line) in wrap(l.goal(s.mission), left.width as usize - 4)
            .iter()
            .enumerate()
        {
            label(left, i as u16 + 1, line, fg(t.fg));
        }
    }
    let children = s.downstream(n.index);
    let title = if children.is_empty() {
        l.pick("Ready for review after all tasks", "全部完成后进入审核")
    } else {
        l.pick("→  Next tasks", "→  后续任务")
    };
    label(right, 0, title, strong(t.ok));
    if children.is_empty() {
        for (i, line) in wrap(l.proof(s.mission), right.width as usize - 4)
            .iter()
            .enumerate()
        {
            label(right, i as u16 + 1, line, fg(t.fg));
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
        label(right, y, &text, fg(t.fg_bright));
        hits.register(row(right, y), AppAction::FocusPane(c.index));
    }
}
