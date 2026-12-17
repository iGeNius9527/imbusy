use clap::Parser;
use imbusy::{
    action::AppAction,
    app::App,
    cli::CliArgs,
    collab::{CollabSnapshot, atlas::AtlasSnapshot, inbox::Priority},
    config::ResolvedConfig,
};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

fn app(args: &[&str]) -> App {
    let cli = CliArgs::parse_from(
        ["imbusy", "--seed", "42", "-n", "24"]
            .into_iter()
            .chain(args.iter().copied()),
    );
    App::from_config(ResolvedConfig::load(&cli).unwrap())
}

fn key(a: &mut App, code: KeyCode) {
    a.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

fn type_in(a: &mut App, text: &str) {
    for c in text.chars() {
        key(a, KeyCode::Char(c));
    }
}

fn click(a: &mut App, column: u16, row: u16) {
    a.handle_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

#[test]
fn a_frozen_search_finds_both_sides_of_a_receipt_and_traces_it_back() {
    let mut a = app(&["--scene", "rush", "--cue", "replay"]);
    let clock = a.atlas.as_ref().unwrap().elapsed_ms;
    type_in(&mut a, "!");
    let list = a.inbox.as_ref().unwrap();
    assert_eq!(list.results(), 6 * 24);
    assert_eq!(list.entry(0).unwrap().priority, Priority::Repair);
    assert!(!a.advance(5_000));
    type_in(&mut a, "auth.ndj");
    // The two exchange endpoints plus the engineer repairing the import.
    let list = a.inbox.as_ref().unwrap();
    assert_eq!(list.results(), 3);
    assert_eq!(list.entry(0).unwrap().handle, "@core-rs");
    type_in(&mut a, " @qa-fuzz PCK-");
    assert!(!a.should_quit);
    let list = a.inbox.as_ref().unwrap();
    assert_eq!(list.results(), 1);
    let row = list.entry(0).unwrap();
    assert_eq!(row.company, "Northdock");
    assert!(row.files.contains("pay-guard"));
    let ticket = row.key.clone();
    key(&mut a, KeyCode::Enter);
    assert!(a.inbox.is_none());
    assert_eq!(a.sim.current_mission().id, "pick-wave");
    assert_eq!(a.focused, a.sim.release_owner());
    assert_eq!(
        CollabSnapshot::capture(&a.sim, a.focused).nodes[a.focused].ticket_key,
        ticket
    );
    type_in(&mut a, "<");
    assert_eq!(a.sim.current_mission().id, "pay-guard");
    assert_eq!(a.sim.workers[a.focused].role.handle, "@qa-fuzz");
    type_in(&mut a, ">");
    assert_eq!(a.sim.current_mission().id, "pick-wave");
    assert_eq!(a.atlas.as_ref().unwrap().elapsed_ms, clock);
    assert!(a.advance(50));
}

#[test]
fn inbox_owns_its_mouse_and_keyboard_and_respects_a_manual_pause() {
    let mut a = app(&["--scene", "rush", "--board", "kanban"]);
    assert!(a.atlas.is_some());
    type_in(&mut a, " Fzzz");
    assert!(a.paused);
    key(&mut a, KeyCode::Enter);
    assert!(a.render_svg_snapshot(80, 24).contains("No matches"));
    click(&mut a, 0, 0);
    assert!(a.inbox.is_some());
    key(&mut a, KeyCode::Esc);
    assert!(a.paused && a.inbox.is_none());
    type_in(&mut a, "!zzz");
    a.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    type_in(&mut a, "arrowpost");
    assert_eq!(a.inbox.as_ref().unwrap().results(), 24);
    key(&mut a, KeyCode::End);
    for (w, h) in [(40, 10), (80, 24), (150, 42)] {
        let svg = a.render_svg_snapshot(w, h);
        assert!(svg.contains("DEMO"));
        let (x, y) = (0..w)
            .flat_map(|x| (0..h).map(move |y| (x, y)))
            .find(|&(x, y)| a.hit_map.hit_test_action(x, y) == Some(AppAction::InboxSelect(23)))
            .unwrap();
        if w == 150 {
            click(&mut a, x, y);
        }
    }
    assert!(a.inbox.is_none() && a.paused);
    assert_eq!(a.sim.current_mission().id, "label-desk");
    assert!(!a.advance(200));
}

#[test]
fn project_trace_tracks_real_gates_and_review_reverses_the_direction() {
    let mut a = app(&["--mission", "order-service"]);
    assert!(a.atlas.is_none());
    a.dispatch(AppAction::FocusPane(0));
    type_in(&mut a, ">>");
    assert_eq!(a.sim.workers[a.focused].role.handle, "@api-go");
    type_in(&mut a, "<");
    assert_eq!(a.sim.workers[a.focused].role.handle, "@core-rs");
    type_in(&mut a, "!");
    assert_eq!(a.inbox.as_ref().unwrap().results(), 24);
    for board in ["stories", "kanban"] {
        let mut a = app(&["--scene", "rush", "--board", board, "--cue", "changes"]);
        let j = a.sim.pending_review().unwrap();
        let snapshot = AtlasSnapshot::capture(a.atlas.as_ref().unwrap(), &a.sim);
        assert_eq!(snapshot.projects[snapshot.active].review, Some(j));
        assert_eq!(a.focused, j.author);
        type_in(&mut a, "<");
        assert_eq!(Some(a.focused), j.reviewer);
        type_in(&mut a, ">");
        assert_eq!(a.focused, j.author);
    }
}

#[test]
fn the_named_world_path_has_clickable_owners_and_a_reconciled_batch() {
    let mut a = app(&["--scene", "rush", "--cue", "replay"]);
    let svg = a.render_svg_snapshot(154, 44);
    for phrase in [
        "1,200 orders",
        "expected",
        "inbox",
        "pick-wave",
        "pay-guard",
        "auth.ndj",
    ] {
        assert!(svg.contains(phrase), "{phrase}");
    }
    let s = AtlasSnapshot::capture(a.atlas.as_ref().unwrap(), &a.sim);
    let d = *s.links.iter().find(|d| d.file == "auth.ndj").unwrap();
    let endpoints = s.endpoints(d);
    for (project, worker) in endpoints {
        a.render_svg_snapshot(154, 44);
        let col = (0..154)
            .find(|&x| {
                a.hit_map.hit_test_action(x, 41)
                    == Some(AppAction::FocusAssignment { project, worker })
            })
            .unwrap();
        click(&mut a, col, 41);
        assert_eq!(
            (a.atlas.as_ref().unwrap().active(), a.focused),
            (project, worker)
        );
    }
    let mut b = app(&["--scene", "rush", "--cue", "release"]);
    let frame = b.render_svg_snapshot(154, 44);
    assert_eq!(frame.matches("One notice per tracked parcel").count(), 1);
    assert!(frame.contains("held back") && frame.contains("notified"));
}

#[test]
fn team_tree_traces_the_repair_crew_and_shows_the_actual_review_record() {
    let mut a = app(&["--scene", "rush", "--board", "stories", "--cue", "replay"]);
    let svg = a.render_svg_snapshot(80, 24);
    assert!(svg.contains("@core-rs") && svg.contains("@qa-fuzz") && svg.contains("auth.ndj"));
    assert!(!svg.contains("coherence"));
    let initial = a.focused;
    type_in(&mut a, ">");
    assert_eq!(a.sim.workers[a.focused].role.handle, "@qa-fuzz");
    type_in(&mut a, "<");
    assert_eq!(a.focused, initial);
    let mut b = app(&["--scene", "rush", "--board", "stories", "--cue", "changes"]);
    let check = b.sim.pending_review().unwrap();
    key(&mut b, KeyCode::Enter);
    let report = b.render_svg_snapshot(144, 40);
    assert!(report.contains("EVIDENCE"));
    assert!(report.contains(check.acceptance.condition));
    assert!(report.contains(check.acceptance.evidence));
    key(&mut b, KeyCode::Esc);
    let view = b.render_svg_snapshot(144, 40);
    assert!(view.contains("CHANGES") && view.contains("RELEASE REVIEW"));
    assert!(!view.contains("approved → main"));
}
