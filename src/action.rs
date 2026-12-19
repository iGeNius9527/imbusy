//! Unidirectional Action & Interactive Hit-Testing Contract (`Event -> AppAction -> State`).
//!
//! Shared between [`crate::ui`] (which emits clickable `(Rect, AppAction)` regions without
//! importing [`crate::app`]) and [`crate::app`] (which reduces [`AppAction`]s deterministically).

use ratatui::layout::Rect;

use crate::layout::NavDirection;

/// Categories inside the interactive In-App Studio Switcher (`s` / `/` / `Ctrl+P` or pill click).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitcherTab {
    /// Pluggable Multi-Agent Collaboration UI Paradigms (`BUILTIN_COLLAB_VIEWS`).
    CollabViews,
    /// Dual-Polarity Light & Dark Color Themes (`ALL_THEMES`).
    Themes,
    /// Built-in & TOML Startup Engineering Epics (`Simulation::missions`).
    Missions,
    /// Simulated terminal layouts for the focused window (`BUILTIN_PERSONAS`).
    AgentPersonas,
    /// Terminal Tiling Strategies & Team Scale / Speed Presets (`BUILTIN_LAYOUTS`).
    LayoutAndSwarm,
    Scenes,
}

impl SwitcherTab {
    pub const ALL: [Self; 6] = [
        Self::CollabViews,
        Self::Themes,
        Self::Missions,
        Self::AgentPersonas,
        Self::LayoutAndSwarm,
        Self::Scenes,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::CollabViews => 0,
            Self::Themes => 1,
            Self::Missions => 2,
            Self::AgentPersonas => 3,
            Self::LayoutAndSwarm => 4,
            Self::Scenes => 5,
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL[idx % Self::ALL.len()]
    }

    pub fn next(self, reverse: bool) -> Self {
        let n = Self::ALL.len();
        let cur = self.index();
        let next_i = if reverse {
            (cur + n - 1) % n
        } else {
            (cur + 1) % n
        };
        Self::ALL[next_i]
    }

    pub fn badge(self) -> &'static str {
        match self {
            Self::CollabViews => "1 ❖ Views",
            Self::Themes => "2 ◐ Theme",
            Self::Missions => "3 ◈ Mission",
            Self::AgentPersonas => "4 ≡ Reports",
            Self::LayoutAndSwarm => "5 ⊞ Layout",
            Self::Scenes => "6 ✦ Scenes",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Scenes => "Choose an example. The current display mode stays the same.",
            Self::CollabViews => {
                "Press b to switch between Kanban and Explore. Extra views focus on one team."
            }
            Self::Themes => {
                "Switch High-Contrast Light & Dark palettes (press [d] anytime for 1-key Light/Dark)"
            }
            Self::Missions => "Choose a project to inspect its active team.",
            Self::AgentPersonas => {
                "Choose a task report for the focused pane (press [a] to shuffle all)"
            }
            Self::LayoutAndSwarm => {
                "Choose a tiled view, resize this team, change speed or hide controls."
            }
        }
    }
}

/// Every user-triggered state transition in `imbusy` (from keyboard shortcuts, mouse clicks,
/// or the interactive In-App Switcher) maps to a single deterministic [`AppAction`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppAction {
    Quit,
    ToggleHelp,
    /// Closes the topmost modal (reverting uncommitted switcher live-preview), or unzooms / resets scroll.
    EscapeOrCancel,

    // --- Interactive In-App Studio Switcher ---
    OpenSwitcher(Option<SwitcherTab>),
    SwitcherSelectTab(SwitcherTab),
    SwitcherCycleTab {
        reverse: bool,
    },
    SwitcherMoveCursor(i32),
    /// The two mode buttons in the demo chooser are staged until Enter.
    ChooseDemoMode(crate::collab::DisplayMode),
    /// Commits the highlighted item in the Switcher (`close = true` on `Enter`/Click, `false` on `Space`).
    SwitcherCommit {
        close: bool,
    },
    /// Mouse click on row `item_idx` inside the Switcher list: selects & commits immediately.
    SwitcherClickRow(usize),

    // --- Collaboration UI Paradigm Switching ---
    SwitchMode,
    BoardFilter(crate::collab::board::BoardFilter),
    ToggleWorldFocus,
    SelectCollabView(usize),
    CycleCollabView {
        reverse: bool,
    },
    QuickToggleCollabView(usize),
    FocusProject(usize),
    CycleProject {
        reverse: bool,
    },
    ToggleTour,
    ToggleShowcase,
    NextCue,
    NextJunction,
    NextAttention,
    OpenInbox,
    InboxFilter(crate::collab::inbox::InboxFilter),
    InboxSelect(usize),
    TraceHandoff {
        upstream: bool,
    },
    FocusAssignment {
        project: usize,
        worker: usize,
    },
    SelectScene(usize),
    CycleScene {
        reverse: bool,
    },

    // --- Theme & Light/Dark Polarity Switching ---
    SelectTheme(usize),
    CycleTheme {
        reverse: bool,
    },
    /// Instant 1-key toggle between the user's preferred Dark theme and preferred Light theme (`d`).
    ToggleThemePolarity,
    ToggleLanguage,

    // --- Startup Mission Switching ---
    SelectMission(usize),
    CycleMission {
        reverse: bool,
    },

    // --- Task Report Selection ---
    SelectFocusedPersona(usize),
    CycleFocusedPersona {
        reverse: bool,
    },
    RandomizeAllPersonas,

    // --- Tiling Strategy & Swarm Scale Switching ---
    SelectLayout(usize),
    CycleLayout {
        reverse: bool,
    },
    SetAgentCount(usize),
    AddAgent,
    RemoveAgent,
    RerollAgents,

    // --- Pane Focus, Zoom & Transcript Scroll ---
    FocusPane(usize),
    CycleFocus {
        reverse: bool,
    },
    MoveFocusSpatial(NavDirection),
    ScrollPane {
        target: Option<usize>,
        delta_up: isize,
    },
    SnapPaneToLiveTail,
    ToggleZoom,
    InspectSample(usize),
    OpenLocal,
    Local(crate::local::Command),

    // --- Playback & Display Controls ---
    TogglePause,
    ToggleStealth,
    SetSpeed(f32),
    ScaleSpeed(f32),
}

/// Transient HUD toast notification confirming a recent hotkey or switcher change.
#[derive(Debug, Clone)]
pub struct SwitchToast {
    pub category: &'static str,
    pub value: String,
    pub remaining_ms: u32,
}

/// Frame-accurate spatial registry of agent pane geometries and interactive clickable UI regions.
///
/// Populated freshly on each `ui::render_app` pass and queried in reverse z-order on mouse events
/// so modal overlay controls automatically shadow underlying header/footer pills and panes.
#[derive(Debug, Clone, Default)]
pub struct UiHitMap {
    pub pane_rects: Vec<Rect>,
    regions: Vec<(Rect, AppAction)>,
}

impl UiHitMap {
    pub fn clear_for_frame(&mut self, worker_count: usize) {
        self.regions.clear();
        self.pane_rects.clear();
        self.pane_rects.resize(worker_count, Rect::default());
    }

    #[inline]
    pub fn register(&mut self, rect: Rect, action: AppAction) {
        if rect.width > 0 && rect.height > 0 {
            self.regions.push((rect, action));
        }
    }

    /// Tests `(col, row)` in reverse registration order (topmost overlay first).
    pub fn hit_test_action(&self, col: u16, row: u16) -> Option<AppAction> {
        self.regions
            .iter()
            .rev()
            .find(|(r, _)| contains_point(*r, col, row))
            .map(|(_, act)| *act)
    }

    pub fn hit_test_pane(&self, col: u16, row: u16) -> Option<usize> {
        self.pane_rects
            .iter()
            .position(|r| contains_point(*r, col, row))
    }
}

#[inline]
pub fn contains_point(r: Rect, x: u16, y: u16) -> bool {
    x >= r.x && x < r.x.saturating_add(r.width) && y >= r.y && y < r.y.saturating_add(r.height)
}
