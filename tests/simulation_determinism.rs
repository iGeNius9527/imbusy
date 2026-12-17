use clap::Parser;
use imbusy::{
    agents::{BUILTIN_PERSONAS, ToolKind, find_persona_by_id},
    app::App,
    cli::CliArgs,
    config::ResolvedConfig,
    sim::{bus::MAX_HANDOFF_HISTORY, worker::MAX_SCROLLBACK_ROWS},
    theme::ALL_THEMES,
};
use unicode_width::UnicodeWidthStr;

#[test]
fn a_configured_random_range_overrides_the_preset_on_launch_and_reroll() {
    let mut seen_min_band = false;
    let mut seen_mid_band = false;
    let mut seen_high_band = false;

    for seed in 1..=300u64 {
        let cli = CliArgs::parse_from([
            "imbusy",
            "--seed",
            &seed.to_string(),
            "--min-agents",
            "3",
            "--max-agents",
            "19",
        ]);
        let cfg = ResolvedConfig::load(&cli).expect("valid default config");
        let mut app = App::from_config(cfg);

        let n = app.sim.workers.len();
        assert!(
            (3..=19).contains(&n),
            "expected 3..=19 agents on seed {seed}, got {n}"
        );
        if n <= 5 {
            seen_min_band = true;
        } else if n <= 13 {
            seen_mid_band = true;
        } else {
            seen_high_band = true;
        }

        app.reroll_agents();
        let rerolled = app.sim.workers.len();
        assert!((3..=19).contains(&rerolled));
        assert_ne!(rerolled, n, "reroll should change pane count");
    }

    assert!(
        seen_min_band && seen_mid_band && seen_high_band,
        "random startup distribution should span the configured 3..=19 range"
    );
}

#[test]
fn all_required_coding_agent_personas_exist_with_deterministic_glyph_widths() {
    for required in [
        "outline", "panel", "steps", "compact", "sidebar", "journal", "cards", "queue", "rail",
        "patch", "shell", "thread",
    ] {
        assert!(
            find_persona_by_id(required).is_some(),
            "missing required coding agent persona: {required}"
        );
    }
    assert_eq!(BUILTIN_PERSONAS.len(), 12);

    for p in BUILTIN_PERSONAS {
        let gw = UnicodeWidthStr::width(p.glyph);
        assert!(
            (1..=2).contains(&gw),
            "persona {} glyph '{}' has unexpected cell width {gw}",
            p.id,
            p.glyph
        );
        assert!(!p.models.is_empty());
        assert!(!p.spinner_frames.is_empty());
        assert!(!p.description.is_empty());

        for theme in ALL_THEMES {
            for kind in [
                ToolKind::Read,
                ToolKind::Edit,
                ToolKind::Write,
                ToolKind::Bash,
                ToolKind::Search,
            ] {
                let line = p.format_tool_call(kind, "crates/wal/src/segment.rs", 18, 4, theme);
                assert!(!line.spans.is_empty());
            }
        }
    }
}

#[test]
fn long_running_soak_keeps_ring_buffers_strictly_bounded_and_emits_handoffs() {
    let cli = CliArgs::parse_from(["imbusy", "-n", "20", "--seed", "20261207"]);
    let cfg = ResolvedConfig::load(&cli).expect("config");
    let mut app = App::from_config(cfg);

    let initial_commits = app.sim.bus.commits_landed;

    // Simulate ~16 minutes of continuous 20-agent high-speed streaming (10,000 ticks * 100ms)
    for _ in 0..10_000 {
        app.sim.tick(100);
    }

    for (idx, w) in app.sim.workers.iter().enumerate() {
        assert!(
            w.rows.len() <= MAX_SCROLLBACK_ROWS,
            "worker #{idx} exceeded ring-buffer cap: {}",
            w.rows.len()
        );
        assert_eq!(w.rows.len(), MAX_SCROLLBACK_ROWS);
    }

    assert!(app.sim.bus.handoffs.len() <= MAX_HANDOFF_HISTORY);
    assert!(
        app.sim.bus.commits_landed > initial_commits + 40,
        "expected active team commits & handoffs across soak run"
    );
}
