//! Keep the purpose visible while the simulation progresses.
use super::*;

pub(super) fn chapter(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    a: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let l = ctx.snapshot.lang;
    let t = ctx.theme;
    let done = a.shipped.iter().filter(|&&p| p).count();
    let total = a.projects.len();
    let m = ctx.snapshot.mission;
    let builtin = a.scene.contains(&m.id);
    let title = format!(
        "  {}   ",
        if builtin {
            l.title(a.scene)
        } else {
            l.project(m)
        }
    );
    let summary = format!(" {done}/{total} {}  ", l.pick("done", "已完成"));
    let compact = l.pick("View projects", "查看项目");
    let objective = if !builtin {
        l.goal(m)
    } else if a.completed_at.is_some() {
        l.outcome(a.scene)
    } else {
        l.objective(a.scene)
    };
    let mut line = Line::styled(title, bold(color(inks.gold)));
    let room = (area.width as usize).saturating_sub(line.width() + display_width(&summary) + 1);
    if room > 12 {
        let short = match a.scene.id {
            "parallel" => l.pick("Three independent teams", "三个团队各自推进"),
            "handoff" => l.pick("Sales → Stock", "接单后按清单留货"),
            "rush" => l.pick(
                "Sales → Payment & stock → Delivery",
                "接单 → 核款与备货 → 发货",
            ),
            _ => compact,
        };
        line.push_span(Span::styled(
            if room >= display_width(objective) || a.completed_at.is_some() {
                objective
            } else {
                short
            }
            .to_owned(),
            fg(t.fg_bright),
        ));
    }
    two_ends(
        frame,
        area,
        line,
        Line::styled(summary, bold(if done == total { t.ok } else { t.fg_muted })),
    );
    if !ctx.stealth {
        hits.register(area, AppAction::OpenSwitcher(Some(SwitcherTab::Scenes)));
    }
}

/// Describe a real transfer. Merely having two neighbors does not
/// mean a split has started or all the inputs have cleared inspection.
fn junction(a: &AtlasSnapshot<'_>, l: crate::content::Language) -> Option<(&'static str, String)> {
    let active = a.active;
    let name = |i: usize| l.project(a.projects[i].mission);
    let split = a.scene.outputs(active) > 1
        && a.links
            .iter()
            .any(|d| d.from == active && matches!(d.state, DeliveryState::InTransit(_)));
    let (ready, needed) = a.inputs(active);
    let join = needed > 1 && ready == needed && !a.shipped[active];
    if !split && !join {
        return None;
    }
    let partners = a
        .links
        .iter()
        .filter_map(|d| {
            if split {
                (d.from == active).then_some(d.to)
            } else {
                (d.to == active).then_some(d.from)
            }
        })
        .map(name)
        .collect::<Vec<_>>()
        .join(" + ");
    let here = name(active);
    Some(if split {
        (l.pick("Split", "分工"), format!("{here} → {partners}"))
    } else {
        (
            l.pick("Combine", "汇合"),
            format!(
                "{partners} → {here}    {ready}/{needed} {}",
                l.pick("received", "已收到")
            ),
        )
    })
}

pub(super) fn headline(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    a: &AtlasSnapshot<'_>,
    _: &Inks,
    _: bool,
) {
    let l = ctx.snapshot.lang;
    let t = ctx.theme;
    let p = &a.projects[a.active];
    let (tag, ink, text) = if a.completed_at.is_some() {
        (
            l.pick("Complete", "交付完成"),
            t.ok,
            if !a.scene.contains(&p.mission.id) {
                l.rule(p.mission).to_owned()
            } else if a.links.is_empty() {
                l.outcome(a.scene).to_owned()
            } else {
                format!(
                    "{} {}   ·   {}",
                    a.links.len(),
                    l.pick("handoffs verified", "次交接已核对"),
                    l.rule(a.projects[a.scene.finale.unwrap_or(a.active)].mission)
                )
            },
        )
    } else if let Some(r) = a.recovery {
        let m = a.projects[r.slot].mission;
        let who = l.actor(m, r.worker);
        let issue = l.issue(r.delivery.file);
        let job = l.repair(r.job);
        let mut info = format!("{issue}   ·   {who}  {job}    {}%", r.job.percent());
        if let Some(data) = a.orders.and_then(|batch| batch.manifest(r.delivery)) {
            let counts = format!(
                "    {} {}   /   {} {}",
                l.pick("received", "收到"),
                data.records,
                l.pick("expected", "应有"),
                data.expected
            );
            if display_width(&info) + display_width(&counts) + 16 <= area.width as usize {
                info.push_str(&counts);
            }
        }
        (l.pick("Attention", "需要处理"), t.warn, info)
    } else if let Some((label, text)) = junction(a, l) {
        (label, t.accent_primary, text)
    } else if let Some(j) = p.review {
        let [from, to] = j.handoff().map(|w| {
            w.map_or(l.pick("Auto check", "自动检查"), |i| {
                l.actor(p.mission, i)
            })
        });
        let goal = if j.stage == crate::sim::ReviewStage::Changes {
            l.proof(p.mission)
        } else {
            l.rule(p.mission)
        };
        (
            l.review(j.stage),
            t.accent_secondary,
            format!("{from} → {to}   {goal}"),
        )
    } else if let Some(d) = p.waiting_for {
        let file = l.file(d.file);
        let from = l.project(a.projects[d.from].mission);
        let to = l.project(p.mission);
        (
            l.pick("Waiting", "等待交接"),
            t.warn,
            if l == crate::content::Language::Zh {
                format!("{to}正在等{from}发来{file}")
            } else {
                format!("{to} needs the {} from {from}", file.to_lowercase())
            },
        )
    } else if let Some(alert) = p.alert {
        let name = l.actor(p.mission, p.lead);
        (
            l.pick("Fixing", "正在修正"),
            t.warn,
            format!("{name}   {}", l.problem(alert.detail())),
        )
    } else {
        (
            l.pick("Goal", "目标"),
            t.accent_primary,
            format!("{}   ·   {}", l.project(p.mission), l.goal(p.mission)),
        )
    };
    write(
        frame,
        area,
        Line::from(vec![
            Span::styled(format!(" {tag} "), badge(t, ink)),
            Span::styled(format!("  {text}"), fg(t.fg_bright)),
        ]),
    );
}

pub(super) fn footer(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    crate::ui::team::footer(frame, area, ctx, hits);
}
