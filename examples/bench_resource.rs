use std::time::Instant;

use clap::Parser;
use imbusy::{app::App, cli::CliArgs, config::ResolvedConfig, ui};
use ratatui::{Terminal, backend::TestBackend};

fn main() {
    benchmark("kanban", &["--mode", "kanban", "--scene", "rush", "--tour"]);
    benchmark(
        "explore",
        &["--mode", "explore", "--scene", "rush", "--tour"],
    );
    benchmark(
        "stories",
        &["--board", "stories", "--mission", "order-service"],
    );
}

fn benchmark(view: &str, args: &[&str]) {
    let cli = CliArgs::parse_from(
        [
            "imbusy",
            "--config",
            "config/config.example.toml",
            "-n",
            "20",
            "--seed",
            "2026",
        ]
        .into_iter()
        .chain(args.iter().copied()),
    );
    let cfg = ResolvedConfig::load(&cli).expect("valid config");
    let mut app = App::from_config(cfg);
    let teams = app
        .atlas
        .as_ref()
        .map_or(1, |atlas| atlas.teams(&app.sim).len());
    let agents = teams * app.sim.workers.len();

    let backend = TestBackend::new(190, 52);
    let mut terminal = Terminal::new(backend).expect("infallible");

    let frames = 2_000u32; // 100 seconds of simulated time at 20 FPS
    let mut drawn_frames = 0u32;

    let start = Instant::now();
    for _ in 0..frames {
        let dirty = app.advance(50);
        if dirty {
            terminal
                .draw(|frame| ui::render_app(frame, &mut app))
                .expect("draw");
            drawn_frames += 1;
        }
    }
    let elapsed = start.elapsed();
    let per_tick_us = elapsed.as_secs_f64() * 1_000_000.0 / f64::from(frames);
    let frame_budget = (per_tick_us / 50_000.0) * 100.0;

    println!("=== imbusy {view} (190x52, headless) ===");
    println!("Simulated ticks : {frames} (teams = {teams}, agents = {agents})");
    println!("Frames redrawn  : {drawn_frames}");
    println!("Total wall time : {:.2} ms", elapsed.as_secs_f64() * 1000.0);
    println!("Avg time / tick : {:.1} µs", per_tick_us);
    println!("20 FPS budget   : {frame_budget:.2}% per frame, excluding terminal I/O");
}
