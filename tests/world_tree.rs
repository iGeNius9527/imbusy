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
fn world_tree_is_the_default_and_old_launch_commands_still_work() {
    let default = app("8", &[]);
    assert_eq!(default.synergy_mode, SynergyMode::World);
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
    assert!(a.sim.pending_review().is_some());
    let mut remaining = 7900;
    while a.sim.pending_review().is_some() && remaining > 0 {
        play(&mut a, 50);
        remaining -= 50;
    }
    let merged = render(&mut a, 144, 40);
    assert!(merged.contains("merged into main") && merged.contains("with currents.bin"));
    play(&mut a, remaining);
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
fn branches_and_routes_select_the_correct_project_and_modals_block_clicks() {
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
    let (x, y) = reef
        .into_iter()
        .find(|&(_, y)| (18..28).contains(&y))
        .expect("reef branch");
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
    render(&mut a, 152, 44);
    assert!(a.hit_map.pane_rects.iter().all(|r| r.is_empty()));
    let (x, y) = (0..152)
        .map(|x| (x, 42))
        .find(|&(x, y)| a.hit_map.hit_test_action(x, y) == Some(AppAction::FocusPane(3)))
        .expect("worker marker");
    click(&mut a, x, y);
    assert_eq!(a.sim.current_mission().id, "tidal-core");
    assert_eq!(a.focused, 3);
    render(&mut a, 17, 5);
    assert!(a.hit_map.hit_test_action(x, y).is_none());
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
    assert_eq!(a.synergy_mode, SynergyMode::World);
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
        "READING THE TREE",
        "Two of three inputs in",
        "Independent release",
    ] {
        assert!(help.contains(text), "missing {text} in {help}");
    }
}

#[test]
fn the_compact_tree_keeps_all_projects_and_routes_and_scales_to_144_workers() {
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
#[test]
fn one_portfolio_view_accepts_legacy_configs_and_world_tree_spellings() {
    use imbusy::{collab::CollabPerspective, ui::views::BUILTIN_COLLAB_VIEWS};
    let portfolios = BUILTIN_COLLAB_VIEWS
        .iter()
        .filter(|v| v.perspective() == CollabPerspective::Portfolio)
        .map(|v| (v.id(), v.title()))
        .collect::<Vec<_>>();
    assert_eq!(portfolios, [("world", "World Tree")]);
    for slug in [
        "world",
        "world-tree",
        "word",
        "word-tree",
        "portfolio",
        "atlas",
        "time-atlas",
        "Time Atlas",
    ] {
        let mut a = app("8", &["--board", slug, "--scene", "festival"]);
        assert_eq!(a.synergy_mode, SynergyMode::World);
        let svg = a.render_svg_snapshot(84, 24);
        assert!(svg.contains("World Tree"));
        assert!(!svg.contains("Time Atlas"));
    }
}

#[test]
fn junction_key_traces_a_fork_into_a_join_without_unpausing() {
    use imbusy::sim::atlas::DeliveryState;
    for n in ["1", "8", "24"] {
        let mut a = app(n, &["--scene", "festival"]);
        key(&mut a, KeyCode::Char(' '));
        key(&mut a, KeyCode::Char(','));
        let atlas = a.atlas.as_ref().unwrap();
        assert_eq!(atlas.active(), 0);
        assert_eq!(
            atlas
                .links
                .iter()
                .filter(|p| p.state == DeliveryState::InTransit(0))
                .count(),
            // With one worker all three exports share the same gate.
            if n == "1" { 3 } else { 2 }
        );
        let fork = render(&mut a, 144, 40);
        assert!(fork.contains("FORK") && fork.contains("PAUSED"));
        key(&mut a, KeyCode::Char(','));
        let atlas = a.atlas.as_ref().unwrap();
        assert_eq!(atlas.active(), 4);
        assert_eq!(AtlasSnapshot::capture(atlas, &a.sim).inputs(4), (3, 3));
        let join = render(&mut a, 144, 40);
        assert!(join.contains("JOIN 3/3"));
        assert!(a.paused);
        assert_eq!(render(&mut a, 144, 40), join);
    }
}

#[test]
fn all_six_branch_shortcuts_work_with_no_agent_tiles_or_moving_logs() {
    let mut a = app(
        "24",
        &["--showcase", "--scene", "cutover", "--cue", "rollback"],
    );
    for (width, height) in [(80, 24), (144, 40), (226, 64)] {
        let view = render(&mut a, width, height);
        for d in &a.atlas.as_ref().unwrap().links {
            assert!(view.contains(d.file), "{width} lost {}", d.file);
        }
        assert!(view.contains("144 agents") && view.contains("ROLLBACK"));
        assert!(a.hit_map.pane_rects.iter().all(|p| p.is_empty()));
        assert!(!view.contains("DELIVERY LOG") && !view.contains("RECENT EVENTS"));
    }
    for i in 0..6 {
        key(&mut a, KeyCode::Char((b'1' + i as u8) as char));
        assert_eq!(a.atlas.as_ref().unwrap().active(), i);
        key(&mut a, KeyCode::Up);
        let idx = a.focused;
        let normal = render(&mut a, 144, 40);
        assert!(normal.contains(a.sim.workers[idx].role.handle));
        key(&mut a, KeyCode::Enter);
        render(&mut a, 144, 40);
        assert!(!a.hit_map.pane_rects[idx].is_empty());
        key(&mut a, KeyCode::Esc);
        assert_eq!(a.focused, idx);
        assert_eq!(a.synergy_mode, SynergyMode::World);
        assert_eq!(render(&mut a, 144, 40), normal);
    }
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(a.synergy_mode, SynergyMode::Stories);
    key(&mut a, KeyCode::Char('u'));
    assert_eq!(a.synergy_mode, SynergyMode::World);
    assert_eq!(a.atlas.as_ref().unwrap().active(), 5);
}
#[test]
fn story_tree_trades_crowded_transcripts_for_clickable_task_leaves() {
    let mut a = app("24", &["--board", "stories", "--mission", "nebula-db"]);
    for (w, h) in [(80, 24), (144, 40), (210, 60)] {
        let screen = render(&mut a, w, h);
        assert!(screen.contains("DEPENDENCY TREE") && screen.contains("Enter report"));
        assert!(a.hit_map.pane_rects.iter().all(|r| r.is_empty()));
        for idx in 0..24 {
            let (x, y) = (2..h - 2)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .find(|&(x, y)| a.hit_map.hit_test_action(x, y) == Some(AppAction::FocusPane(idx)))
                .unwrap_or_else(|| panic!("missing leaf {idx} at {w}x{h}"));
            click(&mut a, x, y);
            assert_eq!(a.focused, idx);
        }
    }
    key(&mut a, KeyCode::Down);
    assert_eq!(a.focused, 0);
    key(&mut a, KeyCode::Up);
    assert_eq!(a.focused, 23);
    key(&mut a, KeyCode::Enter);
    render(&mut a, 144, 40);
    assert!(a.zoomed && !a.hit_map.pane_rects[23].is_empty());
    key(&mut a, KeyCode::Esc);
    render(&mut a, 144, 40);
    key(&mut a, KeyCode::Char('l'));
    assert_eq!(a.synergy_mode, SynergyMode::Minimal);

    let mut small = app("6", &["--board", "stories"]);
    for (w, h, hidden) in [(144, 44, false), (80, 24, true), (144, 44, false)] {
        render(&mut small, w, h);
        assert_eq!(
            small.hit_map.pane_rects.iter().all(|r| r.is_empty()),
            hidden
        );
    }
}
#[test]
fn the_guided_camera_visits_live_forks_and_joins_before_the_release() {
    use imbusy::content::atlas::SCENES;
    for s in &SCENES[1..] {
        let mut a = app("16", &["--scene", s.id, "--showcase"]);
        let mut observed = 0;
        for _ in 0..3600 {
            a.advance(50);
            let atlas = a.atlas.as_ref().unwrap();
            if atlas.completed_at.is_some() {
                break;
            }
            if let Some(slot) = atlas.junction_target(&a.sim)
                && atlas.recovery().is_none()
            {
                assert_eq!(slot, atlas.active());
                observed += 1;
            }
        }
        assert!(observed > 0, "no visible junction in {}", s.id);
    }
}

#[test]
fn repair_withdraws_files_until_the_same_versions_are_resent() {
    let mut a = app("24", &["--cue", "rollback"]);
    let view = render(&mut a, 80, 24);
    assert!(view.contains("2 REVOKED") && view.contains("JOIN 0/2"));
    assert!(!view.contains("JOINED 2/2"));
    play(&mut a, 3900);
    assert!(render(&mut a, 80, 24).contains("VERIFY"));
    play(&mut a, 3750);
    let view = render(&mut a, 144, 40);
    assert!(view.contains("RETRY") && !view.contains("REVOKED"));
    play(&mut a, 2550);
    assert!(render(&mut a, 144, 40).contains("JOINED 2/2"));
    play(&mut a, 200);
    assert!(a.sim.pending_review().is_some());
    assert!(!render(&mut a, 144, 40).contains("6/6 SHIPPED"));
    for _ in 0..180 {
        play(&mut a, 50);
        if a.atlas.as_ref().unwrap().completed_at.is_some() {
            break;
        }
    }
    assert!(render(&mut a, 144, 40).contains("6/6 SHIPPED"));
}
#[test]
fn narrow_captions_keep_both_ends_of_the_rollback_visible() {
    let mut a = app("24", &["--cue", "rollback", "--showcase"]);
    for (width, height, route) in [
        (44, 14, "5 → trial.rpt → 6"),
        (60, 18, "read-trial → trial.rpt → zone-flip"),
        (68, 20, "read-trial → trial.rpt → zone-flip"),
    ] {
        let screen = render(&mut a, width, height);
        let detail = screen.lines().nth_back(2).unwrap();
        assert!(
            detail.contains(route),
            "{width} missing {route} in {detail}"
        );
        assert!(screen.contains("JOIN 0/2"));
        assert!(screen.contains("ROLLBACK"));
    }
}
#[test]
fn a_small_team_keeps_its_numbers_and_resizes_behind_the_layout_menu() {
    let mut a = app("6", &["--board", "stories", "--mission", "nebula-db"]);
    let compact = render(&mut a, 80, 24);
    assert!(compact.contains("01 Log format"));
    assert!(compact.contains("02 Batch writes"));

    key(&mut a, KeyCode::Char('s'));
    render(&mut a, 80, 24);
    key(&mut a, KeyCode::Char('5'));
    render(&mut a, 144, 44);
    key(&mut a, KeyCode::Enter);
    assert_eq!(a.synergy_mode, SynergyMode::Stories);
    render(&mut a, 144, 44);
    assert!(a.hit_map.pane_rects.iter().all(|r| !r.is_empty()));

    key(&mut a, KeyCode::Char('s'));
    render(&mut a, 144, 44);
    key(&mut a, KeyCode::Char('5'));
    render(&mut a, 80, 24);
    key(&mut a, KeyCode::Enter);
    assert_eq!(a.synergy_mode, SynergyMode::Minimal);
}

#[test]
fn help_uses_the_visible_board_while_a_repair_is_in_progress() {
    let mut a = app("16", &["--cue", "rollback"]);
    key(&mut a, KeyCode::Char('y'));
    key(&mut a, KeyCode::Char('?'));
    let team = render(&mut a, 144, 40);
    assert!(team.contains("VIEWS AND CONTROLS") && team.contains("Select an agent"));
    assert!(!team.contains("Change project"));
    assert!(!team.contains("READING THE TREE"));
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Char('u'));
    key(&mut a, KeyCode::Char('?'));
    assert!(render(&mut a, 144, 40).contains("READING THE TREE"));
}
#[test]
fn a_relay_can_display_the_join_and_the_next_split_together() {
    for n in ["1", "8", "24"] {
        let mut a = app(n, &["--scene", "eclipse", "--cue", "join"]);
        let join = render(&mut a, 80, 24);
        assert!(join.contains("JOINED 2/2"));
        assert!(!join.contains("FORK 2/2"));
        key(&mut a, KeyCode::Char(','));
        for (width, height) in [(76, 24), (80, 40), (144, 40)] {
            let view = render(&mut a, width, height);
            assert!(view.contains("JOINED 2/2") && view.contains("FORK 2/2"));
            assert!(view.contains("solar-time") && view.contains("umbra-map"));
            // The relay is now reviewed before it forks. An unrelated
            // rebuild may have finished while this approval was in flight.
            if let Some(job) = a
                .atlas
                .as_ref()
                .unwrap()
                .recovery()
                .and_then(|d| d.repair())
            {
                assert!(view.contains(job.label()));
            }
            assert_eq!(
                a.sim.review.unwrap().stage,
                imbusy::sim::ReviewStage::Approved
            );
        }
        play(&mut a, 1_750);
        let later = render(&mut a, 144, 40);
        assert!(later.contains("FORK 2/2") && !later.contains("JOINED 2/2"));
    }
}
