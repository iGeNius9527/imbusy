use clap::Parser;
use imbusy::{
    action::AppAction,
    app::App,
    cli::CliArgs,
    collab::{CollabSnapshot, atlas::AtlasSnapshot, board::Board, work::Assignment},
    config::ResolvedConfig,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

fn app(cue: &str, n: &str, theme: &str) -> App {
    let cli = CliArgs::parse_from([
        "imbusy", "--seed", "42", "--theme", theme, "-n", n, "--scene", "rush", "--cue", cue,
        "--board", "kanban",
    ]);
    App::from_config(ResolvedConfig::load(&cli).unwrap())
}

fn snapshot(a: &App) -> CollabSnapshot<'_> {
    let mut s = CollabSnapshot::capture(&a.sim, a.focused);
    s.atlas = Some(AtlasSnapshot::capture(a.atlas.as_ref().unwrap(), &a.sim));
    s
}

fn key(a: &mut App, code: KeyCode) {
    a.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

#[test]
fn each_release_duty_moves_one_card_and_preserves_the_local_job() {
    for (cue, n, lane) in [
        ("replay", "24", 1),
        ("review", "24", 2),
        ("review", "1", 2),
        ("changes", "24", 1),
        ("release", "24", 3),
    ] {
        let a = app(cue, n, "ink");
        let s = snapshot(&a);
        let b = Board::project(&s);
        let mut members = b.lanes.iter().flatten().copied().collect::<Vec<_>>();
        members.sort_unstable();
        assert_eq!(members, (0..s.nodes.len()).collect::<Vec<_>>());
        assert!(b.lanes[lane].contains(&a.focused), "{cue} {b:?}");
        let selected = &s.nodes[a.focused];
        assert_eq!(selected.lane, imbusy::collab::FlowLane::MergedDone);
        match cue {
            "release" => assert_eq!(b.lanes[3].len(), s.nodes.len()),
            "replay" => {
                assert!(matches!(s.assignment(selected), Assignment::Repair(_)));
                assert_eq!(b.lanes[0].len(), 1);
                assert_eq!(b.lanes[3].len(), 22);
            }
            _ => {
                assert!(matches!(s.assignment(selected), Assignment::Check(_)));
                assert_eq!(b.lanes[3].len(), s.nodes.len() - 1);
            }
        }
    }
}

#[test]
fn even_a_full_done_column_keeps_the_selected_card_readable_and_clickable() {
    for (w, h, theme) in [(44, 14, "ink"), (80, 24, "paper"), (146, 40, "ink")] {
        let mut app = app("release", "24", theme);
        key(&mut app, KeyCode::Char(' '));
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        let start = app.focused;
        for step in 0..24 {
            term.draw(|f| app.render_frame(f)).unwrap();
            assert_eq!(app.focused, (start + step) % 24);
            assert!(app.hit_map.pane_rects.iter().all(|r| r.is_empty()));
            let buf = term.backend().buffer();
            let (x, y) = (2..h - 2)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .find(|&(x, y)| {
                    app.hit_map.hit_test_action(x, y) == Some(AppAction::FocusPane(app.focused))
                        && (w < 72 || buf[(x, y)].symbol() == "▸")
                })
                .unwrap_or_else(|| panic!("missing slot {} at {w}×{h}", app.focused + 1));
            for offset in [1, 4] {
                let cell = &buf[(x + offset, y)];
                assert_ne!(cell.fg, cell.bg, "illegible card at {w}×{h}");
            }
            key(&mut app, KeyCode::Tab);
        }
        assert_eq!(app.focused, start);
    }
}

#[test]
fn arrows_skip_empty_lanes_and_the_selection_survives_board_changes() {
    let mut a = app("replay", "24", "ink");
    let board = Board::project(&snapshot(&a));
    assert!(board.lanes[2].is_empty());
    key(&mut a, KeyCode::Right);
    assert_eq!(a.focused, board.lanes[3][0]);
    key(&mut a, KeyCode::Up);
    let last = *board.lanes[3].last().unwrap();
    assert_eq!(a.focused, last);
    key(&mut a, KeyCode::Char('y'));
    let svg = a.render_svg_snapshot(80, 24);
    assert!(svg.contains("DEPENDENCY TREE"));
    assert_eq!(a.focused, last);
    for project in 0..6 {
        assert!(
            (0..80)
                .any(|x| a.hit_map.hit_test_action(x, 2) == Some(AppAction::FocusProject(project)))
        );
    }
    for slot in 0..24 {
        assert!(
            (4..20).any(|y| (0..80)
                .any(|x| a.hit_map.hit_test_action(x, y) == Some(AppAction::FocusPane(slot)))),
            "leaf {slot}"
        );
    }
    key(&mut a, KeyCode::Char('w'));
    key(&mut a, KeyCode::Down);
    assert_eq!(a.focused, board.lanes[3][0]);
    key(&mut a, KeyCode::End);
    assert_eq!(a.focused, board.lanes[1][0]);
}
