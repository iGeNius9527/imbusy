//! A demo chooses the work. A display mode only projects that work.
use clap::Parser;
use imbusy::{
    action::{AppAction, SwitcherTab},
    app::{App, SynergyMode},
    cli::CliArgs,
    collab::{
        CollabSnapshot,
        atlas::AtlasSnapshot,
        board::{Board, BoardFilter, WorkType},
    },
    config::ResolvedConfig,
    content::{Language, atlas::SCENES},
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

fn start(args: &[&str]) -> App {
    let cli = CliArgs::parse_from(
        [
            "imbusy",
            "--config",
            "config/config.example.toml",
            "--seed",
            "42",
        ]
        .into_iter()
        .chain(args.iter().copied()),
    );
    App::from_config(ResolvedConfig::load(&cli).unwrap())
}
fn key(a: &mut App, code: KeyCode) {
    a.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}
fn tap(a: &mut App, c: char) {
    key(a, KeyCode::Char(c))
}
fn render(a: &mut App, w: u16, h: u16) -> String {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.render_frame(f)).unwrap();
    term.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect::<String>()
}
fn snapshot(a: &App) -> CollabSnapshot<'_> {
    let mut snap = CollabSnapshot::capture(&a.sim, a.focused);
    snap.atlas = a
        .atlas
        .as_ref()
        .map(|at| AtlasSnapshot::capture(at, &a.sim));
    snap.lang = a.lang;
    snap
}

fn same_work(a: &App, b: &App) {
    let x = a.atlas.as_ref().unwrap();
    let y = b.atlas.as_ref().unwrap();
    assert_eq!(
        (x.scene.id, x.active(), x.round, x.elapsed_ms, a.focused),
        (y.scene.id, y.active(), y.round, y.elapsed_ms, b.focused)
    );
    assert_eq!(x.links, y.links);
    assert_eq!(x.history, y.history);
    assert_eq!(x.orders, y.orders);
    assert_eq!(x.shipped, y.shipped);
    for (s, t) in x.teams(&a.sim).iter().zip(y.teams(&b.sim)) {
        assert_eq!(s.current_mission().id, t.current_mission().id);
        assert_eq!(
            (s.seed, s.release_id(), s.review),
            (t.seed, t.release_id(), t.review)
        );
        assert_eq!(s.workers.len(), t.workers.len());
        for (m, n) in s.workers.iter().zip(&t.workers) {
            assert_eq!(
                (
                    m.task,
                    m.alert,
                    &m.dag_state,
                    m.task_progress_pct(),
                    m.rows.len()
                ),
                (
                    n.task,
                    n.alert,
                    &n.dag_state,
                    n.task_progress_pct(),
                    n.rows.len()
                )
            );
        }
    }
}

#[test]
fn each_demo_can_start_in_either_mode_and_keep_its_seed_and_team_size() {
    for demo in &SCENES {
        let mut left = start(&["--mode", "kanban", "--scene", demo.id]);
        let mut right = start(&["--scene", demo.id, "--mode", "explore"]);
        assert_eq!(left.synergy_mode, SynergyMode::Kanban);
        assert_eq!(right.synergy_mode, SynergyMode::World);
        assert_eq!(left.sim.workers.len(), demo.agents);
        assert_eq!(
            left.atlas.as_ref().unwrap().teams(&left.sim).len(),
            demo.projects.len()
        );
        for tick in 0..500 {
            if tick % 73 == 0 {
                same_work(&left, &right);
                tap(&mut left, 'b');
                same_work(&left, &right);
                assert_eq!(
                    left.render_svg_snapshot(126, 35),
                    right.render_svg_snapshot(126, 35)
                );
                tap(&mut left, 'w');
            }
            left.advance(100);
            right.advance(100);
        }
        same_work(&left, &right);
    }
}

#[test]
fn mode_is_independent_of_demo_selection_rotation_and_cue() {
    for (mode, view) in [
        ("kanban", SynergyMode::Kanban),
        ("explore", SynergyMode::World),
    ] {
        let mut a = start(&["--scene", "simple", "--mode", mode]);
        for s in &SCENES {
            assert_eq!(a.atlas.as_ref().unwrap().scene.id, s.id);
            assert_eq!(a.sim.workers.len(), s.agents);
            assert_eq!(a.synergy_mode, view);
            tap(&mut a, 'n');
        }
        tap(&mut a, 'N');
        assert_eq!(a.atlas.as_ref().unwrap().scene.id, "rush");
        tap(&mut a, 'e');
        assert_eq!(a.switcher.as_ref().unwrap().active_tab, SwitcherTab::Scenes);
        a.dispatch(AppAction::SwitcherClickRow(1));
        assert_eq!(a.sim.current_mission().id, "order-service");
        assert_eq!(a.synergy_mode, view);
        tap(&mut a, '.');
        assert!(a.sim.pending_review().is_some());
        assert_eq!(a.synergy_mode, view);
        let mut b = start(&["--mode", mode, "--showcase", "-n", "4"]);
        for _ in 0..900 {
            b.advance(50);
            if b.atlas.as_ref().unwrap().scene.id != "simple" {
                break;
            }
        }
        assert_eq!(b.atlas.as_ref().unwrap().scene.id, "software");
        assert_eq!(b.sim.workers.len(), 4);
        assert_eq!(b.synergy_mode, view);
    }
}

#[test]
fn switching_during_a_handoff_preserves_a_pinned_worker_even_in_a_report() {
    for cue in [
        "fork", "join", "replay", "rebuild", "changes", "review", "release",
    ] {
        let mut a = start(&[
            "--mode", "explore", "--scene", "rush", "--cue", cue, "-n", "24",
        ]);
        let mut b = start(&[
            "--mode", "kanban", "--scene", "rush", "--cue", cue, "-n", "24",
        ]);
        for app in [&mut a, &mut b] {
            tap(app, ' ');
            app.dispatch(AppAction::FocusPane(19));
        }
        for c in ['w', 'w', 'b', 'U', 'y', 'u', 'u', 'b', 'u'] {
            tap(&mut a, c);
            assert_eq!(a.world_only, c == 'U');
            same_work(&a, &b);
            let view = render(&mut a, 152, 44);
            assert!(
                view.contains(a.lang.actor(a.sim.current_mission(), a.focused)),
                "{cue} {c}"
            );
            assert!(a.paused && !a.advance(1000));
        }
        key(&mut a, KeyCode::Enter);
        assert!(a.zoomed);
        tap(&mut a, 'w');
        assert!(!a.zoomed);
        same_work(&a, &b);
        tap(&mut a, ' ');
        tap(&mut b, ' ');
        for _ in 0..120 {
            a.advance(50);
            b.advance(50);
        }
        assert_eq!(a.focused, 19);
        same_work(&a, &b);
    }
}

#[test]
fn both_trees_share_the_same_live_selection_and_every_leaf_can_be_clicked() {
    for lang in ["en", "zh"] {
        let mut a = start(&[
            "--mode", "explore", "--scene", "rush", "--lang", lang, "-n", "24", "--cue", "replay",
        ]);
        for (w, h) in [(80, 24), (108, 28), (136, 36), (182, 52)] {
            let text = render(&mut a, w, h).replace(' ', "");
            for name in ["world", "stories"] {
                assert!(text.contains(&a.lang.board(name).replace(' ', "")));
            }
            assert!(a.hit_map.pane_rects.iter().all(|r| r.is_empty()));
            let target = |a: &App, action| {
                (0..h)
                    .flat_map(|y| (0..w).map(move |x| (x, y)))
                    .find(|&(x, y)| a.hit_map.hit_test_action(x, y) == Some(action))
                    .unwrap_or_else(|| panic!("missing {action:?} at {w}×{h} {lang}"))
            };
            let split = target(
                &a,
                AppAction::QuickToggleCollabView(SynergyMode::Stories.index()),
            )
            .0;
            assert!(split > 0);
            for project in 0..6 {
                let (x, y) = target(&a, AppAction::FocusProject(project));
                assert!(x < split);
                a.dispatch(a.hit_map.hit_test_action(x, y).unwrap());
                let screen = render(&mut a, w, h).replace(' ', "");
                assert_eq!(a.atlas.as_ref().unwrap().active(), project);
                assert!(screen.contains(&a.lang.project(a.sim.current_mission()).replace(' ', "")));
                for i in 0..24 {
                    let (x, y) = target(&a, AppAction::FocusPane(i));
                    assert!(x >= split, "leaf {i} moved out of the story pane");
                    a.dispatch(a.hit_map.hit_test_action(x, y).unwrap());
                    assert_eq!(a.focused, i);
                }
            }
            let left = target(&a, AppAction::ToggleWorldFocus);
            a.dispatch(a.hit_map.hit_test_action(left.0, left.1).unwrap());
            assert!(a.world_only);
            key(&mut a, KeyCode::Esc);
            assert!(!a.world_only);
        }
    }
}

#[test]
fn language_and_mode_changes_preserve_the_same_incident_and_owner() {
    let mut a = start(&["--scene", "software", "--mode", "kanban"]);
    for _ in 0..36 {
        a.advance(50);
    }
    tap(&mut a, ' ');
    for (lang, actor, name) in [
        (Language::En, "Leo", "Fix duplicates"),
        (Language::Zh, "程浩", "修复重复下单"),
    ] {
        assert_eq!(lang, a.lang);
        for c in ['w', 'u', 'y'] {
            tap(&mut a, c);
            let view = render(&mut a, 154, 42).replace(' ', "");
            assert!(
                view.contains(actor) && view.contains(&name.replace(' ', "")),
                "{lang:?} {c}"
            );
            let s = snapshot(&a);
            assert_eq!(WorkType::for_node(&s, &s.nodes[a.focused]), WorkType::Bug);
            assert_eq!(s.blocked_count(), 4);
        }
        tap(&mut a, 'I');
    }
}

#[test]
fn visible_shortcuts_and_mouse_filters_use_the_same_selection() {
    let mut a = start(&["--scene", "software", "--mode", "kanban"]);
    for _ in 0..36 {
        a.advance(50);
    }
    tap(&mut a, ' ');
    let screen = render(&mut a, 144, 40);
    for text in [
        "Bug",
        "Test",
        "Task",
        "To do",
        "In development",
        "Done",
        "Needs attention 5",
    ] {
        assert!(screen.contains(text), "missing {text}");
    }
    let time = a.atlas.as_ref().unwrap().elapsed_ms;
    for filter in [
        BoardFilter::Open,
        BoardFilter::Attention,
        BoardFilter::Review,
        BoardFilter::All,
    ] {
        tap(&mut a, 'f');
        assert_eq!(a.board_filter, filter);
        render(&mut a, 144, 40);
        let b = Board::filtered(&snapshot(&a), filter);
        let visible = b.lanes.iter().flatten().count();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..visible {
            assert!(b.contains(a.focused));
            seen.insert(a.focused);
            key(&mut a, KeyCode::Tab);
        }
        assert_eq!(seen.len(), visible);
        let click = (0..144)
            .find_map(|x| {
                a.hit_map
                    .hit_test_action(x, 3)
                    .filter(|action| *action == AppAction::BoardFilter(filter))
            })
            .unwrap();
        a.dispatch(click);
        assert_eq!(a.board_filter, filter);
        assert_eq!(a.atlas.as_ref().unwrap().elapsed_ms, time);
    }
    a.dispatch(AppAction::BoardFilter(BoardFilter::Attention));
    a.dispatch(AppAction::FocusPane(0));
    assert_eq!(a.board_filter, BoardFilter::All);
    a.dispatch(AppAction::BoardFilter(BoardFilter::Open));
    tap(&mut a, 'u');
    assert_eq!(a.board_filter, BoardFilter::All);
}

#[test]
fn empty_review_filter_never_opens_an_invisible_card_and_can_receive_new_work() {
    let mut a = start(&["--scene", "software"]);
    a.dispatch(AppAction::BoardFilter(BoardFilter::Review));
    assert!(render(&mut a, 80, 24).contains("No matching tasks"));
    key(&mut a, KeyCode::Enter);
    assert!(!a.zoomed);
    for _ in 0..400 {
        a.advance(50);
        let b = Board::filtered(&snapshot(&a), BoardFilter::Review);
        if b.first().is_some() {
            assert!(b.contains(a.focused));
            assert!(!render(&mut a, 80, 24).contains("No matching tasks"));
            key(&mut a, KeyCode::Esc);
            assert_eq!(a.board_filter, BoardFilter::All);
            return;
        }
    }
    panic!("no card reached review");
}

#[test]
fn demo_picker_stages_mode_until_commit_and_reuses_the_live_cast() {
    use imbusy::collab::DisplayMode;
    let mut a = start(&["--scene", "rush", "--cue", "replay", "--mode", "explore"]);
    tap(&mut a, ' ');
    a.dispatch(AppAction::FocusPane(6));
    let original = a.render_svg_snapshot(144, 40);
    tap(&mut a, 'e');
    tap(&mut a, 'b');
    assert_eq!(a.switcher.as_ref().unwrap().demo_mode, DisplayMode::Kanban);
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Esc);
    assert_eq!(original, a.render_svg_snapshot(144, 40));
    for (w, h) in [(40, 14), (80, 24), (154, 42)] {
        tap(&mut a, 'e');
        let menu = render(&mut a, w, h);
        assert!(menu.contains("w  Kanban") && menu.contains("u  Explore"));
        for mode in [DisplayMode::Explore, DisplayMode::Kanban] {
            let action = AppAction::ChooseDemoMode(mode);
            let target = (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .find(|&(x, y)| a.hit_map.hit_test_action(x, y) == Some(action))
                .unwrap();
            a.dispatch(a.hit_map.hit_test_action(target.0, target.1).unwrap());
            assert_eq!(a.switcher.as_ref().unwrap().demo_mode, mode);
        }
        key(&mut a, KeyCode::Enter);
        assert_eq!(a.synergy_mode, SynergyMode::Kanban);
        assert_eq!(a.focused, 6);
        assert!(a.atlas.as_ref().unwrap().recovery().is_some());
        tap(&mut a, 'u');
        assert_eq!(a.render_svg_snapshot(144, 40), original);
    }
    tap(&mut a, 'e');
    tap(&mut a, 'w');
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Enter);
    assert_eq!(a.synergy_mode, SynergyMode::Kanban);
    assert_eq!(a.sim.current_mission().id, "store-video");
    assert_eq!(a.sim.workers.len(), 3);
    tap(&mut a, 'e');
    tap(&mut a, 'u');
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Enter);
    assert_eq!(a.synergy_mode, SynergyMode::World);
    assert_eq!(a.sim.current_mission().id, "order-service");
}

#[test]
fn changing_the_opening_project_never_changes_the_simulation() {
    for mode in ["kanban", "explore"] {
        for demo in &SCENES {
            for (index, &mission) in demo.projects.iter().enumerate() {
                let mut first = start(&["--mode", mode, "--scene", demo.id]);
                first.dispatch(AppAction::FocusProject(index));
                let mut direct = start(&["--mode", mode, "--scene", demo.id, "--mission", mission]);
                same_work(&first, &direct);
                for _ in 0..200 {
                    first.advance(125);
                    direct.advance(125);
                }
                same_work(&first, &direct);
            }
        }
    }
    let a = start(&["--mode", "kanban", "--mission", "pick-wave"]);
    let b = start(&["--mode", "explore", "--mission", "pick-wave"]);
    same_work(&a, &b);
    assert_eq!(a.atlas.unwrap().active(), 3);
}

#[test]
fn explicit_mode_and_agent_ranges_override_presets_without_overriding_each_other() {
    let path = std::env::temp_dir().join(format!("imbusy-mode-{}.toml", std::process::id()));
    std::fs::write(&path, "mode='kanban'\nscene='parallel'\nmax_agents=4\n").unwrap();
    let cfg = |args: &[&str]| {
        let cli = CliArgs::parse_from(
            ["imbusy", "--seed", "42", "--config", path.to_str().unwrap()]
                .into_iter()
                .chain(args.iter().copied()),
        );
        ResolvedConfig::load(&cli).unwrap()
    };
    let file = App::from_config(cfg(&[]));
    assert_eq!(file.synergy_mode, SynergyMode::Kanban);
    assert!(file.sim.workers.len() <= 4);
    assert_eq!(file.atlas.unwrap().scene.id, "parallel");
    let cli = cfg(&[
        "--max-agents",
        "20",
        "--mode",
        "explore",
        "--scene",
        "software",
    ]);
    assert!(!cli.use_scene_size && cli.max_agents == 20);
    let cli = App::from_config(cli);
    assert_eq!(cli.synergy_mode, SynergyMode::World);
    assert_eq!(cli.sim.current_mission().id, "order-service");
    let legacy = App::from_config(cfg(&["--board", "stories"]));
    assert_eq!(legacy.synergy_mode, SynergyMode::Stories);
    std::fs::remove_file(path).unwrap();
    assert!(CliArgs::try_parse_from(["imbusy", "--mode", "kanban", "--board", "world"]).is_err());
}

#[test]
fn a_custom_project_uses_its_own_title_and_goal_in_both_modes() {
    let config = |mode: &str| {
        let cli = CliArgs::parse_from([
            "imbusy",
            "--config",
            "examples/custom_mission.toml",
            "--mode",
            mode,
            "--seed",
            "42",
        ]);
        App::from_config(ResolvedConfig::load(&cli).unwrap())
    };
    let mut a = config("kanban");
    let mut b = config("explore");
    same_work(&a, &b);
    for _ in 0..520 {
        a.advance(50);
        b.advance(50);
    }
    same_work(&a, &b);
    for mode in ['u', 'w', 'u'] {
        tap(&mut a, mode);
        let svg = a.render_svg_snapshot(154, 42);
        assert!(svg.contains("Book search") && svg.contains("Find a book by title"));
        assert!(!svg.contains("Order system") && !svg.contains("double click"));
    }
    tap(&mut a, 'e');
    assert!(a.switcher.as_ref().unwrap().committed_scene_idx.is_none());
    key(&mut a, KeyCode::Esc);
    tap(&mut a, 'n');
    assert_eq!(a.atlas.unwrap().scene.id, "simple");
}

#[test]
fn checkout_metrics_focus_their_project_in_both_languages() {
    for cue in ["fork", "replay", "release"] {
        for code in ["en", "zh"] {
            let mut a = start(&[
                "--scene", "rush", "--mode", "explore", "--lang", code, "--cue", cue,
            ]);
            render(&mut a, 154, 42);
            let targets = (0..154)
                .filter_map(|x| match a.hit_map.hit_test_action(x, 3) {
                    Some(AppAction::FocusProject(p)) => Some(p),
                    _ => None,
                })
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(targets, (0..6).collect());
        }
    }
}

#[test]
fn project_paging_matches_in_both_modes_and_leaves_reports_and_menus_alone() {
    for demo in ["parallel", "handoff", "rush"] {
        let mut board = start(&["--scene", demo, "--mode", "kanban", "--tour"]);
        let mut trees = start(&["--scene", demo, "--mode", "explore", "--tour"]);
        let count = board.atlas.as_ref().unwrap().scene.projects.len();
        let original = board.atlas.as_ref().unwrap().active();
        assert!(render(&mut board, 144, 40).contains("Pg↑↓"));
        let previous = AppAction::CycleProject { reverse: true };
        let next = AppAction::CycleProject { reverse: false };
        for action in [previous, next] {
            assert!((0..144).any(|x| board.hit_map.hit_test_action(x, 39) == Some(action)));
        }
        tap(&mut board, 'f');
        for (code, offset) in [
            (KeyCode::PageUp, count - 1),
            (KeyCode::PageDown, 0),
            (KeyCode::PageDown, 1),
        ] {
            key(&mut board, code);
            key(&mut trees, code);
            assert_eq!(
                board.atlas.as_ref().unwrap().active(),
                (original + offset) % count
            );
            assert_eq!(board.board_filter, BoardFilter::All);
            same_work(&board, &trees);
        }
        for app in [&mut board, &mut trees] {
            let project = app.atlas.as_ref().unwrap().active();
            key(app, KeyCode::Enter);
            assert!(app.zoomed);
            key(app, KeyCode::PageUp);
            assert_eq!(app.atlas.as_ref().unwrap().active(), project);
            key(app, KeyCode::Esc);
            for dialog in ['!', 'e', '?'] {
                tap(app, dialog);
                key(app, KeyCode::PageDown);
                key(app, KeyCode::Esc);
                assert_eq!(app.atlas.as_ref().unwrap().active(), project);
            }
        }
        same_work(&board, &trees);
    }
    let mut single = start(&["--scene", "software"]);
    assert!(!render(&mut single, 144, 40).contains("Pg↑↓"));
}

#[test]
fn picker_arrows_match_the_mode_columns_and_demo_rows() {
    use imbusy::collab::DisplayMode;
    let mut app = start(&["--scene", "software", "--mode", "kanban"]);
    tap(&mut app, 'e');
    key(&mut app, KeyCode::Down);
    for (arrow, mode) in [
        (KeyCode::Right, DisplayMode::Explore),
        (KeyCode::Left, DisplayMode::Kanban),
        (KeyCode::Right, DisplayMode::Explore),
    ] {
        // An extra press against either edge cannot open a settings tab.
        key(&mut app, arrow);
        key(&mut app, arrow);
        let sw = app.switcher.as_ref().unwrap();
        assert_eq!(sw.active_tab, SwitcherTab::Scenes);
        assert_eq!(sw.cursor, 2);
        assert_eq!(sw.demo_mode, mode);
        assert_eq!(app.synergy_mode, SynergyMode::Kanban);
        assert_eq!(app.sim.current_mission().id, "order-service");
    }
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.synergy_mode, SynergyMode::World);
    assert_eq!(app.atlas.as_ref().unwrap().scene.id, "parallel");
    tap(&mut app, 'e');
    key(&mut app, KeyCode::Tab);
    assert_ne!(
        app.switcher.as_ref().unwrap().active_tab,
        SwitcherTab::Scenes
    );
}

#[test]
fn filter_key_in_explore_opens_the_same_card_before_filtering() {
    let mut app = start(&["--scene", "rush", "--mode", "explore", "--cue", "replay"]);
    let expected = start(&["--scene", "rush", "--mode", "kanban", "--cue", "replay"]);
    tap(&mut app, 'f');
    assert_eq!(app.synergy_mode, SynergyMode::Kanban);
    assert_eq!(app.board_filter, BoardFilter::All);
    same_work(&app, &expected);
    tap(&mut app, 'f');
    assert_eq!(app.board_filter, BoardFilter::Open);
}
