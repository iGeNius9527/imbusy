use clap::Parser;
use imbusy::{
    agents::{ALL_PERSONAS, BUILTIN_PERSONAS, ToolKind, find_persona_index},
    app::App,
    cli::CliArgs,
    config::ResolvedConfig,
    content::{CodeLang, ModalityTelemetry},
    sim::worker::TranscriptRow,
    theme::ALL_THEMES,
    ui::transcript::render_worker_transcript,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers},
    layout::Rect,
    text::Line,
};

fn session() -> App {
    let args = CliArgs::parse_from([
        "imbusy",
        "-n",
        "8",
        "--seed",
        "42",
        "--mission",
        "order-service",
    ]);
    let mut app = App::from_config(ResolvedConfig::load(&args).unwrap());
    // These fixtures edit worker 01, independently of who owns the live gate.
    app.dispatch(imbusy::action::AppAction::FocusPane(0));
    app
}

fn render(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| app.render_frame(frame)).unwrap();
    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn as_text(rows: &[Line<'_>]) -> String {
    rows.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn summary_and_status_respect_the_cell_budget_in_both_polarities() {
    let app = session();
    let mut tel = app.sim.workers[0].chrome_telemetry(app.sim.current_mission());
    tel.repo_name = "工作区/very-long-目录/源代码-and-cafe\u{301}";
    tel.branch = "feat/很长的分支名称-0123456789";
    tel.active_file = "src/组件/嵌套目录/界面.rs";
    for p in ALL_PERSONAS {
        for theme in ALL_THEMES {
            for w in [7, 8, 14, 20, 26, 30, 34, 43, 49, 64, 66, 80, 96, 126] {
                for h in 0..=8 {
                    let rows = p.render_summary(&tel, w, h, theme);
                    assert!(rows.len() <= usize::from(h), "{} {w}x{h}", p.id);
                    for row in rows.into_iter().chain([p.render_status(&tel, w, theme)]) {
                        assert!(row.width() <= usize::from(w), "{} {w}x{h}: {row}", p.id);
                    }
                }
            }
        }
    }
}

#[test]
fn layouts_report_the_same_worker_from_different_angles() {
    let app = session();
    let tel = app.sim.workers[0].chrome_telemetry(app.sim.current_mission());
    let mut summaries = std::collections::HashSet::new();
    for p in BUILTIN_PERSONAS {
        let summary = as_text(&p.render_summary(&tel, 100, 3, &ALL_THEMES[0]));
        assert!(!summary.is_empty());
        assert!(summaries.insert(summary), "duplicate summary for {}", p.id);
        assert_eq!(
            p.render_status(&tel, 100, &ALL_THEMES[0])
                .to_string()
                .split_whitespace()
                .next(),
            Some("Delivered")
        );
    }
}

#[test]
fn event_formats_preserve_failures_and_pair_source_lines_without_mutating_the_log() {
    use TranscriptRow::{ShellOut, StaticCode, Tool};
    let mut app = session();
    let w = &mut app.sim.workers[0];
    w.rows = [
        Tool {
            kind: ToolKind::Read,
            target: "src/main.rs:1..5".into(),
            added: 0,
            removed: 0,
        },
        Tool {
            kind: ToolKind::Edit,
            target: "src/main.rs".into(),
            added: 1,
            removed: 1,
        },
        StaticCode {
            lang: CodeLang::Rust,
            line_no: Some(2),
            raw: "-let n = 1;",
        },
        StaticCode {
            lang: CodeLang::Rust,
            line_no: Some(2),
            raw: "+let n = 2;",
        },
        Tool {
            kind: ToolKind::Bash,
            target: "cargo test".into(),
            added: 0,
            removed: 0,
        },
        ShellOut {
            text: "test failed",
            is_ok: false,
            is_err: true,
        },
        ShellOut {
            text: "expected 3",
            is_ok: false,
            is_err: false,
        },
    ]
    .into();
    let mut view = |id| {
        w.set_persona(find_persona_index(id).unwrap());
        as_text(&render_worker_transcript(w, 40, &ALL_THEMES[0]))
    };
    let outline = view("outline");
    assert!(outline.contains("READ │ src/main.rs") && outline.contains("L1–5"));
    let journal = view("journal");
    assert!(journal.contains("02  EDIT") && journal.contains("03  RUN"));
    let patch = view("patch");
    assert!(patch.contains("Before") && patch.contains("After"));
    assert!(
        patch
            .lines()
            .any(|line| line.contains("let n = 1;") && line.contains("let n = 2;"))
    );
    let cards = view("cards");
    assert!(
        cards.contains("failed") && cards.contains("expected 3") && cards.contains("cargo test")
    );
    assert_eq!(w.rows.len(), 7);

    w.set_persona(find_persona_index("patch").unwrap());
    app.stealth = true;
    app.zoomed = true;
    let narrow = render(&mut app, 64, 26);
    assert!(!narrow.contains("Before") && !narrow.contains("After"));
    let old = narrow
        .lines()
        .position(|line| line.contains("let n = 1;"))
        .unwrap();
    let new = narrow
        .lines()
        .position(|line| line.contains("let n = 2;"))
        .unwrap();
    assert!(old < new);
    let wide = render(&mut app, 112, 26);
    assert!(
        wide.lines()
            .any(|line| line.contains("Before") && line.contains("After"))
    );
}

#[test]
fn patch_keeps_additions_without_a_matching_deletion() {
    let mut app = session();
    let worker = &mut app.sim.workers[0];
    worker.set_persona(find_persona_index("patch").unwrap());
    worker.rows = [
        TranscriptRow::StaticCode {
            lang: CodeLang::Rust,
            line_no: Some(7),
            raw: "+let first = 1;",
        },
        TranscriptRow::StaticCode {
            lang: CodeLang::Rust,
            line_no: Some(8),
            raw: "+let next = first + 1;",
        },
    ]
    .into();

    let log = as_text(&render_worker_transcript(worker, 8, &ALL_THEMES[0]));
    assert!(!log.contains("Before") && !log.contains("After"));
    let mut rows = log.lines();
    assert!(rows.next().unwrap().contains("let first = 1;"));
    assert!(rows.next().unwrap().contains("let next = first + 1;"));
    assert!(rows.next().is_none());
}

#[test]
fn deletions_use_old_file_numbers_and_replacements_use_new_file_numbers() {
    let mut app = session();
    let w = &mut app.sim.workers[1];
    for _ in 0..300 {
        if w.tick(100).1.is_some() {
            break;
        }
    }
    let numbers = |sign| {
        w.rows
            .iter()
            .filter_map(|row| match row {
                TranscriptRow::StaticCode { raw, line_no, .. } if raw.starts_with(sign) => *line_no,
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let deleted = numbers('-');
    let added = numbers('+');
    assert!(deleted.len() >= 2 && added.len() >= 2);
    assert_eq!(deleted[1], deleted[0] + 1);
    assert_eq!(added[0], deleted[0]);
    assert_eq!(added[1], added[0] + 1);
}

#[test]
fn long_unbroken_prompt_survives_a_narrow_session() {
    let mut app = session();
    app.stealth = true;
    app.zoomed = true;
    let w = &mut app.sim.workers[0];
    w.set_persona(find_persona_index("outline").unwrap());
    w.rows = [TranscriptRow::Prompt(
        "src/目录/a-very-long-unbroken-filename/controller.rs".into(),
    )]
    .into();
    let screen = render(&mut app, 32, 24);
    assert!(screen.contains("Brief  src/") && screen.contains("controller.rs"));
}

#[test]
fn zoom_and_stealth_hide_the_workspace_but_keep_switching_and_hit_testing() {
    let mut app = session();
    app.sim.workers[0].set_persona(find_persona_index("sidebar").unwrap());
    let key = |c| Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    app.handle_event(key('z'));
    assert!(render(&mut app, 126, 38).contains("OUT  G1"));
    app.handle_event(key('c'));
    let wide = render(&mut app, 126, 38);
    assert!(wide.contains("ASSIGNMENT"));
    assert!(wide.contains("OUT  G1") && wide.contains("imbusy · DEMO"));
    assert_eq!(app.hit_map.pane_rects[0], Rect::new(0, 0, 126, 38));
    assert!(!render(&mut app, 86, 38).contains("ASSIGNMENT"));
    app.handle_event(key('p'));
    assert!(render(&mut app, 120, 38).contains("Field notes"));
    app.handle_event(key('P'));
    assert!(app.zoomed && app.stealth);
    assert_eq!(app.sim.workers[0].persona().id, "sidebar");
    app.handle_event(Event::Key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)));
    let next = render(&mut app, 120, 38);
    assert!(next.contains("imbusy · DEMO"));
    assert_eq!(app.hit_map.pane_rects[1], Rect::new(0, 0, 120, 38));
    assert_eq!(app.hit_map.pane_rects[0], Rect::default());
    app.handle_event(key('c'));
    app.handle_event(key('z'));
    assert!(!app.stealth && !app.zoomed);
}

#[test]
fn elapsed_time_includes_existing_streams_and_stops_while_waiting() {
    let mut app = session();
    let mission = app.sim.current_mission().clone();
    let active = app
        .sim
        .workers
        .iter_mut()
        .find(|w| w.dag_state.is_key_gate())
        .unwrap();
    let initial = active.turn_elapsed_ms;
    assert!(initial > 1000);
    active.tick(100);
    assert_eq!(active.turn_elapsed_ms, initial + 100);
    active.activate_from_gate("G2", true, 0, None, &mission);
    assert_eq!(active.turn_elapsed_ms, 0);
    let waiting = app
        .sim
        .workers
        .iter_mut()
        .find(|w| w.dag_state.is_waiting())
        .unwrap();
    waiting.tick(1000);
    assert_eq!(waiting.turn_elapsed_ms, 0);
}

#[test]
fn assignment_streams_in_place_once_without_an_input_box() {
    let mut app = session();
    app.zoomed = true;
    app.stealth = true;
    let mission = app.sim.current_mission().clone();
    let w = &mut app.sim.workers[0];
    w.rows.clear();
    w.set_persona(find_persona_index("outline").unwrap());
    w.activate_from_gate("G2", false, 0, None, &mission);
    w.tick(150);
    let Some((TranscriptRow::Prompt(text), n)) = w.active_streaming_row() else {
        panic!("expected an incoming prompt");
    };
    let partial = text.chars().take(n).collect::<String>();
    assert!(n > 0 && n < text.chars().count());
    let typing = render(&mut app, 110, 32);
    // The title and brief can start with the same task name. Count the log only.
    assert_eq!(
        typing
            .lines()
            .skip(1)
            .filter(|l| l.contains(&partial))
            .count(),
        1
    );
    assert!(
        typing
            .lines()
            .take(10)
            .any(|line| line.contains(&format!("Brief  {partial}▍")))
    );
    for _ in 0..80 {
        let w = &mut app.sim.workers[0];
        w.tick(50);
        if matches!(w.rows.back(), Some(TranscriptRow::Prompt(_))) {
            break;
        }
    }
    let submitted = render(&mut app, 110, 32);
    assert_eq!(
        submitted
            .lines()
            .skip(1)
            .filter(|l| l.contains(&partial))
            .count(),
        1
    );
    assert!(
        submitted
            .lines()
            .take(10)
            .any(|line| line.contains(&partial))
    );
    assert!(submitted.contains("Brief  "));
    assert_eq!(submitted.matches("Brief  ").count(), 1);
}

#[test]
fn published_ids_are_unique_and_all_report_sizes_keep_the_demo_label() {
    let keys = ALL_PERSONAS
        .iter()
        .map(|p| p.id)
        .collect::<Vec<_>>()
        .join(",");
    let args = CliArgs::parse_from(["imbusy", "--personas", &keys]);
    let cfg = ResolvedConfig::load(&args).unwrap();
    assert_eq!(
        cfg.allowed_personas,
        (0..ALL_PERSONAS.len()).collect::<Vec<_>>()
    );
    let mut app = session();
    assert!(render(&mut app, 100, 30).contains("DEMO"));
    app.stealth = true;
    assert!(render(&mut app, 80, 25).contains("DEMO"));
    app.zoomed = true;
    for (i, p) in ALL_PERSONAS.iter().enumerate() {
        app.sim.workers[0].set_persona(i);
        for (w, h) in [(20, 6), (47, 16), (130, 40)] {
            let screen = render(&mut app, w, h);
            assert!(screen.contains("imbusy · DEMO"), "{} {w}x{h}", p.id);
        }
        let svg = app.render_svg_snapshot(132, 38);
        assert!(svg.contains("imbusy DEMO") && svg.contains("Work report"));
        assert!(svg.contains(p.id), "missing report style {}", p.id);
    }
}

#[test]
fn a_new_command_does_not_inherit_an_earlier_outcome() {
    let mut app = session();
    let mission = app.sim.current_mission().clone();
    let worker = &mut app.sim.workers[0];
    worker.set_persona(find_persona_index("cards").unwrap());
    let command = |name: &str| TranscriptRow::Tool {
        kind: ToolKind::Bash,
        target: name.into(),
        added: 0,
        removed: 0,
    };
    worker.rows = [
        command("first check"),
        TranscriptRow::ShellOut {
            text: "ok",
            is_ok: true,
            is_err: false,
        },
        command("retry"),
    ]
    .into();
    let tel = worker.chrome_telemetry(&mission);
    assert_eq!(tel.recent.latest_command, Some("retry"));
    assert_eq!(tel.recent.latest_result, None);
    assert_eq!(tel.recent.commands, 2);
    worker.rows.push_back(TranscriptRow::ShellOut {
        text: "bad checksum",
        is_ok: false,
        is_err: true,
    });
    assert_eq!(
        worker.chrome_telemetry(&mission).recent.latest_result,
        Some(false)
    );
    worker.scroll_up = 1;
    let recent = worker.chrome_telemetry(&mission).recent;
    assert_eq!(recent.latest_result, None);
    assert_eq!(recent.levels.last(), Some(&5));
    let history = as_text(&render_worker_transcript(worker, 30, &ALL_THEMES[0]));
    assert!(
        history.contains("retry")
            && !history.contains("failed")
            && !history.contains("bad checksum")
    );
}

#[test]
fn review_totals_use_only_the_edits_in_history() {
    let mut app = session();
    let mission = app.sim.current_mission().clone();
    let worker = &mut app.sim.workers[0];
    worker.set_persona(find_persona_index("patch").unwrap());
    let edit = |added, removed| TranscriptRow::Tool {
        kind: ToolKind::Edit,
        target: "src/wal.rs".into(),
        added,
        removed,
    };
    worker.rows = [edit(16, 4), edit(2, 1)].into();
    for (scroll, added, removed) in [(0, 18, 5), (1, 16, 4), (2, 0, 0)] {
        worker.scroll_up = scroll;
        let tel = worker.chrome_telemetry(&mission);
        let summary = worker
            .persona()
            .render_summary(&tel, 100, 2, &ALL_THEMES[0]);
        assert!(as_text(&summary).contains(&format!("+{added} -{removed}")));
    }
}

#[test]
fn boards_and_live_reports_agree_after_prewarm_and_during_delivery() {
    let mut app = session();
    let mut saw_edit = false;
    for _ in 0..500 {
        for w in &app.sim.workers {
            let e = w.chrome_telemetry(app.sim.current_mission()).recent;
            saw_edit |= e.added > 0;
            assert_eq!(
                w.modality_telemetry,
                ModalityTelemetry::CodeDiff {
                    added: e.added,
                    removed: e.removed
                }
            );
        }
        app.sim.tick(100);
    }
    assert!(saw_edit);
}
