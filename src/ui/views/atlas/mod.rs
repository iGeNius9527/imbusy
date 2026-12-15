//! Time Atlas. At the top, read six time lines from the margins toward the
//! fold. The lower section follows one team without hiding its partners.

mod book;
mod detail;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Block,
};

use crate::{
    action::{AppAction, SwitcherTab, UiHitMap},
    agents::chrome::fit,
    collab::{
        CollabPerspective, CollabSnapshot, CollabStageLayout, CollabView,
        atlas::{AtlasSnapshot, ProjectSummary},
    },
    layout::NavDirection,
    sim::atlas::{DeliveryState, TRANSIT_MS},
    theme::ThemePalette,
    ui::context::UiFrameContext,
    util::{display_width, truncate_to_width},
};

use book::{Inks, color};

pub struct AtlasView;

impl CollabView for AtlasView {
    fn id(&self) -> &'static str {
        "atlas"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["portfolio", "time-atlas"]
    }
    fn quick_toggle_key(&self) -> Option<char> {
        Some('a')
    }
    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::Portfolio
    }
    fn short_label(&self) -> &'static str {
        "atlas"
    }
    fn topology_tag(&self) -> &'static str {
        "Full stage"
    }
    fn title(&self) -> &'static str {
        "Time Atlas"
    }
    fn description(&self) -> &'static str {
        "Six concurrent projects, their agents and cross-organization deliveries"
    }
    fn stage_layout(&self, _: Rect, _: usize) -> CollabStageLayout {
        CollabStageLayout::Atlas
    }
    fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        snapshot: &CollabSnapshot<'_>,
        _: &[Rect],
        theme: &ThemePalette,
    ) {
        if let Some(atlas) = &snapshot.atlas {
            book::render(frame, area, atlas, theme);
        }
    }
}

fn fg(c: Color) -> Style {
    Style::default().fg(c)
}
fn bold(c: Color) -> Style {
    fg(c).add_modifier(Modifier::BOLD)
}
fn badge(theme: &ThemePalette, ink: Color) -> Style {
    bold(theme.pill_fg_on(ink)).bg(ink)
}

fn band(frame: &mut Frame, area: Rect, bg: Color) {
    frame.render_widget(Block::default().style(Style::default().bg(bg)), area);
}

fn row(area: Rect, y: u16) -> Rect {
    Rect::new(area.x, area.y + y, area.width, 1)
}

fn inset(area: Rect, x: u16) -> Rect {
    Rect::new(
        area.x + x,
        area.y,
        area.width.saturating_sub(2 * x),
        area.height,
    )
}

fn write(frame: &mut Frame, area: Rect, line: Line<'static>) {
    if !area.is_empty() {
        frame.render_widget(fit(line, area.width as usize), area);
    }
}

fn two_ends(frame: &mut Frame, area: Rect, left: Line<'static>, right: Line<'static>) {
    let w = right.width().min(usize::from(area.width)) as u16;
    write(
        frame,
        Rect::new(area.x, area.y, area.width.saturating_sub(w + 1), 1),
        left,
    );
    write(frame, Rect::new(area.right() - w, area.y, w, 1), right);
}

fn pct(p: &ProjectSummary<'_>) -> u8 {
    (p.progress * 100.).round() as u8
}

fn state(p: &ProjectSummary<'_>, theme: &ThemePalette) -> (&'static str, Color) {
    if let Some(a) = p.alert {
        (a.label(), crate::ui::alert_color(a, theme))
    } else if p.merge > 0. {
        ("MERGED", theme.ok)
    } else if p.waiting_for.is_some() {
        ("HOLD", theme.warn)
    } else if p.running == 0 {
        ("SYNC", theme.accent_secondary)
    } else {
        ("ACTIVE", theme.ok)
    }
}

fn header(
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
        "  T I M E   A T L A S  "
    } else {
        " TIME ATLAS "
    };
    let demo = if w >= 68 { " imbusy  DEMO " } else { " DEMO " };
    let mut left = Line::from(vec![
        Span::styled(demo, badge(theme, gold)),
        Span::styled(title, bold(gold)),
    ]);
    if w >= 74 {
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
        left.push_span(Span::styled(
            format!("{} running", atlas.running),
            bold(theme.ok),
        ));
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

fn headline(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
) {
    let theme = ctx.theme;
    let project = &atlas.projects[atlas.active];
    let ink = color(inks.tracks[atlas.active]);
    let id = project.mission.id.to_uppercase();
    let mut line = Line::default();
    if let Some((node, alert)) = ctx.snapshot.incident() {
        let accent = crate::ui::alert_color(alert, theme);
        line.push_span(Span::styled(
            format!(" {} ", alert.label()),
            badge(theme, accent),
        ));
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
    } else if project.merge > 0. {
        line.push_span(Span::styled(" MERGED ", badge(theme, theme.ok)));
        line.push_span(Span::styled(
            format!(" {id}   v{} merged into main", project.release),
            bold(theme.fg_bright),
        ));
        if let Some(d) = atlas.links.iter().find(|d| d.to == atlas.active) {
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

fn card(
    frame: &mut Frame,
    area: Rect,
    i: usize,
    atlas: &AtlasSnapshot<'_>,
    theme: &ThemePalette,
    inks: &Inks,
) {
    let project = &atlas.projects[i];
    let selected = i == atlas.active;
    let accent = color(inks.tracks[i]);
    let (status, status_color) = state(project, theme);
    let w = area.width as usize;
    let border = if selected { accent } else { theme.border_muted };
    if selected {
        band(
            frame,
            area,
            color(crate::ui::loom::mix_rgb(inks.paper, inks.tracks[i], 0.105)),
        );
    }
    for y in 0..area.height {
        let x = if i < 3 { area.x } else { area.right() - 1 };
        frame.render_widget(
            Span::styled(if selected { "┃" } else { "│" }, fg(border)),
            Rect::new(x, area.y + y, 1, 1),
        );
    }
    let inner = inset(area, if w >= 24 { 2 } else { 1 });
    let mut name = Line::default();
    if w >= 25 {
        name.push_span(Span::styled(
            format!(" {:02} ", i + 1),
            if selected {
                badge(theme, accent)
            } else {
                bold(accent)
            },
        ));
        name.push_span(" ");
    }
    name.push_span(Span::styled(
        project.mission.id.clone(),
        bold(if selected { accent } else { theme.fg_bright }),
    ));
    let amount = Line::styled(format!("{}%", pct(project)), bold(accent));
    two_ends(frame, row(inner, 0), name, amount);
    if area.height >= 2 {
        let org = if i < 3 && group_left(atlas) && area.height >= 3 {
            let destinations = atlas
                .links
                .iter()
                .filter(|link| link.from == i)
                .map(|d| format!("{:02}", d.to + 1))
                .collect::<Vec<_>>();
            let role = match destinations.len() {
                0 if w >= 25 => "Independent".into(),
                0 => "Solo".into(),
                _ if w >= 25 => format!("→ {}", destinations.join("  ")),
                1 => "1 export".into(),
                count => format!("{count} exports"),
            };
            Line::styled(role, fg(theme.fg_muted))
        } else {
            Line::styled(project.mission.company.clone(), fg(theme.fg_muted))
        };
        let count = if w >= 27 {
            format!("{}/{} done", project.completed, project.total)
        } else {
            format!("{}/{}", project.completed, project.total)
        };
        two_ends(
            frame,
            row(inner, 1),
            org,
            Line::styled(count, fg(theme.fg_muted)),
        );
    }
    if area.height >= 3 {
        let bar_w = inner.width.saturating_sub(9) as usize;
        let lit = (bar_w as f32 * project.progress).round() as usize;
        let meter = Line::from(vec![
            Span::styled("━".repeat(lit), bold(accent)),
            Span::styled("─".repeat(bar_w - lit), fg(theme.border_muted)),
        ]);
        two_ends(
            frame,
            row(inner, 2),
            meter,
            Line::styled(status, bold(status_color)),
        );
    }
    if area.height >= 4 {
        let task = if let Some(wait) = project.waiting_for {
            format!("Await {}", wait.file)
        } else if project.merge > 0. {
            format!("v{} into main", project.release)
        } else {
            project.task.short.to_owned()
        };
        write(frame, row(inner, 3), Line::styled(task, fg(theme.fg)));
    }
}

fn group_left(atlas: &AtlasSnapshot<'_>) -> bool {
    atlas.projects[..3]
        .iter()
        .all(|p| p.mission.company == atlas.projects[0].mission.company)
}

fn margins(
    frame: &mut Frame,
    hero: Rect,
    side: u16,
    atlas: &AtlasSnapshot<'_>,
    inks: &Inks,
    theme: &ThemePalette,
) {
    if hero.height < 12 {
        return;
    }
    let y = hero.y + u16::from(hero.height >= 18);
    let left = if group_left(atlas) {
        atlas.projects[0].mission.company.to_uppercase()
    } else {
        "PROJECTS".to_string()
    };
    for (x, title) in [
        (hero.x, left),
        (hero.right() - side, "PARTNERS".to_string()),
    ] {
        let r = inset(Rect::new(x, y, side, 1), if side >= 24 { 2 } else { 1 });
        let line = Line::from(vec![
            Span::styled(format!("{title}  "), bold(color(inks.gold))),
            Span::styled(
                "─".repeat(usize::from(r.width).saturating_sub(display_width(&title) + 2)),
                fg(theme.border_muted),
            ),
        ]);
        write(frame, r, line);
    }
    let current = atlas
        .links
        .iter()
        .filter(|d| {
            [d.from, d.to].contains(&atlas.active) || matches!(d.state, DeliveryState::InTransit(_))
        })
        .min_by_key(|d| {
            (
                !matches!(d.state, DeliveryState::InTransit(_)),
                ![d.from, d.to].contains(&atlas.active),
                d.state == DeliveryState::Waiting,
            )
        });
    if let Some(d) = current {
        let width = (u32::from(hero.width) * 38 / 100) as u16;
        let y = hero.bottom() - 1 - u16::from(hero.height >= 22);
        let left = Rect::new(hero.x + 1, y, width, 1);
        let right = Rect::new(hero.right() - width - 1, y, width, 1);
        let gold = color(inks.gold);
        let a = atlas.projects[d.from].mission;
        let b = atlas.projects[d.to].mission;
        let from = if width >= 30 { &a.id } else { &a.ticket_prefix };
        let to = if width >= 30 { &b.id } else { &b.ticket_prefix };
        let route = Line::from(vec![
            Span::styled(" ✦  ", bold(gold)),
            Span::styled(from.clone(), bold(color(inks.tracks[d.from]))),
            Span::styled(" → ", bold(gold)),
            Span::styled(to.clone(), bold(color(inks.tracks[d.to]))),
        ]);
        write(frame, left, route);
        let DeliveryState::InTransit(ms) = d.state else {
            let (status, ink) = detail::delivery_label(*d, atlas, theme);
            let info = Line::from(vec![
                Span::styled(format!("{}   ", d.file), fg(theme.fg_muted)),
                Span::styled(format!("{status} "), bold(ink)),
            ])
            .right_aligned();
            if info.width() <= width as usize {
                frame.render_widget(info, right);
            }
            return;
        };
        let percent = ms * 100 / TRANSIT_MS;
        let n = usize::from(width.saturating_sub(22)).min(16);
        let lit = n * percent as usize / 100;
        let info = Line::from(vec![
            Span::styled(format!("{}  ", d.file), bold(theme.fg_bright)),
            Span::styled("━".repeat(lit), bold(gold)),
            Span::styled("─".repeat(n - lit), fg(theme.border_muted)),
            Span::styled(format!(" {percent:>2}% "), bold(gold)),
        ])
        .right_aligned();
        frame.render_widget(info, right);
    }
}

fn footer(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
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
    let compact = area.width < 92;
    let buttons = [
        (
            "←→",
            if compact { "repo" } else { "project" },
            AppAction::MoveFocusSpatial(NavDirection::Right),
        ),
        (
            "↑↓",
            "agent",
            AppAction::MoveFocusSpatial(NavDirection::Down),
        ),
        (
            "Enter",
            if compact { "zoom" } else { "report" },
            AppAction::ToggleZoom,
        ),
        (
            "y",
            "tree",
            AppAction::QuickToggleCollabView(super::collab_view_by_quick_key('y').unwrap_or(0)),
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
    let mut x = area.x + 1;
    for (key, label, action) in buttons {
        if compact && matches!(key, "y" | "d") {
            continue;
        }
        if key == "End" && ctx.following && area.width < 116 {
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
        x += w + if area.width >= 135 { 3 } else { 2 };
    }
}

pub fn render_workspace(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
) {
    let inks = Inks::new(ctx.theme);
    hits.pane_rects.fill(Rect::default());
    header(frame, row(area, 0), ctx, hits, atlas, &inks);
    if area.height >= 12 {
        headline(frame, row(area, 1), ctx, atlas, &inks);
    }
    let top = if area.height >= 12 { 2 } else { 1 };
    let available = area.height - top - 1;
    let hero_h = if area.width < 54 || available < 12 {
        available.saturating_sub(2).min(atlas.projects.len() as u16)
    } else if available >= 16 {
        ((u32::from(available) * 60 / 100) as u16)
            .max(12)
            .min(available - 4)
    } else {
        available.saturating_sub(3)
    };
    let hero = Rect::new(area.x, area.y + top, area.width, hero_h);
    if hero.height >= 8 && area.width >= 54 {
        band(frame, hero, color(inks.paper));
        let side = (area.width / 5).clamp(17, 31);
        let canvas = inset(hero, side);
        ctx.collab_view
            .render(frame, canvas, ctx.snapshot, &hits.pane_rects, ctx.theme);
        margins(frame, hero, side, atlas, &inks, ctx.theme);
        let h = match hero.height {
            0..=11 => 2,
            12..=19 => 3,
            _ => 4,
        };
        for i in 0..atlas.projects.len() {
            let x = if i < 3 { hero.x } else { hero.right() - side };
            let y = hero.y + book::anchor(hero.height, i) - (h - 1) / 2;
            let rect = Rect::new(x, y, side, h);
            card(frame, rect, i, atlas, ctx.theme, &inks);
            hits.register(rect, AppAction::FocusProject(i));
        }
    } else {
        let start = (atlas.active + 1).saturating_sub(usize::from(hero_h));
        for (i, p) in atlas
            .projects
            .iter()
            .enumerate()
            .skip(start)
            .take(hero_h as usize)
        {
            let rect = row(hero, (i - start) as u16);
            let ink = color(inks.tracks[i]);
            let (label, status) = state(p, ctx.theme);
            let name = if i == atlas.active {
                badge(ctx.theme, ink)
            } else {
                fg(ink)
            };
            let end = Line::from(vec![
                Span::styled(format!("{}% ", pct(p)), fg(ink)),
                Span::styled(label, bold(status)),
            ]);
            two_ends(
                frame,
                rect,
                Line::styled(format!(" {} ", p.mission.id), name),
                end,
            );
            hits.register(rect, AppAction::FocusProject(i));
        }
    }
    let details = Rect::new(area.x, hero.bottom(), area.width, available - hero_h);
    detail::render(frame, details, ctx, hits, atlas, &inks);
    footer(frame, row(area, area.height - 1), ctx, hits);
}
