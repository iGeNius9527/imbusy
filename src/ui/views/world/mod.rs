//! Explore brings the project map and the selected team’s task tree together.
//! Both panes share one snapshot and one selection.

mod canopy;
mod explore;
mod labels;
mod routes;
mod summary;

mod chrome;
mod handoffs;
mod palette;

use chrome::{chapter, footer, headline};
pub(crate) use handoffs::render_zoom_recovery;
use palette::{Inks, color};
pub(crate) use routes::route_status;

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
    sim::atlas::{DeliveryState, TRANSIT_MS},
    theme::ThemePalette,
    ui::context::UiFrameContext,
    util::display_width,
};

use crate::collab::world::WorldTree;
use crate::sim::atlas::PROJECT_COUNT;

pub struct WorldTreeView;

impl CollabView for WorldTreeView {
    fn id(&self) -> &'static str {
        "world"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &[
            "explore",
            "world-tree",
            "worldtree",
            "word-tree",
            "word tree",
            "wordtree",
            "word",
            "portfolio",
            "atlas",
            "time-atlas",
            "time atlas",
        ]
    }
    fn quick_toggle_key(&self) -> Option<char> {
        Some('u')
    }
    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::Portfolio
    }
    fn short_label(&self) -> &'static str {
        "explore"
    }
    fn topology_tag(&self) -> &'static str {
        "Full stage"
    }
    fn title(&self) -> &'static str {
        "Explore"
    }
    fn description(&self) -> &'static str {
        "World Tree and Story Tree together, from partner companies to each task"
    }
    fn stage_layout(&self, _: Rect, _: usize) -> CollabStageLayout {
        CollabStageLayout::WorldTree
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
            let tree = Tree::new(atlas, theme, snapshot.lang);
            tree.draw(frame, area, theme, &mut UiHitMap::default());
        }
    }
}

struct Tree<'a> {
    atlas: &'a AtlasSnapshot<'a>,
    world: WorldTree,
    inks: Inks,
    lang: crate::content::Language,
}

/// The endpoints are shared by the ribbons, labels and hit targets. Keep
/// them fixed as the camera moves, even during a repair or a release.
#[derive(Clone, Copy)]
struct Tip {
    label: Rect,
    x: u16,
    y: u16,
}

impl Tip {
    fn layout(area: Rect, slot: usize, count: usize) -> Self {
        let (level, left) = match (count, slot) {
            (1, _) => (2, true),
            (2, _) => (1, slot == 0),
            (3, 0) => (0, true),
            (3, 1) => (2, true),
            (3, _) => (1, false),
            _ => (slot % 3, slot < 3),
        };
        let h = match area.height {
            0..=15 => 2,
            16..=22 => 3,
            23..=27 => 4,
            _ => 5,
        };
        let width = (area.width / 5).clamp(if area.width < 66 { 17 } else { 20 }, 31);
        let gap = (area.width / 28).clamp(3, 7);
        let inset = (area.width as f32 * [0.19, 0.25, 0.346][level]) as u16;
        let inset = inset.max(width + gap + 1);
        let x = if left {
            area.x + inset
        } else {
            area.right() - inset - 1
        };
        let fraction = [0.55, 0.335, 0.12][level];
        let stagger = u16::from(area.height >= 29 && matches!(slot, 1 | 3 | 5));
        let y = area.y + (area.height as f32 * fraction).floor() as u16 + stagger;
        let origin = if left { x - gap - width } else { x + gap + 1 };
        let label = Rect::new(origin, y - (h - 1) / 2, width, h);
        Self { label, x, y }
    }
}

impl<'a> Tree<'a> {
    fn new(
        atlas: &'a AtlasSnapshot<'a>,
        theme: &ThemePalette,
        lang: crate::content::Language,
    ) -> Self {
        Self {
            atlas,
            lang,
            world: WorldTree::project(atlas),
            inks: Inks::new(theme, atlas.scene.motif),
        }
    }

    fn roots(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.atlas.projects.len()).filter(|&i| self.world.branches[i].root == i)
    }

    fn draw(&self, frame: &mut Frame, area: Rect, theme: &ThemePalette, hits: &mut UiHitMap) {
        if area.width < 54 || area.height < 13 {
            self.compact(frame, area, theme, hits);
            return;
        }
        let n = self.atlas.projects.len();
        let tips: Vec<_> = (0..n).map(|i| Tip::layout(area, i, n)).collect();
        self.paint(frame, area, theme, &tips);
        self.labels(frame, area, theme, hits, &tips);
        self.routes(frame, area, theme, hits, &tips);
    }
}

pub fn render_workspace(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
) {
    let tree = Tree::new(atlas, ctx.theme, ctx.snapshot.lang);
    crate::ui::team::header(frame, row(area, 0), ctx, hits);
    // Reserve space by viewport, never by the current event. A review or
    // incident must not move a project out from under the pointer.
    let wide = area.width >= 76;
    let extended = wide && area.height >= 28;
    let mut top = 1;
    if area.height >= 12 {
        if !extended
            && !(atlas.projects.len() == 1 && wide && area.height >= 24)
            && (atlas.recovery.is_some()
                || atlas.completed_at.is_some()
                || ctx.snapshot.incident().is_some())
        {
            headline(frame, row(area, top), ctx, atlas, &tree.inks, true);
        } else {
            chapter(frame, row(area, top), ctx, hits, atlas, &tree.inks);
        }
        top += 1;
    }
    if wide && area.height >= 24 {
        if atlas.projects.len() == 1 {
            crate::ui::team::status(frame, row(area, top), ctx, hits);
        } else {
            tree.overview(frame, row(area, top), ctx, hits);
        }
        top += 1;
    }
    if extended && let Some(batch) = atlas.checkout() {
        tree.checkout(frame, row(area, top), ctx.theme, batch, hits);
        top += 1;
    }
    if atlas.ledger.is_some() || ctx.snapshot.mission.development().is_some() {
        let band = Rect::new(area.x, area.y + top, area.width, area.height - top - 1);
        top += crate::ui::team::shift::strip(frame, band, ctx, hits);
    }
    let bottom = area.height - 1;
    footer(frame, row(area, bottom), ctx, hits);
    let details = if extended {
        3
    } else if area.height >= 11 {
        2
    } else {
        0
    };
    let stage = Rect::new(area.x, area.y + top, area.width, bottom - details - top);
    if extended && !atlas.links.is_empty() {
        let line = row(area, bottom - 3);
        band(frame, line, ctx.theme.header_bg);
        headline(frame, line, ctx, atlas, &tree.inks, false);
    }
    if ctx.world_only {
        tree.draw(frame, stage, ctx.theme, hits);
    } else {
        tree.linked(frame, stage, ctx, hits);
    }
    if details != 0 && atlas.links.is_empty() {
        crate::ui::team::focus(
            frame,
            Rect::new(area.x, stage.bottom(), area.width, details),
            ctx,
            hits,
        );
    } else if details != 0 {
        tree.crossing(frame, row(area, bottom - 2), ctx.theme, hits, extended);
        tree.worker(frame, row(area, bottom - 1), ctx, hits);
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
    frame.render_widget(ratatui::widgets::Clear, area);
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
