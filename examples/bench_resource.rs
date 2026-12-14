use std::time::Instant;

use clap::Parser;
use imbusy::{app::App, cli::CliArgs, config::ResolvedConfig, ui};
use ratatui::{Terminal, backend::TestBackend};

fn main() {
    let cli = CliArgs::parse_from(["imbusy", "-n", "20", "--seed", "2026"]);
    let cfg = ResolvedConfig::load(&cli).expect("valid config");
    let mut app = App::from_config(cfg);

    let backend = TestBackend::new(190, 52);
    let mut terminal = Terminal::new(backend).expect("infallible");

    let frames = 2_000u32; // Equivalent to 100 seconds of live 20 FPS 20-agent TUI streaming
    let mut drawn_frames = 0u32;

    let start = Instant::now();
    for _ in 0..frames {
        let dirty = app.sim.tick(50);
        if dirty {
            terminal
                .draw(|frame| ui::render_app(frame, &mut app))
                .expect("draw");
            drawn_frames += 1;
        }
    }
    let elapsed = start.elapsed();
    let per_tick_us = elapsed.as_secs_f64() * 1_000_000.0 / f64::from(frames);
    let est_cpu_at_20fps = (per_tick_us / 50_000.0) * 100.0;

    println!("=== imbusy 20-Agent Resource Benchmark (190x52 viewport) ===");
    println!("Simulated ticks : {frames} (20 concurrent agents)");
    println!("Frames redrawn  : {drawn_frames}");
    println!("Total wall time : {:.2} ms", elapsed.as_secs_f64() * 1000.0);
    println!("Avg time / tick : {:.1} µs", per_tick_us);
    println!(
        "Est. steady CPU : {:.2}% of 1 core at 20 FPS ({:.2}% in --eco 8 FPS)",
        est_cpu_at_20fps,
        est_cpu_at_20fps * 0.4
    );
}
