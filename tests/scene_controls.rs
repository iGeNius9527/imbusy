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
    for _ in 0..5_000 {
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
        ["eclipse", "festival", "cutover", "skyward", "meridian"]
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
    assert_eq!(a.synergy_mode, SynergyMode::Atlas);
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
