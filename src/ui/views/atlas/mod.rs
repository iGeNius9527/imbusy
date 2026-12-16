//! Time Atlas. At the top, read six time lines from the margins toward the
//! fold. The lower section follows one team without hiding its partners.

mod book;
mod chrome;
mod detail;
mod handoffs;
pub mod world;

use chrome::{chapter, footer, header, headline};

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
    if let Some(job) = p.repair {
        (job.job.label(), theme.warn)
    } else if let Some(a) = p.alert {
        (a.label(), crate::ui::alert_color(a, theme))
    } else if p.progress >= 1. {
        ("MERGED", theme.ok)
    } else if p.waiting_for.is_some() {
        ("HOLD", theme.warn)
    } else if p.running == 0 {
        ("SYNC", theme.accent_secondary)
    } else {
        ("ACTIVE", theme.ok)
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
            let incoming = atlas.links.iter().filter(|link| link.to == i).count();
            let role = match destinations.len() {
                _ if incoming > 0 => format!("{} in  {} out", incoming, destinations.len()),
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
            format!(
                "{}/{} {}",
                project.completed,
                project.total,
                if project.repair.is_some() {
                    "local"
                } else {
                    "done"
                }
            )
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
        let task = if let Some(job) = project.repair {
            format!("{}  {}%", job.delivery.file, job.job.percent())
        } else if let Some(wait) = project.waiting_for {
            format!("Await {}", wait.file)
        } else if project.progress >= 1. {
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
            d.repair().is_some()
                || [d.from, d.to].contains(&atlas.active)
                || matches!(d.state, DeliveryState::InTransit(_))
        })
        .min_by_key(|d| {
            (
                Some(d.file) != atlas.recovery.map(|job| job.delivery.file),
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
            let (status, ink) = handoffs::delivery_label(*d, atlas, theme, false);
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

pub fn render_workspace(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
) {
    let inks = Inks::new(ctx.theme, atlas.scene.motif);
    hits.pane_rects.fill(Rect::default());
    header(frame, row(area, 0), ctx, hits, atlas, &inks);
    if area.height >= 12 {
        headline(frame, row(area, 1), ctx, atlas, &inks);
    }
    let top = if area.height >= 25 {
        chapter(frame, row(area, 2), ctx, hits, atlas, &inks);
        3
    } else if area.height >= 12 {
        2
    } else {
        1
    };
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
    // Leave room for one complete row per route on a standard terminal.
    // As soon as enough lines are available show full project names too.
    let detailed = (atlas.links.len() as u16) * 2 + 2;
    let hero_h = if atlas.links.len() > 3 && available >= detailed + 19 {
        hero_h.min(available - detailed)
    } else if atlas.links.len() > 3 && available >= 18 {
        hero_h.min(available - (atlas.links.len() as u16 + 2))
    } else {
        hero_h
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

/// The current partner job and the pinned engineer's local record have
/// separate lifetimes. Show both when a delivery fails after a local merge.
pub(crate) fn render_zoom_recovery(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    atlas: &AtlasSnapshot<'_>,
    response: crate::collab::atlas::RecoverySummary,
) {
    let theme = ctx.theme;
    let inks = Inks::new(theme, atlas.scene.motif);
    let (job, transcript) = if area.width >= 100 && area.height >= 14 {
        let w = (u32::from(area.width) * 2 / 5).clamp(42, 62) as u16;
        (
            Rect::new(area.x, area.y, w, area.height),
            Rect::new(area.x + w, area.y, area.width - w, area.height),
        )
    } else {
        let h = area.height.min(10);
        (
            Rect::new(area.x, area.y, area.width, h),
            Rect::new(area.x, area.y + h, area.width, area.height - h),
        )
    };
    band(frame, job, theme.panel_bg);
    let title = Line::from(vec![
        Span::styled(" DEMO ", badge(theme, color(inks.gold))),
        Span::styled(
            format!(" INCIDENT   {}", response.handle),
            bold(theme.fg_bright),
        ),
    ]);
    write(frame, row(job, 0), title);
    let body = Rect::new(job.x, job.y + 1, job.width, job.height - 1);
    handoffs::recovery_report(frame, body, response, atlas, theme, &inks);
    if body.height >= 16 {
        let target = atlas.projects[response.delivery.to].mission;
        write(
            frame,
            row(body, 11),
            Line::styled(
                format!("  INPUTS TO {}", target.id.to_uppercase()),
                bold(theme.fg_muted),
            ),
        );
        for (i, d) in atlas
            .links
            .iter()
            .filter(|d| d.to == response.delivery.to)
            .enumerate()
        {
            let (status, ink) = handoffs::delivery_label(*d, atlas, theme, false);
            let from = &atlas.projects[d.from].mission.id;
            two_ends(
                frame,
                inset(row(body, 12 + i as u16), 1),
                Line::styled(format!(" {from}  {}", d.file), fg(theme.fg)),
                Line::styled(status, bold(ink)),
            );
        }
    }
    if transcript.height >= 2 {
        let worker = &ctx.workers[ctx.focused];
        let title = format!(
            "  LOCAL TASK   {}  /  {}",
            worker.role.handle, worker.task.title
        );
        write(
            frame,
            row(transcript, 0),
            Line::styled(title, bold(theme.accent_secondary)),
        );
        let log = Rect::new(
            transcript.x,
            transcript.y + 1,
            transcript.width,
            transcript.height - 1,
        );
        crate::ui::pane::render_session(frame, log, worker, ctx.snapshot.mission, theme, false);
    }
}
