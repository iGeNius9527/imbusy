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
        Language, MissionSpec, PipelineStage,
        atlas::{Cue, SCENES, Scene},
        builtin_missions,
    },
    layout::BUILTIN_LAYOUTS,
    theme::ALL_THEMES,
    ui::views::BUILTIN_COLLAB_VIEWS,
};

pub(super) fn list(args: &CliArgs) -> ExitCode {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let local = args.use_cwd
        || args.setup
        || args.unit.is_some()
        || args.profile.is_some()
        || args.local.is_some()
        || args.tasks.is_some()
        || args.volume.is_some();
    let result = if local || args.config.is_some() || args.scene.is_some() || args.mission.is_some()
    {
        let cfg = match ResolvedConfig::load(args) {
            Ok(cfg) => cfg,
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::from(2);
            }
        };
        let mission = &cfg.missions[cfg.mission_idx];
        if mission.local.is_some() || args.mission.is_some() {
            assignments(&mut out, mission, cfg.exact_agents, cfg.lang)
        } else if args.scene.is_none() {
            all(&mut out, cfg.lang)
        } else {
            let scene = &SCENES[cfg.scene_idx.expect("validated demo")];
            brief(&mut out, scene, cfg.lang)
        }
    } else {
        all(&mut out, args.lang.unwrap_or_default())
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

fn brief(out: &mut impl Write, scene: &Scene, l: Language) -> io::Result<()> {
    writeln!(out, "{}   ·   {}", l.category(scene), l.title(scene))?;
    writeln!(out, "{}\n", l.objective(scene))?;
    writeln!(
        out,
        "{}   ·   --list --mission <id>",
        l.pick("Projects", "项目")
    )?;
    let missions = builtin_missions();
    let project = |i: usize| {
        missions
            .iter()
            .find(|m| m.id == scene.projects[i])
            .expect("built-in project")
    };
    for i in 0..scene.projects.len() {
        let m = project(i);
        writeln!(
            out,
            "  {:<14}  {}  ·  {}   {}",
            m.id,
            l.company(&m.company),
            l.project(m),
            l.goal(m)
        )?;
    }
    if !scene.routes.is_empty() {
        write!(out, "\n{}   ·   --cue handoff", l.pick("Handoffs", "交接"))?;
        for (cue, name) in [(Cue::Fork, "fork"), (Cue::Join, "join")] {
            if cue.available_in(scene) {
                write!(out, "   ·   --cue {name}")?;
            }
        }
        writeln!(out)?;
        for route in scene.routes {
            writeln!(
                out,
                "  {} → {}  ·  {}",
                l.project(project(route.from)),
                l.project(project(route.to)),
                l.file(route.file)
            )?;
            if let Some(risk) = route.incident {
                writeln!(
                    out,
                    "    --cue {:<9}  {}",
                    risk.kind.label().to_ascii_lowercase(),
                    l.issue(route.file)
                )?;
            }
        }
    }
    writeln!(
        out,
        "\n{}   ·   --cue review   ·   --cue changes",
        l.pick("Review", "审核")
    )?;
    writeln!(out, "{}   ·   --cue release", l.outcome(scene))
}

fn assignments(
    out: &mut impl Write,
    m: &MissionSpec,
    count: Option<usize>,
    l: Language,
) -> io::Result<()> {
    if let Some(plan) = &m.local {
        if let Some(dev) = plan.software {
            writeln!(
                out,
                "DEMO   ·   software   ·   {}   ·   {}   ·   {}",
                plan.profile.name(l),
                dev.title(l),
                dev.intent.label(l)
            )?;
        } else {
            writeln!(
                out,
                "DEMO   ·   {}    {}   ·   {} {} {}",
                l.pick("Local work", "本地业务"),
                plan.profile.id(),
                l.pick("Simulated", "模拟"),
                plan.volume,
                plan.unit(l)
            )?;
        }
        if let Some(d) = &plan.detection {
            writeln!(
                out,
                "{}   ·   {}   ·   {}",
                d.origin.name(l),
                d.clues(l),
                l.pick("Source data hidden", "不展示原始数据")
            )?;
        }
        if !plan.checklist.is_empty() {
            writeln!(
                out,
                "{}",
                l.pick("Showing your own task labels", "显示自填任务名称")
            )?;
        }
    }
    let pool = m.role_pool();
    let defaults = Scene::locate(&m.id).map_or(pool.len(), |(s, _)| s.agents);
    let roles: Vec<_> = (0..count.unwrap_or(defaults).min(pool.len()))
        .map(|i| m.role_at(i))
        .collect();
    writeln!(
        out,
        "{}   ·   {}   ·   {} {}",
        l.project(m),
        l.company(&m.company),
        roles.len(),
        l.pick("agents", "名助手")
    )?;
    writeln!(out, "{}", l.goal(m))?;
    writeln!(
        out,
        "{}   ·   {}",
        l.pick("Acceptance", "验收标准"),
        l.rule(m)
    )?;
    writeln!(
        out,
        "{}   ·   {}",
        l.pick("Evidence", "验证方法"),
        l.proof(m)
    )?;
    for stage in PipelineStage::ALL {
        let mut members = roles
            .iter()
            .enumerate()
            .filter(|(_, r)| r.stage == stage)
            .peekable();
        if members.peek().is_none() {
            continue;
        }
        writeln!(out, "\n{}", l.stage(m, stage))?;
        for (i, _) in members {
            writeln!(out, "  {:<8}  {}", l.actor(m, i), l.task(m, i))?;
        }
    }
    Ok(())
}

fn all(out: &mut impl Write, l: Language) -> io::Result<()> {
    writeln!(
        out,
        "imbusy   ·   {}   ·   --scene <id>   ·   --showcase",
        l.pick("Choose a demo", "选择演示")
    )?;
    writeln!(
        out,
        "{}    --mode kanban    ·    --mode explore",
        l.pick("Display", "展示方式")
    )?;
    writeln!(
        out,
        "{}    --profile warehouse    ·    --local <path>    ·    --tasks <file>",
        l.pick("Local work", "本地业务")
    )?;
    for scene in &SCENES {
        writeln!(
            out,
            "\n  {:<10}  {}   ·   {}",
            scene.id,
            l.category(scene),
            l.title(scene)
        )?;
        writeln!(out, "              {}", l.objective(scene))?;
    }
    writeln!(
        out,
        "\n{}    --list --scene rush    ·    --list --mission order-service",
        l.pick("Explore", "查看任务")
    )?;
    writeln!(
        out,
        "{}    --lang en    ·    --lang zh",
        l.pick("Language", "语言")
    )?;
    writeln!(
        out,
        "\n  --board     {}",
        BUILTIN_COLLAB_VIEWS
            .iter()
            .map(|v| v.id())
            .collect::<Vec<_>>()
            .join(" ")
    )?;
    writeln!(
        out,
        "  --theme     {}",
        ALL_THEMES
            .iter()
            .map(|t| t.slug)
            .collect::<Vec<_>>()
            .join(" ")
    )?;
    writeln!(
        out,
        "  --layout    {}",
        BUILTIN_LAYOUTS
            .iter()
            .map(|v| v.id())
            .collect::<Vec<_>>()
            .join(" ")
    )?;
    writeln!(
        out,
        "  --personas  {}",
        ALL_PERSONAS
            .iter()
            .map(|p| p.id)
            .collect::<Vec<_>>()
            .join(",")
    )
}
