//! Scene navigation, release progress, and the current incident.

use super::*;

pub(super) fn header(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let theme = ctx.theme;
    let w = area.width;
    band(frame, area, theme.header_bg);
    let gold = color(inks.gold);
    let title = if w >= 100 {
        "  W O R L D   T R E E  "
    } else {
        " WORLD TREE "
    };
    let demo = if w >= 68 { " imbusy  DEMO " } else { " DEMO " };
    let mut left = Line::from(vec![
        Span::styled(demo, badge(theme, gold)),
        Span::styled(title, bold(gold)),
    ]);
    if (52..100).contains(&w) {
        left.push_span(Span::styled(
            format!("  {} orgs  {} agents", atlas.orgs, atlas.agents),
            fg(theme.fg),
        ));
    } else if w >= 74 {
        let counts = if w >= 107 {
            format!(
                "{} orgs   {} projects   {} agents   ",
                atlas.orgs,
                atlas.projects.len(),
                atlas.agents
            )
        } else {
            format!(
                "{} orgs  {} teams  {} agents",
                atlas.orgs,
                atlas.projects.len(),
                atlas.agents
            )
        };
        left.push_span(Span::styled(counts, fg(theme.fg)));
    }
    if w >= 118 {
        let moving = atlas.moving();
        let activity = if atlas.completed_at.is_some() && atlas.scene.finale.is_some() {
            "release complete".to_string()
        } else if atlas.running == 0 && moving != 0 {
            format!("{moving} in flight")
        } else {
            format!("{} running", atlas.running)
        };
        left.push_span(Span::styled(activity, bold(theme.ok)));
    }
    let blocked: usize = atlas.projects.iter().map(|p| p.blocked).sum();
    if blocked > 0 && w >= 144 {
        left.push_span(Span::styled(
            format!("   {blocked} blocked"),
            bold(theme.warn),
        ));
    }
    let mut right = Line::default();
    if ctx.paused {
        right.push_span(Span::styled(" PAUSED ", badge(theme, theme.warn)));
    } else if ctx.showcasing {
        right.push_span(Span::styled(
            " SHOWCASE ",
            badge(theme, theme.accent_secondary),
        ));
    } else if ctx.touring {
        right.push_span(Span::styled(" TOUR ", badge(theme, theme.accent_secondary)));
    } else if w >= 44 {
        right.push_span(Span::styled("● LIVE ", bold(theme.ok)));
    }
    if w >= 93 {
        right.push_span(Span::styled(
            format!(" {:4.2}×  ", ctx.speed),
            fg(theme.fg_muted),
        ));
    }
    if w >= 60 {
        let elapsed = atlas.elapsed_ms / 1000;
        right.push_span(Span::styled(
            format!(
                " {:02}:{:02}:{:02}  ",
                elapsed / 3600,
                elapsed / 60 % 60,
                elapsed % 60
            ),
            fg(theme.fg_bright),
        ));
    }
    if w >= 138 && !ctx.stealth {
        let label = format!(" {} ▾ ", theme.name);
        hits.register(
            Rect::new(
                area.right() - display_width(&label) as u16,
                area.y,
                display_width(&label) as u16,
                1,
            ),
            AppAction::OpenSwitcher(Some(SwitcherTab::Themes)),
        );
        right.push_span(Span::styled(
            label,
            fg(theme.accent_primary).bg(theme.composer_bg),
        ));
    }
    two_ends(frame, area, left, right);
    if !ctx.stealth {
        hits.register(
            Rect::new(area.x, area.y, demo.len() as u16, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::Missions)),
        );
        hits.register(
            Rect::new(area.x + demo.len() as u16, area.y, title.len() as u16, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::CollabViews)),
        );
    }
}

pub(super) fn chapter(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let theme = ctx.theme;
    let w = area.width;
    let gold = color(inks.gold);
    band(frame, area, color(inks.paper));
    let number = atlas.scene.index() + 1;
    let name = if w >= 65 {
        format!("  {number:02}   {}  ", atlas.scene.title.to_uppercase())
    } else {
        format!(" {} ", atlas.scene.id.to_uppercase())
    };
    let mut left = Line::styled(name, bold(gold));
    let mut right = Line::default();
    let done = atlas.shipped.iter().filter(|yes| **yes).count();
    let label = if w >= 93 {
        format!("  {done}/6 shipped  ")
    } else {
        format!("  {done}/6  ")
    };
    let slots = if w >= 132 {
        4
    } else if w >= 90 {
        2
    } else {
        0
    };
    let x = area
        .right()
        .saturating_sub(display_width(&label) as u16 + 6 * slots);
    if !ctx.stealth {
        hits.register(
            Rect::new(area.x, area.y, left.width().min(w as usize) as u16, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::Scenes)),
        );
    }
    if slots > 0 {
        for (i, &shipped) in atlas.shipped.iter().enumerate() {
            let ink = color(inks.tracks[i]);
            let style = if shipped && slots == 4 {
                badge(theme, ink)
            } else if shipped || i == atlas.active {
                bold(ink)
            } else {
                fg(theme.fg_muted)
            };
            if slots == 4 {
                right.push_span(Span::styled(format!(" {:02}", i + 1), style));
            } else {
                right.push_span(Span::styled(if shipped { "◆" } else { "◇" }, style));
            }
            right.push_span(" ");
            hits.register(
                Rect::new(x + i as u16 * slots, area.y, slots, 1),
                AppAction::FocusProject(i),
            );
        }
    }
    right.push_span(Span::styled(
        label,
        bold(if done == 6 { theme.ok } else { theme.fg_muted }),
    ));
    if let Some((node, alert)) = ctx.snapshot.incident() {
        let ink = crate::ui::alert_color(alert, theme);
        left.push_span(Span::styled(
            format!(" {} ", alert.label()),
            badge(theme, ink),
        ));
        if w >= 108 {
            left.push_span(Span::styled(
                format!("  {}  ", node.handle),
                bold(theme.fg_bright),
            ));
        }
        left.push_span(Span::styled(
            format!(" {} BLOCKED  ", ctx.snapshot.blocked_count()),
            bold(theme.warn),
        ));
        left.push_span(Span::styled(alert.detail(), fg(ink)));
    } else if w >= 65 {
        left.push_span(Span::styled(atlas.scene.objective, fg(theme.fg)));
    }
    if w >= 145 && ctx.snapshot.incident().is_none() {
        left.push_span(Span::styled(
            format!("   /   round {}", atlas.round),
            fg(theme.fg_muted),
        ));
    }
    two_ends(frame, area, left, right);
}

pub(super) fn headline(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
    compact: bool,
) {
    let theme = ctx.theme;
    let project = &atlas.projects[atlas.active];
    let ink = color(inks.tracks[atlas.active]);
    let id = project.mission.id.to_uppercase();
    let mut line = Line::default();
    if atlas.completed_at.is_some() && (atlas.scene.finale.is_some() || ctx.showcasing) {
        line.push_span(Span::styled(" RELEASED ", badge(theme, theme.ok)));
        line.push_span(Span::styled(
            format!("  {} ", atlas.scene.outcome),
            bold(theme.fg_bright),
        ));
        let mut proof = format!("{} files delivered", atlas.links.len());
        if area.width >= 95 {
            proof = format!("Round {}   ·   {proof}  ", atlas.round);
        }
        two_ends(frame, area, line, Line::styled(proof, bold(theme.ok)));
        return;
    }
    if let Some(recovery) = atlas.recovery {
        let job = recovery.job;
        let d = recovery.delivery;
        line.push_span(Span::styled(
            format!(" {} ", job.label()),
            badge(theme, theme.warn),
        ));
        if area.width >= 88 || area.width < 74 {
            line.push_span(Span::styled(format!(" {} ", d.file), bold(theme.fg_bright)));
        }
        if area.width >= 74 {
            line.push_span(Span::styled(
                format!(" {}  ", job.incident.failure),
                fg(theme.warn),
            ));
        }
        if area.width >= 98 {
            let name = if area.width >= 137 {
                format!("{} ", atlas.projects[recovery.slot].mission.id)
            } else {
                String::new()
            };
            line.push_span(Span::styled(
                format!(" {name}{} ", recovery.handle),
                bold(color(inks.tracks[recovery.slot])),
            ));
        }
        line.push_span(Span::styled(
            format!(" › {}", job.task()),
            fg(theme.fg_bright),
        ));
        let percent = job.percent();
        let mut right = Line::default();
        if let Some(m) = atlas.orders.and_then(|batch| batch.manifest(d)) {
            if area.width >= 112 {
                right.push_span(Span::styled(
                    format!("{} rows / {} expected   ", m.records, m.expected),
                    bold(theme.warn),
                ));
            }
        } else if area.width >= 130 {
            let bars = percent as usize / 10;
            right.push_span(Span::styled("━".repeat(bars), bold(theme.warn)));
            right.push_span(Span::styled("─".repeat(10 - bars), fg(theme.border_muted)));
        }
        right.push_span(Span::styled(format!(" {percent:>2}%  "), bold(theme.warn)));
        two_ends(frame, area, line, right);
        return;
    }
    if let Some(job) = project.review {
        let changes = job.stage == crate::sim::ReviewStage::Changes;
        let accent = if changes {
            theme.warn
        } else {
            theme.accent_secondary
        };
        let [from, to] = job
            .handoff()
            .map(|id| id.map_or("CI", |i| project.handle(i)));
        line.push_span(Span::styled(
            format!(" {} ", job.stage.label()),
            badge(theme, accent),
        ));
        if area.width >= 106 {
            line.push_span(Span::styled(
                format!("  {id} v{} ", job.revision),
                bold(ink),
            ));
        }
        line.push_span(Span::styled(
            format!(" {from} → {to}  "),
            bold(theme.fg_bright),
        ));
        line.push_span(Span::styled(job.action(), fg(theme.fg)));
        two_ends(
            frame,
            area,
            line,
            Line::styled(format!(" {}%  ", job.percent()), bold(accent)),
        );
        return;
    }
    if compact && let Some((node, alert)) = ctx.snapshot.incident() {
        let accent = crate::ui::alert_color(alert, theme);
        line.push_span(Span::styled(
            format!(" {} ", alert.label()),
            badge(theme, accent),
        ));
        if area.width >= 105 {
            line.push_span(Span::styled(format!("  {id} {}  ", node.handle), bold(ink)));
        }
        line.push_span(Span::styled(
            format!(" {}  ", node.task.short),
            bold(theme.fg_bright),
        ));
        if project.blocked > 0 {
            line.push_span(Span::styled(
                format!("{} BLOCKED   ", project.blocked),
                bold(theme.warn),
            ));
        }
        line.push_span(Span::styled(alert.detail(), fg(accent)));
    } else if let Some(d) = project.waiting_for {
        line.push_span(Span::styled(" HOLD ", badge(theme, theme.warn)));
        line.push_span(Span::styled(
            format!(
                " {id}   Merge waiting for {} from {}",
                d.file, atlas.projects[d.from].mission.id
            ),
            fg(theme.fg_bright),
        ));
    } else if project.progress >= 1. {
        line.push_span(Span::styled(" MERGED ", badge(theme, theme.ok)));
        line.push_span(Span::styled(
            format!(" {id}   v{} merged into main", project.release),
            bold(theme.fg_bright),
        ));
        let mut inputs = atlas.links.iter().filter(|d| d.to == atlas.active);
        if inputs.clone().count() > 1 {
            line.push_span(Span::styled(
                format!("   with {} inputs", inputs.count()),
                fg(theme.ok),
            ));
        } else if let Some(d) = inputs.next() {
            line.push_span(Span::styled(
                format!(
                    "   with {} from {}",
                    d.file, atlas.projects[d.from].mission.id
                ),
                fg(theme.ok),
            ));
        }
    } else {
        line.push_span(Span::styled(format!("  {id}   "), bold(ink)));
        line.push_span(Span::styled(
            project.mission.sprint_goal.clone(),
            fg(theme.fg),
        ));
    }
    if area.width >= 140 {
        let right = Line::styled(
            format!(
                "{}   /   {}   ",
                project.mission.company, project.mission.branch
            ),
            fg(theme.fg_muted),
        );
        two_ends(frame, area, line, right);
    } else {
        write(frame, area, line);
    }
}

pub(super) fn footer(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    let theme = ctx.theme;
    band(frame, area, theme.footer_bg);
    if ctx.stealth {
        let text = if let Some((node, alert)) = ctx.snapshot.incident() {
            format!(
                "  {}    {}   /   {}",
                node.handle,
                alert.label(),
                alert.detail()
            )
        } else {
            format!(
                "  {}    /    {}    ·    offline simulation",
                ctx.snapshot.mission.id, ctx.snapshot.mission.sprint_goal
            )
        };
        write(frame, area, Line::styled(text, fg(theme.fg_muted)));
        return;
    }
    if let Some(t) = ctx.toast {
        write(
            frame,
            area,
            Line::from(vec![
                Span::styled(
                    format!(" {} ", t.category),
                    badge(theme, theme.accent_primary),
                ),
                Span::styled(format!("  {}", t.value), fg(theme.fg_bright)),
            ]),
        );
        return;
    }
    let compact = area.width < 109;
    let buttons = [
        (
            "←→",
            if compact { "repo" } else { "project" },
            AppAction::MoveFocusSpatial(NavDirection::Right),
        ),
        (
            "↑↓",
            if area.width < 83 { "pin" } else { "agent" },
            AppAction::MoveFocusSpatial(NavDirection::Down),
        ),
        (
            "Enter",
            if area.width < 83 {
                "log"
            } else if compact {
                "zoom"
            } else {
                "report"
            },
            AppAction::ToggleZoom,
        ),
        (
            "e",
            "scenes",
            AppAction::OpenSwitcher(Some(SwitcherTab::Scenes)),
        ),
        ("n", "next", AppAction::CycleScene { reverse: false }),
        (".", "cue", AppAction::NextCue),
        (
            "x",
            if ctx.showcasing {
                "stop"
            } else if compact {
                "auto"
            } else {
                "showcase"
            },
            AppAction::ToggleShowcase,
        ),
        (",", "fork/join", AppAction::NextJunction),
        (
            "y",
            "tree",
            AppAction::QuickToggleCollabView(
                crate::ui::views::collab_view_by_quick_key('y').unwrap_or(0),
            ),
        ),
        (
            "w",
            "board",
            AppAction::QuickToggleCollabView(
                crate::ui::views::collab_view_by_quick_key('w').unwrap_or(0),
            ),
        ),
        (
            "o",
            if ctx.touring && !compact {
                "stop tour"
            } else {
                "tour"
            },
            AppAction::ToggleTour,
        ),
        (
            "Space",
            if ctx.paused { "play" } else { "pause" },
            AppAction::TogglePause,
        ),
        (
            "s",
            if compact { "menu" } else { "switch" },
            AppAction::OpenSwitcher(None),
        ),
        ("End", "follow", AppAction::SnapPaneToLiveTail),
        ("d", "theme", AppAction::ToggleThemePolarity),
        ("?", "help", AppAction::ToggleHelp),
        ("q", "quit", AppAction::Quit),
    ];
    let gap = if area.width < 108 {
        1
    } else if area.width >= 165 {
        3
    } else {
        2
    };
    let mut widths = buttons
        .map(|(key, label, _)| display_width(key) as u16 + 1 + display_width(label) as u16 + gap);
    let mut required = 1 + widths.iter().sum::<u16>() - gap;
    // Both playback modes and the next event must fit at 80 columns.
    for key in [
        "End", "d", "s", "n", ",", "w", "y", ".", "Space", "↑↓", "Enter", "o",
    ] {
        if required <= area.width {
            break;
        }
        if let Some(i) = buttons.iter().position(|b| b.0 == key) {
            required -= widths[i];
            widths[i] = 0;
        }
    }
    let mut x = area.x + 1;
    for ((key, label, action), width) in buttons.into_iter().zip(widths) {
        if width == 0 {
            continue;
        }
        let item = Line::from(vec![
            Span::styled(key, bold(theme.accent_primary)),
            Span::styled(format!(" {label}"), fg(theme.fg_muted)),
        ]);
        let w = item.width() as u16;
        if x + w > area.right() {
            continue;
        }
        let rect = Rect::new(x, area.y, w, 1);
        hits.register(rect, action);
        if let Some(dir) = match key {
            "←→" => Some(NavDirection::Left),
            "↑↓" => Some(NavDirection::Up),
            _ => None,
        } {
            hits.register(Rect::new(x, area.y, 1, 1), AppAction::MoveFocusSpatial(dir));
        }
        write(frame, rect, item);
        x += width;
    }
}
