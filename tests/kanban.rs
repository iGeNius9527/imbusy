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
    s.lang = a.lang;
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
    assert!(svg.contains("Story Tree"));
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

fn render_text(a: &mut App, w: u16, h: u16) -> (ratatui::buffer::Buffer, String) {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| a.render_frame(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let mut out = String::new();
    for y in 0..h {
        let mut x = 0;
        while x < w {
            let sym = buf[(x, y)].symbol();
            out.push_str(sym);
            x += imbusy::util::display_width(sym).max(1) as u16;
        }
        out.push('\n');
    }
    (buf, out)
}

fn assert_action_cells_legible(
    a: &App,
    buf: &ratatui::buffer::Buffer,
    y: u16,
    w: u16,
    target: AppAction,
) {
    let mut found = false;
    let mut x = 0;
    while x < w {
        let cell = &buf[(x, y)];
        let step = imbusy::util::display_width(cell.symbol()).max(1) as u16;
        if a.hit_map.hit_test_action(x, y) == Some(target) {
            found = true;
            assert_ne!(
                cell.fg,
                cell.bg,
                "illegible cell '{}' at ({x}, {y})",
                cell.symbol()
            );
        }
        x += step;
    }
    assert!(found, "missing hit target {target:?} on row {y}");
}

#[test]
fn software_kanban_surfaces_files_diffs_upstream_progress_and_blast_radius() {
    for theme in ["ink", "paper"] {
        let cli = CliArgs::parse_from([
            "imbusy", "--seed", "42", "--theme", theme, "--scene", "software", "--mode", "kanban",
        ]);
        let mut a = App::from_config(ResolvedConfig::load(&cli).unwrap());
        let mut saw_diff = false;
        let mut saw_upstream_pct = false;
        let mut saw_blast = false;
        for _ in 0..400 {
            a.advance(50);
            let s = snapshot(&a);
            if s.nodes.iter().any(|n| n.diff_added + n.diff_removed > 0) {
                saw_diff = true;
            }
            if s.nodes
                .iter()
                .any(|n| s.upstream_progress(n.index).is_some_and(|(_, p)| p > 0))
            {
                saw_upstream_pct = true;
            }
            if s.nodes
                .iter()
                .any(|n| s.is_action_root(n.index) && s.blast_radius(n.index) > 0)
            {
                saw_blast = true;
            }
            if saw_diff && saw_upstream_pct && saw_blast {
                break;
            }
        }
        assert!(saw_diff, "expected diff edits in software sim");
        assert!(saw_upstream_pct, "expected active upstream progress");
        assert!(saw_blast, "expected action root with blast radius");
        key(&mut a, KeyCode::Char(' '));

        for (zh, action_text, next_text, blast_word, check_word, acc_ledger, next_tasks_word) in [
            (
                false,
                "needs check",
                "; Next issue",
                "Blocks ",
                "How to check:",
                "Acceptance",
                "Next tasks ·",
            ),
            (
                true,
                "项待处理",
                "; 下一待办",
                "影响 ",
                "验证:",
                "验收标准",
                "后续任务 ·",
            ),
        ] {
            if zh {
                key(&mut a, KeyCode::Char('I'));
            }
            // Wide layout (144×40): full telemetry, triage pill, Next issue chip & handoff deck.
            let (buf, screen) = render_text(&mut a, 144, 40);
            let s = snapshot(&a);
            let header = screen.lines().next().unwrap();
            assert!(
                header.contains(action_text),
                "{theme} zh={zh}: missing '{action_text}' in header: {header}"
            );
            assert_action_cells_legible(&a, &buf, 0, 144, AppAction::NextAttention);
            assert!(
                screen.contains(next_text),
                "{theme} zh={zh}: missing '{next_text}'"
            );
            assert_action_cells_legible(&a, &buf, 3, 144, AppAction::NextAttention);
            assert!(
                screen.contains(check_word),
                "{theme} zh={zh}: missing '{check_word}' in handoff deck"
            );
            assert!(
                screen.contains(acc_ledger),
                "{theme} zh={zh}: missing '{acc_ledger}' in ledger row"
            );
            assert!(
                !screen.contains(if zh { "验收:" } else { "Acceptance:" }),
                "{theme} zh={zh}: duplicate acceptance line in handoff deck"
            );
            if zh {
                for raw in ["THINK ", "READ ", "DIFF ", "DOC ", "TEST ", "SYNC "] {
                    assert!(
                        !screen.contains(raw),
                        "{theme} zh={zh}: leaked raw English phase badge '{raw}'"
                    );
                }
            }
            assert!(
                screen.contains(blast_word),
                "{theme} zh={zh}: missing '{blast_word}' blast radius"
            );
            let has_file = s
                .nodes
                .iter()
                .any(|n| !n.short_file.is_empty() && screen.contains(n.short_file));
            assert!(has_file, "{theme} zh={zh}: missing isolated short_file");
            let has_diff = s.nodes.iter().any(|n| {
                n.diff_added + n.diff_removed > 0
                    && screen.contains(&format!("+{} −{}", n.diff_added, n.diff_removed))
            });
            assert!(has_diff, "{theme} zh={zh}: missing diff telemetry");
            let has_upstream_pct = s.nodes.iter().any(|n| {
                s.upstream_progress(n.index).is_some_and(|(up, p)| {
                    p > 0
                        && screen.contains(&format!("{} · {p}%", s.lang.actor(s.mission, up.index)))
                })
            });
            assert!(
                has_upstream_pct,
                "{theme} zh={zh}: missing upstream progress percentage"
            );
            assert!(
                screen.contains('▏') && screen.contains('▎'),
                "{theme} zh={zh}: missing card/handoff rails"
            );
            // Focus the action root so the handoff right pane displays the blast-radius count.
            let root = s
                .nodes
                .iter()
                .find(|n| s.is_action_root(n.index) && s.blast_radius(n.index) > 0)
                .unwrap()
                .index;
            let blast_n = s.blast_radius(root);
            let non_root = s
                .nodes
                .iter()
                .find(|n| !s.is_action_root(n.index))
                .unwrap()
                .index;
            a.dispatch(AppAction::FocusPane(non_root));
            let (_, non_root_screen) = render_text(&mut a, 144, 40);
            let stage_label = if zh { "阶段:" } else { "Stage:" };
            assert!(
                non_root_screen.contains(stage_label),
                "{theme} zh={zh}: missing '{stage_label}' on non-root handoff center pane"
            );
            a.dispatch(AppAction::FocusPane(root));
            let (_, root_screen) = render_text(&mut a, 144, 40);
            assert!(
                root_screen.contains(next_tasks_word),
                "{theme} zh={zh}: missing '{next_tasks_word}' on action root"
            );
            let root_blast = if zh {
                format!("影响 {blast_n} 项后续任务")
            } else {
                format!("Blocks {blast_n} downstream")
            };
            assert!(
                root_screen.contains(&root_blast),
                "{theme} zh={zh}: missing '{root_blast}' in handoff center pane"
            );

            // Compact layout (80×24): focused card remains readable and clickable without clipping.
            let (small_buf, _) = render_text(&mut a, 80, 24);
            let focused = a.focused;
            let (fx, fy) = (2..22)
                .flat_map(|y| (0..80).map(move |x| (x, y)))
                .find(|&(x, y)| {
                    a.hit_map.hit_test_action(x, y) == Some(AppAction::FocusPane(focused))
                        && small_buf[(x, y)].symbol() == "▸"
                })
                .unwrap_or_else(|| panic!("{theme} zh={zh}: missing focused card at 80×24"));
            for offset in [1, 4] {
                let cell = &small_buf[(fx + offset, fy)];
                assert_ne!(cell.fg, cell.bg, "{theme} zh={zh}: illegible at 80×24");
            }
            if zh {
                key(&mut a, KeyCode::Char('I'));
            }
        }
    }
}

#[test]
fn header_shows_review_triage_pill_and_routes_click_to_next_attention() {
    for theme in ["ink", "paper"] {
        let cli = CliArgs::parse_from([
            "imbusy", "--seed", "42", "--theme", theme, "--scene", "software", "--cue", "review",
            "--board", "kanban",
        ]);
        let mut a = App::from_config(ResolvedConfig::load(&cli).unwrap());
        key(&mut a, KeyCode::Char(' '));
        for (zh, label) in [(false, "in review"), (true, "项待核对")] {
            if zh {
                key(&mut a, KeyCode::Char('I'));
            }
            let (buf, screen) = render_text(&mut a, 144, 40);
            let header = screen.lines().next().unwrap();
            assert!(
                header.contains(label),
                "{theme} zh={zh}: missing '{label}' in header: {header}"
            );
            assert_action_cells_legible(&a, &buf, 0, 144, AppAction::NextAttention);
            let click_x = (0..144)
                .find(|&x| a.hit_map.hit_test_action(x, 0) == Some(AppAction::NextAttention))
                .unwrap();
            a.dispatch(a.hit_map.hit_test_action(click_x, 0).unwrap());
            let s = snapshot(&a);
            assert!(
                s.triage_summary().review > 0
                    || s.atlas.as_ref().unwrap().triage_summary().review > 0
            );
            let focused = &s.nodes[a.focused];
            assert!(
                s.is_action_root(focused.index)
                    || s.assignment(focused).lane(focused)
                        == imbusy::collab::FlowLane::VerifyingHandoff
            );
            if zh {
                key(&mut a, KeyCode::Char('I'));
            }
        }
    }
}
