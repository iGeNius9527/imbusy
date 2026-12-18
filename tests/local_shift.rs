use clap::Parser;
use imbusy::{
    action::AppAction,
    app::{App, CollabViewHandle},
    cli::CliArgs,
    config::ResolvedConfig,
    content::Language,
    local::{HISTORY_SECONDS, Ledger, Profile},
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

fn work(extra: &[&str]) -> App {
    let args = CliArgs::try_parse_from(
        [
            "imbusy",
            "--config",
            "config/config.example.toml",
            "--seed",
            "42",
        ]
        .into_iter()
        .chain(extra.iter().copied()),
    )
    .unwrap();
    App::from_config(ResolvedConfig::load(&args).unwrap())
}
fn visible(app: &mut App, w: u16, h: u16) -> String {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| app.render_frame(f)).unwrap();
    term.backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol().trim())
        .collect::<String>()
}
fn key(app: &mut App, k: KeyCode) {
    app.handle_key(KeyEvent::new(k, KeyModifiers::NONE));
}
fn ledger(app: &App) -> &Ledger {
    app.atlas.as_ref().unwrap().ledger.as_ref().unwrap()
}

#[test]
fn quantities_balance_and_restart_only_with_the_team() {
    for (profile, count, volume) in [
        ("warehouse", 5, 120),
        ("receiving", 1, 1),
        ("packing", 2, 99_999),
        ("support", 3, 61),
        ("sales", 4, 32),
        ("office", 24, 53),
    ] {
        let mut app = work(&[
            "--profile",
            profile,
            "--volume",
            &volume.to_string(),
            "-n",
            &count.to_string(),
        ]);
        let [a, b] = ledger(&app).owners;
        let mut finished = false;
        for _ in 0..3000 {
            let prev = ledger(&app).latest();
            let batch = ledger(&app).batch;
            app.advance(50);
            let atlas = app.atlas.as_ref().unwrap();
            let book = ledger(&app);
            let step = book.latest();
            assert_eq!(book.batch, atlas.round);
            assert_eq!(step.total, volume);
            assert_eq!(step.checked + step.pending() + step.untouched(), volume);
            assert!(step.checked <= step.logged && step.logged <= volume);
            assert_eq!(step.logged, volume * u32::from(step.log_pct) / 100);
            assert_eq!(step.checked, volume * u32::from(step.check_pct) / 100);
            assert!(book.history().len() <= HISTORY_SECONDS);
            if book.batch != batch {
                assert!(finished);
                assert_eq!(step.second, 0);
                assert_eq!(book.history().len(), 1);
                assert!(!atlas.shipped[0]);
                finished = false;
                if batch >= 2 {
                    break;
                }
            } else {
                assert!(prev.checked <= step.checked && prev.logged <= step.logged);
                assert!(step.log_pct >= app.sim.workers[a].task_progress_pct());
                assert!(step.check_pct >= app.sim.workers[b].task_progress_pct());
            }
            if atlas.shipped[0] {
                assert!(app.sim.dag.convergence_hold_ms > 0);
                assert_eq!(step.checked, volume);
                finished = true;
            }
            if count == 5 && app.sim.workers[4].task_progress_pct() > 0 {
                assert_eq!(app.sim.workers[3].task_progress_pct(), 100);
            }
        }
        assert!(ledger(&app).batch >= 3, "{profile} did not restart");
    }
}

#[test]
fn both_views_and_the_mouse_inspector_read_the_same_batch() {
    use KeyCode::*;
    let mut app = work(&["--profile", "warehouse", "--lang", "zh"]);
    for _ in 0..164 {
        app.advance(50);
    }
    let before = ledger(&app).latest();
    assert!(before.pending() > 0 && before.checked > 0);
    let focused = app.focused;
    for view in [CollabViewHandle::Kanban, CollabViewHandle::World] {
        assert_eq!(app.synergy_mode, view);
        let display = visible(&mut app, 100, 26);
        assert!(display.contains("120库位"));
        assert!(display.contains(&format!(
            "已核对{}待复核{}未开始{}",
            before.checked,
            before.pending(),
            before.untouched()
        )));
        assert!(!display.contains("家公司"));
        assert_eq!(app.focused, focused);
        key(&mut app, Char('b'));
    }
    assert_eq!(before, ledger(&app).latest());
    key(&mut app, Enter);
    let screen = visible(&mut app, 100, 26);
    for term in [
        "库存盘点",
        "回看读数",
        "如何计算",
        "向下取整",
        "模拟说明",
        "清点货架实物",
        "核对库存账",
        "00:08",
    ] {
        assert!(screen.contains(term), "{term}");
    }
    assert!(!app.paused && !app.advance(200));
    let point = ledger(&app).history()[0];
    let hit = app.hit_map.hit_test_action(26, 4).unwrap();
    assert_eq!(hit, AppAction::InspectSample(0));
    app.dispatch(hit);
    let check = |app: &mut App, at: usize| {
        let step = ledger(app).history()[at];
        let s = visible(app, 100, 26);
        assert!(s.contains(&format!(
            "{}库位={}已核对+{}待复核+{}未开始",
            step.total,
            step.checked,
            step.pending(),
            step.untouched()
        )));
    };
    check(&mut app, 0);
    assert_ne!(point, before);
    key(&mut app, Right);
    check(&mut app, 1);
    key(&mut app, End);
    check(&mut app, 8);
    key(&mut app, Left);
    check(&mut app, 7);
    key(&mut app, Up);
    assert_ne!(app.focused, focused);
    assert_eq!(before, ledger(&app).latest());
    key(&mut app, Esc);
    assert!(!app.zoomed && app.advance(50));
    key(&mut app, Char(' '));
    key(&mut app, Enter);
    key(&mut app, Enter);
    assert!(app.paused && !app.advance(50));
}

#[test]
fn reports_are_localized_business_work_at_terminal_breakpoints() {
    for p in Profile::BUSINESS {
        let mut app = work(&["--profile", p.id(), "--volume", "99999"]);
        for _ in 0..64 {
            app.advance(50);
        }
        for l in [Language::Zh, Language::En] {
            app.lang = l;
            for state in ['w', 'u', 'z'] {
                key(&mut app, KeyCode::Char(state));
                for (w, h) in [
                    (20, 6),
                    (28, 11),
                    (41, 12),
                    (46, 14),
                    (63, 19),
                    (80, 24),
                    (112, 32),
                    (160, 47),
                ] {
                    let screen = visible(&mut app, w, h);
                    for forbidden in [
                        "@core",
                        "cargo",
                        "src/",
                        "API/SDK",
                        "GitHub",
                        "@qa",
                        "Tests",
                        "测试",
                        "家公司",
                        "company",
                    ] {
                        assert!(
                            !screen.contains(forbidden),
                            "{forbidden} in {w}x{h} for {state}"
                        );
                    }
                    if w >= 80 {
                        assert!(screen.contains("99999"));
                        assert!(screen.contains(p.unit(l)));
                    }
                }
            }
        }
    }
}

#[test]
fn switching_to_the_demo_and_back_keeps_the_two_clocks_separate() {
    let mut app = work(&["--profile", "packing"]);
    let local = app.sim.mission_idx;
    let software = app
        .sim
        .missions
        .iter()
        .position(|m| m.id == "order-service")
        .unwrap();
    app.dispatch(AppAction::SelectMission(software));
    assert!(app.atlas.as_ref().unwrap().ledger.is_none());
    app.dispatch(AppAction::SelectMission(local));
    assert_eq!(ledger(&app).latest().second, 0);
    assert_eq!(app.sim.workers.len(), 5);
    app.advance(2000);
    app.dispatch(AppAction::AddAgent);
    assert_eq!(app.sim.workers.len(), 6);
    assert_eq!(ledger(&app).history().len(), 1);
    for ch in ['g', 'B', 'v', 'p', 'x'] {
        key(&mut app, KeyCode::Char(ch));
        assert!(!visible(&mut app, 120, 34).contains("src/"));
    }
}

#[test]
fn my_work_is_editable_and_replaces_only_the_local_slot() {
    use KeyCode::*;
    let mut app = work(&["--mode", "explore", "--scene", "handoff"]);
    let count = app.sim.missions.len();
    let before = visible(&mut app, 80, 24);
    assert!(before.contains("LMywork"));
    key(&mut app, Char('e'));
    key(&mut app, Left);
    key(&mut app, Char('L'));
    assert!(app.switcher.is_none());
    for code in [Down, Down, Char('v'), Char('0'), Enter] {
        key(&mut app, code);
    }
    assert!(app.setup.as_ref().unwrap().error.is_some());
    key(&mut app, Backspace);
    for code in [Char('6'), Char('4'), Enter, Right] {
        key(&mut app, code);
    }
    for (n, label) in [('0', "晚班交运"), ('1', "分拣加急订单")] {
        key(&mut app, Char(n));
        for c in label.chars() {
            key(&mut app, Char(c));
        }
        key(&mut app, Enter);
    }
    key(&mut app, Char('I'));
    let preview = visible(&mut app, 80, 24);
    for label in ["拣货打包", "晚班交运", "分拣加急订单", "按单拣货", "65包裹"]
    {
        assert!(preview.contains(label), "{label}");
    }
    key(&mut app, Enter);
    assert_eq!(app.sim.missions.len(), count + 1);
    assert_eq!(app.synergy_mode, CollabViewHandle::Kanban);
    let plan = app.sim.current_mission().local.as_ref().unwrap();
    assert_eq!(plan.task(Language::En, 0), "分拣加急订单");
    assert_eq!(plan.task(Language::En, 1), "Pick the items");
    assert_eq!(ledger(&app).latest().total, 65);
    for _ in 0..30 {
        app.advance(50);
    }
    let before = ledger(&app).latest();
    for code in [Char('L'), Char('b'), Enter] {
        key(&mut app, code);
    }
    assert_eq!(app.synergy_mode, CollabViewHandle::World);
    assert_eq!(before, ledger(&app).latest());
    for _ in 0..8 {
        for code in [Char('L'), Char('r'), Down, Enter] {
            key(&mut app, code);
        }
        assert_eq!(app.sim.missions.len(), count + 1);
        let size = if app.sim.current_mission().is_software() {
            8
        } else {
            5
        };
        assert_eq!(app.sim.workers.len(), size);
        assert_ne!(
            app.sim
                .current_mission()
                .local
                .as_ref()
                .unwrap()
                .title(Language::Zh),
            "晚班交运"
        );
    }
    for code in [Char('e'), Enter] {
        key(&mut app, code);
    }
    assert!(app.sim.current_mission().local.is_none());
    assert_eq!(
        app.sim.workers.len(),
        imbusy::content::atlas::SCENES[0].agents
    );
}

#[test]
fn picker_hits_only_activate_the_displayed_control_and_small_frames_are_safe() {
    use imbusy::local::{Command, Field};
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let click = |app: &mut App, target: AppAction| {
        visible(app, 80, 24);
        for y in 0..24 {
            for x in 0..80 {
                if app.hit_map.hit_test_action(x, y) == Some(target) {
                    app.handle_mouse(MouseEvent {
                        kind: MouseEventKind::Down(MouseButton::Left),
                        column: x,
                        row: y,
                        modifiers: KeyModifiers::NONE,
                    });
                    return;
                }
            }
        }
        panic!("no visible target {target:?}");
    };
    let mut app = work(&["--scene", "rush", "--mode", "explore"]);
    click(&mut app, AppAction::OpenLocal);
    click(
        &mut app,
        AppAction::Local(Command::Select(Profile::Support)),
    );
    click(&mut app, AppAction::Local(Command::Adjust(1)));
    click(&mut app, AppAction::Local(Command::Edit(Field::Source)));
    for (w, h) in [
        (20, 6),
        (44, 14),
        (45, 13),
        (52, 19),
        (64, 22),
        (70, 23),
        (100, 25),
        (112, 27),
        (128, 43),
    ] {
        visible(&mut app, w, h);
    }
    click(&mut app, AppAction::Local(Command::Cancel));
    let draft = app.setup.as_ref().unwrap();
    assert_eq!(draft.plan.profile, Profile::Support);
    assert_eq!(draft.plan.volume, Profile::Support.volume() + 1);
    click(&mut app, AppAction::Local(Command::Accept));
    assert!(app.setup.is_none());
    assert_eq!(
        app.sim.current_mission().local.as_ref().unwrap().profile,
        Profile::Support
    );
}

#[test]
fn a_shift_can_count_custom_units_in_both_languages_and_views() {
    use KeyCode::*;
    use ratatui::crossterm::event::Event;
    let mut app = work(&["--setup", "--profile", "packing"]);
    for invalid in [
        "0",
        "100000",
        "5 boxes7",
        "90 per box",
        "2\u{202e}box",
        "箱",
    ] {
        key(&mut app, Char('v'));
        app.handle_event(Event::Paste(invalid.into()));
        key(&mut app, Enter);
        let editor = app.setup.as_ref().unwrap();
        assert!(editor.error.is_some(), "{invalid}");
        assert_eq!(editor.plan.volume, 160);
        assert!(editor.plan.unit.is_none());
        key(&mut app, Esc);
    }
    for (text, expected) in [
        ("80 箱", "80箱"),
        ("200件", "200件"),
        ("99", "99件"),
        ("36 cartons", "36cartons"),
    ] {
        key(&mut app, Char('v'));
        app.handle_event(Event::Paste(text.into()));
        key(&mut app, Enter);
        assert!(visible(&mut app, 80, 24).contains(expected));
    }
    key(&mut app, Enter);
    assert_eq!(ledger(&app).latest().total, 36);
    for k in ['w', 'b', 'z', 'I', 'z', 'b'] {
        key(&mut app, Char(k));
        assert!(visible(&mut app, 80, 24).contains("36cartons"), "{k}");
    }
    key(&mut app, Char('L'));
    key(&mut app, Down);
    assert!(app.setup.unwrap().plan.unit.is_none());
}
