//! The same catalog drives the scene browser, the CLI and live assignments.
use std::{
    io::{self, Write},
    process::ExitCode,
};

use imbusy::{
    agents::ALL_PERSONAS,
    cli::CliArgs,
    config::ResolvedConfig,
    content::{
        MissionKind, MissionSpec, PipelineStage,
        atlas::{Cue, SCENES, Scene},
        builtin_missions,
    },
    layout::BUILTIN_LAYOUTS,
    theme::ALL_THEMES,
    ui::views::BUILTIN_COLLAB_VIEWS,
};

pub(super) fn list(args: &CliArgs) -> ExitCode {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let result = if args.scene.is_some() || args.mission.is_some() {
        let cfg = match ResolvedConfig::load(args) {
            Ok(cfg) => cfg,
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::from(2);
            }
        };
        let mission = &cfg.missions[cfg.mission_idx];
        if args.mission.is_some() {
            assignments(&mut out, mission, cfg.exact_agents)
        } else {
            let (scene, _) = Scene::locate(&mission.id).expect("validated scene member");
            brief(&mut out, scene)
        }
    } else {
        all(&mut out)
    };
    match result.and_then(|_| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error writing catalog: {err}");
            ExitCode::FAILURE
        }
    }
}

fn brief(out: &mut impl Write, scene: &Scene) -> io::Result<()> {
    writeln!(
        out,
        "{}   /   {}   ·   {}",
        scene.title, scene.id, scene.objective
    )?;
    writeln!(out, "\nPROJECTS   ·   --list --mission <id>")?;
    for p in scene.projects {
        writeln!(out, "  {:<12}  {:<12}  {}", p.id, p.company, p.goal)?;
    }
    write!(out, "\nHANDOFFS   ·   --cue handoff")?;
    for (cue, name) in [(Cue::Fork, "fork"), (Cue::Join, "join")] {
        if cue.available_in(scene) {
            write!(out, "   ·   --cue {name}")?;
        }
    }
    writeln!(out)?;
    for route in scene.routes {
        let from = scene.projects[route.from].id;
        let to = scene.projects[route.to].id;
        writeln!(out, "  {from:<12} → {to:<12}  {}", route.file)?;
        if let Some(risk) = route.incident {
            let cue = risk.kind.label().to_ascii_lowercase();
            writeln!(
                out,
                "    --cue {cue:<9}  {}  →  {}",
                risk.failure, risk.action
            )?;
        }
    }
    writeln!(out, "\nREVIEW   ·   --cue review   ·   --cue changes")?;
    writeln!(out, "RELEASE   ·   --cue release   ·   {}", scene.outcome)
}

fn assignments(
    out: &mut impl Write,
    mission: &MissionSpec,
    count: Option<usize>,
) -> io::Result<()> {
    let pool = mission.role_pool();
    let roles = &pool[..count.unwrap_or(pool.len()).min(pool.len())];
    let project = mission.project();
    writeln!(
        out,
        "{} / {}   ·   {} assignment{}",
        mission.company,
        mission.id,
        roles.len(),
        if roles.len() == 1 { "" } else { "s" }
    )?;
    writeln!(out, "{}", mission.sprint_goal)?;
    let rule = mission.acceptance();
    writeln!(out, "Acceptance   ·   {}", rule.condition)?;
    writeln!(out, "Evidence     ·   {}", rule.evidence)?;
    for stage in PipelineStage::ALL {
        let mut members = roles
            .iter()
            .enumerate()
            .filter(|(_, r)| r.stage == stage)
            .peekable();
        if members.peek().is_none() {
            continue;
        }
        writeln!(out, "\n{}", stage.studio_short_name(mission.kind))?;
        for (i, &role) in members {
            write!(
                out,
                "  {:02}  {:<12}  {}",
                i + 1,
                role.handle,
                mission.task(role).title
            )?;
            if let Some(project) = project {
                write!(out, "  ·  {}", project.patch(role).default_path)?;
            }
            writeln!(out)?;
        }
        if let Some(check) = project.and_then(|p| p.check(stage)) {
            writeln!(
                out,
                "      CHECK         {}  →  {}",
                check.problem, check.recovery
            )?;
        }
    }
    Ok(())
}

fn all(out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "imbusy · read-only task reports ({}):",
        ALL_PERSONAS.len()
    )?;
    for p in ALL_PERSONAS {
        writeln!(
            out,
            "  {:<10} [{:<4}] {:<3} {:<15} {}",
            p.id,
            p.modality.badge(),
            p.glyph,
            p.display_name,
            p.description
        )?;
    }

    writeln!(
        out,
        "\nMulti-Agent Collaboration UI Views ({}):",
        BUILTIN_COLLAB_VIEWS.len()
    )?;
    for v in BUILTIN_COLLAB_VIEWS {
        writeln!(
            out,
            "  {:<14} [{:<10}] {:<35} — {}",
            v.id(),
            v.perspective().badge(),
            v.title(),
            v.description()
        )?;
    }

    writeln!(out, "\nTiling Layouts ({}):", BUILTIN_LAYOUTS.len())?;
    for l in BUILTIN_LAYOUTS {
        writeln!(
            out,
            "  {:<14} {:<16} — {}",
            l.id(),
            l.title(),
            l.description()
        )?;
    }

    writeln!(out, "\nThemes ({}):", ALL_THEMES.len())?;
    for t in ALL_THEMES {
        let polarity = if t.is_light { "[Light]" } else { "[Dark] " };
        writeln!(out, "  {:<14} {} {}", t.slug, polarity, t.name)?;
    }

    writeln!(
        out,
        "\nWorld Tree scenes ({}) · --scene <id> or --showcase",
        SCENES.len()
    )?;
    for scene in &SCENES {
        let teams = scene
            .projects
            .iter()
            .map(|p| p.id)
            .collect::<Vec<_>>()
            .join("  ");
        writeln!(
            out,
            "  {:<12} {:<19} {}  ·  {} routes",
            scene.id,
            scene.title,
            scene.objective,
            scene.routes.len()
        )?;
        writeln!(out, "               {teams}")?;
    }

    writeln!(
        out,
        "  --list --scene <id> for routes, --list --mission <id> for tasks"
    )?;

    let missions = builtin_missions();
    writeln!(
        out,
        "\nStartup & Multi-Modal Studio Missions ({}):",
        missions.len()
    )?;
    for m in &missions {
        let kind = match m.kind {
            MissionKind::Engineering => "[Code]  ",
            MissionKind::MultimodalStudio => "[Studio]",
        };
        writeln!(
            out,
            "  {:<15} {} {} // {} — {}",
            m.id, kind, m.company, m.repo_name, m.sprint_goal
        )?;
    }
    Ok(())
}
