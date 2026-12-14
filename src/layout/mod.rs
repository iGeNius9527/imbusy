pub mod bsp;
pub mod grid;
pub mod spotlight;

use ratatui::layout::Rect;

/// Pluggable Multi-Pane Terminal Tiling Strategy interface.
///
/// Adding a new tiling engine (e.g. `Spiral`, `Columns`, `Carousel`) only requires implementing
/// [`TilingStrategy`] and appending it to [`BUILTIN_LAYOUTS`].
pub trait TilingStrategy: Sync {
    /// Stable CLI / TOML identifier (e.g. `"bento"`, `"grid"`, `"spotlight"`).
    fn id(&self) -> &'static str;

    /// Optional CLI / TOML aliases.
    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }

    /// Display title shown in `--list` and the In-App Switcher.
    fn title(&self) -> &'static str;

    /// Concise 1-line description of the spatial split behavior.
    fn description(&self) -> &'static str;

    /// Partitions `area` into `count` non-overlapping terminal pane rectangles.
    fn compute(&self, area: Rect, count: usize, seed: u64) -> Vec<Rect>;
}

pub struct BentoStrategy;
impl TilingStrategy for BentoStrategy {
    fn id(&self) -> &'static str {
        "bento"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["bsp", "tmux"]
    }
    fn title(&self) -> &'static str {
        "Bento BSP"
    }
    fn description(&self) -> &'static str {
        "Asymmetric organic BSP splits resembling a live tmux / zellij workspace"
    }
    fn compute(&self, area: Rect, count: usize, seed: u64) -> Vec<Rect> {
        bsp::compute_bsp(area, count, seed)
    }
}

pub struct GridStrategy;
impl TilingStrategy for GridStrategy {
    fn id(&self) -> &'static str {
        "grid"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["matrix", "equal"]
    }
    fn title(&self) -> &'static str {
        "Swarm Grid"
    }
    fn description(&self) -> &'static str {
        "Hole-free balanced matrix where every agent gets equal visual weight"
    }
    fn compute(&self, area: Rect, count: usize, _seed: u64) -> Vec<Rect> {
        grid::compute_grid(area, count)
    }
}

pub struct SpotlightStrategy;
impl TilingStrategy for SpotlightStrategy {
    fn id(&self) -> &'static str {
        "spotlight"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["lead", "master"]
    }
    fn title(&self) -> &'static str {
        "Lead + Swarm"
    }
    fn description(&self) -> &'static str {
        "Large Lead-Architect master terminal paired with a tiled N-1 worker swarm"
    }
    fn compute(&self, area: Rect, count: usize, _seed: u64) -> Vec<Rect> {
        spotlight::compute_spotlight(area, count)
    }
}

pub static BENTO_STRATEGY: BentoStrategy = BentoStrategy;
pub static GRID_STRATEGY: GridStrategy = GridStrategy;
pub static SPOTLIGHT_STRATEGY: SpotlightStrategy = SpotlightStrategy;

/// Master registry of all available terminal tiling strategies.
pub static BUILTIN_LAYOUTS: &[&'static dyn TilingStrategy] =
    &[&BENTO_STRATEGY, &GRID_STRATEGY, &SPOTLIGHT_STRATEGY];

#[inline]
pub fn layout_at(idx: usize) -> &'static dyn TilingStrategy {
    BUILTIN_LAYOUTS[idx % BUILTIN_LAYOUTS.len()]
}

pub fn find_layout_index(query: &str) -> Option<usize> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    BUILTIN_LAYOUTS.iter().position(|l| {
        l.id().eq_ignore_ascii_case(&q)
            || l.aliases().iter().any(|a| a.eq_ignore_ascii_case(&q))
            || l.title().to_ascii_lowercase() == q
    })
}

/// Extensible handle indexing into [`BUILTIN_LAYOUTS`].
///
/// Provides named constants (`Bento`, `Grid`, `Spotlight`) while automatically supporting
/// any future [`TilingStrategy`] registered in [`BUILTIN_LAYOUTS`] without enum edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LayoutMode(pub usize);

#[allow(non_upper_case_globals)]
impl LayoutMode {
    pub const Bento: Self = Self(0);
    pub const Grid: Self = Self(1);
    pub const Spotlight: Self = Self(2);
    pub const ALL: [Self; 3] = [Self::Bento, Self::Grid, Self::Spotlight];

    #[inline]
    pub fn index(self) -> usize {
        self.0 % BUILTIN_LAYOUTS.len()
    }

    #[inline]
    pub fn from_index(idx: usize) -> Self {
        Self(idx % BUILTIN_LAYOUTS.len())
    }

    #[inline]
    pub fn strategy(self) -> &'static dyn TilingStrategy {
        layout_at(self.0)
    }

    pub fn label(self) -> &'static str {
        self.strategy().title()
    }

    pub fn next(self) -> Self {
        Self((self.index() + 1) % BUILTIN_LAYOUTS.len())
    }

    pub fn prev(self) -> Self {
        let n = BUILTIN_LAYOUTS.len();
        Self((self.index() + n - 1) % n)
    }

    pub fn compute(self, area: Rect, count: usize, seed: u64) -> Vec<Rect> {
        self.strategy().compute(area, count, seed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavDirection {
    Left,
    Right,
    Up,
    Down,
}

/// Finds the most natural spatial neighbor pane when navigating with `hjkl` or arrow keys.
pub fn navigate_spatial(rects: &[Rect], current: usize, dir: NavDirection) -> usize {
    if rects.is_empty() {
        return 0;
    }
    let current = current.min(rects.len() - 1);
    let cur = rects[current];
    let cx = i32::from(cur.x) + i32::from(cur.width) / 2;
    let cy = i32::from(cur.y) + i32::from(cur.height) / 2;

    let mut best_idx = current;
    let mut best_score = i64::MAX;

    for (idx, r) in rects.iter().enumerate() {
        if idx == current {
            continue;
        }
        let rx = i32::from(r.x) + i32::from(r.width) / 2;
        let ry = i32::from(r.y) + i32::from(r.height) / 2;

        let (primary, secondary) = match dir {
            NavDirection::Left => (cx - rx, (cy - ry).abs() * 2),
            NavDirection::Right => (rx - cx, (cy - ry).abs() * 2),
            NavDirection::Up => ((cy - ry) * 2, (cx - rx).abs()),
            NavDirection::Down => ((ry - cy) * 2, (cx - rx).abs()),
        };

        if primary <= 0 {
            continue;
        }

        let score = i64::from(primary) + i64::from(secondary) * 3;
        if score < best_score {
            best_score = score;
            best_idx = idx;
        }
    }

    best_idx
}
