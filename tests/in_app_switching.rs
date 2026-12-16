use clap::Parser;
use imbusy::{
    action::{AppAction, SwitcherTab},
    agents::BUILTIN_PERSONAS,
    app::{App, SynergyMode},
    cli::CliArgs,
    config::ResolvedConfig,
    layout::{BUILTIN_LAYOUTS, LayoutMode, find_layout_index},
    theme::{ALL_THEMES, find_theme_index},
    ui::views::{BUILTIN_COLLAB_VIEWS, find_collab_view_index},
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{
        Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    },
};

fn key_ev(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn left_click(col: u16, row: u16) -> Event {
    Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: col,
        row,
        modifiers: KeyModifiers::NONE,
    })
}

#[test]
fn in_app_switcher_live_preview_revert_commit_and_polarity_memory() {
    let cli = CliArgs::parse_from(["imbusy", "-n", "10", "--seed", "42"]);
    let cfg = ResolvedConfig::load(&cli).expect("valid config");
    let mut app = App::from_config(cfg);

    assert_eq!(app.synergy_mode, SynergyMode::Atlas);
    app.handle_event(key_ev(KeyCode::Char('y')));
    assert_eq!(app.synergy_mode, SynergyMode::Stories);
    assert_eq!(app.theme_idx, 0);
    assert!(!app.theme().is_light);

    // 1. `d` key toggles 1-key Light <-> Dark polarity while remembering preferred dark & light palettes!
    app.handle_event(key_ev(KeyCode::Char('d')));
    assert!(
        app.theme().is_light,
        "`d` must switch immediately to Light theme"
    );
    assert_eq!(app.theme().slug, "light");

    // Pick Catppuccin Latte (`latte`) as our preferred Light theme, then press `d` twice
    let latte_idx = find_theme_index("latte").unwrap();
    let mocha_idx = find_theme_index("catppuccin").unwrap();
    app.dispatch(AppAction::SelectTheme(latte_idx));
    assert_eq!(app.theme_idx, latte_idx);

    app.dispatch(AppAction::SelectTheme(mocha_idx));
    assert_eq!(app.theme_idx, mocha_idx);
    assert!(!app.theme().is_light);

    app.handle_event(key_ev(KeyCode::Char('d')));
    assert_eq!(
        app.theme_idx, latte_idx,
        "`d` must recall preferred Light theme (Catppuccin Latte)"
    );
    app.handle_event(key_ev(KeyCode::Char('d')));
    assert_eq!(
        app.theme_idx, mocha_idx,
        "`d` must recall preferred Dark theme (Catppuccin Mocha)"
    );

    // 2. Open Studio Switcher (`s`), live-preview Views with Down arrow, then press `Esc` to revert!
    app.handle_event(key_ev(KeyCode::Char('s')));
    assert!(app.switcher.is_some());
    assert_eq!(
        app.switcher.as_ref().unwrap().active_tab,
        SwitcherTab::CollabViews
    );

    app.handle_event(key_ev(KeyCode::Down));
    assert_eq!(
        app.synergy_mode,
        SynergyMode::Book,
        "moving cursor in Switcher must live-preview Book immediately"
    );
    app.handle_event(key_ev(KeyCode::Down));
    app.handle_event(key_ev(KeyCode::Down));
    assert_eq!(
        app.synergy_mode,
        SynergyMode::Kanban,
        "moving cursor again must live-preview Kanban immediately"
    );

    // Cancel via `Esc` -> must cleanly roll back to the committed tree.
    app.handle_event(key_ev(KeyCode::Esc));
    assert!(app.switcher.is_none());
    assert_eq!(
        app.synergy_mode,
        SynergyMode::Stories,
        "`Esc` must revert uncommitted live preview back to Stories"
    );

    // `y` quick-toggles away from / back to the God-of-Stories tree, `g` opens the Observatory.
    app.handle_event(key_ev(KeyCode::Char('g')));
    assert_eq!(app.synergy_mode, SynergyMode::Observatory);
    app.handle_event(key_ev(KeyCode::Char('g')));
    assert_eq!(app.synergy_mode, SynergyMode::Stories);

    // 3. Multi-tab `Space` (apply & stay) + `Enter` (apply & close)!
    app.handle_event(key_ev(KeyCode::Char('s')));
    app.handle_event(key_ev(KeyCode::Down)); // Book
    app.handle_event(key_ev(KeyCode::Down)); // Observatory
    app.handle_event(key_ev(KeyCode::Down)); // Kanban
    app.handle_event(key_ev(KeyCode::Char(' '))); // Commit Kanban & stay open!
    assert!(app.switcher.is_some());
    assert_eq!(app.synergy_mode, SynergyMode::Kanban);

    // Jump to Tab 2 (`Themes`) via `'2'`, preview Light theme (`idx 1`), press `Esc` -> keeps Kanban, reverts Theme!
    app.handle_event(key_ev(KeyCode::Char('2')));
    assert_eq!(
        app.switcher.as_ref().unwrap().active_tab,
        SwitcherTab::Themes
    );
    let light_idx = find_theme_index("light").unwrap();
    while app.switcher.as_ref().unwrap().cursor != light_idx {
        app.handle_event(key_ev(KeyCode::Down));
    }
    assert_eq!(app.theme_idx, light_idx);
    app.handle_event(key_ev(KeyCode::Esc));
    assert_eq!(
        app.synergy_mode,
        SynergyMode::Kanban,
        "Space-committed view must persist after Esc on later tab"
    );
    assert_eq!(
        app.theme_idx, mocha_idx,
        "Uncommitted theme preview on Tab 2 must revert on Esc"
    );

    // Reopen tab 4, preview the next report and apply with `Enter`
    let orig_persona = app.sim.workers[app.focused].persona_idx;
    app.dispatch(AppAction::OpenSwitcher(Some(SwitcherTab::AgentPersonas)));
    app.handle_event(key_ev(KeyCode::Down));
    let previewed_persona = app.sim.workers[app.focused].persona_idx;
    assert_ne!(previewed_persona, orig_persona);
    app.handle_event(key_ev(KeyCode::Enter));
    assert!(app.switcher.is_none());
    assert_eq!(app.sim.workers[app.focused].persona_idx, previewed_persona);
    assert!(app.toast.is_some());
}

#[test]
fn mouse_clickable_header_footer_pills_and_switcher_modal_render_across_viewports() {
    let cli = CliArgs::parse_from(["imbusy", "-n", "8", "--seed", "99", "--theme", "light"]);
    let cfg = ResolvedConfig::load(&cli).expect("valid config");
    let mut app = App::from_config(cfg);

    let backend = TestBackend::new(176, 48);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| app.render_frame(f)).unwrap();

    // 1. Clicking company/repo badge on top-left `(col=4, row=0)` opens Switcher on Missions tab!
    app.handle_event(left_click(4, 0));
    assert_eq!(
        app.switcher.as_ref().map(|s| s.active_tab),
        Some(SwitcherTab::Missions)
    );

    // Render every single Switcher tab across compact & wide viewports to verify zero layout panics
    for tab in SwitcherTab::ALL {
        app.dispatch(AppAction::SwitcherSelectTab(tab));
        terminal.draw(|f| app.render_frame(f)).unwrap();

        let tiny = TestBackend::new(48, 16);
        let mut tiny_term = Terminal::new(tiny).unwrap();
        tiny_term.draw(|f| app.render_frame(f)).unwrap();
    }

    // Re-draw wide frame on `LayoutAndSwarm` tab & click row preset via `SwitcherClickRow`
    app.dispatch(AppAction::SwitcherSelectTab(SwitcherTab::LayoutAndSwarm));
    terminal.draw(|f| app.render_frame(f)).unwrap();
    app.dispatch(AppAction::SwitcherClickRow(BUILTIN_LAYOUTS.len() + 3)); // 14-Agent War-Room preset
    assert!(app.switcher.is_none());
    assert_eq!(app.sim.workers.len(), 14);

    // 2. Verify dynamic plugin registries resolve all built-in IDs and aliases cleanly
    assert_eq!(BUILTIN_COLLAB_VIEWS.len(), 10);
    assert_eq!(
        find_collab_view_index("atlas"),
        Some(SynergyMode::Atlas.index())
    );
    assert_eq!(find_collab_view_index("stories"), Some(0));
    assert_eq!(find_collab_view_index("loki"), Some(0));
    assert_eq!(find_collab_view_index("book"), Some(1));
    assert_eq!(find_collab_view_index("kanban-flow"), Some(3));
    assert_eq!(find_collab_view_index("jira"), Some(4));
    assert_eq!(find_collab_view_index("workflow"), Some(5));
    assert_eq!(find_collab_view_index("dag"), Some(2));
    assert_eq!(BUILTIN_LAYOUTS.len(), 3);
    assert_eq!(find_layout_index("bsp"), Some(LayoutMode::Bento.index()));
    assert_eq!(BUILTIN_PERSONAS.len(), 12);
    assert_eq!(imbusy::agents::ALL_PERSONAS.len(), 16);
    assert_eq!(ALL_THEMES.len(), 8);

    // 3. Verify Multi-Modal Studio Mission (`lumina-film`: Text + Image + Video + Audio + Code)
    // renders cleanly across Jira, Workflow, Kanban, Observatory & Book views!
    let mut mm_app = App::from_config(
        ResolvedConfig::load(&CliArgs::parse_from([
            "imbusy",
            "-n",
            "8",
            "--seed",
            "42",
            "--mission",
            "lumina-film",
            "--board",
            "workflow",
        ]))
        .expect("multimodal studio config"),
    );
    for _ in 0..36 {
        mm_app.sim.tick(50);
    }
    let modalities: Vec<_> = mm_app
        .sim
        .workers
        .iter()
        .map(|w| w.effective_modality())
        .collect();
    assert!(modalities.contains(&imbusy::content::AgentModality::Text));
    assert!(modalities.contains(&imbusy::content::AgentModality::Image));
    assert!(modalities.contains(&imbusy::content::AgentModality::Video));
    assert!(modalities.contains(&imbusy::content::AgentModality::Audio));
    assert!(modalities.contains(&imbusy::content::AgentModality::Code));

    for v_idx in 0..BUILTIN_COLLAB_VIEWS.len() {
        mm_app.dispatch(AppAction::SelectCollabView(v_idx));
        terminal.draw(|f| mm_app.render_frame(f)).unwrap();
    }

    // Optional visual QA dump when `IMBUSY_VISUAL_QA_DIR` is set
    if let Ok(dir) = std::env::var("IMBUSY_VISUAL_QA_DIR") {
        let mut qa_app = App::from_config(
            ResolvedConfig::load(&CliArgs::parse_from(["imbusy", "-n", "10", "--seed", "42"]))
                .unwrap(),
        );
        for _ in 0..44 {
            qa_app.sim.tick(50);
        }
        qa_app.dispatch(AppAction::OpenSwitcher(Some(SwitcherTab::Themes)));
        std::fs::write(
            format!("{dir}/qa_switcher_dark_themes.svg"),
            qa_app.render_svg_snapshot(176, 48),
        )
        .unwrap();

        qa_app.dispatch(AppAction::ToggleThemePolarity); // flips to Light (`Daylight Paper`)!
        qa_app.dispatch(AppAction::SwitcherSelectTab(SwitcherTab::CollabViews));
        qa_app.dispatch(AppAction::SwitcherMoveCursor(3)); // live-previews Kanban Flow in Light mode!
        std::fs::write(
            format!("{dir}/qa_switcher_light_views.svg"),
            qa_app.render_svg_snapshot(176, 48),
        )
        .unwrap();

        qa_app.dispatch(AppAction::SwitcherCommit { close: false });
        qa_app.dispatch(AppAction::SwitcherSelectTab(SwitcherTab::AgentPersonas));
        std::fs::write(
            format!("{dir}/qa_switcher_light_personas.svg"),
            qa_app.render_svg_snapshot(176, 48),
        )
        .unwrap();

        qa_app.dispatch(AppAction::SwitcherSelectTab(SwitcherTab::LayoutAndSwarm));
        std::fs::write(
            format!("{dir}/qa_switcher_light_swarm.svg"),
            qa_app.render_svg_snapshot(176, 48),
        )
        .unwrap();
    }
}
