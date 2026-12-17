//! Keep the purpose visible while the simulation progresses.
use super::*;

pub(super) fn header(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    a: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let t = ctx.theme;
    let l = ctx.snapshot.lang;
    let w = area.width as usize;
    band(frame, area, t.header_bg);
    let gold = color(inks.gold);
    let brand = if w >= 60 { " imbusy  DEMO " } else { " DEMO " };
    let title = l.pick(" World Tree ", " 世界树 ");
    let mut left = Line::from(vec![
        Span::styled(brand, badge(t, gold)),
        Span::styled(title, bold(gold)),
    ]);
    let mut right = Line::default();
    let (mode, hue) = if ctx.paused {
        (l.pick("Paused", "已暂停"), t.warn)
    } else if ctx.showcasing {
        (l.pick("Showcase", "自动演示"), t.accent_secondary)
    } else if ctx.touring {
        (l.pick("Tour", "巡览"), t.accent_secondary)
    } else {
        (l.pick("Live", "运行中"), t.ok)
    };
    right.push_span(Span::styled(format!(" ● {mode} "), bold(hue)));
    if w >= 64 {
        let s = a.elapsed_ms / 1000;
        right.push_span(Span::styled(
            format!(" {:02}:{:02}  ", s / 60, s % 60),
            fg(t.fg_bright),
        ));
    }
    if !ctx.stealth && w >= 135 {
        let key = format!(" {} ▾ ", t.name);
        let len = display_width(&key) as u16;
        right.push_span(Span::styled(key, bold(t.accent_primary)));
        hits.register(
            Rect::new(area.right() - len, area.y, len, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::Themes)),
        );
    }
    let count = |n: usize, en, zh| {
        if l == crate::content::Language::Zh {
            format!("{n} {zh}")
        } else {
            format!("{n} {en}{}", if n == 1 { "" } else { "s" })
        }
    };
    let projects = count(a.projects.len(), "project", "个项目");
    let agents = count(a.agents, "agent", "个助手");
    let orgs = if l == crate::content::Language::Zh {
        format!("{} 家公司", a.orgs)
    } else if a.orgs == 1 {
        "1 company".into()
    } else {
        format!("{} companies", a.orgs)
    };
    let active = format!("{} {}", a.running, l.pick("working", "人工作中"));
    for text in [
        format!("  {orgs}   {projects}   {agents}   "),
        format!(" {projects}   {agents} "),
    ] {
        if left.width() + display_width(&text) + right.width() + 2 < w {
            left.push_span(Span::styled(text, fg(t.fg)));
            break;
        }
    }
    if left.width() + right.width() + display_width(&active) + 4 < w && a.running > 0 {
        left.push_span(Span::styled(active, bold(t.ok)));
    }
    if !ctx.stealth {
        hits.register(
            Rect::new(area.x, area.y, brand.len() as u16, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::Scenes)),
        );
        hits.register(
            Rect::new(
                area.x + brand.len() as u16,
                area.y,
                display_width(title) as u16,
                1,
            ),
            AppAction::OpenSwitcher(Some(SwitcherTab::CollabViews)),
        );
    }
    two_ends(frame, area, left, right);
}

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
    let title = format!("  {}   ", l.title(a.scene));
    let summary = format!(" {done}/{total} {}  ", l.pick("done", "已完成"));
    let compact = l.pick("View projects", "查看项目");
    let objective = if a.completed_at.is_some() {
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
            },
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
            l.outcome(a.scene).to_owned(),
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
    } else if let Some(j) = p.review {
        let [from, to] = j
            .handoff()
            .map(|w| w.map_or(l.pick("Tests", "自动检查"), |i| l.actor(p.mission, i)));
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
        let stage = if a.scene.inputs(a.active) > 1 {
            l.pick("Combine", "汇合")
        } else if a.scene.outputs(a.active) > 1 {
            l.pick("Split", "分工")
        } else {
            l.pick("Goal", "目标")
        };
        (
            stage,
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
