use clap::Parser;
use imbusy::{
    action::{AppAction, SwitcherTab},
    app::{App, SynergyMode},
    cli::CliArgs,
    collab::atlas::{AtlasSnapshot, lead},
    config::ResolvedConfig,
    content::Language,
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
    assert_eq!(default.sim.current_mission().id, "order-hub");
    let snapshot = AtlasSnapshot::capture(default.atlas.as_ref().unwrap(), &default.sim);
    assert_eq!((snapshot.orgs, snapshot.agents), (4, 48));
    let single = app("3", &["--mission", "order-service"]);
    assert_eq!(single.synergy_mode, SynergyMode::Kanban);
    assert!(single.atlas.is_none());
    let mut extra = app("3", &["--board", "atlas", "--mission", "order-service"]);
    key(&mut extra, KeyCode::Left);
    key(&mut extra, KeyCode::Right);
    assert_eq!(extra.sim.current_mission().id, "order-service");
    let atlas = extra.atlas.as_ref().unwrap();
    assert_eq!(atlas.teams(&extra.sim).len(), 1);
    assert!(atlas.links.is_empty());
}

#[test]
fn a_tour_follows_each_project_in_order_and_respects_pause() {
    let mut a = app("8", &["--tour"]);
    play(&mut a, 2000);
    let failed = render(&mut a, 146, 42);
    assert!(failed.contains("Tour") && failed.contains("Fixing"));
    key(&mut a, KeyCode::Char(' '));
    let paused = a.render_svg_snapshot(112, 32);
    assert!(paused.contains("Paused"));
    assert!(!a.advance(10_000));
    assert_eq!(paused, a.render_svg_snapshot(112, 32));
    key(&mut a, KeyCode::Char(' '));
    play(&mut a, 7000);
    for expected in [
        "stock-hold",
        "pay-guard",
        "pick-wave",
        "label-desk",
        "ship-notice",
        "order-hub",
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
    assert_eq!(a.sim.current_mission().id, "order-hub");
    key(&mut a, KeyCode::End);
    assert_eq!(a.focused, lead(&a.sim));
    key(&mut a, KeyCode::Right);
    assert_eq!(a.sim.current_mission().id, "stock-hold");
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
    assert_eq!(a.sim.current_mission().id, "stock-hold");
    key(&mut a, KeyCode::Char('o'));
    play(&mut a, 9000);
    assert_eq!(a.sim.current_mission().id, "pay-guard");
    key(&mut a, KeyCode::Char('o'));
    play(&mut a, 9000);
    assert_eq!(a.sim.current_mission().id, "pay-guard");
}

#[test]
fn branches_and_routes_select_the_correct_project_and_modals_block_clicks() {
    let mut a = app("8", &["--cue", "fork"]);
    let (w, h) = (152, 44);
    let find = |a: &App, action| {
        (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .find(|&(x, y)| a.hit_map.hit_test_action(x, y) == Some(action))
            .unwrap()
    };
    render(&mut a, w, h);
    let (x, y) = find(&a, AppAction::FocusProject(3));
    key(&mut a, KeyCode::Char('e'));
    render(&mut a, w, h);
    click(&mut a, 0, 0);
    assert!(a.switcher.is_none());
    assert_eq!(a.sim.current_mission().id, "order-hub");
    render(&mut a, w, h);
    click(&mut a, x, y);
    assert_eq!(a.sim.current_mission().id, "pick-wave");
    let screen = render(&mut a, w, h);
    assert!(screen.contains("Story Tree  ·  Packing"));
    let (x, y) = find(&a, AppAction::FocusPane(3));
    assert!(x > w / 2);
    click(&mut a, x, y);
    assert_eq!(a.focused, 3);
    assert!(a.hit_map.pane_rects.iter().all(|r| r.is_empty()));
    key(&mut a, KeyCode::Char('?'));
    render(&mut a, w, h);
    assert!(a.hit_map.hit_test_action(x, y).is_none());
    click(&mut a, x, y);
    assert!(!a.show_help);
    assert_eq!(a.focused, 3);
}

#[test]
fn previewing_the_map_never_adds_dependencies_to_a_standalone_project() {
    let mut a = app("8", &["--mission", "pick-wave", "--board", "stories"]);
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
fn common_terminal_size_shows_both_modes_and_help() {
    let mut a = app("8", &[]);
    let screen = render(&mut a, 80, 24);
    for phrase in [
        "w Kanban",
        "u Explore",
        "World Tree",
        "Story Tree",
        "b board",
        "Enter report",
        "e demos",
        "? help",
    ] {
        assert!(screen.contains(phrase), "missing {phrase}");
    }
    key(&mut a, KeyCode::Char('?'));
    let help = render(&mut a, 80, 24);
    for text in [
        "w / u / b",
        "U / y / u",
        "Kanban filters",
        "x / o",
        "! / F",
        "Space",
        "I ",
        "? / q",
        "simulated",
    ] {
        assert!(help.contains(text), "missing {text} in {help}");
    }
}

#[test]
fn the_compact_tree_keeps_projects_visible_and_scales_to_144_workers() {
    for n in ["1", "3", "8", "24"] {
        let mut a = app(n, &["--tour", "--stealth"]);
        for (w, h) in [
            (20, 6),
            (40, 14),
            (56, 28),
            (66, 18),
            (80, 24),
            (106, 34),
            (108, 34),
            (140, 42),
            (242, 60),
        ] {
            let screen = render(&mut a, w, h);
            assert!(screen.contains("DEMO"), "{w}×{h}");
            assert!(a.hit_map.pane_rects.iter().all(|r| r.is_empty()));
            if w >= 80 && h >= 24 {
                for team in a.atlas.as_ref().unwrap().teams(&a.sim) {
                    let name = Language::En.project(team.current_mission());
                    assert!(screen.contains(name), "{w}×{h} lost {name}");
                }
                assert!(screen.contains("World Tree") && screen.contains("Story Tree"));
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
    assert_eq!(portfolios, [("world", "Explore")]);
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
        let mut a = app("8", &["--board", slug, "--scene", "rush"]);
        assert_eq!(a.synergy_mode, SynergyMode::World);
        let svg = a.render_svg_snapshot(84, 24);
        assert!(svg.contains("World Tree"));
        assert!(!svg.contains("Time Atlas"));
    }
}

#[test]
fn junction_key_traces_a_fork_into_a_join_without_unpausing() {
    for n in ["1", "8", "24"] {
        let mut a = app(n, &["--scene", "rush"]);
        key(&mut a, KeyCode::Char(' '));
        key(&mut a, KeyCode::Char(','));
        let atlas = a.atlas.as_ref().unwrap();
        assert_eq!(atlas.active(), 0);
        assert!(
            atlas
                .links
                .iter()
                .any(|d| d.state == imbusy::sim::atlas::DeliveryState::InTransit(0))
        );
        let fork = render(&mut a, 144, 40);
        assert!(fork.contains("Split") && fork.contains("Paused"));
        key(&mut a, KeyCode::Char(','));
        let atlas = a.atlas.as_ref().unwrap();
        assert_eq!(atlas.active(), 3);
        assert_eq!(AtlasSnapshot::capture(atlas, &a.sim).inputs(3), (2, 2));
        let join = render(&mut a, 144, 40);
        assert!(join.contains("Combine") && join.contains("Packing"));
        assert!(a.paused);
        assert_eq!(render(&mut a, 144, 40), join);
    }
}

#[test]
fn all_six_branch_shortcuts_work_with_no_agent_tiles_or_moving_logs() {
    let mut a = app("24", &["--cue", "replay"]);
    key(&mut a, KeyCode::Char(' '));
    for i in 0..6 {
        key(&mut a, KeyCode::Char((b'1' + i as u8) as char));
        assert_eq!(a.atlas.as_ref().unwrap().active(), i);
        let screen = render(&mut a, 144, 40);
        assert!(screen.contains("144 agents") && screen.contains("One payment was reported twice"));
        assert!(a.hit_map.pane_rects.iter().all(|r| r.is_empty()));
        let idx = a.focused;
        assert!(screen.contains(Language::En.actor(a.sim.current_mission(), idx)));
        key(&mut a, KeyCode::Enter);
        render(&mut a, 144, 40);
        assert!(!a.hit_map.pane_rects[idx].is_empty());
        key(&mut a, KeyCode::Esc);
        assert_eq!(a.focused, idx);
        assert_eq!(a.synergy_mode, SynergyMode::World);
    }
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(a.synergy_mode, SynergyMode::Stories);
    key(&mut a, KeyCode::Char('u'));
    assert_eq!(a.atlas.as_ref().unwrap().active(), 5);
}

#[test]
fn story_tree_trades_crowded_transcripts_for_clickable_task_leaves() {
    let mut a = app("24", &["--board", "stories", "--mission", "order-service"]);
    for (w, h) in [(80, 24), (144, 40), (210, 60)] {
        let screen = render(&mut a, w, h);
        assert!(screen.contains("Story Tree") && screen.contains("Enter report"));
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
    for s in SCENES
        .iter()
        .filter(|s| s.projects.iter().enumerate().any(|(i, _)| s.inputs(i) > 1))
    {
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
fn a_missing_tracking_number_is_reviewed_resent_and_only_then_released() {
    let mut a = app("24", &["--cue", "rebuild"]);
    assert!(render(&mut a, 80, 24).contains("Find missing ID"));
    play(&mut a, 3000);
    assert!(render(&mut a, 80, 24).contains("Check tracking"));
    play(&mut a, 2350);
    let view = render(&mut a, 144, 40);
    assert!(view.contains("Sending 5%") && !view.contains("6/6 done"));
    play(&mut a, 2850);
    let a1 = a.atlas.as_ref().unwrap();
    assert_eq!(AtlasSnapshot::capture(a1, &a.sim).inputs(5), (2, 2));
    assert!(a1.completed_at.is_none());
    for _ in 0..500 {
        play(&mut a, 50);
        if a.atlas.as_ref().unwrap().completed_at.is_some() {
            break;
        }
    }
    let released = render(&mut a, 144, 40);
    assert!(released.contains("6/6 done") && released.contains("7 handoffs verified"));
}

#[test]
fn narrow_captions_keep_both_ends_of_the_repair_visible() {
    for (cue, from, file, to) in [
        ("replay", "Payments", "Receipts", "Packing"),
        ("rebuild", "Pickup", "Tracking numbers", "Notices"),
    ] {
        let mut a = app("24", &["--cue", cue, "--showcase"]);
        for (width, height) in [(40, 14), (44, 14), (60, 18), (68, 20), (80, 24)] {
            let screen = render(&mut a, width, height);
            let route = screen.lines().nth_back(2).unwrap();
            for part in [from, file, to] {
                assert!(route.contains(part), "{width} missing {part} in {route}");
            }
        }
    }
}

#[test]
fn a_small_team_keeps_names_and_resizes_behind_the_layout_menu() {
    let mut a = app("6", &["--board", "stories", "--mission", "order-service"]);
    let compact = render(&mut a, 80, 24);
    assert!(compact.contains("Ada Define the bug"));
    assert!(compact.contains("Leo Fix duplicates"));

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
    let mut a = app("16", &["--cue", "replay"]);
    key(&mut a, KeyCode::Char('y'));
    key(&mut a, KeyCode::Char('?'));
    let team = render(&mut a, 144, 40);
    assert!(team.contains("Story Tree") && team.contains("Select an agent"));
    assert!(!team.contains("Select a project"));
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Char('u'));
    key(&mut a, KeyCode::Char('?'));
    assert!(render(&mut a, 144, 40).contains("Select a project on the left"));
}

#[test]
fn a_relay_only_opens_its_two_outgoing_paths_after_approval() {
    use imbusy::collab::world::WorldTree;
    for n in ["1", "8", "24"] {
        let mut a = app(n, &["--scene", "rush", "--cue", "join"]);
        let project = |a: &App| {
            WorldTree::project(&AtlasSnapshot::capture(a.atlas.as_ref().unwrap(), &a.sim)).branches
                [3]
        };
        let before = project(&a);
        assert_eq!((before.accepted, before.sent), (2, 0));
        key(&mut a, KeyCode::Char(','));
        let after = project(&a);
        assert_eq!((after.accepted, after.sent), (2, 2));
        assert_eq!(
            a.sim.review.unwrap().stage,
            imbusy::sim::ReviewStage::Approved
        );
        for (width, height) in [(76, 24), (80, 40), (144, 40)] {
            let screen = render(&mut a, width, height);
            assert!(
                screen.contains("Packing")
                    && screen.contains("Pickup")
                    && screen.contains("Notices")
            );
            assert!(screen.contains("Sending"));
        }
        play(&mut a, 1750);
        assert!(render(&mut a, 144, 40).contains("Sending 58%"));
    }
}

fn buffer_at(app: &mut App, w: u16, h: u16) -> ratatui::buffer::Buffer {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| app.render_frame(f)).unwrap();
    terminal.backend().buffer().clone()
}

fn buf_row(buf: &ratatui::buffer::Buffer, x0: u16, x1: u16, y: u16) -> String {
    let mut out = String::new();
    let mut x = x0;
    while x < x1 {
        let sym = buf[(x, y)].symbol();
        out.push_str(sym);
        x += imbusy::util::display_width(sym).max(1) as u16;
    }
    out
}

fn buf_text(buf: &ratatui::buffer::Buffer, w: u16, h: u16) -> String {
    (0..h)
        .map(|y| buf_row(buf, 0, w, y))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn world_tree_plaques_show_spine_utilization_and_warning_progress_bar() {
    let mut a = app("8", &["--scene", "rush", "--cue", "replay"]);
    key(&mut a, KeyCode::Char('U'));
    assert!(a.world_only);
    let theme = a.theme();
    let buf = buffer_at(&mut a, 154, 44);
    let text = (0..44)
        .map(|y| (0..154).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("▎"), "missing active/warning left spine");
    assert!(text.contains("▏"), "missing standard left spine");
    assert!(text.contains(" · "), "missing done/total utilization");
    assert!(text.contains(" !"), "missing alert/repair marker");
    assert!(text.contains("╸"), "missing active progress frontier cap");
    let has_warn_bar = (0..44)
        .flat_map(|y| (0..154).map(move |x| (x, y)))
        .any(|(x, y)| {
            let cell = &buf[(x, y)];
            cell.symbol() == "━" && cell.fg == theme.warn
        });
    assert!(
        has_warn_bar,
        "expected warning-tinted progress bar on Fix project"
    );

    // Verify in-transit handoff wake renders deterministically when paused and in light mode.
    let mut wake = app(
        "8",
        &["--scene", "rush", "--cue", "fork", "--theme", "light"],
    );
    play(&mut wake, 600);
    key(&mut wake, KeyCode::Char('U'));
    key(&mut wake, KeyCode::Char(' '));
    let svg = wake.render_svg_snapshot(154, 44);
    assert!(wake.paused);
    assert_eq!(svg, wake.render_svg_snapshot(154, 44));
}

#[test]
fn overview_shows_phase_glyphs_and_clickable_next_badge_in_en_and_zh() {
    for (lang, glyphs, find_label, next_label) in [
        (
            "en",
            ["● Working", "◇ Review", "! Fixing", "◷ Waiting", "✓ Done"],
            "! Find work",
            "; Next",
        ),
        (
            "zh",
            ["● 进行中", "◇ 审核中", "! 处理中", "◷ 等待中", "✓ 已完成"],
            "! 查找任务",
            "; 待办",
        ),
    ] {
        let mut a = app("8", &["--scene", "rush", "--cue", "replay", "--lang", lang]);
        key(&mut a, KeyCode::Char(' '));
        let buf = buffer_at(&mut a, 154, 44);
        let screen = buf_text(&buf, 154, 44);
        for glyph in glyphs {
            assert!(
                screen.contains(glyph),
                "{lang}: missing {glyph} in {:?}",
                screen.lines().nth(2)
            );
        }
        assert!(screen.contains(find_label), "{lang}: missing {find_label}");
        assert!(screen.contains(next_label), "{lang}: missing {next_label}");
        let next_col = (0..154)
            .find(|&x| a.hit_map.hit_test_action(x, 2) == Some(AppAction::NextAttention))
            .unwrap_or_else(|| panic!("{lang}: missing NextAttention click target on overview"));
        assert!(
            (0..154).any(|x| a.hit_map.hit_test_action(x, 2) == Some(AppAction::OpenInbox)),
            "{lang}: missing OpenInbox click target on overview"
        );
        let before_ms = a.atlas.as_ref().unwrap().elapsed_ms;
        click(&mut a, next_col, 2);
        assert_eq!(a.atlas.as_ref().unwrap().elapsed_ms, before_ms);
        assert!(a.paused);
        key(&mut a, KeyCode::Char(';'));
        assert_eq!(a.atlas.as_ref().unwrap().elapsed_ms, before_ms);

        // Single-project World Tree right-hand summary pulse.
        let mut solo = app(
            "8",
            &[
                "--board",
                "world",
                "--mission",
                "order-service",
                "--lang",
                lang,
            ],
        );
        for _ in 0..120 {
            let snap = imbusy::collab::CollabSnapshot::capture(&solo.sim, solo.focused);
            if snap.triage_summary().action > 0 {
                break;
            }
            solo.advance(50);
        }
        let snap = imbusy::collab::CollabSnapshot::capture(&solo.sim, solo.focused);
        let summary = snap.triage_summary();
        let solo_buf = buffer_at(&mut solo, 144, 40);
        let solo_screen = buf_text(&solo_buf, 144, 40);
        let expected_pulse = if lang == "zh" {
            format!("● {} 进行中 · ! {} 待处理", summary.running, summary.action)
        } else {
            format!("● {} active · ! {} check", summary.running, summary.action)
        };
        assert!(
            solo_screen.contains(&expected_pulse),
            "{lang}: missing solo pulse {expected_pulse}"
        );
        let (progress_title, activity_title, check_title) = if lang == "zh" {
            ("团队进展", "最近动态", "验证方法")
        } else {
            ("Team progress", "Activity", "How to check")
        };
        assert!(solo_screen.contains(progress_title));
        assert!(solo_screen.contains(activity_title));
        assert!(solo_screen.contains(check_title));
        if summary.action > 0 {
            assert!(
                (0..40)
                    .flat_map(|y| (0..72).map(move |x| (x, y)))
                    .any(|(x, y)| {
                        solo.hit_map.hit_test_action(x, y) == Some(AppAction::NextAttention)
                    }),
                "{lang}: solo pulse should be clickable when action > 0"
            );
        }
    }
}

#[test]
fn story_tree_and_ledger_show_badges_diff_stats_and_blast_radius() {
    for (lang, blocks_word) in [("en", "Blocks "), ("zh", "影响 ")] {
        let mut a = app(
            "8",
            &[
                "--board",
                "stories",
                "--mission",
                "order-service",
                "--lang",
                lang,
            ],
        );
        let mut saw_key_gate = false;
        let mut saw_completed = false;
        let mut saw_diff = false;
        let mut saw_blast = false;
        let theme = a.theme();

        for _ in 0..400 {
            let (has_key_gate, has_completed, diff_node, blast_node) = {
                let snap = imbusy::collab::CollabSnapshot::capture(&a.sim, a.focused);
                let diff_node = snap
                    .nodes
                    .iter()
                    .find(|n| {
                        matches!(snap.assignment(n), imbusy::collab::work::Assignment::Build)
                            && (n.diff_added > 0 || n.diff_removed > 0)
                    })
                    .map(|n| (n.index, n.diff_added, n.diff_removed));
                let blast_node = snap
                    .nodes
                    .iter()
                    .find(|n| snap.is_action_root(n.index) && snap.blast_radius(n.index) > 0)
                    .map(|n| (n.index, snap.blast_radius(n.index)));
                (
                    snap.nodes.iter().any(|n| n.is_key_gate()),
                    snap.nodes.iter().any(|n| {
                        matches!(n.lifecycle, imbusy::collab::NodeLifecycle::Completed { .. })
                    }),
                    diff_node,
                    blast_node,
                )
            };
            if !saw_key_gate && has_key_gate {
                let s = render(&mut a, 176, 48);
                if s.contains(" ★") {
                    saw_key_gate = true;
                }
            }
            if !saw_completed && has_completed {
                let s = render(&mut a, 176, 48);
                if s.contains(" ✓") {
                    saw_completed = true;
                }
            }
            if !saw_diff && let Some((idx, diff_added, diff_removed)) = diff_node {
                a.focused = idx;
                let added = format!("+{diff_added}");
                let removed = format!("−{diff_removed}");
                let buf = buffer_at(&mut a, 176, 48);
                let text = (0..48)
                    .map(|y| (0..176).map(|x| buf[(x, y)].symbol()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n");
                let has_ok_plus = (0..48).any(|y| {
                    (128..176).any(|x| buf[(x, y)].symbol() == "+" && buf[(x, y)].fg == theme.ok)
                });
                let has_err_minus = (0..48).any(|y| {
                    (128..176).any(|x| buf[(x, y)].symbol() == "−" && buf[(x, y)].fg == theme.err)
                });
                if text.contains(&added) && text.contains(&removed) && has_ok_plus && has_err_minus
                {
                    saw_diff = true;
                }
            }
            if !saw_blast && let Some((idx, blast)) = blast_node {
                a.focused = idx;
                let expected = if lang == "zh" {
                    format!("{blocks_word}{blast} 项后续任务")
                } else {
                    format!("{blocks_word}{blast} tasks")
                };
                let buf = buffer_at(&mut a, 176, 48);
                let text = buf_text(&buf, 176, 48);
                let has_warn_blast = (0..48).any(|y| {
                    let row_str = buf_row(&buf, 128, 176, y);
                    row_str.contains(&expected) && (128..176).any(|x| buf[(x, y)].fg == theme.warn)
                });
                if text.contains(&expected) && has_warn_blast {
                    saw_blast = true;
                }
            }
            if saw_key_gate && saw_completed && saw_diff && saw_blast {
                break;
            }
            a.advance(100);
        }
        assert!(saw_key_gate, "{lang}: missing ★ key-gate badge");
        assert!(saw_completed, "{lang}: missing ✓ completed badge");
        assert!(saw_diff, "{lang}: missing ledger diff stats");
        assert!(saw_blast, "{lang}: missing ledger blast radius");
    }
}
