use clap::Parser;
use imbusy::{
    action::{AppAction, SwitcherTab},
    app::{App, SynergyMode},
    cli::CliArgs,
    config::ResolvedConfig,
    content::atlas::SCENES,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

fn config(args: &[&str]) -> Result<ResolvedConfig, String> {
    let cli = CliArgs::parse_from(
        ["imbusy", "-n", "8", "--seed", "42"]
            .into_iter()
            .chain(args.iter().copied()),
    );
    ResolvedConfig::load(&cli)
}

fn app(args: &[&str]) -> App {
    App::from_config(config(args).unwrap())
}

fn press(app: &mut App, key: KeyCode) {
    app.handle_key(KeyEvent::new(key, KeyModifiers::NONE));
}

fn play(app: &mut App, count: usize) {
    for _ in 0..count {
        app.advance(50);
    }
}

fn scene(app: &App) -> &'static str {
    app.atlas.as_ref().unwrap().scene.id
}

#[test]
fn scene_selection_validates_membership_and_cli_replaces_the_file_pair() {
    assert!(
        config(&["--scene", "missing"])
            .unwrap_err()
            .contains("parallel")
    );
    let error = config(&["--scene", "parallel", "--mission", "pay-guard"]).unwrap_err();
    assert!(error.contains("does not belong") && error.contains("stock-hold"));
    assert!(config(&["--showcase", "--board", "minimal"]).is_err());
    assert!(CliArgs::try_parse_from(["imbusy", "--showcase", "--tour"]).is_err());
    let solo = app(&["--board", "workflow", "--scene", "PARALLEL"]);
    assert!(solo.atlas.is_none());
    assert_eq!(solo.sim.current_mission().id, "order-hub");
    let a = app(&["--mission", "pay-guard"]);
    assert_eq!(scene(&a), "rush");
    assert_eq!(a.atlas.as_ref().unwrap().active(), 2);
    let file =
        std::env::temp_dir().join(format!("imbusy-scene-{}-control.toml", std::process::id()));
    std::fs::write(
        &file,
        "scene = 'parallel'\nmission = 'ship-notice'\nshowcase = true\n",
    )
    .unwrap();
    let path = file.to_str().unwrap();
    let a = app(&["--config", path]);
    let b = app(&["--config", path, "--scene", "simple"]);
    let c = app(&["--config", path, "--mission", "pick-wave"]);
    std::fs::remove_file(file).unwrap();
    assert_eq!(a.sim.current_mission().id, "ship-notice");
    assert_eq!(b.sim.current_mission().id, "store-video");
    assert_eq!(scene(&c), "rush");
}

#[test]
fn showcase_follows_each_repair_and_waits_for_the_whole_cast_before_moving_on() {
    let mut a = app(&["--showcase"]);
    let mut order = Vec::new();
    let mut assignments = std::collections::HashSet::new();
    // Allow one minute of work and a final review window per cast.
    for _ in 0..1_500 * SCENES.len() {
        let old = scene(&a);
        let complete = a.atlas.as_ref().unwrap().completed_at.is_some();
        a.advance(50);
        let atlas = a.atlas.as_ref().unwrap();
        if let Some(link) = atlas.recovery() {
            let (slot, worker) = link.owner(&atlas.teams(&a.sim)).unwrap();
            assert_eq!((atlas.active(), a.focused), (slot, worker));
            assignments.insert((link.file, link.repair().unwrap().verifying()));
        }
        if scene(&a) != old {
            assert!(complete);
            assert_eq!(atlas.elapsed_ms, 0);
            assert_eq!(atlas.active(), 0);
            order.push(old);
            if order.len() == SCENES.len() {
                break;
            }
        }
    }
    assert_eq!(assignments.len(), 4);
    assert_eq!(order, ["simple", "software", "parallel", "handoff", "rush"]);
    assert_eq!(scene(&a), "simple");
}

#[test]
fn browsing_then_selecting_a_smaller_cast_reuses_its_own_team_order() {
    let mut a = app(&["--scene", "parallel"]);
    play(&mut a, 200);
    let original = a.atlas.as_ref().unwrap().links.clone();
    press(&mut a, KeyCode::Char('e'));
    assert_eq!(a.switcher.as_ref().unwrap().cursor, 2);
    press(&mut a, KeyCode::Down);
    press(&mut a, KeyCode::Esc);
    assert_eq!(original, a.atlas.as_ref().unwrap().links);
    press(&mut a, KeyCode::Char('s'));
    press(&mut a, KeyCode::Char('6'));
    assert_eq!(a.switcher.as_ref().unwrap().active_tab, SwitcherTab::Scenes);
    let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
    term.draw(|frame| a.render_frame(frame)).unwrap();
    let menu = format!("{:?}", term.backend().buffer());
    for s in &SCENES {
        assert!(menu.contains(s.title), "{}", s.title);
    }
    let (x, y) = (0..24)
        .flat_map(|y| (0..80).map(move |x| (x, y)))
        .find(|&(x, y)| a.hit_map.hit_test_action(x, y) == Some(AppAction::SwitcherClickRow(3)))
        .unwrap();
    a.dispatch(a.hit_map.hit_test_action(x, y).unwrap());
    assert_eq!(scene(&a), "handoff");
    assert!(a.switcher.is_none());
    press(&mut a, KeyCode::Char('n'));
    assert_eq!(scene(&a), "rush");
    press(&mut a, KeyCode::Char('N'));
    assert_eq!(scene(&a), "handoff");
    press(&mut a, KeyCode::Right);
    assert_eq!(a.sim.current_mission().id, "stock-hold");
    let atlas = a.atlas.as_ref().unwrap();
    assert_eq!(atlas.scene.id, "handoff");
    for (team, project) in atlas.teams(&a.sim).iter().zip(atlas.scene.projects) {
        assert_eq!(team.current_mission().id, *project);
    }
}

#[test]
fn pause_and_manual_inspection_take_precedence_over_showcase() {
    let mut a = app(&["--mission", "order-service"]);
    press(&mut a, KeyCode::Char('n'));
    assert_eq!(a.synergy_mode, SynergyMode::Kanban);
    assert_eq!(scene(&a), "parallel");
    press(&mut a, KeyCode::Char('x'));
    play(&mut a, 101);
    assert_eq!(a.sim.current_mission().id, "stock-hold");
    press(&mut a, KeyCode::Char(' '));
    let frozen = a.render_svg_snapshot(144, 40);
    play(&mut a, 600);
    assert_eq!(frozen, a.render_svg_snapshot(144, 40));
    press(&mut a, KeyCode::Char(' '));
    press(&mut a, KeyCode::Down);
    let owner = a.focused;
    play(&mut a, 1200);
    assert_eq!(scene(&a), "parallel");
    assert_eq!(a.focused, owner);
    assert_eq!(a.sim.current_mission().id, "stock-hold");
    press(&mut a, KeyCode::Char('x'));
    play(&mut a, 1400);
    assert_ne!(scene(&a), "parallel");
    assert_eq!(a.synergy_mode, SynergyMode::Kanban);
}

fn render(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| app.render_frame(frame)).unwrap();
    let cells = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| cells[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_held_team_can_follow_each_input_to_its_live_sender() {
    let mut a = app(&["--scene", "rush", "--cue", "replay"]);
    a.paused = true;
    let atlas = a.atlas.as_ref().unwrap();
    let before = atlas.elapsed_ms;
    let dest = atlas.active();
    assert_eq!(dest, 3);
    let snap = imbusy::collab::atlas::AtlasSnapshot::capture(atlas, &a.sim);
    let senders: Vec<_> = snap
        .links
        .iter()
        .filter(|d| d.to == dest)
        .map(|d| snap.endpoints(*d)[0])
        .collect();
    assert_eq!(senders.len(), 2);
    for (project, worker) in senders {
        a.dispatch(AppAction::FocusAssignment { project, worker });
        assert_eq!(
            (a.atlas.as_ref().unwrap().active(), a.focused),
            (project, worker)
        );
        press(&mut a, KeyCode::Char('>'));
        assert_eq!(a.atlas.as_ref().unwrap().active(), dest);
        assert_eq!(a.focused, a.sim.release_owner());
        assert_eq!(a.atlas.as_ref().unwrap().elapsed_ms, before);
    }
}

#[test]
fn every_scene_retains_its_cast_routes_and_recovery_details_when_resized() {
    for s in &SCENES {
        for cue in ["review", "replay", "rebuild", "release"] {
            if !cue
                .parse::<imbusy::content::atlas::Cue>()
                .unwrap()
                .available_in(s)
            {
                continue;
            }
            let mut a = app(&["--mode", "explore", "--scene", s.id, "--cue", cue]);
            let initial = (a.atlas.as_ref().unwrap().active(), a.focused);
            for (w, h) in [(44, 14), (80, 24), (120, 34), (160, 44)] {
                let screen = render(&mut a, w, h);
                assert!(screen.contains("DEMO") && screen.contains("Explore"));
                let atlas = a.atlas.as_ref().unwrap();
                assert_eq!((atlas.active(), a.focused), initial);
                assert_eq!(atlas.links.len(), s.routes.len());
                let l = imbusy::content::Language::En;
                if w >= 80 {
                    for team in atlas.teams(&a.sim) {
                        let title = l.project(team.current_mission());
                        assert!(screen.contains(title), "{w}×{h} {} lost {title}", s.id);
                    }
                    assert!(screen.contains("World Tree") && screen.contains("Story Tree"));
                    assert!(screen.contains("e demos"));
                }
                if w >= 120 {
                    if let Some(d) = atlas.recovery() {
                        assert!(screen.contains(l.issue(d.file)));
                        assert!(screen.contains(l.repair(d.repair().unwrap())));
                    }
                    if cue == "release" {
                        assert!(screen.contains(s.outcome), "{} {w}", s.id);
                    }
                }
            }
        }
    }
}

#[test]
fn live_cues_seek_by_event_across_seeds_team_sizes_and_while_paused() {
    for s in SCENES
        .iter()
        .filter(|s| s.routes.iter().any(|r| r.incident.is_some()))
    {
        for n in [1, 8, 24] {
            let mut cfg = config(&["--scene", s.id]).unwrap();
            cfg.exact_agents = Some(n);
            cfg.seed = Some(200 + n as u64);
            let mut a = App::from_config(cfg);
            a.paused = true;
            let mut expected = s
                .routes
                .iter()
                .filter_map(|r| r.incident)
                .collect::<Vec<_>>();
            let mut last = 0;
            for _ in 0..2 {
                press(&mut a, KeyCode::Char('.'));
                assert!(a.paused && !a.advance(1000));
                let atlas = a.atlas.as_ref().unwrap();
                let d = atlas.recovery().unwrap();
                let repair = d.repair().unwrap();
                assert_eq!(repair.elapsed_ms, 0);
                assert!(atlas.elapsed_ms > last);
                last = atlas.elapsed_ms;
                expected.retain(|i| i.kind != repair.incident.kind);
                let owner = d.owner(&atlas.teams(&a.sim)).unwrap();
                assert_eq!((atlas.active(), a.focused), owner);
            }
            assert!(expected.is_empty());
            press(&mut a, KeyCode::Char('.'));
            let atlas = a.atlas.as_ref().unwrap();
            assert_eq!(atlas.completed_at, Some(atlas.elapsed_ms));
            assert_eq!(atlas.active(), s.finale.unwrap());
            assert!(atlas.elapsed_ms > last);
        }
    }
}

#[test]
fn named_cues_reach_the_same_revision_and_history_as_normal_playback() {
    assert!(
        config(&["--scene", "simple", "--cue", "replay"])
            .unwrap_err()
            .contains("rush")
    );
    assert!(config(&["--cue", "not-a-cue"]).is_err());
    assert_eq!(scene(&app(&["--cue", "replay"])), "rush");
    for s in &SCENES {
        let queries = [
            "handoff", "fork", "join", "review", "changes", "incident", "replay", "rebuild",
            "release",
        ]
        .into_iter()
        .filter(|q| {
            q.parse::<imbusy::content::atlas::Cue>()
                .unwrap()
                .available_in(s)
        });
        for cue in queries {
            let a = app(&["--scene", s.id, "--cue", cue]);
            let atlas = a.atlas.as_ref().unwrap();
            assert!(
                atlas
                    .cue_target(&a.sim, Some(cue.parse().unwrap()))
                    .is_some(),
                "{cue}"
            );
            let mut b = app(&["--scene", s.id]);
            play(&mut b, (atlas.elapsed_ms / 50) as usize);
            let played = b.atlas.as_ref().unwrap();
            assert_eq!(atlas.links, played.links);
            assert_eq!(atlas.history, played.history);
            assert_eq!(atlas.shipped, played.shipped);
            assert_eq!(atlas.round, played.round);
            for (x, y) in atlas.teams(&a.sim).iter().zip(played.teams(&b.sim)) {
                assert_eq!(x.review, y.review);
                assert_eq!(x.release_id(), y.release_id());
            }
        }
    }
}

#[test]
fn the_zoomed_report_keeps_the_partner_job_separate_from_local_work() {
    let mut a = app(&["--cue", "rebuild"]);
    press(&mut a, KeyCode::Enter);
    for (w, h) in [(144, 40), (80, 24)] {
        let frame = render(&mut a, w, h);
        for label in [
            "1 RUN",
            "REBUILD",
            "One tracking ID missing",
            "Recover the carrier receipt",
            "LOCAL TASK",
        ] {
            assert!(frame.contains(label), "{label} in {frame}");
        }
        assert!(!frame.contains("CI ✓"));
        assert!(frame.lines().next().unwrap().contains("8 agents"));
    }
    press(&mut a, KeyCode::Char('c'));
    play(&mut a, 80);
    for (w, h) in [(20, 6), (44, 14), (144, 40)] {
        let frame = render(&mut a, w, h);
        assert!(frame.contains("DEMO") && frame.contains("REBUILD"));
        if h >= 14 {
            assert!(frame.contains("@qa-fuzz"));
        }
    }
    play(&mut a, 80);
    assert!(!render(&mut a, 144, 40).contains(" INCIDENT "));
}

#[test]
fn paused_camera_returns_to_the_current_incident_owner() {
    let mut a = app(&["--cue", "rebuild"]);
    for expected in ["@storage", "@qa-fuzz"] {
        press(&mut a, KeyCode::Char(' '));
        assert!(a.paused);
        press(&mut a, KeyCode::Right);
        press(&mut a, KeyCode::Left);
        assert_eq!(a.sim.workers[a.focused].role.handle, expected);
        press(&mut a, KeyCode::Up);
        press(&mut a, KeyCode::End);
        assert_eq!(a.sim.workers[a.focused].role.handle, expected);
        press(&mut a, KeyCode::Char(' '));
        play(&mut a, 80);
    }
}
