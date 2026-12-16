//! World Tree. The same six live teams as Time Atlas, with a full-height
//! canopy and just one line about the selected engineer.

mod canopy;
mod labels;

use super::*;
use crate::collab::world::WorldTree;
use crate::sim::atlas::PROJECT_COUNT;

pub struct WorldTreeView;

impl CollabView for WorldTreeView {
    fn id(&self) -> &'static str {
        "world"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["world-tree", "worldtree", "word-tree", "wordtree", "word"]
    }
    fn quick_toggle_key(&self) -> Option<char> {
        Some('u')
    }
    fn perspective(&self) -> CollabPerspective {
        CollabPerspective::Portfolio
    }
    fn short_label(&self) -> &'static str {
        "world tree"
    }
    fn topology_tag(&self) -> &'static str {
        "Full stage"
    }
    fn title(&self) -> &'static str {
        "World Tree"
    }
    fn description(&self) -> &'static str {
        "Trace parallel projects, shared roots and handoffs across companies"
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
            let tree = Tree::new(atlas, theme);
            tree.draw(frame, area, theme, &mut UiHitMap::default());
        }
    }
}

struct Tree<'a> {
    atlas: &'a AtlasSnapshot<'a>,
    world: WorldTree,
    inks: Inks,
}

/// The endpoints are shared by the ribbons, labels and hit targets. Keep
/// them fixed as the camera moves, even during a rollback or a release.
#[derive(Clone, Copy)]
struct Tip {
    label: Rect,
    x: u16,
    y: u16,
}

impl Tip {
    fn layout(area: Rect, slot: usize) -> Self {
        let level = slot % 3;
        let left = slot < 3;
        let h = match area.height {
            0..=15 => 2,
            16..=22 => 3,
            _ => 4,
        };
        let width = (area.width / 6).clamp(19, 27);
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
    fn new(atlas: &'a AtlasSnapshot<'a>, theme: &ThemePalette) -> Self {
        Self {
            atlas,
            world: WorldTree::project(atlas),
            inks: Inks::new(theme, atlas.scene.motif),
        }
    }

    fn roots(&self) -> impl Iterator<Item = usize> + '_ {
        (0..PROJECT_COUNT).filter(|&i| self.world.branches[i].root == i)
    }

    fn draw(&self, frame: &mut Frame, area: Rect, theme: &ThemePalette, hits: &mut UiHitMap) {
        if area.width < 60 || area.height < 13 {
            self.compact(frame, area, theme, hits);
            return;
        }
        let tips = std::array::from_fn(|i| Tip::layout(area, i));
        self.paint(frame, area, theme, &tips);
        self.labels(frame, area, theme, hits, &tips);
    }
}

pub fn render_workspace(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    atlas: &AtlasSnapshot<'_>,
) {
    let tree = Tree::new(atlas, ctx.theme);
    header(frame, row(area, 0), ctx, hits, atlas, &tree.inks);
    let top = if area.height >= 12 {
        if ctx.snapshot.incident().is_some() || atlas.recovery.is_some() {
            headline(frame, row(area, 1), ctx, atlas, &tree.inks);
        } else {
            chapter(frame, row(area, 1), ctx, hits, atlas, &tree.inks);
        }
        2
    } else {
        1
    };
    let bottom = area.height - 1;
    footer(frame, row(area, bottom), ctx, hits);
    let details = if area.height >= 11 { 2 } else { 0 };
    let stage = Rect::new(area.x, area.y + top, area.width, bottom - details - top);
    tree.draw(frame, stage, ctx.theme, hits);
    if details != 0 {
        tree.crossing(frame, row(area, bottom - 2), ctx.theme, hits);
        tree.worker(frame, row(area, bottom - 1), ctx, hits);
    }
}
