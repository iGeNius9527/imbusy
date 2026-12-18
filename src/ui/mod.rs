pub mod context;
pub mod header;
pub mod highlight;
mod inbox;
pub mod loom;
pub mod overlays;
pub mod pane;
pub mod svg_export;
pub mod switcher;
pub(crate) mod team;
pub mod transcript;
pub mod views;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::Block,
};

use crate::{action::UiHitMap, collab::CollabStageLayout, ui::context::UiFrameContext};

pub use crate::util::truncate_to_width;

pub(crate) fn alert_color(
    alert: crate::sim::TaskAlert,
    theme: &crate::theme::ThemePalette,
) -> ratatui::style::Color {
    match alert {
        crate::sim::TaskAlert::Failed(_) => theme.err,
        crate::sim::TaskAlert::Retrying(_) => theme.accent_secondary,
        crate::sim::TaskAlert::Blocked(_) => theme.warn,
    }
}

/// Draws the [`CollabSnapshot`](crate::collab::CollabSnapshot) in this
/// [`UiFrameContext`] and rebuilds the [`UiHitMap`] for mouse input.
pub fn render_workspace(frame: &mut Frame, ctx: &UiFrameContext<'_>, hit_map: &mut UiHitMap) {
    let area = frame.area();
    let theme = ctx.theme;
    let n_workers = ctx.workers.len();

    hit_map.clear_for_frame(n_workers);

    frame.render_widget(
        Block::default().style(Style::default().bg(theme.bg).fg(theme.fg)),
        area,
    );

    if area.width < 20 || area.height < 6 {
        return;
    }

    // A selected team's report can also carry a recovery snapshot.
    // Show the World Tree legend only when its canvas is visible.
    let world = !ctx.zoomed
        && ctx.collab_view.stage_layout(area, n_workers) == CollabStageLayout::WorldTree;
    if world && let Some(atlas) = &ctx.snapshot.atlas {
        views::world::render_workspace(frame, area, ctx, hit_map, atlas);
    } else {
        render_project(frame, area, ctx, hit_map);
    }

    if let Some(list) = ctx.inbox {
        hit_map.clear_for_frame(n_workers);
        inbox::draw(frame, area, theme, list, hit_map);
        return;
    }
    if ctx.switcher.is_some() || ctx.show_help {
        // Clicks outside the modal must never activate a card underneath it.
        hit_map.clear_for_frame(n_workers);
    }
    if let Some(sw) = &ctx.switcher {
        switcher::render_switcher_modal(frame, area, ctx, sw, hit_map);
    } else if ctx.show_help {
        let board = if ctx.zoomed { "" } else { ctx.collab_view.id() };
        overlays::render_help_for_board(
            frame,
            area,
            theme,
            hit_map,
            board,
            ctx.snapshot.lang,
            ctx.snapshot.mission.is_shift(),
        );
    }
}

pub(crate) fn project_regions(area: Rect, fullscreen: bool) -> [Rect; 3] {
    let header_h = if fullscreen {
        0
    } else if area.height >= 20 {
        2
    } else {
        1
    };
    let footer_h = u16::from(!fullscreen);

    Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(header_h),
            Constraint::Min(3),
            Constraint::Length(footer_h),
        ])
        .areas(area)
}

pub(crate) fn team_strip_fits(stage: Rect) -> bool {
    stage.width >= 78 && stage.height >= 21
}

fn render_project(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, hit_map: &mut UiHitMap) {
    let theme = ctx.theme;
    let n_workers = ctx.workers.len();
    let fullscreen = ctx.zoomed && ctx.stealth;
    let [header, stage, footer] = project_regions(area, fullscreen);
    let mission = ctx.snapshot.mission;
    if ctx.zoomed
        && let Some(dev) = mission.development()
    {
        team::software::report(frame, area, ctx, hit_map, dev);
        return;
    }
    if ctx.zoomed
        && let Some(plan) = &mission.local
        && let Some(book) = ctx.snapshot.atlas.as_ref().and_then(|a| a.ledger)
    {
        team::shift::report(frame, area, ctx, hit_map, plan, book);
        return;
    }
    let focus_board = !ctx.zoomed && matches!(ctx.collab_view.id(), "stories" | "kanban");
    if focus_board {
        team::header(frame, header, ctx, hit_map);
    } else if !fullscreen {
        header::render_header(frame, header, ctx, hit_map);
    }
    let mut stage = stage;
    if focus_board && mission.local.is_some() {
        let n = team::shift::strip(frame, stage, ctx, hit_map);
        stage.y += n;
        stage.height -= n;
    }
    if focus_board
        && ctx
            .snapshot
            .atlas
            .as_ref()
            .is_some_and(|a| a.projects.len() > 1)
        && team_strip_fits(stage)
    {
        team::projects(frame, team::row(stage, 0), ctx, hit_map);
        stage.y += 1;
        stage.height -= 1;
    }

    if ctx.zoomed && n_workers > 0 {
        let idx = ctx.focused.min(n_workers - 1);
        hit_map.pane_rects.fill(Rect::default());
        hit_map.pane_rects[idx] = stage;
        if let Some(atlas) = &ctx.snapshot.atlas
            && let Some(recovery) = atlas.projects[atlas.active].repair
        {
            views::world::render_zoom_recovery(frame, stage, ctx, atlas, recovery);
        } else if let Some(job) = ctx.snapshot.review {
            team::review_report(frame, stage, ctx, hit_map, job);
        } else if fullscreen {
            pane::render_session(frame, stage, &ctx.workers[idx], mission, theme, true);
        } else {
            pane::render_agent_pane(frame, stage, &ctx.workers[idx], mission, true, theme);
        }
    } else {
        let layout = if ctx.collab_view.id() == "stories" && ctx.snapshot.atlas.is_some() {
            CollabStageLayout::TaskTree
        } else {
            ctx.collab_view.stage_layout(stage, n_workers)
        };
        match layout {
            CollabStageLayout::CenterSpine { width } if n_workers >= 2 => {
                let spine_w = width.min(stage.width.saturating_sub(48));
                let rem_w = stage.width.saturating_sub(spine_w);
                let left_n = (n_workers / 2).max(1);
                let right_n = n_workers - left_n;

                let left_w = ((u32::from(rem_w) * (left_n as u32 * 2 + 3))
                    / ((n_workers as u32) * 2 + 6)) as u16;
                let left_w = left_w.clamp(24, rem_w.saturating_sub(24));
                let right_w = rem_w - left_w;

                let left_page = Rect::new(stage.x, stage.y, left_w, stage.height);
                let spine_rect = Rect::new(stage.x + left_w, stage.y, spine_w, stage.height);
                let right_page =
                    Rect::new(stage.x + left_w + spine_w, stage.y, right_w, stage.height);

                let mut rects = ctx.layout.compute(left_page, left_n, ctx.layout_seed);
                let right_rects =
                    ctx.layout
                        .compute(right_page, right_n, ctx.layout_seed.rotate_left(19));
                rects.extend(right_rects);
                hit_map.pane_rects.clone_from(&rects);

                for (idx, (worker, rect)) in ctx.workers.iter().zip(rects.iter()).enumerate() {
                    pane::render_agent_pane(
                        frame,
                        *rect,
                        worker,
                        mission,
                        idx == ctx.focused,
                        theme,
                    );
                }

                ctx.collab_view
                    .render(frame, spine_rect, ctx.snapshot, &hit_map.pane_rects, theme);
            }
            CollabStageLayout::TaskBoard if n_workers != 0 => {
                views::kanban_flow::render_focused(frame, stage, ctx, hit_map);
            }
            CollabStageLayout::TaskTree if n_workers != 0 => {
                views::god_of_stories::render_focused(frame, stage, ctx, hit_map);
            }
            CollabStageLayout::TopDeck { height } => {
                let split = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Length(height), Constraint::Min(6)])
                    .split(stage);

                render_tiled_panes(frame, split[1], ctx, hit_map);
                if ctx.collab_view.id() == "stories" {
                    views::god_of_stories::draw_tree(
                        frame,
                        split[0],
                        ctx.snapshot,
                        theme,
                        Some(hit_map),
                    );
                } else {
                    ctx.collab_view.render(
                        frame,
                        split[0],
                        ctx.snapshot,
                        &hit_map.pane_rects,
                        theme,
                    );
                }
            }
            CollabStageLayout::RightDock { width } => {
                let split = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Min(44), Constraint::Length(width)])
                    .split(stage);

                render_tiled_panes(frame, split[0], ctx, hit_map);
                ctx.collab_view
                    .render(frame, split[1], ctx.snapshot, &hit_map.pane_rects, theme);
            }
            _ => {
                render_tiled_panes(frame, stage, ctx, hit_map);
            }
        }
    }

    if focus_board {
        team::footer(frame, footer, ctx, hit_map);
    } else if !fullscreen {
        views::render_footer_ribbon(
            frame,
            footer,
            ctx.snapshot,
            ctx.collab_view.short_label(),
            ctx.stealth,
            ctx.toast,
            theme,
            hit_map,
        );
    }
}

/// Convenience entrypoint rendering [`crate::app::App`] directly into `frame`.
pub fn render_app(frame: &mut Frame, app: &mut crate::app::App) {
    app.render_frame(frame);
}

fn render_tiled_panes(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hit_map: &mut UiHitMap,
) {
    let rects = ctx.layout.compute(area, ctx.workers.len(), ctx.layout_seed);
    hit_map.pane_rects.clone_from(&rects);

    for (idx, (worker, rect)) in ctx.workers.iter().zip(rects.iter()).enumerate() {
        pane::render_agent_pane(
            frame,
            *rect,
            worker,
            ctx.snapshot.mission,
            idx == ctx.focused,
            ctx.theme,
        );
    }
}
