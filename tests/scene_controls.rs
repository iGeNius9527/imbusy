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
            .contains("skyward")
    );
    let error = config(&["--scene", "festival", "--mission", "key-remap"]).unwrap_err();
    assert!(error.contains("does not belong") && error.contains("beat-grid"));
    assert!(config(&["--showcase", "--board", "minimal"]).is_err());
    assert!(CliArgs::try_parse_from(["imbusy", "--showcase", "--tour"]).is_err());
    let solo = app(&["--board", "workflow", "--scene", "SKYWARD"]);
    assert!(solo.atlas.is_none());
    assert_eq!(solo.sim.current_mission().id, "sky-mesh");
    let a = app(&["--mission", "light-cues"]);
    assert_eq!(scene(&a), "festival");
    assert_eq!(a.atlas.as_ref().unwrap().active(), 2);
    let file =
        std::env::temp_dir().join(format!("imbusy-scene-{}-control.toml", std::process::id()));
    std::fs::write(
        &file,
        "scene = 'festival'\nmission = 'lyric-sync'\nshowcase = true\n",
    )
    .unwrap();
    let path = file.to_str().unwrap();
    let a = app(&["--config", path]);
    let b = app(&["--config", path, "--scene", "eclipse"]);
    let c = app(&["--config", path, "--mission", "zone-flip"]);
    std::fs::remove_file(file).unwrap();
    assert_eq!(a.sim.current_mission().id, "lyric-sync");
    assert_eq!(b.sim.current_mission().id, "solar-time");
    assert_eq!(scene(&c), "cutover");
}

#[test]
fn showcase_follows_each_repair_and_waits_for_the_whole_cast_before_moving_on() {
    let mut a = app(&["--showcase"]);
    let mut order = Vec::new();
    let mut assignments = 0;
    // Allow one minute of work and a final review window per cast.
    for _ in 0..1_500 * SCENES.len() {
        let old = scene(&a);
        let complete = a.atlas.as_ref().unwrap().completed_at.is_some();
        a.advance(50);
        let atlas = a.atlas.as_ref().unwrap();
        if let Some(link) = atlas.recovery() {
            let (slot, worker) = link.owner(&atlas.teams(&a.sim)).unwrap();
            assert_eq!((atlas.active(), a.focused), (slot, worker));
            assignments += 1;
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
    assert!(assignments > 500);
    assert_eq!(
        order,
        [
            "eclipse", "festival", "cutover", "skyward", "rush", "meridian"
        ]
    );
    assert_eq!(scene(&a), "eclipse");
}

#[test]
fn browsing_canceling_and_mouse_selection_keep_six_teams_in_the_same_scene() {
    let mut a = app(&["--scene", "festival"]);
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
    assert_eq!(scene(&a), "cutover");
    assert!(a.switcher.is_none());
    press(&mut a, KeyCode::Char('n'));
    assert_eq!(scene(&a), "skyward");
    press(&mut a, KeyCode::Char('N'));
    assert_eq!(scene(&a), "cutover");
    press(&mut a, KeyCode::Char('M'));
    let atlas = a.atlas.as_ref().unwrap();
    assert_eq!(atlas.scene.id, "festival");
    for (team, project) in atlas.teams(&a.sim).iter().zip(atlas.scene.projects) {
        assert_eq!(team.current_mission().id, project.id);
    }
}

#[test]
fn pause_and_manual_inspection_take_precedence_over_showcase() {
    let mut a = app(&["--mission", "nebula-db"]);
    press(&mut a, KeyCode::Char('n'));
    assert_eq!(a.synergy_mode, SynergyMode::World);
    assert_eq!(scene(&a), "eclipse");
    press(&mut a, KeyCode::Char('x'));
    play(&mut a, 82);
    assert_eq!(a.sim.current_mission().id, "lens-array");
    press(&mut a, KeyCode::Char(' '));
    let frozen = a.render_svg_snapshot(144, 40);
    play(&mut a, 600);
    assert_eq!(frozen, a.render_svg_snapshot(144, 40));
    press(&mut a, KeyCode::Char(' '));
    press(&mut a, KeyCode::Right);
    play(&mut a, 1_200);
    assert_eq!(scene(&a), "eclipse");
    assert_eq!(a.sim.current_mission().id, "umbra-map");
    press(&mut a, KeyCode::Char('x'));
    play(&mut a, 1_400);
    assert_ne!(scene(&a), "eclipse");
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
    let mut a = app(&["--scene", "festival"]);
    play(&mut a, 240);
    a.dispatch(AppAction::FocusProject(4));
    let frame = render(&mut a, 152, 44);
    assert!(
        frame.contains("inputs received") && frame.contains("AFTER MERGE"),
        "{frame}"
    );
    for (name, dest) in [
        ("mix.opus", 1),
        ("lights.dmx", 2),
        ("lyrics.vtt", 3),
        ("show.m3u8", 5),
    ] {
        let (y, x) = frame
            .lines()
            .enumerate()
            .filter(|(y, _)| *y > 25)
            .find_map(|(y, r)| {
                let i = r.find(name)?;
                let x = r[..i].chars().count();
                Some((y, x))
            })
            .unwrap_or_else(|| panic!("{name} in {frame}"));
        assert_eq!(
            a.hit_map.hit_test_action(x as u16, y as u16),
            Some(AppAction::FocusProject(dest))
        );
    }
}

#[test]
fn every_scene_retains_its_cast_routes_and_recovery_details_when_resized() {
    use imbusy::collab::atlas::AtlasSnapshot;
    for s in &SCENES[1..] {
        let mut a = app(&["--scene", s.id, "--showcase"]);
        let mut saw_repair = false;
        let mut saw_release = false;
        for _ in 0..1_500 {
            a.advance(50);
            let atlas = a.atlas.as_ref().unwrap();
            let phase = atlas.recovery().and_then(|d| d.repair());
            let released = atlas.completed_at.is_some();
            if !released && (phase.is_none() || saw_repair) {
                continue;
            }
            if let Some(job) = phase {
                saw_repair = true;
                assert!(AtlasSnapshot::capture(atlas, &a.sim).running >= 1);
                let wide = render(&mut a, 144, 40);
                for detail in [job.label(), job.incident.failure, job.task(), job.review()] {
                    assert!(wide.contains(detail), "{detail} in {wide}");
                }
            }
            for (w, h) in [
                (20, 6),
                (44, 14),
                (54, 18),
                (80, 24),
                (89, 25),
                (116, 31),
                (144, 40),
                (176, 48),
            ] {
                let view = render(&mut a, w, h);
                assert!(view.contains("DEMO"));
                if w >= 44 {
                    for p in s.projects {
                        assert!(view.contains(p.id), "{w}x{h} lost {} in {view}", p.id);
                    }
                }
                if w >= 80 {
                    for d in s.routes {
                        assert!(view.contains(d.file), "{w}x{h} lost {} in {view}", d.file);
                    }
                    if let Some(job) = phase {
                        assert!(view.contains(job.incident.failure));
                    }
                    if released {
                        assert!(view.contains(s.outcome));
                    }
                    assert!(view.contains("e scenes"));
                    assert!(
                        view.lines().last().unwrap().contains(". cue"),
                        "{w}x{h} in {view}"
                    );
                }
            }
            if released {
                saw_release = true;
                break;
            }
        }
        assert!(saw_repair && saw_release);
    }
}

#[test]
fn live_cues_seek_by_event_across_seeds_team_sizes_and_while_paused() {
    for s in &SCENES[1..] {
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
        config(&["--scene", "eclipse", "--cue", "rollback"])
            .unwrap_err()
            .contains("cutover")
    );
    assert!(config(&["--cue", "not-a-cue"]).is_err());
    assert_eq!(scene(&app(&["--cue", "rollback"])), "cutover");
    for s in &SCENES {
        let mut queries = vec!["handoff", "fork", "release"];
        if s.finale.is_some() {
            queries.push("join");
        }
        queries.extend(
            s.routes
                .iter()
                .filter_map(|r| r.incident.map(|i| i.kind.label())),
        );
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
            assert_eq!(atlas.round, 1);
        }
    }
}

#[test]
fn the_zoomed_report_keeps_the_partner_job_separate_from_local_work() {
    let mut a = app(&["--cue", "rollback"]);
    press(&mut a, KeyCode::Enter);
    for (w, h) in [(144, 40), (80, 24)] {
        let frame = render(&mut a, w, h);
        for label in [
            "1 RUN",
            "ROLLBACK",
            "Canary lag 920 ms",
            "Restore primary and retry",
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
        assert!(frame.contains("DEMO") && frame.contains("ROLLBACK"));
        if h >= 14 {
            assert!(frame.contains("@qa-fuzz"));
        }
    }
    play(&mut a, 80);
    assert!(!render(&mut a, 144, 40).contains(" INCIDENT "));
}

#[test]
fn paused_camera_returns_to_the_current_incident_owner() {
    let mut a = app(&["--cue", "rollback"]);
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
