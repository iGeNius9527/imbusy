//! Application Controller, Unidirectional [`AppAction`] Reducer & Event Loop.

mod atlas;
pub mod keymap;
mod setup;
pub mod switcher;
mod work;

use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    crossterm::event::{self, Event, KeyEvent, KeyEventKind, MouseEvent},
    layout::Rect,
};

use crate::{
    action::{AppAction, SwitchToast, SwitcherTab, UiHitMap},
    collab::{
        CollabSnapshot, CollabStageLayout, CollabView, DisplayMode,
        atlas::{AtlasSnapshot, lead},
        board::{Board, BoardFilter},
    },
    config::ResolvedConfig,
    layout::{BUILTIN_LAYOUTS, LayoutMode, NavDirection, navigate_spatial},
    sim::{FastRng, Simulation, atlas::Atlas},
    terminal::TuiTerminal,
    theme::{ALL_THEMES, ThemePalette, first_theme_of_polarity},
    ui::{
        self,
        context::{SwitcherModalView, UiFrameContext},
        views::{BUILTIN_COLLAB_VIEWS, collab_view_at},
    },
};

use self::{atlas::Camera, switcher::SwitcherSession};

const TOAST_DURATION_MS: u32 = 1_750;

/// Extensible handle indexing into [`BUILTIN_COLLAB_VIEWS`].
///
/// Provides named constants for the built-in paradigms (`Stories`, `Book`, `Observatory`, `Kanban`,
/// `Jira`, `Workflow`, `Dock`, `Minimal`, `World`) while automatically supporting any newly registered [`CollabView`] without enum edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollabViewHandle(pub usize);

#[allow(non_upper_case_globals)]
impl CollabViewHandle {
    pub const Stories: Self = Self(0);
    pub const Book: Self = Self(1);
    pub const Observatory: Self = Self(2);
    pub const Kanban: Self = Self(3);
    pub const Jira: Self = Self(4);
    pub const Workflow: Self = Self(5);
    pub const Dock: Self = Self(6);
    pub const Minimal: Self = Self(7);

    pub const World: Self = Self(8);

    pub const ALL: [Self; 9] = [
        Self::Stories,
        Self::Book,
        Self::Observatory,
        Self::Kanban,
        Self::Jira,
        Self::Workflow,
        Self::Dock,
        Self::Minimal,
        Self::World,
    ];

    fn display_mode(self) -> DisplayMode {
        if self == Self::Kanban {
            DisplayMode::Kanban
        } else {
            DisplayMode::Explore
        }
    }

    pub fn is_portfolio(self) -> bool {
        self.view().perspective() == crate::collab::CollabPerspective::Portfolio
    }

    #[inline]
    pub fn index(self) -> usize {
        self.0 % BUILTIN_COLLAB_VIEWS.len()
    }

    #[inline]
    pub fn from_index(idx: usize) -> Self {
        Self(idx % BUILTIN_COLLAB_VIEWS.len())
    }

    #[inline]
    pub fn view(self) -> &'static dyn CollabView {
        collab_view_at(self.0)
    }

    pub fn label(self) -> &'static str {
        self.view().short_label()
    }

    pub fn next(self) -> Self {
        Self((self.index() + 1) % BUILTIN_COLLAB_VIEWS.len())
    }

    pub fn prev(self) -> Self {
        let n = BUILTIN_COLLAB_VIEWS.len();
        Self((self.index() + n - 1) % n)
    }
}

/// Backward-compatible type aliases.
pub type SynergyMode = CollabViewHandle;
pub type CollabViewMode = CollabViewHandle;
pub type BoardVisibility = CollabViewHandle;

/// Primary interactive TUI controller and dirty-flag simulation driver.
pub struct App {
    pub lang: crate::content::Language,
    pub sim: Simulation,
    pub atlas: Option<Atlas>,
    preview_atlas: Option<Atlas>,
    camera: Camera,
    scene_seed: u64,
    scene_agents: Option<usize>,
    following: bool,
    pub min_agents: usize,
    pub max_agents: usize,
    pub layout_mode: LayoutMode,
    pub theme_idx: usize,
    pub synergy_mode: CollabViewHandle,
    pub world_only: bool,
    pub board_filter: BoardFilter,
    pub focused: usize,
    pub zoomed: bool,
    sample: usize,
    pub paused: bool,
    pub stealth: bool,
    pub show_help: bool,
    pub speed: f32,
    pub fps: u16,
    pub should_quit: bool,
    last_area: Option<Rect>,
    pub last_pane_rects: Vec<Rect>,
    pub hit_map: UiHitMap,

    /// Active interactive In-App Studio Switcher modal session (if open).
    pub switcher: Option<SwitcherSession>,
    pub setup: Option<crate::local::Setup>,
    pub inbox: Option<crate::collab::inbox::Inbox>,
    last_switcher_tab: SwitcherTab,

    /// Remembers the user's preferred Dark and Light themes for 1-key `d` polarity toggling.
    preferred_dark_theme_idx: usize,
    preferred_light_theme_idx: usize,

    /// Transient confirmation pill displayed in the footer ribbon after switching settings.
    pub toast: Option<SwitchToast>,

    dirty: bool,
}

impl App {
    pub fn from_config(cfg: ResolvedConfig) -> Self {
        let preset = cfg.scene_idx.map(|i| &crate::content::atlas::SCENES[i]);
        let initial_count = match cfg.exact_agents {
            None if cfg.use_scene_size => preset
                .or_else(|| {
                    crate::content::atlas::Scene::locate(&cfg.missions[cfg.mission_idx].id)
                        .map(|(s, _)| s)
                })
                .map_or(8, |s| s.agents),
            Some(n) => n,
            None => {
                let mut boot_rng = match cfg.seed {
                    Some(s) => FastRng::from_seed(s ^ 0xA5A5_5A5A_F0F0_0F0F),
                    None => FastRng::from_entropy().0,
                };
                boot_rng.range_inclusive(cfg.min_agents, cfg.max_agents)
            }
        };

        // Selecting a different starting project must not re-seed that team
        // or skip its warm-up. Build an explicit demo in its canonical order.
        let selected = cfg.mission_idx;
        let synergy_mode = CollabViewHandle::from_index(cfg.view_idx);
        let following = matches!(
            synergy_mode,
            CollabViewHandle::World | CollabViewHandle::Kanban | CollabViewHandle::Stories
        );
        let opening = preset
            .filter(|_| following)
            .and_then(|s| cfg.missions.iter().position(|m| m.id == s.projects[0]))
            .unwrap_or(selected);
        let mut sim = Simulation::new(
            cfg.seed,
            initial_count,
            cfg.missions,
            opening,
            cfg.allowed_personas,
        );

        let theme_idx = cfg.theme_idx % ALL_THEMES.len();
        let initial_is_light = ALL_THEMES[theme_idx].is_light;
        let preferred_light_theme_idx = if initial_is_light {
            theme_idx
        } else {
            first_theme_of_polarity(true)
        };
        let preferred_dark_theme_idx = if !initial_is_light {
            theme_idx
        } else {
            first_theme_of_polarity(false)
        };

        let custom = crate::content::atlas::Scene::locate(&sim.current_mission().id).is_none();
        let mut atlas =
            (synergy_mode.is_portfolio() || ((preset.is_some() || custom) && following)).then(
                || preset.map_or_else(|| Atlas::new(&sim), |scene| Atlas::for_scene(&sim, scene)),
            );
        let scene_seed = sim.seed;
        if let Some(a) = &mut atlas
            && opening != selected
        {
            let slot = a
                .scene
                .projects
                .iter()
                .position(|&id| id == sim.missions[selected].id)
                .expect("validated project in scene");
            a.focus(&mut sim, slot);
        }
        let focused = if following { lead(&sim) } else { 0 };
        let mut app = Self {
            lang: cfg.lang,
            scene_seed,
            scene_agents: (!cfg.use_scene_size && sim.current_mission().local.is_none())
                .then_some(initial_count),
            sim,
            atlas,
            preview_atlas: None,
            camera: if following && cfg.showcase {
                Camera::Showcase(0)
            } else if following && cfg.tour {
                Camera::Tour(0)
            } else {
                Camera::Manual
            },
            following,
            min_agents: cfg.min_agents,
            max_agents: cfg.max_agents,
            layout_mode: cfg.layout,
            theme_idx,
            synergy_mode,
            world_only: false,
            board_filter: BoardFilter::All,
            focused,
            zoomed: false,
            sample: usize::MAX,
            paused: false,
            stealth: cfg.stealth,
            show_help: false,
            speed: cfg.speed,
            fps: cfg.fps,
            should_quit: false,
            last_area: None,
            last_pane_rects: Vec::new(),
            hit_map: UiHitMap::default(),
            switcher: None,
            setup: None,
            inbox: None,
            last_switcher_tab: SwitcherTab::CollabViews,
            preferred_dark_theme_idx,
            preferred_light_theme_idx,
            toast: None,
            dirty: true,
        };
        if cfg.setup {
            app.open_local();
        }
        if let Some(cue) = cfg.cue {
            app.seek_cue(Some(cue));
            // The bookmark belongs to the whole scene, including a team view.
            app.synergy_mode = synergy_mode;
            app.toast = None;
        }
        app
    }

    #[inline]
    pub fn theme(&self) -> &'static ThemePalette {
        &ALL_THEMES[self.theme_idx % ALL_THEMES.len()]
    }

    /// Renders a single frame by capturing `CollabSnapshot` once and delegating to `ui::render_workspace`.
    pub fn render_frame(&mut self, frame: &mut Frame) {
        let focused = self.focused.min(self.sim.workers.len().saturating_sub(1));
        let theme = self.theme();
        if let Some(editor) = &self.setup {
            self.hit_map.clear_for_frame(self.sim.workers.len());
            ui::team::setup::draw(frame, theme, self.lang, editor, &mut self.hit_map);
            self.last_area = Some(frame.area());
            self.last_pane_rects.clone_from(&self.hit_map.pane_rects);
            return;
        }
        let mut snapshot = CollabSnapshot::capture(&self.sim, focused);
        snapshot.lang = self.lang;
        if self.on_map() {
            // Previewing a board must not introduce a merge barrier when the
            // user cancels the switcher and goes back to a standalone project.
            let atlas = self.atlas.as_ref().unwrap_or_else(|| {
                self.preview_atlas
                    .get_or_insert_with(|| Atlas::new(&self.sim))
            });
            snapshot.waiting_for_partner = atlas.waiting_for(atlas.active(), &self.sim).is_some();
            snapshot.atlas = Some(AtlasSnapshot::capture(atlas, &self.sim));
        } else if let Some(atlas) = &self.atlas {
            if let Some(link) = atlas.waiting_for(atlas.active(), &self.sim) {
                let from = atlas.teams(&self.sim)[link.from].current_mission();
                snapshot.headline = format!("Merge waiting for {} from {}", link.file, from.id);
                snapshot.waiting_for_partner = true;
            }
            // Other boards retain the exact same cross-project context.
            snapshot.atlas = Some(AtlasSnapshot::capture(atlas, &self.sim));
        }
        let collab_view = self.synergy_mode.view();

        let (focused_slot_id, focused_role_handle) = self
            .sim
            .workers
            .get(focused)
            .map_or((1, "@arch"), |w| (w.slot_id, w.role.handle));

        let switcher_view = self.switcher.as_ref().map(|sw| SwitcherModalView {
            active_tab: sw.active_tab,
            cursor: sw.cursor,
            committed_view_idx: sw.committed_view_idx,
            committed_theme_idx: sw.committed_theme_idx,
            committed_mission_idx: sw.committed_mission_idx,
            committed_scene_idx: sw.committed_scene_idx,
            demo_mode: sw.demo_mode,
            committed_persona_idx: sw.committed_persona_idx,
            committed_layout_idx: sw.committed_layout_idx,
            focused_slot_id,
            focused_role_handle,
        });

        let ctx = UiFrameContext {
            snapshot: &snapshot,
            workers: &self.sim.workers,
            missions: &self.sim.missions,
            mission_idx: self.sim.mission_idx,
            collab_view,
            view_idx: self.synergy_mode.index(),
            scene_agents: self.scene_agents,
            world_only: self.world_only,
            board_filter: self.board_filter,
            layout: self.layout_mode,
            layout_seed: self.sim.layout_seed,
            theme,
            theme_idx: self.theme_idx % ALL_THEMES.len(),
            focused,
            zoomed: self.zoomed,
            sample: self.sample,
            paused: self.paused,
            touring: matches!(self.camera, Camera::Tour(_)),
            showcasing: matches!(self.camera, Camera::Showcase(_)),
            following: self.following,
            stealth: self.stealth,
            speed: self.speed,
            show_help: self.show_help,
            switcher: switcher_view,
            inbox: self.inbox.as_ref(),
            toast: self.toast.as_ref(),
        };

        ui::render_workspace(frame, &ctx, &mut self.hit_map);
        self.last_area = Some(frame.area());
        self.last_pane_rects.clone_from(&self.hit_map.pane_rects);
    }

    /// Runs the low-CPU event & dirty-flag rendering loop until the user exits.
    pub fn run(&mut self, terminal: &mut TuiTerminal) -> io::Result<()> {
        let frame_interval = Duration::from_millis((1000 / u64::from(self.fps.max(4))).max(16));
        let mut last_tick = Instant::now();

        while !self.should_quit {
            if self.dirty {
                terminal.draw(|frame| self.render_frame(frame))?;
                self.dirty = false;
            }

            let elapsed = last_tick.elapsed();
            let timeout = if self.clock_stopped() && self.toast.is_none() {
                Duration::from_millis(250)
            } else {
                frame_interval.saturating_sub(elapsed)
            };

            if event::poll(timeout)? {
                loop {
                    self.handle_event(event::read()?);
                    if self.should_quit || !event::poll(Duration::ZERO)? {
                        break;
                    }
                }
            }

            let now = Instant::now();
            let dt = now.duration_since(last_tick);
            if dt >= frame_interval || (!self.paused && dt >= Duration::from_millis(20)) {
                last_tick = now;
                let raw_dt_ms = (dt.as_millis() as u32).min(500);
                if self.tick_toast(raw_dt_ms) {
                    self.dirty = true;
                }
                if !self.paused {
                    let scaled_ms = ((dt.as_millis() as f32) * self.speed).round() as u32;
                    if scaled_ms > 0 && self.advance(scaled_ms.min(500)) {
                        self.dirty = true;
                    }
                }
            }
        }

        Ok(())
    }

    /// Renders a single headless frame into an SVG document (`--dump-svg`).
    pub fn render_svg_snapshot(&mut self, width: u16, height: u16) -> String {
        let backend = TestBackend::new(width.max(40), height.max(14));
        let mut terminal = Terminal::new(backend).expect("infallible TestBackend");
        terminal
            .draw(|frame| self.render_frame(frame))
            .expect("infallible TestBackend draw");
        let mission = self.sim.current_mission();
        let title = if self.setup.is_some() {
            self.lang
                .pick("imbusy DEMO  ·  My work", "imbusy DEMO  ·  我的工作")
                .to_string()
        } else if self.on_map() {
            format!(
                "imbusy DEMO  ·  {}  ·  {}  /  {}",
                if self.world_only {
                    self.lang.pick("World Tree", "世界树")
                } else {
                    self.lang
                        .pick("Explore · World Tree + Story Tree", "探索 · 世界树与故事树")
                },
                self.current_demo().map_or_else(
                    || self.lang.company(&mission.company),
                    |_| self.lang.title(self.current_scene())
                ),
                self.lang.project(mission)
            )
        } else {
            let board = match self.synergy_mode {
                _ if self.zoomed => self.lang.pick("Work report", "任务详情"),
                CollabViewHandle::Kanban => self.lang.pick("Kanban", "任务看板"),
                CollabViewHandle::Stories => self.lang.pick("Story Tree", "故事树"),
                _ => self.synergy_mode.label(),
            };
            let mut title = format!(
                "imbusy DEMO  ·  {}  /  {}  ·  {}",
                self.lang.company(&mission.company),
                self.lang.project(mission),
                board
            );
            if self.zoomed
                && self.stealth
                && let Some(worker) = self.sim.workers.get(self.focused)
            {
                title.push_str(&format!("  ·  {}", worker.persona().id));
            }
            title
        };
        ui::svg_export::buffer_to_svg(terminal.backend().buffer(), self.theme(), &title)
    }

    pub fn handle_event(&mut self, ev: Event) {
        match ev {
            Event::Key(key) if key.kind == KeyEventKind::Press => self.handle_key(key),
            Event::Mouse(mouse) => self.handle_mouse(mouse),
            Event::Paste(text) => self.paste(&text),
            Event::Resize(_, _) => self.dirty = true,
            _ => {}
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        if self.setup.is_some() {
            self.setup_key(key);
            return;
        }
        if self.inbox.is_some() {
            self.inbox_key(key);
            return;
        }
        let sw_tab = self.switcher.as_ref().map(|s| s.active_tab);
        if sw_tab.is_none()
            && !self.show_help
            && self.zoomed
            && let Some(ledger) = self.atlas.as_ref().and_then(|a| a.ledger.as_ref())
        {
            use event::KeyCode;
            let end = ledger.history().len() - 1;
            let at = self.sample.min(end);
            let index = match key.code {
                KeyCode::Left => Some(at.saturating_sub(1)),
                KeyCode::Right => Some((at + 1).min(end)),
                KeyCode::Home => Some(0),
                KeyCode::End => Some(end),
                _ => None,
            };
            if let Some(idx) = index {
                self.dispatch(AppAction::InspectSample(idx));
                return;
            }
        }
        if sw_tab.is_none() && !self.show_help && !self.zoomed {
            use event::KeyCode;
            match key.code {
                KeyCode::Char('f') if self.synergy_mode == CollabViewHandle::Kanban => {
                    self.dispatch(AppAction::BoardFilter(self.board_filter.next()));
                    return;
                }
                // In Explore, open the same card with all filters visible.
                // Applying a filter here might hide the selected task.
                KeyCode::Char('f')
                    if matches!(
                        self.synergy_mode,
                        CollabViewHandle::World | CollabViewHandle::Stories
                    ) =>
                {
                    self.dispatch(AppAction::SelectCollabView(
                        CollabViewHandle::Kanban.index(),
                    ));
                    return;
                }
                // Columns own the horizontal arrows on the board. Both main
                // views can page through projects without opening a report.
                KeyCode::PageUp | KeyCode::PageDown
                    if matches!(
                        self.synergy_mode,
                        CollabViewHandle::Kanban | CollabViewHandle::World
                    ) && self
                        .atlas
                        .as_ref()
                        .is_some_and(|a| a.scene.projects.len() > 1) =>
                {
                    self.dispatch(AppAction::CycleProject {
                        reverse: key.code == KeyCode::PageUp,
                    });
                    return;
                }
                _ => {}
            }
        }
        if let Some(action) = keymap::map_key_event(key, self.show_help, sw_tab) {
            // The World Tree uses digits as project shortcuts.
            // A zoomed report keeps its usual worker shortcuts.
            if self.synergy_mode == CollabViewHandle::World
                && self.on_map()
                && let AppAction::FocusPane(slot) = action
            {
                if self
                    .atlas
                    .as_ref()
                    .is_some_and(|a| slot < a.scene.projects.len())
                {
                    self.dispatch(AppAction::FocusProject(slot));
                }
                return;
            }
            self.dispatch(action);
        }
    }

    pub fn handle_mouse(&mut self, mouse: MouseEvent) {
        if self.setup.is_some() {
            self.setup_mouse(mouse);
            return;
        }
        if self.inbox.is_some() {
            self.inbox_mouse(mouse);
            return;
        }
        if let Some(action) = keymap::map_mouse_event(
            mouse,
            &self.hit_map,
            self.show_help,
            self.switcher.is_some(),
        ) {
            self.dispatch(action);
        }
    }

    /// Central deterministic state reducer for all keyboard, mouse, and Switcher commands.
    pub fn dispatch(&mut self, action: AppAction) {
        self.dirty = true;
        let resize = matches!(
            action,
            AppAction::AddAgent
                | AppAction::RemoveAgent
                | AppAction::SetAgentCount(_)
                | AppAction::RerollAgents
        );
        let current_size = self.sim.workers.len();
        if let Some(plan) = &self.sim.current_mission().local
            && ((resize && !plan.checklist.is_empty())
                || matches!(action, AppAction::ToggleTour | AppAction::ToggleShowcase))
        {
            return;
        }
        if self.follows_work()
            && matches!(
                action,
                AppAction::FocusPane(_)
                    | AppAction::MoveFocusSpatial(_)
                    | AppAction::CycleFocus { .. }
                    | AppAction::ScrollPane { .. }
                    | AppAction::AddAgent
                    | AppAction::RemoveAgent
                    | AppAction::RerollAgents
                    | AppAction::SetAgentCount(_)
                    | AppAction::ToggleZoom
                    | AppAction::SelectFocusedPersona(_)
                    | AppAction::CycleFocusedPersona { .. }
            )
        {
            self.camera = Camera::Manual;
            self.following = false;
        }

        match action {
            AppAction::Quit => self.should_quit = true,
            AppAction::OpenLocal => self.open_local(),
            AppAction::Local(cmd) => self.local_command(cmd),
            AppAction::ToggleHelp => {
                if self.switcher.is_some() {
                    self.cancel_switcher_preview();
                }
                self.show_help = !self.show_help;
            }
            AppAction::EscapeOrCancel => {
                if self.setup.is_some() {
                    self.local_command(crate::local::Command::Cancel);
                } else if self.inbox.is_some() {
                    self.inbox = None;
                } else if self.switcher.is_some() {
                    self.cancel_switcher_preview();
                } else if self.show_help {
                    self.show_help = false;
                } else if self.zoomed {
                    self.zoomed = false;
                } else if self.board_filter != BoardFilter::All {
                    self.board_filter = BoardFilter::All;
                } else if self.world_only {
                    self.world_only = false;
                } else if let Some(w) = self.sim.workers.get_mut(self.focused) {
                    w.scroll_up = 0;
                }
            }

            // --- Interactive Studio Switcher ---
            AppAction::OpenSwitcher(maybe_tab) => {
                self.show_help = false;
                if let Some(tab) = maybe_tab {
                    self.last_switcher_tab = tab;
                }
                let tab = self.last_switcher_tab;
                if self.switcher.is_some() {
                    self.revert_to_switcher_committed();
                    if let Some(sw) = &mut self.switcher {
                        sw.switch_tab(tab);
                    }
                    self.apply_switcher_live_preview();
                } else {
                    self.switcher = Some(SwitcherSession::open(tab, self));
                }
            }
            AppAction::SwitcherSelectTab(tab) => {
                self.last_switcher_tab = tab;
                self.revert_to_switcher_committed();
                if let Some(sw) = &mut self.switcher {
                    sw.switch_tab(tab);
                }
                self.apply_switcher_live_preview();
            }
            AppAction::SwitcherCycleTab { reverse } => {
                if let Some(cur_tab) = self.switcher.as_ref().map(|s| s.active_tab) {
                    let next_tab = cur_tab.next(reverse);
                    self.dispatch(AppAction::SwitcherSelectTab(next_tab));
                }
            }
            AppAction::SwitcherMoveCursor(delta) => {
                let mission_cnt = self.sim.missions.len();
                if let Some(sw) = &mut self.switcher {
                    sw.move_cursor(delta, mission_cnt);
                }
                self.apply_switcher_live_preview();
            }
            AppAction::ChooseDemoMode(mode) => {
                if let Some(sw) = &mut self.switcher
                    && sw.active_tab == SwitcherTab::Scenes
                {
                    sw.demo_mode = mode;
                }
            }
            AppAction::SwitcherClickRow(row_idx) => {
                if let Some(sw) = &mut self.switcher {
                    sw.cursor = row_idx;
                }
                self.apply_switcher_live_preview();
                self.commit_switcher_selection(true);
            }
            AppAction::SwitcherCommit { close } => {
                self.commit_switcher_selection(close);
            }

            // --- Collaboration UI Paradigm ---
            AppAction::BoardFilter(filter) => {
                self.board_filter = filter;
                self.camera = Camera::Manual;
                self.following = false;
                self.ensure_visible_card();
            }
            AppAction::SwitchMode => {
                if let Some(sw) = &mut self.switcher
                    && sw.active_tab == SwitcherTab::Scenes
                {
                    sw.demo_mode = match sw.demo_mode {
                        DisplayMode::Explore => DisplayMode::Kanban,
                        DisplayMode::Kanban => DisplayMode::Explore,
                    };
                    return;
                }
                let next = if self.synergy_mode == CollabViewHandle::Kanban {
                    CollabViewHandle::World
                } else {
                    CollabViewHandle::Kanban
                };
                self.select_board(next);
            }
            AppAction::ToggleWorldFocus => {
                let expand = !self.on_map() || !self.world_only;
                self.select_board(CollabViewHandle::World);
                self.world_only = expand;
            }
            AppAction::SelectCollabView(idx) => {
                self.select_board(CollabViewHandle::from_index(idx))
            }
            AppAction::CycleCollabView { reverse } => {
                self.select_board(if reverse {
                    self.synergy_mode.prev()
                } else {
                    self.synergy_mode.next()
                });
            }
            AppAction::QuickToggleCollabView(target_idx) => {
                let target = CollabViewHandle::from_index(target_idx);
                self.select_board(
                    if self.synergy_mode == target
                        && !self.zoomed
                        && !matches!(
                            target,
                            CollabViewHandle::Kanban
                                | CollabViewHandle::World
                                | CollabViewHandle::Stories
                        )
                    {
                        CollabViewHandle::Stories
                    } else {
                        target
                    },
                );
            }
            AppAction::CycleProject { reverse } => {
                self.camera = Camera::Manual;
                self.next_project(reverse);
            }
            AppAction::FocusProject(slot) => {
                self.camera = Camera::Manual;
                self.select_project(slot);
            }
            AppAction::ToggleTour => self.toggle_camera(false),
            AppAction::ToggleShowcase => self.toggle_camera(true),
            AppAction::NextCue => self.seek_cue(None),
            AppAction::NextJunction => self.seek_event(None, true),
            AppAction::NextAttention => self.next_attention(),
            AppAction::OpenInbox => {
                self.inbox = Some(crate::collab::inbox::Inbox::localized(
                    &self.sim,
                    self.atlas.as_ref(),
                    self.lang,
                ));
            }
            AppAction::InboxFilter(mode) => {
                if let Some(list) = &mut self.inbox {
                    list.set_mode(mode);
                }
            }
            AppAction::InboxSelect(i) => {
                if let Some(e) = self.inbox.as_ref().and_then(|list| list.entry(i)) {
                    let (project, worker) = (e.project, e.worker);
                    self.inbox = None;
                    self.pin_assignment(project, worker);
                }
            }
            AppAction::TraceHandoff { upstream } => self.trace(upstream),
            AppAction::FocusAssignment { project, worker } => self.pin_assignment(project, worker),
            AppAction::SelectScene(idx) => self.open_scene(idx, false),
            AppAction::CycleScene { reverse } => self.cycle_scene(reverse, false),

            // --- Theme & Instant Light/Dark Polarity Toggle ---
            AppAction::SelectTheme(idx) => {
                self.apply_theme_index(idx);
                let pal = self.theme();
                let pol = if pal.is_light {
                    "☀ Light"
                } else {
                    "☾ Dark"
                };
                self.set_toast("THEME", format!("{} [{pol}]", pal.name));
            }
            AppAction::CycleTheme { reverse } => {
                let n = ALL_THEMES.len();
                let cur = self.theme_idx % n;
                let next = if reverse {
                    (cur + n - 1) % n
                } else {
                    (cur + 1) % n
                };
                self.dispatch(AppAction::SelectTheme(next));
            }
            AppAction::ToggleLanguage => {
                self.lang = self.lang.toggle();
                self.toast = None;
            }
            AppAction::ToggleThemePolarity => {
                let target_idx = if self.theme().is_light {
                    self.preferred_dark_theme_idx
                } else {
                    self.preferred_light_theme_idx
                };
                self.apply_theme_index(target_idx);
                if let Some(sw) = &mut self.switcher {
                    sw.committed_theme_idx = self.theme_idx;
                    if sw.active_tab == SwitcherTab::Themes {
                        sw.cursor = self.theme_idx;
                    }
                }
                let pal = self.theme();
                let pol = if pal.is_light {
                    "☀ Light"
                } else {
                    "☾ Dark"
                };
                self.set_toast("POLARITY", format!("{} [{pol}]", pal.name));
            }

            // --- Startup Mission ---
            AppAction::SelectMission(idx) => self.select_mission(idx),
            AppAction::CycleMission { reverse } => {
                let offset = if reverse {
                    self.sim.missions.len() - 1
                } else {
                    1
                };
                self.select_mission(self.sim.mission_idx + offset);
            }

            // --- Task Report ---
            AppAction::SelectFocusedPersona(p_idx) => {
                if let Some(w) = self.sim.workers.get_mut(self.focused) {
                    w.set_persona(p_idx);
                    let slot = w.slot_id;
                    let name = w.persona().display_name;
                    self.set_toast("REPORT", format!("Pane #{slot:02} → {name}"));
                }
            }
            AppAction::CycleFocusedPersona { reverse } => {
                if let Some(w) = self.sim.workers.get_mut(self.focused) {
                    w.cycle_persona_dir(reverse);
                    let slot = w.slot_id;
                    let name = w.persona().display_name;
                    self.set_toast("REPORT", format!("Pane #{slot:02} → {name}"));
                }
            }
            AppAction::RandomizeAllPersonas => {
                self.sim.randomize_all_personas();
                if let Some(sw) = &mut self.switcher
                    && let Some(w) = self.sim.workers.get(sw.target_worker_idx)
                {
                    sw.committed_persona_idx = w.persona_idx;
                    if sw.active_tab == SwitcherTab::AgentPersonas {
                        sw.cursor = w.persona_idx;
                    }
                }
                self.set_toast(
                    "REPORTS",
                    format!("Shuffled all {} task reports", self.sim.workers.len()),
                );
            }

            // --- Tiling Strategy & Swarm Size ---
            AppAction::SelectLayout(idx) => {
                self.layout_mode = LayoutMode::from_index(idx);
                self.zoomed = false;
                if self.tiles_hidden() {
                    self.select_board(CollabViewHandle::Minimal);
                }
                self.set_toast("TILING", self.layout_mode.label().to_string());
            }
            AppAction::CycleLayout { reverse } => {
                let next = if reverse {
                    self.layout_mode.prev()
                } else {
                    self.layout_mode.next()
                };
                self.dispatch(AppAction::SelectLayout(next.index()));
            }
            AppAction::SetAgentCount(count) => {
                self.zoomed = false;
                self.sim.set_team_size(count);
                self.focused = self.focused.min(self.sim.workers.len().saturating_sub(1));
                self.set_toast(
                    "SWARM",
                    format!("{} active coding agents", self.sim.workers.len()),
                );
            }
            AppAction::AddAgent => {
                if self.sim.add_agent() {
                    self.focused = self.sim.workers.len() - 1;
                    self.zoomed = false;
                    self.set_toast(
                        "SWARM",
                        format!(
                            "Spawned Pane #{:02} ({} agents)",
                            self.focused + 1,
                            self.sim.workers.len()
                        ),
                    );
                }
            }
            AppAction::RemoveAgent => {
                if self.sim.remove_agent() {
                    self.focused = self.focused.min(self.sim.workers.len().saturating_sub(1));
                    self.set_toast(
                        "SWARM",
                        format!("{} active coding agents", self.sim.workers.len()),
                    );
                }
            }
            AppAction::RerollAgents => {
                self.reroll_agents();
                self.set_toast(
                    "REROLL",
                    format!("Fresh {} agent workspace", self.sim.workers.len()),
                );
            }

            // --- Focus, Zoom & Scroll ---
            AppAction::FocusPane(target) => {
                if target < self.sim.workers.len() {
                    self.focused = target;
                    if self.filtering() && !self.board().contains(target) {
                        self.board_filter = BoardFilter::All;
                    }
                }
            }
            AppAction::CycleFocus { reverse } if self.filtering() => {
                self.focused = self.board().cycle(self.focused, reverse);
            }
            AppAction::CycleFocus { reverse } => {
                let n = self.sim.workers.len();
                if n > 0 {
                    self.focused = if reverse {
                        (self.focused + n - 1) % n
                    } else {
                        (self.focused + 1) % n
                    };
                }
            }
            AppAction::MoveFocusSpatial(dir) if self.on_map() => {
                self.camera = Camera::Manual;
                match dir {
                    NavDirection::Left | NavDirection::Right => {
                        self.next_project(dir == NavDirection::Left)
                    }
                    NavDirection::Up | NavDirection::Down => self.dispatch(AppAction::CycleFocus {
                        reverse: dir == NavDirection::Up,
                    }),
                }
            }
            AppAction::MoveFocusSpatial(dir) => {
                self.following = false;
                self.move_focus(dir);
            }
            AppAction::ScrollPane { delta_up, .. }
                if !self.zoomed && self.synergy_mode == CollabViewHandle::Kanban =>
            {
                self.move_focus(if delta_up > 0 {
                    NavDirection::Up
                } else {
                    NavDirection::Down
                });
            }
            AppAction::ScrollPane { target, delta_up } => {
                let idx = target.unwrap_or(self.focused);
                if let Some(w) = self.sim.workers.get_mut(idx) {
                    w.scroll_by(delta_up);
                }
            }
            AppAction::SnapPaneToLiveTail => {
                self.board_filter = BoardFilter::All;
                if let Some(w) = self.sim.workers.get_mut(self.focused) {
                    w.scroll_up = 0;
                }
                if self.follows_work() {
                    self.following = true;
                    self.focused = self.live_lead();
                    self.sim.workers[self.focused].scroll_up = 0;
                }
            }
            AppAction::ToggleZoom if self.filtering() && self.board().first().is_none() => {}
            AppAction::ToggleZoom => {
                self.sample = usize::MAX;
                self.zoomed = !self.zoomed;
            }
            AppAction::InspectSample(index) => self.sample = index,

            // --- Playback & Stealth ---
            AppAction::TogglePause => self.paused = !self.paused,
            AppAction::ToggleStealth => {
                self.stealth = !self.stealth;
                if !self.stealth {
                    self.set_toast("STEALTH", "OFF (controls visible)".into());
                } else {
                    self.toast = None;
                }
            }
            AppAction::SetSpeed(s) => {
                self.speed = s.clamp(0.25, 4.0);
                self.set_toast("SPEED", format!("{:.2}x stream cadence", self.speed));
            }
            AppAction::ScaleSpeed(factor) => {
                self.speed = (self.speed * factor).clamp(0.25, 4.0);
                self.set_toast("SPEED", format!("{:.2}x stream cadence", self.speed));
            }
        }
        if resize
            && self.sim.current_mission().local.is_some()
            && (current_size != self.sim.workers.len() || matches!(action, AppAction::RerollAgents))
        {
            self.atlas = Some(Atlas::new(&self.sim));
            self.zoomed = false;
            self.toast = None;
        }
        // A resized team or a report closed on another owner can leave
        // the current filter without a visible selection.
        if matches!(
            action,
            AppAction::ToggleZoom
                | AppAction::EscapeOrCancel
                | AppAction::SetAgentCount(_)
                | AppAction::RemoveAgent
                | AppAction::AddAgent
                | AppAction::RerollAgents
        ) {
            self.ensure_visible_card();
        }
    }

    pub fn reroll_agents(&mut self) {
        let cur = self.sim.workers.len();
        let mut next = self
            .sim
            .rng
            .range_inclusive(self.min_agents, self.max_agents);
        if self.max_agents > self.min_agents && next == cur {
            next = if cur < self.max_agents {
                cur + 1
            } else {
                self.min_agents
            };
        }
        self.zoomed = false;
        self.sim.respawn_team(next);
        self.focused = 0;
        self.dirty = true;
    }

    fn apply_theme_index(&mut self, idx: usize) {
        let resolved = idx % ALL_THEMES.len();
        self.theme_idx = resolved;
        if ALL_THEMES[resolved].is_light {
            self.preferred_light_theme_idx = resolved;
        } else {
            self.preferred_dark_theme_idx = resolved;
        }
    }

    fn set_toast(&mut self, category: &'static str, value: String) {
        if self.stealth {
            return;
        }
        self.toast = Some(SwitchToast {
            category,
            value,
            remaining_ms: TOAST_DURATION_MS,
        });
    }

    fn tick_toast(&mut self, dt_ms: u32) -> bool {
        let Some(t) = &mut self.toast else {
            return false;
        };
        if dt_ms >= t.remaining_ms {
            self.toast = None;
            true
        } else {
            t.remaining_ms -= dt_ms;
            false
        }
    }

    /// Applies zero-latency non-destructive live preview for the highlighted Switcher item.
    fn apply_switcher_live_preview(&mut self) {
        let Some(sw) = &self.switcher else {
            return;
        };
        match sw.active_tab {
            SwitcherTab::CollabViews => {
                self.zoomed = false;
                self.synergy_mode = self.supported_board(CollabViewHandle::from_index(sw.cursor));
            }
            SwitcherTab::Themes => {
                self.theme_idx = sw.cursor % ALL_THEMES.len();
            }
            SwitcherTab::Missions | SwitcherTab::Scenes => {
                // Browsing must leave the running teams untouched.
            }
            SwitcherTab::AgentPersonas => {
                if let Some(w) = self.sim.workers.get_mut(sw.target_worker_idx) {
                    w.persona_idx = sw.cursor % crate::agents::ALL_PERSONAS.len();
                }
            }
            SwitcherTab::LayoutAndSwarm => {
                self.synergy_mode = CollabViewHandle::from_index(sw.committed_view_idx);
                if sw.cursor < BUILTIN_LAYOUTS.len() {
                    self.zoomed = false;
                    if self.tiles_hidden() {
                        self.synergy_mode = self.supported_board(CollabViewHandle::Minimal);
                    }
                    self.layout_mode = LayoutMode::from_index(sw.cursor);
                } else {
                    self.layout_mode = LayoutMode::from_index(sw.committed_layout_idx);
                }
            }
        }
    }

    /// Reverts any uncommitted live preview back to the session's committed baseline.
    fn revert_to_switcher_committed(&mut self) {
        self.preview_atlas = None;
        let Some(sw) = &self.switcher else {
            return;
        };
        self.synergy_mode = CollabViewHandle::from_index(sw.committed_view_idx);
        self.theme_idx = sw.committed_theme_idx % ALL_THEMES.len();
        self.layout_mode = LayoutMode::from_index(sw.committed_layout_idx);
        if let Some(w) = self.sim.workers.get_mut(sw.target_worker_idx) {
            w.persona_idx = sw.committed_persona_idx % crate::agents::ALL_PERSONAS.len();
        }
    }

    fn cancel_switcher_preview(&mut self) {
        self.revert_to_switcher_committed();
        self.switcher = None;
    }

    fn commit_switcher_selection(&mut self, close: bool) {
        let Some(sw) = self.switcher.clone() else {
            return;
        };

        match sw.active_tab {
            SwitcherTab::CollabViews => {
                self.dispatch(AppAction::SelectCollabView(sw.cursor));
                if let Some(s) = &mut self.switcher {
                    s.committed_view_idx = self.synergy_mode.index();
                }
            }
            SwitcherTab::Themes => {
                self.dispatch(AppAction::SelectTheme(sw.cursor));
                if let Some(s) = &mut self.switcher {
                    s.committed_theme_idx = self.theme_idx;
                }
            }
            SwitcherTab::Missions | SwitcherTab::Scenes => {
                if sw.active_tab == SwitcherTab::Scenes {
                    // Choosing a new lens on the current demo keeps the running
                    // cast, its clock, and the viewer's pinned assignment.
                    if self.atlas.is_none() || self.current_demo() != Some(sw.cursor) {
                        self.open_scene(sw.cursor, false);
                    }
                    self.select_board(match sw.demo_mode {
                        DisplayMode::Kanban => CollabViewHandle::Kanban,
                        DisplayMode::Explore => CollabViewHandle::World,
                    });
                } else {
                    self.dispatch(AppAction::SelectMission(sw.cursor));
                }
                let scene = self.current_demo();
                if let Some(s) = &mut self.switcher {
                    s.committed_view_idx = self.synergy_mode.index();
                    s.committed_scene_idx = scene;
                    s.committed_mission_idx = self.sim.mission_idx;
                    s.target_worker_idx =
                        self.focused.min(self.sim.workers.len().saturating_sub(1));
                    s.committed_persona_idx = self
                        .sim
                        .workers
                        .get(s.target_worker_idx)
                        .map_or(0, |w| w.persona_idx);
                }
            }
            SwitcherTab::AgentPersonas => {
                self.focused = sw
                    .target_worker_idx
                    .min(self.sim.workers.len().saturating_sub(1));
                self.dispatch(AppAction::SelectFocusedPersona(sw.cursor));
                if let Some(s) = &mut self.switcher {
                    s.committed_persona_idx = sw.cursor % crate::agents::ALL_PERSONAS.len();
                }
            }
            SwitcherTab::LayoutAndSwarm => {
                let n_layouts = BUILTIN_LAYOUTS.len();
                if sw.cursor < n_layouts {
                    self.synergy_mode = CollabViewHandle::from_index(sw.committed_view_idx);
                    self.dispatch(AppAction::SelectLayout(sw.cursor));
                    if let Some(s) = &mut self.switcher {
                        s.committed_view_idx = self.synergy_mode.index();
                        s.committed_layout_idx = self.layout_mode.index();
                    }
                } else {
                    match sw.cursor - n_layouts {
                        0 => self.dispatch(AppAction::RerollAgents),
                        1 => self.dispatch(AppAction::SetAgentCount(4)),
                        2 => self.dispatch(AppAction::SetAgentCount(8)),
                        3 => self.dispatch(AppAction::SetAgentCount(14)),
                        4 => self.dispatch(AppAction::SetAgentCount(20)),
                        5 => {
                            let next_s = if self.speed < 0.75 {
                                1.0
                            } else if self.speed < 1.35 {
                                1.75
                            } else if self.speed < 2.4 {
                                3.0
                            } else {
                                0.5
                            };
                            self.dispatch(AppAction::SetSpeed(next_s));
                        }
                        _ => self.dispatch(AppAction::ToggleStealth),
                    }
                    if let Some(s) = &mut self.switcher {
                        s.target_worker_idx =
                            self.focused.min(self.sim.workers.len().saturating_sub(1));
                        s.committed_persona_idx = self
                            .sim
                            .workers
                            .get(s.target_worker_idx)
                            .map_or(0, |w| w.persona_idx);
                    }
                }
            }
        }

        if close {
            self.switcher = None;
        }
    }

    fn tiles_hidden(&self) -> bool {
        if self.synergy_mode != CollabViewHandle::Stories {
            return self.on_map() || self.synergy_mode == CollabViewHandle::Kanban;
        }
        if self.atlas.is_some() {
            return true;
        }
        let n = self.sim.workers.len();
        let Some(area) = self.last_area else {
            return n > ui::views::god_of_stories::MAX_TILED_TASKS;
        };
        let [_, stage, _] = ui::project_regions(area, false);
        self.synergy_mode.view().stage_layout(stage, n) == CollabStageLayout::TaskTree
    }

    fn filtering(&self) -> bool {
        self.synergy_mode == CollabViewHandle::Kanban
            && !self.zoomed
            && self.board_filter != BoardFilter::All
    }
    fn board(&self) -> Board {
        let mut s = CollabSnapshot::capture(&self.sim, self.focused);
        s.atlas = self
            .atlas
            .as_ref()
            .map(|a| AtlasSnapshot::capture(a, &self.sim));
        Board::filtered(&s, self.board_filter)
    }
    fn ensure_visible_card(&mut self) {
        if self.filtering() {
            let board = self.board();
            if !board.contains(self.focused)
                && let Some(next) = board.first()
            {
                self.focused = next;
            }
        }
    }
    fn move_focus(&mut self, dir: NavDirection) {
        if !self.zoomed && self.synergy_mode == CollabViewHandle::Kanban {
            self.focused = self.board().neighbor(self.focused, dir);
            return;
        }
        if self.zoomed || self.last_pane_rects.len() <= 1 || self.tiles_hidden() {
            if !self.sim.workers.is_empty() {
                self.focused = match dir {
                    NavDirection::Right | NavDirection::Down => {
                        (self.focused + 1) % self.sim.workers.len()
                    }
                    NavDirection::Left | NavDirection::Up => {
                        (self.focused + self.sim.workers.len() - 1) % self.sim.workers.len()
                    }
                };
            }
            return;
        }
        self.focused = navigate_spatial(&self.last_pane_rects, self.focused, dir);
    }
}
