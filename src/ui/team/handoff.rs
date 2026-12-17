//! A single inspection area under the board. A dependency is a ticket,
//! a file and a named person, even when several agents share a stage.
use super::*;
use crate::collab::NodeLifecycle;

pub(super) fn draw(frame: &mut Frame, r: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    let s = ctx.snapshot;
    let t = ctx.theme;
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
    let mut label = |r: Rect, i: u16, text: String, style: Style| {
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
    if let Some(r) = s.repair_crew(n.index) {
        let [owner, verify] = r.crew;
        label(left, 0, "01   REPAIR".into(), strong(t.warn));
        label(right, 0, "02   VERIFY".into(), strong(t.accent_secondary));
        for (rect, id, task) in [
            (left, owner, r.job.incident.action),
            (right, verify, r.job.review()),
        ] {
            label(rect, 1, s.nodes[id].handle.into(), strong(t.fg_bright));
            label(rect, 2, task.into(), fg(t.fg));
            hits.register(rect, AppAction::FocusPane(id));
        }
        label(
            center,
            0,
            format!("{}  ·  {}", r.job.label(), r.delivery.file),
            strong(t.warn),
        );
        label(
            center,
            1,
            r.job.incident.failure.into(),
            strong(t.fg_bright),
        );
        label(center, 2, r.job.task().into(), fg(t.fg));
        if let Some(m) = s
            .atlas
            .as_ref()
            .and_then(|a| a.orders)
            .and_then(|b| b.manifest(r.delivery))
        {
            label(
                center,
                3,
                format!("{} rows / {} expected", m.records, m.expected),
                fg(t.warn),
            );
        }
        return;
    }
    if let Some(j) = s.review.filter(|j| j.handoff().contains(&Some(n.index))) {
        let roles = if j.stage == ReviewStage::Changes {
            ["REVIEWER", "AUTHOR"]
        } else {
            ["AUTHOR", "REVIEWER"]
        };
        for ((rect, name), id) in [left, right].into_iter().zip(roles).zip(j.handoff()) {
            label(rect, 0, name.into(), strong(t.accent_primary));
            if let Some(i) = id {
                let actor = &s.nodes[i];
                label(
                    rect,
                    1,
                    format!("{}   {}", actor.handle, actor.ticket_key),
                    strong(t.fg_bright),
                );
                label(rect, 2, actor.active_file.into(), fg(t.fg));
                hits.register(rect, AppAction::FocusPane(i));
            } else {
                label(rect, 1, "Automated CI".into(), fg(t.fg_bright));
            }
        }
        label(
            center,
            0,
            format!("{}   ·   v{}", j.stage.label(), j.revision),
            strong(t.accent_secondary),
        );
        label(
            center,
            1,
            j.acceptance.condition.into(),
            strong(t.fg_bright),
        );
        label(center, 2, j.acceptance.evidence.into(), fg(t.fg));
        label(center, 3, "Merge on hold until approved".into(), fg(t.warn));
        return;
    }
    if let Assignment::Intake(d) = a
        && let Some(atlas) = &s.atlas
    {
        let (project, worker) = atlas.endpoints(d)[0];
        let p = &atlas.projects[project];
        label(left, 0, "SUPPLIER".into(), strong(t.accent_secondary));
        label(
            left,
            1,
            format!("{} / {}", p.mission.company, p.mission.id),
            strong(t.fg_bright),
        );
        label(left, 2, p.handle(worker).to_string(), fg(t.fg));
        hits.register(left, AppAction::FocusAssignment { project, worker });
        label(center, 0, "PENDING RECEIPT".into(), strong(t.warn));
        label(center, 1, d.file.into(), strong(t.fg_bright));
        for (i, l) in atlas
            .links
            .iter()
            .filter(|l| l.to == atlas.active)
            .enumerate()
        {
            let (state, tint) = crate::ui::views::world::delivery_label(*l, atlas, t, false);
            label(
                center,
                i as u16 + 2,
                format!("{:<14} {state}", l.file),
                fg(tint),
            );
        }
        label(right, 0, "RELEASE OWNER".into(), strong(t.accent_primary));
        label(right, 1, n.handle.into(), strong(t.fg_bright));
        label(right, 2, s.mission.acceptance().condition.into(), fg(t.fg));
        return;
    }
    label(left, 0, "INPUT   →".into(), strong(t.accent_secondary));
    if let Some(parent) = s.parent(n.index) {
        label(
            left,
            1,
            format!(
                "{:02}  {}   {}",
                parent.slot_id,
                parent.handle,
                parent.status()
            ),
            strong(t.fg_bright),
        );
        label(left, 2, parent.task.short.to_owned(), fg(t.fg));
        label(
            left,
            3,
            parent.active_file.to_owned(),
            fg(t.accent_secondary),
        );
        hits.register(left, AppAction::FocusPane(parent.index));
    } else {
        for (i, line) in wrap(&s.mission.sprint_goal, w as usize - 4)
            .into_iter()
            .enumerate()
        {
            label(left, 1 + i as u16, line, fg(t.fg));
        }
    }
    let children = s.downstream(n.index);
    if children.is_empty() {
        label(
            right,
            0,
            if s.converging_to_main {
                "MERGED INTO MAIN".into()
            } else {
                "RELEASE CHECK".into()
            },
            strong(t.ok),
        );
        for (i, line) in wrap(s.mission.acceptance().condition, w as usize - 4)
            .into_iter()
            .enumerate()
        {
            label(right, 1 + i as u16, line, fg(t.fg));
        }
    } else {
        let name = if matches!(n.lifecycle, NodeLifecycle::Completed { .. }) {
            "DELIVERED TO"
        } else {
            "UNLOCKS"
        };
        let visible = children.len().min((r.height - 1) as usize);
        let range = if visible < children.len() {
            format!(" 1–{visible} of {}", children.len())
        } else {
            children.len().to_string()
        };
        label(
            right,
            0,
            format!("→   {name}  {range}"),
            strong(t.accent_primary),
        );
        for (i, p) in children.iter().take(visible).enumerate() {
            let y = 1 + i as u16;
            label(
                right,
                y,
                format!("{:02}  {:<12} {}", p.slot_id, p.handle, p.task.short),
                fg(if p.alert.is_some() {
                    t.warn
                } else {
                    t.fg_bright
                }),
            );
            hits.register(row(right, y), AppAction::FocusPane(p.index));
        }
    }
    label(
        center,
        0,
        format!("{}   ·   {}", n.status(), n.active_file),
        strong(t.accent_primary),
    );
    let width = center.width.saturating_sub(4);
    let lines = crate::ui::transcript::visible_history(
        &ctx.workers[ctx.focused],
        width as usize,
        (r.height - 1) as usize,
        t,
    );
    for (i, line) in lines.into_iter().take((r.height - 1) as usize).enumerate() {
        frame.render_widget(
            fit(line, width as usize),
            Rect::new(center.x + 2, center.y + 1 + i as u16, width, 1),
        );
    }
}
