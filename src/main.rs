use std::{fs, process::ExitCode};

use clap::Parser;
use imbusy::{
    agents::ALL_PERSONAS,
    app::App,
    cli::CliArgs,
    config::ResolvedConfig,
    content::{MissionKind, atlas::SCENES, builtin_missions},
    layout::BUILTIN_LAYOUTS,
    terminal::TerminalGuard,
    theme::ALL_THEMES,
    ui::views::BUILTIN_COLLAB_VIEWS,
};

fn main() -> ExitCode {
    let args = CliArgs::parse();

    if args.list {
        print_catalog();
        return ExitCode::SUCCESS;
    }

    let cfg = match ResolvedConfig::load(&args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };

    let mut app = App::from_config(cfg);

    if let Some(svg_path) = &args.dump_svg {
        if args.advance_ms > 0 {
            let mut rem = args.advance_ms;
            while rem > 0 {
                let step = rem.min(50);
                app.advance(step);
                rem -= step;
            }
        }
        let svg = app.render_svg_snapshot(args.width, args.height);
        if let Some(parent) = svg_path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(err) = fs::create_dir_all(parent)
        {
            eprintln!("error creating directory '{}': {err}", parent.display());
            return ExitCode::FAILURE;
        }
        if let Err(err) = fs::write(svg_path, svg) {
            eprintln!("error writing SVG '{}': {err}", svg_path.display());
            return ExitCode::FAILURE;
        }
        return ExitCode::SUCCESS;
    }

    let mut guard = match TerminalGuard::init() {
        Ok(g) => g,
        Err(err) => {
            eprintln!("error initializing terminal TUI: {err}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(err) = app.run(&mut guard.terminal) {
        drop(guard);
        eprintln!("runtime error: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn print_catalog() {
    println!("imbusy · read-only task reports ({}):", ALL_PERSONAS.len());
    for p in ALL_PERSONAS {
        println!(
            "  {:<10} [{:<4}] {:<3} {:<15} {}",
            p.id,
            p.modality.badge(),
            p.glyph,
            p.display_name,
            p.description
        );
    }

    println!(
        "\nMulti-Agent Collaboration UI Views ({}):",
        BUILTIN_COLLAB_VIEWS.len()
    );
    for v in BUILTIN_COLLAB_VIEWS {
        println!(
            "  {:<14} [{:<10}] {:<35} — {}",
            v.id(),
            v.perspective().badge(),
            v.title(),
            v.description()
        );
    }

    println!("\nTiling Layouts ({}):", BUILTIN_LAYOUTS.len());
    for l in BUILTIN_LAYOUTS {
        println!("  {:<14} {:<16} — {}", l.id(), l.title(), l.description());
    }

    println!("\nThemes ({}):", ALL_THEMES.len());
    for t in ALL_THEMES {
        let polarity = if t.is_light { "[Light]" } else { "[Dark] " };
        println!("  {:<14} {} {}", t.slug, polarity, t.name);
    }

    println!(
        "\nTime Atlas scenes ({}) · --scene <id> or --showcase",
        SCENES.len()
    );
    for scene in &SCENES {
        let teams = scene
            .projects
            .iter()
            .map(|p| p.id)
            .collect::<Vec<_>>()
            .join("  ");
        println!(
            "  {:<12} {:<19} {}  ·  {} routes",
            scene.id,
            scene.title,
            scene.objective,
            scene.routes.len()
        );
        println!("               {teams}");
    }

    let missions = builtin_missions();
    println!(
        "\nStartup & Multi-Modal Studio Missions ({}):",
        missions.len()
    );
    for m in &missions {
        let kind = match m.kind {
            MissionKind::Engineering => "[Code]  ",
            MissionKind::MultimodalStudio => "[Studio]",
        };
        println!(
            "  {:<15} {} {} // {} — {}",
            m.id, kind, m.company, m.repo_name, m.sprint_goal
        );
    }
}
