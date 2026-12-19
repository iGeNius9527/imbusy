//! Show the same gates that the simulation checks before it can merge.
use super::*;
use crate::sim::{GateStatus, ReleaseReview};

pub(crate) fn header(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    use crate::action::SwitcherTab;
    if area.is_empty() {
        return;
    }
    let s = ctx.snapshot;
    let l = s.lang;
    let t = ctx.theme;
    let m = s.mission;
    let first = row(area, 0);
    fill(frame, first, t.header_bg);
    let mut bar = Bar::new(first, hits);
    let open = |tab| AppAction::OpenSwitcher(Some(tab));
    bar.link(
        if area.width < 60 {
            " DEMO "
        } else {
            " imbusy  DEMO "
        },
        tag(t, t.warn),
        open(SwitcherTab::Scenes),
    );
    let world = ctx.collab_view.id() == "world";
    let kanban = ctx.collab_view.id() == "kanban";
    for (key, title, selected) in [
        ('w', l.board("kanban"), kanban),
        ('u', l.board("explore"), !kanban),
    ] {
        let name = if ctx.stealth {
            format!(" {title} ")
        } else {
            format!(" {key} {title} ")
        };
        bar.link(
            name,
            if selected {
                tag(t, t.accent_primary)
            } else {
                strong(t.fg_muted)
            },
            AppAction::QuickToggleCollabView(collab_view_by_quick_key(key).unwrap()),
        );
    }
    if (!world || m.local.is_some()) && area.width >= 54 {
        let title = s
            .atlas
            .as_ref()
            .filter(|a| a.projects.len() == 1 && a.scene.contains(&m.id))
            .map_or_else(|| l.project(m), |a| l.title(a.scene));
        let title = if m.local.is_some() {
            crate::ui::truncate_to_width(title, bar.left().saturating_sub(25).max(10))
        } else {
            title.to_string()
        };
        bar.link(
            format!("  {title}  "),
            strong(t.fg_bright),
            if m.local.is_some() {
                AppAction::OpenLocal
            } else {
                open(SwitcherTab::Missions)
            },
        );
    }
    let (mode, hue) = if ctx.paused {
        (l.pick("Paused", "已暂停"), t.warn)
    } else if ctx.showcasing {
        (l.pick("Showcase", "自动演示"), t.accent_secondary)
    } else if ctx.touring {
        (l.pick("Tour", "巡览"), t.accent_secondary)
    } else {
        (l.pick("Live", "运行中"), t.ok)
    };
    let time = if area.width >= 74 {
        let stamp = s.atlas.as_ref().map_or_else(
            || s.clock_hms.clone(),
            |a| {
                format!(
                    "{:02}:{:02}",
                    a.elapsed_ms / 60000,
                    a.elapsed_ms / 1000 % 60
                )
            },
        );
        format!("  {stamp}  ")
    } else {
        String::new()
    };
    let badge = format!(" ● {mode} ");
    let theme = if area.width >= 120 && !ctx.stealth {
        format!(" {} ▾ ", t.name)
    } else {
        String::new()
    };
    let status_width = display_width(&badge) + display_width(&theme) + time.len();
    let local = l.pick(" L My work ", " L 我的工作 ");
    let shortcut =
        !ctx.stealth && m.local.is_none() && bar.left() >= display_width(local) + status_width;
    let reserve = status_width + if shortcut { display_width(local) } else { 0 };
    let triage = s
        .atlas
        .as_ref()
        .map_or_else(|| s.triage_summary(), |a| a.triage_summary());
    let triage_pill = if ctx.stealth {
        None
    } else if triage.action > 0 {
        let text = if l == crate::content::Language::Zh {
            format!(" ! {} 项待处理 ", triage.action)
        } else {
            format!(" ! {} needs check ", triage.action)
        };
        let style = if area.width >= 100 {
            tag(t, t.warn)
        } else {
            strong(t.warn)
        };
        Some((text, style))
    } else if triage.review > 0 {
        let text = if l == crate::content::Language::Zh {
            format!(" ◇ {} 项待核对 ", triage.review)
        } else {
            format!(" ◇ {} in review ", triage.review)
        };
        Some((text, strong(t.accent_secondary)))
    } else {
        None
    };
    let pill_want = triage_pill
        .as_ref()
        .map_or(0, |(text, _)| display_width(text));
    let keep = if pill_want > 0 && bar.left() >= reserve + pill_want {
        reserve + pill_want
    } else {
        reserve
    };
    let count = |n: usize, en: &str, zh: &str| {
        if l == crate::content::Language::Zh {
            format!("{n} {zh}")
        } else {
            format!("{n} {en}{}", if n == 1 { "" } else { "s" })
        }
    };
    if world
        && m.local.is_none()
        && let Some(a) = &s.atlas
    {
        let orgs = if l == crate::content::Language::Zh {
            format!("{} 家公司", a.orgs)
        } else if a.orgs == 1 {
            "1 company".into()
        } else {
            format!("{} companies", a.orgs)
        };
        let projects = count(a.projects.len(), "project", "个项目");
        let people = count(a.agents, "agent", "名助手");
        for title in [
            format!("   {orgs}   {projects}   {people}"),
            format!("  {projects}  {people}"),
            format!(" {people}"),
        ] {
            if bar.left() >= reserve + display_width(&title) {
                bar.text(title, fg(t.fg));
                break;
            }
        }
        let active = format!("   {} {}", a.running, l.pick("working", "人工作中"));
        if a.running > 0 && bar.left() > keep + display_width(&active) {
            bar.text(active, strong(t.ok));
        }
    } else {
        let size = format!("  {}  ", count(s.nodes.len(), "agent", "名助手"));
        if bar.left() >= display_width(&size) + reserve {
            bar.text(size, fg(t.fg));
        }
        if area.width >= 108 {
            let company = l.company(&m.company);
            if bar.left() > keep + display_width(company) + 4 {
                bar.text(format!("  ·  {company}"), fg(t.fg_muted));
            }
        }
    }
    let show_pill = pill_want > 0 && bar.left() >= reserve + pill_want;
    let pill_w = if show_pill { pill_want } else { 0 };
    bar.text(
        " ".repeat(bar.left().saturating_sub(reserve + pill_w)),
        fg(t.fg),
    );
    if show_pill && let Some((text, style)) = triage_pill {
        bar.link(text, style, AppAction::NextAttention);
    }
    if shortcut {
        bar.link(local, strong(t.accent_secondary), AppAction::OpenLocal);
    }
    bar.link(badge, strong(hue), AppAction::TogglePause);
    bar.text(time, fg(t.fg_bright));
    bar.link(theme, strong(t.accent_primary), open(SwitcherTab::Themes));
    bar.paint(frame);
    if area.height > 1 {
        status(frame, row(area, 1), ctx, hits);
    }
}

pub(crate) fn status(frame: &mut Frame, r: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    use GateStatus::*;
    let s = ctx.snapshot;
    let l = s.lang;
    let t = ctx.theme;
    let wide = r.width >= 108;
    fill(frame, r, t.panel_bg);
    let mut bar = Bar::new(r, hits);
    if let Some((n, alert)) = s.incident() {
        let tint = crate::ui::alert_color(alert, t);
        bar.link(
            format!(" {} ", l.status(s.assignment(n), n)),
            tag(t, tint),
            AppAction::FocusPane(n.index),
        );
        bar.link(
            format!("  {}  ", l.actor(s.mission, n.index)),
            strong(t.fg_bright),
            AppAction::FocusPane(n.index),
        );
        bar.text(l.problem(alert.detail()), fg(t.fg_bright));
        let count = s.blocked_count();
        if count > 0 && bar.left() >= 15 {
            bar.text(
                format!("   {count} {}", l.pick("blocked", "项受阻")),
                strong(t.warn),
            );
        }
    } else if let Some(j) = s.review {
        let result = if j.stage == ReviewStage::Changes {
            l.proof(s.mission)
        } else {
            l.rule(s.mission)
        };
        let tint = if j.stage == ReviewStage::Changes {
            t.warn
        } else {
            t.accent_secondary
        };
        bar.text(format!(" {}  ", l.review(j.stage)), tag(t, tint));
        bar.text("  ", fg(t.fg));
        reviewers(&mut bar, s, j, t);
        bar.text(format!("   {}%   ", j.percent()), strong(tint));
        bar.text(result, fg(t.fg_bright));
    } else if let Some(repair) = s.atlas.as_ref().and_then(|a| a.projects[a.active].repair) {
        bar.text(
            format!(" {} ", l.file(repair.delivery.file)),
            tag(t, t.warn),
        );
        bar.text(format!("  {}   ", l.issue(repair.delivery.file)), fg(t.fg));
        bar.link(
            format!(
                "{}  {}  {}%",
                l.actor(s.mission, repair.worker),
                l.repair(repair.job),
                repair.job.percent()
            ),
            strong(t.warn),
            AppAction::FocusPane(repair.worker),
        );
    } else if let Some(d) = s.receiving() {
        bar.text(format!(" {} ", l.pick("Waiting", "等待中")), tag(t, t.warn));
        super::detail::route(&mut bar, s, d, t);
    } else {
        bar.text(
            if wide {
                l.pick("  Stages    ", "  工作阶段    ")
            } else {
                " "
            },
            strong(t.fg_bright),
        );
        let mut depth = None;
        for gate in &s.gates {
            let Some(n) = s
                .nodes
                .iter()
                .find(|n| n.stage == gate.stage && n.is_wave_gatekeeper)
            else {
                continue;
            };
            let (value, color) = match gate.status {
                Absent => continue,
                LockedDone => ("✓".to_owned(), t.ok),
                ActiveGate | TailFinishing => (format!("{}%", gate.progress_pct), t.accent_primary),
                UnlockingInFlight => ("↳".into(), t.accent_secondary),
                BlockedOn(_) => ("·".into(), t.fg_muted),
            };
            if let Some(prev) = depth {
                let arrow = if prev == n.topological_depth {
                    "+"
                } else {
                    "→"
                };
                bar.text(
                    if wide {
                        format!("  {arrow}  ")
                    } else {
                        format!(" {arrow} ")
                    },
                    fg(t.fg_muted),
                );
            }
            depth = Some(n.topological_depth);
            let name = l.stage(s.mission, gate.stage);
            bar.link(
                format!("{name} {value}"),
                strong(color),
                AppAction::FocusPane(n.index),
            );
        }
        let (text, color) = if s.converging_to_main {
            (l.pick("  → Done ✓", "  → 已完成 ✓"), t.ok)
        } else {
            (l.pick("  → Review", "  → 审核"), t.fg_muted)
        };
        if bar.left() >= display_width(text) {
            bar.text(text, strong(color));
        }
    }
    bar.paint(frame);
}

pub(super) fn reviewers(
    bar: &mut Bar<'_>,
    s: &CollabSnapshot<'_>,
    j: ReleaseReview,
    t: &ThemePalette,
) {
    for (index, id) in j.handoff().into_iter().enumerate() {
        if index == 1 {
            bar.text(" → ", fg(t.fg_muted));
        }
        if let Some(i) = id {
            bar.link(
                s.lang.actor(s.mission, i),
                strong(if index == 1 {
                    t.accent_primary
                } else {
                    t.fg_bright
                }),
                AppAction::FocusPane(i),
            );
        } else {
            bar.text(s.lang.pick("Auto check", "自动检查"), strong(t.fg_bright));
        }
    }
}

/// The check applies to the whole release. Keep the pinned worker's own log
/// below it, including when looking back at the other side of a request.
pub(crate) fn review_report(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    j: ReleaseReview,
) {
    let s = ctx.snapshot;
    let t = ctx.theme;
    let h = if area.height >= 17 { 4 } else { 1 };
    let head = Rect::new(area.x, area.y, area.width, h);
    fill(frame, head, t.panel_bg);
    let mut bar = Bar::new(row(head, 0), hits);
    if ctx.stealth || area.height < 17 {
        bar.text(" DEMO ", tag(t, t.accent_primary));
        bar.text(
            format!("  {} v{}   ", j.stage.label(), j.revision),
            strong(t.warn),
        );
        reviewers(&mut bar, s, j, t);
        bar.text(format!("    {}%", j.percent()), strong(t.accent_secondary));
    } else {
        let n = &s.nodes[ctx.focused];
        bar.text(" RELEASE REVIEW ", tag(t, t.accent_secondary));
        bar.text(
            format!("   {}   {}   ", n.ticket_key, n.handle),
            strong(t.fg_bright),
        );
        bar.text(n.task.short, fg(t.fg));
    }
    bar.paint(frame);
    if h == 4 {
        for (i, (name, desc)) in [
            ("RULE", j.acceptance.condition),
            ("EVIDENCE", j.acceptance.evidence),
            (
                "NEXT",
                match j.stage {
                    ReviewStage::Changes => {
                        "Return evidence for another check. Merge remains on hold."
                    }
                    ReviewStage::Recheck => {
                        "Compare the new evidence with the original requirement."
                    }
                    _ => "Approve the release or return it to the author.",
                },
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let line = Line::from(vec![
                Span::styled(format!("  {name:<10}"), strong(t.fg_muted)),
                Span::styled(
                    desc,
                    if desc == j.action() {
                        strong(t.fg_bright)
                    } else {
                        fg(t.fg)
                    },
                ),
            ]);
            frame.render_widget(fit(line, area.width as usize), row(head, i as u16 + 1));
        }
    }
    let log = Rect::new(area.x, head.bottom(), area.width, area.height - h);
    crate::ui::pane::render_session(
        frame,
        log,
        &ctx.workers[ctx.focused],
        s.mission,
        t,
        ctx.stealth,
    );
}
