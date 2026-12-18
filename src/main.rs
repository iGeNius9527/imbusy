use std::{fs, process::ExitCode};

use clap::Parser;
use imbusy::{app::App, cli::CliArgs, config::ResolvedConfig, terminal::TerminalGuard};

mod catalog;

fn main() -> ExitCode {
    let args = CliArgs::parse();

    if args.list {
        return catalog::list(&args);
    }

    let cfg = match ResolvedConfig::launch_in(&args, std::path::Path::new(".")) {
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
        if app.sim.current_mission().local.is_some() {
            if let Err(err) = imbusy::local::write_private(svg_path, &svg) {
                eprintln!(
                    "{} ({})",
                    app.lang.pick("Cannot save the preview", "无法保存预览图"),
                    err.kind()
                );
                return ExitCode::FAILURE;
            }
            return ExitCode::SUCCESS;
        }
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
