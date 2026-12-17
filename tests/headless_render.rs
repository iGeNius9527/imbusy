use clap::Parser;
use imbusy::{
    app::{App, SynergyMode},
    cli::CliArgs,
    collab::CollabSnapshot,
    config::ResolvedConfig,
    layout::LayoutMode,
    theme::{ALL_THEMES, find_theme_index},
    ui::{self, views::BUILTIN_COLLAB_VIEWS},
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers},
};

#[test]
fn headless_renders_across_counts_layouts_synergy_modes_themes_and_tiny_terminals() {
    let cli = CliArgs::parse_from(["imbusy", "-n", "12", "--seed", "77"]);
    let cfg = ResolvedConfig::load(&cli).expect("valid config");
    let mut app = App::from_config(cfg);

    for &(w, h) in &[(44, 14), (80, 24), (104, 34), (160, 46), (210, 58)] {
        let backend = TestBackend::new(w, h);
        let mut terminal = Terminal::new(backend).unwrap();

        for s_mode in SynergyMode::ALL {
            app.synergy_mode = s_mode;
            for mode in [LayoutMode::Bento, LayoutMode::Grid, LayoutMode::Spotlight] {
                app.layout_mode = mode;
                terminal.draw(|f| ui::render_app(f, &mut app)).unwrap();
            }
        }

        for theme_i in 0..ALL_THEMES.len() {
            app.theme_idx = theme_i;
            for s_mode in [
                SynergyMode::World,
                SynergyMode::Stories,
                SynergyMode::Book,
                SynergyMode::Observatory,
                SynergyMode::Kanban,
            ] {
                app.synergy_mode = s_mode;
                terminal.draw(|f| ui::render_app(f, &mut app)).unwrap();
            }
        }

        app.stealth = true;
        app.zoomed = true;
        terminal.draw(|f| ui::render_app(f, &mut app)).unwrap();

        app.show_help = true;
        terminal.draw(|f| ui::render_app(f, &mut app)).unwrap();
        app.show_help = false;
        app.zoomed = false;
    }

    // Exercise keyboard controls end-to-end (including `g` Observatory, `w` Kanban & `b` view cycle)
    for key in [
        'g', 'g', 'w', 'w', '+', '-', 'p', 'm', 't', 'l', 'b', 'c', 'z', 'z', 'r', '?',
    ] {
        app.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char(key),
            KeyModifiers::NONE,
        )));
    }
    assert!(app.show_help);
    app.handle_event(Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)));
    assert!(!app.show_help);

    app.synergy_mode = SynergyMode::Book;
    let svg_book = app.render_svg_snapshot(168, 48);
    assert!(svg_book.starts_with("<svg "));
    assert!(svg_book.contains("CHRONO-LOOM"));
    assert!(svg_book.contains("</svg>"));

    app.synergy_mode = SynergyMode::Observatory;
    let svg_obs = app.render_svg_snapshot(168, 48);
    assert!(svg_obs.contains("YGGDRASIL OBSERVATORY"));

    // The sprint tree shows stages and the activity log alongside the dependency graph.
    app.synergy_mode = SynergyMode::Stories;
    let svg_stories = app.render_svg_snapshot(176, 48);
    assert!(svg_stories.contains("Story Tree"));
    assert!(svg_stories.contains("Stages"));
    assert!(svg_stories.contains("Activity"));
    assert!(svg_stories.contains("Start here"));

    // Verify Light theme aliases & Kanban / Jira / Workflow view snapshots
    assert_eq!(BUILTIN_COLLAB_VIEWS.len(), 9);
    let light_idx = find_theme_index("light").expect("light theme must exist");
    assert!(ALL_THEMES[light_idx].is_light);
    assert_eq!(find_theme_index("daylight"), Some(light_idx));
    let latte_idx = find_theme_index("latte").expect("latte theme must exist");
    assert!(ALL_THEMES[latte_idx].is_light);

    app.theme_idx = light_idx;
    app.synergy_mode = SynergyMode::Kanban;
    let snap = CollabSnapshot::capture(&app.sim, app.focused);
    assert_eq!(snap.nodes.len(), app.sim.workers.len());
    assert_eq!(
        snap.active_count + snap.waiting_count + snap.sprinting_count + snap.done_count,
        app.sim.workers.len()
    );
    let svg_kanban_light = app.render_svg_snapshot(168, 48);
    assert!(svg_kanban_light.contains("Kanban"));
    assert!(svg_kanban_light.contains("To do") && svg_kanban_light.contains("Done"));
}

#[test]
fn seeded_previews_start_at_a_defined_time_and_replay_the_same_svg() {
    let cli = CliArgs::parse_from([
        "imbusy",
        "--config",
        "config/config.example.toml",
        "--board",
        "stories",
        "--mission",
        "order-service",
        "-n",
        "10",
        "--seed",
        "42",
    ]);
    let cfg = ResolvedConfig::load(&cli).unwrap();
    let mut app = App::from_config(cfg.clone());
    assert_eq!(app.sim.bus.formatted_clock(), "00:00:00");
    for _ in 0..80 {
        app.advance(50);
    }
    let frame = app.render_svg_snapshot(176, 48);
    assert!(frame.contains("00:00:04"));
    let mut repeat = App::from_config(cfg);
    for _ in 0..80 {
        repeat.advance(50);
    }
    assert!(frame == repeat.render_svg_snapshot(176, 48));
}
