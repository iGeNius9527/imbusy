use clap::Parser;
use imbusy::{
    action::{AppAction, SwitcherTab},
    app::{App, SynergyMode},
    cli::CliArgs,
    collab::atlas::{AtlasSnapshot, lead},
    config::ResolvedConfig,
    content::atlas::PROJECTS,
    sim::atlas::INDEPENDENT,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind},
};

fn app(n: &str, args: &[&str]) -> App {
    let cli = CliArgs::parse_from(
        ["imbusy", "--seed", "42", "-n", n]
            .into_iter()
            .chain(args.iter().copied()),
    );
    App::from_config(ResolvedConfig::load(&cli).unwrap())
}

fn render(app: &mut App, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| app.render_frame(f)).unwrap();
    let buf = terminal.backend().buffer();
    (0..h)
        .map(|y| (0..w).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn key(app: &mut App, key: KeyCode) {
    app.handle_key(KeyEvent::new(key, KeyModifiers::NONE));
}

fn click(app: &mut App, column: u16, row: u16) {
    app.handle_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

fn play(app: &mut App, ms: u32) {
    for _ in 0..ms / 50 {
        app.advance(50);
    }
}

#[test]
fn atlas_is_the_default_and_old_launch_commands_still_work() {
    let default = app("8", &[]);
    assert_eq!(default.synergy_mode, SynergyMode::Atlas);
    assert_eq!(default.sim.current_mission().id, "tidal-core");
    let snapshot = AtlasSnapshot::capture(default.atlas.as_ref().unwrap(), &default.sim);
    assert_eq!((snapshot.orgs, snapshot.agents), (3, 48));
    let single = app("3", &["--mission", "nebula-db"]);
    assert_eq!(single.synergy_mode, SynergyMode::Stories);
    assert!(single.atlas.is_none());
    let mut extra = app("3", &["--board", "atlas", "--mission", "nebula-db"]);
    assert_eq!(extra.atlas.as_ref().unwrap().active(), INDEPENDENT);
    assert!(render(&mut extra, 160, 48).contains("nebula-db"));
    key(&mut extra, KeyCode::Left);
    key(&mut extra, KeyCode::Right);
    assert_eq!(extra.sim.current_mission().id, "nebula-db");
    key(&mut extra, KeyCode::Char('m'));
    let atlas = extra.atlas.as_ref().unwrap();
    assert_eq!(atlas.active(), INDEPENDENT);
    assert!(
        atlas
            .links
            .iter()
            .all(|d| d.to != INDEPENDENT && d.from != INDEPENDENT)
    );
}

#[test]
fn a_tour_follows_the_file_from_failure_to_merge_and_back_to_live_work() {
    let mut a = app("8", &["--tour"]);
    play(&mut a, 2500);
    let failed = render(&mut a, 146, 42);
    for phrase in [
        "FAILED",
        "BLOCKED",
        "Current flips at longitude 180",
        "TOUR",
    ] {
        assert!(failed.contains(phrase), "{phrase}");
    }
    assert_eq!(a.sim.workers[a.focused].role.handle, "@core-rs");
    play(&mut a, 5550);
    let sent = render(&mut a, 146, 42);
    assert!(sent.contains("SENDING") && sent.contains("currents.bin"));
    key(&mut a, KeyCode::Char(' '));
    let paused = a.render_svg_snapshot(112, 32);
    assert!(paused.contains("PAUSED"));
    assert!(!a.advance(10_000));
    assert!(paused == a.render_svg_snapshot(112, 32));
    key(&mut a, KeyCode::Char(' '));
    play(&mut a, 1200);
    assert_eq!(a.sim.current_mission().id, "reef-atlas");
    assert!(render(&mut a, 144, 40).contains("Merge waiting for currents.bin from tidal-core"));
    play(&mut a, 850);
    let merged = render(&mut a, 144, 40);
    assert!(merged.contains("merged into main") && merged.contains("with currents.bin"));
    play(&mut a, 7900);
    for expected in [
        "port-flow",
        "night-rail",
        "star-vault",
        "lumen-dome",
        "tidal-core",
    ] {
        assert_eq!(a.sim.current_mission().id, expected);
        play(&mut a, 9000);
    }
}

#[test]
fn inspecting_an_agent_stops_the_tour_and_preserves_the_live_team() {
    let mut a = app("8", &["--tour"]);
    play(&mut a, 2400);
    key(&mut a, KeyCode::Down);
    assert_eq!(a.focused, 2);
    key(&mut a, KeyCode::Enter);
    assert!(a.zoomed);
    key(&mut a, KeyCode::Esc);
    play(&mut a, 10_000);
    assert_eq!(a.focused, 2);
    assert_eq!(a.sim.current_mission().id, "tidal-core");
    key(&mut a, KeyCode::End);
    assert_eq!(a.focused, lead(&a.sim));
    key(&mut a, KeyCode::Right);
    assert_eq!(a.sim.current_mission().id, "night-rail");
    key(&mut a, KeyCode::Char('+'));
    key(&mut a, KeyCode::Left);
    assert_eq!(a.sim.workers.len(), 8);
    key(&mut a, KeyCode::Right);
    assert_eq!(a.sim.workers.len(), 9);
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(a.synergy_mode, SynergyMode::Stories);
    play(&mut a, 1000);
    assert_eq!(a.atlas.as_ref().unwrap().elapsed_ms, 13_400);
    key(&mut a, KeyCode::Char('a'));
    assert_eq!(a.sim.current_mission().id, "night-rail");
    key(&mut a, KeyCode::Char('o'));
    play(&mut a, 9000);
    assert_eq!(a.sim.current_mission().id, "star-vault");
    key(&mut a, KeyCode::Char('o'));
    play(&mut a, 9000);
    assert_eq!(a.sim.current_mission().id, "star-vault");
}

#[test]
fn cards_and_routes_select_the_correct_project_and_modals_block_clicks() {
    let mut a = app("8", &[]);
    play(&mut a, 8050);
    render(&mut a, 152, 44);
    let positions = |app: &App, slot| {
        (0..44)
            .flat_map(|y| (0..152).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                app.hit_map.hit_test_action(x, y) == Some(AppAction::FocusProject(slot))
            })
            .collect::<Vec<_>>()
    };
    let reef = positions(&a, 3);
    let (x, y) = reef[0];
    assert!(y < 20);
    key(&mut a, KeyCode::Char('s'));
    render(&mut a, 152, 44);
    click(&mut a, x, y);
    assert!(a.switcher.is_none());
    assert_eq!(a.sim.current_mission().id, "tidal-core");
    render(&mut a, 152, 44);
    click(&mut a, x, y);
    assert_eq!(a.sim.current_mission().id, "reef-atlas");
    key(&mut a, KeyCode::Char('y'));
    assert!(render(&mut a, 152, 44).contains("Merge waiting for currents.bin"));
    key(&mut a, KeyCode::Char('a'));
    render(&mut a, 152, 44);
    let (x, y) = *positions(&a, 0).last().unwrap();
    assert!(y > 25);
    click(&mut a, x, y);
    let pane = a.hit_map.pane_rects[3];
    click(&mut a, pane.x + 1, pane.y);
    assert_eq!(a.sim.current_mission().id, "tidal-core");
    assert_eq!(a.focused, 3);
    render(&mut a, 17, 5);
    assert!(a.hit_map.hit_test_pane(pane.x + 1, pane.y).is_none());
}

#[test]
fn previewing_the_map_never_adds_dependencies_to_a_standalone_project() {
    let mut a = app("8", &["--mission", "reef-atlas", "--board", "stories"]);
    assert!(a.atlas.is_none());
    for confirm in [false, true] {
        a.dispatch(AppAction::OpenSwitcher(Some(SwitcherTab::CollabViews)));
        key(&mut a, KeyCode::Up);
        assert_eq!(a.synergy_mode, SynergyMode::World);
        render(&mut a, 144, 40);
        assert!(a.atlas.is_none());
        key(&mut a, KeyCode::Up);
        assert_eq!(a.synergy_mode, SynergyMode::Atlas);
        render(&mut a, 144, 40);
        assert!(a.atlas.is_none());
        if confirm {
            key(&mut a, KeyCode::Enter);
            assert_eq!(a.atlas.as_ref().unwrap().active(), 3);
        } else {
            key(&mut a, KeyCode::Esc);
            assert!(a.atlas.is_none());
            assert_eq!(a.synergy_mode, SynergyMode::Stories);
        }
    }
    a.dispatch(AppAction::OpenSwitcher(Some(SwitcherTab::LayoutAndSwarm)));
    key(&mut a, KeyCode::Down);
    assert_eq!(a.synergy_mode, SynergyMode::Minimal);
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.synergy_mode, SynergyMode::Atlas);
    key(&mut a, KeyCode::Char('l'));
    assert_eq!(a.synergy_mode, SynergyMode::Minimal);
}

#[test]
fn common_terminal_size_shows_the_tour_controls_and_help() {
    let mut a = app("8", &[]);
    let compact = render(&mut a, 80, 24);
    for text in ["←→", "↑↓", "Enter", "o tour", "? help", "q quit"] {
        assert!(
            compact.contains(text),
            "{text} in {}",
            compact.lines().last().unwrap()
        );
    }
    key(&mut a, KeyCode::Char('?'));
    let help = render(&mut a, 80, 24);
    for text in [
        "Change project",
        "Start or stop the tour",
        "Pin an agent",
        "Hide shortcuts",
        "TASK REPORTS",
    ] {
        assert!(help.contains(text), "missing {text} in {help}");
    }
}

#[test]
fn the_compact_spread_keeps_all_projects_and_routes_and_scales_to_144_workers() {
    for n in ["1", "2", "8", "24"] {
        let mut a = app(n, &["--tour", "--stealth"]);
        play(&mut a, 9400);
        for (w, h) in [
            (20, 6),
            (44, 14),
            (54, 15),
            (65, 18),
            (80, 24),
            (116, 34),
            (152, 44),
            (228, 56),
        ] {
            let screen = render(&mut a, w, h);
            assert!(screen.contains("DEMO"));
            if w >= 44 {
                for p in &PROJECTS {
                    assert!(screen.contains(p.id), "{w}x{h} lost {}", p.id);
                }
            }
            if w >= 80 {
                for d in &a.atlas.as_ref().unwrap().links {
                    assert!(screen.contains(d.file), "{w}x{h} lost {}", d.file);
                }
                assert!(!screen.contains("stop tour"));
            }
        }
    }
}
