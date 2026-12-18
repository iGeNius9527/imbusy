use std::{
    env, fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    agents::{ALL_PERSONAS, find_any_persona_index},
    cli::CliArgs,
    collab::CollabPerspective,
    content::{
        MissionKind, MissionSpec,
        atlas::{Cue, DEFAULT_SCENE, SCENES, Scene},
        builtin_missions,
    },
    layout::{BUILTIN_LAYOUTS, LayoutMode, find_layout_index},
    sim::{HARD_MAX_AGENTS, MAX_DEFAULT_AGENTS, MIN_DEFAULT_AGENTS},
    theme::{ALL_THEMES, find_theme_index},
    ui::views::{BUILTIN_COLLAB_VIEWS, find_collab_view_index},
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FileConfig {
    pub lang: Option<crate::content::Language>,
    pub min_agents: Option<usize>,
    pub max_agents: Option<usize>,
    pub agents: Option<usize>,
    pub layout: Option<String>,
    pub mode: Option<crate::collab::DisplayMode>,
    pub board: Option<String>,
    pub tour: Option<bool>,
    pub scene: Option<String>,
    pub showcase: Option<bool>,
    pub cue: Option<String>,
    pub theme: Option<String>,
    pub mission: Option<String>,
    pub personas: Option<Vec<String>>,
    pub speed: Option<f32>,
    pub fps: Option<u16>,
    pub stealth: Option<bool>,
    pub use_cwd: Option<bool>,
    pub auto_git: Option<bool>,
    pub custom_missions: Vec<CustomMissionConfig>,
    pub work: Option<crate::local::Plan>,
    pub profile: Option<crate::local::Profile>,
    pub volume: Option<u32>,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomMissionConfig {
    pub id: String,
    #[serde(default)]
    pub kind: MissionKind,
    #[serde(default)]
    pub ticket_prefix: Option<String>,
    pub company: String,
    pub repo_name: String,
    #[serde(default = "default_branch")]
    pub branch: String,
    pub sprint_goal: String,
    #[serde(default)]
    pub milestones: Vec<String>,
    #[serde(default)]
    pub artifacts: Vec<String>,
}

fn default_branch() -> String {
    "main".to_string()
}

/// Resolved runtime settings merging built-in defaults, optional TOML config, and CLI flags.
#[derive(Debug, Clone)]
pub struct ResolvedConfig {
    pub setup: bool,
    pub lang: crate::content::Language,
    pub exact_agents: Option<usize>,
    pub min_agents: usize,
    pub max_agents: usize,
    pub layout: LayoutMode,
    pub view_idx: usize,
    pub tour: bool,
    pub showcase: bool,
    pub cue: Option<Cue>,
    /// Keep all teams on the clock when opening a scene in a project view.
    pub scene_idx: Option<usize>,
    pub use_scene_size: bool,
    pub theme_idx: usize,
    pub missions: Vec<MissionSpec>,
    pub mission_idx: usize,
    pub allowed_personas: Vec<usize>,
    pub speed: f32,
    pub fps: u16,
    pub stealth: bool,
    pub seed: Option<u64>,
}

impl ResolvedConfig {
    /// Resolve an explicit request without inferring a project from the
    /// host process's directory (also used by the catalog and examples).
    pub fn load(cli: &CliArgs) -> Result<Self, String> {
        Self::resolve(cli, None)
    }

    /// Interactive or headless application launch from the given directory.
    /// A caller can pass a path without changing the process working directory.
    pub fn launch_in(cli: &CliArgs, root: &Path) -> Result<Self, String> {
        Self::resolve(cli, Some(root))
    }

    fn resolve(cli: &CliArgs, root: Option<&Path>) -> Result<Self, String> {
        let file_cfg = if let Some(path) = &cli.config {
            load_toml_file(path)?
        } else if let Some(default_path) = default_config_path()
            && default_path.is_file()
        {
            load_toml_file(&default_path)?
        } else {
            FileConfig::default()
        };

        let lang = cli.lang.or(file_cfg.lang).unwrap_or_default();
        let local = resolve_local(cli, &file_cfg, lang, root)?;
        let min_override = cli.min_agents.or(file_cfg.min_agents);
        let max_override = cli.max_agents.or(file_cfg.max_agents);
        let mut min_agents = min_override
            .unwrap_or(MIN_DEFAULT_AGENTS)
            .clamp(1, HARD_MAX_AGENTS);
        let mut max_agents = max_override
            .unwrap_or(MAX_DEFAULT_AGENTS)
            .clamp(1, HARD_MAX_AGENTS);
        if min_agents > max_agents {
            std::mem::swap(&mut min_agents, &mut max_agents);
        }

        let exact_agents = if let Some(plan) = &local {
            if !plan.checklist.is_empty() {
                Some(plan.count())
            } else if cli.min_agents.is_some() || cli.max_agents.is_some() {
                cli.agents.map(|n| n.clamp(1, HARD_MAX_AGENTS))
            } else {
                Some(
                    cli.agents
                        .unwrap_or_else(|| plan.count())
                        .clamp(1, HARD_MAX_AGENTS),
                )
            }
        } else {
            cli.agents
                .or(file_cfg.agents)
                .map(|n| n.clamp(1, HARD_MAX_AGENTS))
        };

        let use_scene_size =
            exact_agents.is_none() && min_override.is_none() && max_override.is_none();
        let layout_query = cli.layout.as_deref().or(file_cfg.layout.as_deref());
        let layout_idx = match layout_query {
            Some(q) => find_layout_index(q).ok_or_else(|| {
                let valid: Vec<&str> = BUILTIN_LAYOUTS.iter().map(|l| l.id()).collect();
                format!(
                    "unknown layout '{q}'. Available layouts: {}",
                    valid.join(", ")
                )
            })?,
            None => 0,
        };
        let layout = LayoutMode::from_index(layout_idx);

        // An explicit CLI selection replaces the file's scene/mission pair.
        let (scene_query, mission_query) = if local.is_some() {
            (None, None)
        } else if cli.scene.is_some() || cli.mission.is_some() {
            (cli.scene.as_deref(), cli.mission.as_deref())
        } else {
            (file_cfg.scene.as_deref(), file_cfg.mission.as_deref())
        };
        let cue_query = cli.cue.as_deref().or_else(|| {
            if local.is_some() || cli.scene.is_some() || cli.mission.is_some() {
                None
            } else {
                file_cfg.cue.as_deref()
            }
        });
        let cue = cue_query.map(str::parse::<Cue>).transpose()?;
        let showcase =
            local.is_none() && (cli.showcase || (!cli.tour && file_cfg.showcase.unwrap_or(false)));
        let tour = local.is_none() && !showcase && (cli.tour || file_cfg.tour.unwrap_or(false));
        let explicit_mode = cli.mode.or(file_cfg.mode.filter(|_| cli.board.is_none()));
        let scene = match scene_query {
            Some(q) => Some(Scene::find(q).ok_or_else(|| {
                let valid = SCENES.iter().map(|s| s.id).collect::<Vec<_>>().join(", ");
                format!("unknown scene '{q}'. Available scenes: {valid}")
            })?),
            None if mission_query.is_none() && cue.is_some() => Some(DEFAULT_SCENE),
            None if showcase && mission_query.is_none() => Some(&SCENES[0]),
            None if local.is_none() && mission_query.is_none() && explicit_mode.is_some() => {
                Some(DEFAULT_SCENE)
            }
            None => None,
        };
        let mission_query = mission_query.or_else(|| scene.map(|s| s.projects[0]));
        let portfolio =
            |idx: usize| BUILTIN_COLLAB_VIEWS[idx].perspective() == CollabPerspective::Portfolio;
        let preferred =
            scene.or_else(|| mission_query.and_then(|id| Scene::locate(id).map(|(s, _)| s)));
        // The example never constrains the display mode. Use a familiar
        // development board on first opening the software demo.
        let board_query = explicit_mode
            .map(crate::collab::DisplayMode::board)
            .or(cli.board.as_deref())
            .or(local.as_ref().map(|_| "kanban"))
            .or(file_cfg.board.as_deref())
            .or(tour.then_some("world"))
            .or_else(|| {
                preferred.map(|s| match s.id {
                    "software" => "kanban",
                    "simple" if scene.is_none() => "stories",
                    _ => "world",
                })
            });
        let view_idx = match board_query {
            Some(q) => find_collab_view_index(q).ok_or_else(|| {
                let valid: Vec<&str> = BUILTIN_COLLAB_VIEWS.iter().map(|v| v.id()).collect();
                format!(
                    "unknown collaboration view '{q}'. Available views: {}",
                    valid.join(", ")
                )
            })?,
            None if mission_query.is_none_or(|id| Scene::locate(id).is_some()) => {
                find_collab_view_index("world").expect("built-in world view")
            }
            None => 0,
        };

        if showcase
            && !portfolio(view_idx)
            && !matches!(BUILTIN_COLLAB_VIEWS[view_idx].id(), "kanban" | "stories")
        {
            return Err("--showcase requires kanban or explore mode".to_owned());
        }

        let theme_query = cli.theme.as_deref().or(file_cfg.theme.as_deref());
        let theme_idx = match theme_query {
            Some(q) => find_theme_index(q).ok_or_else(|| {
                let valid: Vec<&str> = ALL_THEMES.iter().map(|t| t.slug).collect();
                format!(
                    "unknown theme '{q}'. Available themes: {}",
                    valid.join(", ")
                )
            })?,
            None => 0,
        };

        let mut missions = builtin_missions();
        for cm in file_cfg.custom_missions {
            let prefix = cm.ticket_prefix.unwrap_or_else(|| {
                let letters: String = cm
                    .id
                    .chars()
                    .filter(|c| c.is_ascii_alphabetic())
                    .take(3)
                    .collect();
                if letters.is_empty() {
                    "TSK".into()
                } else {
                    letters.to_ascii_uppercase()
                }
            });
            missions.push(MissionSpec {
                local: None,
                id: cm.id,
                kind: cm.kind,
                ticket_prefix: prefix,
                company: cm.company,
                repo_name: cm.repo_name,
                branch: cm.branch,
                sprint_goal: cm.sprint_goal,
                milestones: if cm.milestones.is_empty() {
                    vec![
                        "Architecture RFC & interface lock".into(),
                        "Core implementation & unit verification".into(),
                        "Canary rollout & telemetry sign-off".into(),
                    ]
                } else {
                    cm.milestones
                },
                artifacts: if cm.artifacts.is_empty() {
                    vec![
                        "docs/architecture.md".into(),
                        "src/engine.rs".into(),
                        "pkg/api/handler.go".into(),
                        "web/src/App.tsx".into(),
                    ]
                } else {
                    cm.artifacts
                },
            });
        }

        let mission_idx = match mission_query {
            Some(q) => missions
                .iter()
                .position(|m| m.id.eq_ignore_ascii_case(q) || m.repo_name.eq_ignore_ascii_case(q))
                .ok_or_else(|| {
                    let valid: Vec<&str> = missions.iter().map(|m| m.id.as_str()).collect();
                    format!(
                        "unknown mission '{q}'. Available missions: {}",
                        valid.join(", ")
                    )
                })?,
            None if local.is_some() => missions.len(),
            None if portfolio(view_idx) || cue.is_some() => missions
                .iter()
                .position(|m| m.id == DEFAULT_SCENE.projects[0])
                .expect("built-in world mission"),
            None => 0,
        };

        if let Some(plan) = local {
            missions.push(plan.mission());
        }

        if let Some(scene) = scene
            && !scene
                .projects
                .iter()
                .any(|&p| p == missions[mission_idx].id)
        {
            let members = scene.projects.join(", ");
            return Err(format!(
                "mission '{}' does not belong to '{}'. Choose from {members}",
                missions[mission_idx].id, scene.id
            ));
        }

        if let Some(cue) = cue {
            if !portfolio(view_idx)
                && !matches!(BUILTIN_COLLAB_VIEWS[view_idx].id(), "stories" | "kanban")
            {
                return Err("--cue requires the world, stories or kanban board".into());
            }
            let scene = preferred.unwrap_or(&SCENES[1]);
            if !cue.available_in(scene) {
                let available = SCENES
                    .iter()
                    .filter(|s| cue.available_in(s))
                    .map(|s| s.id)
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(format!(
                    "cue '{}' is unavailable in '{}'. Try {available}",
                    cue_query.unwrap_or_default(),
                    scene.id
                ));
            }
        }

        let persona_list = if !cli.personas.is_empty() {
            Some(&cli.personas)
        } else {
            file_cfg.personas.as_ref()
        };

        let allowed_personas = if let Some(queries) = persona_list {
            let mut indices = Vec::new();
            for q in queries {
                let q_trim = q.trim();
                if q_trim.is_empty() {
                    continue;
                }
                let idx = find_any_persona_index(q_trim).ok_or_else(|| {
                    let valid: Vec<&str> = ALL_PERSONAS.iter().map(|p| p.id).collect();
                    format!(
                        "unknown task report '{q_trim}'. Use a report ID from --list: {}",
                        valid.join(", ")
                    )
                })?;
                if !indices.contains(&idx) {
                    indices.push(idx);
                }
            }
            indices
        } else {
            Vec::new() // Empty = auto-select modality-appropriate personas per mission!
        };

        let mut fps = cli.fps.or(file_cfg.fps).unwrap_or(20).clamp(4, 60);
        let mut speed = cli.speed.or(file_cfg.speed).unwrap_or(1.0).clamp(0.2, 5.0);

        if cli.eco {
            fps = fps.min(8);
            speed = (speed * 0.75).max(0.25);
        }

        let stealth = cli.stealth || file_cfg.stealth.unwrap_or(false);

        Ok(Self {
            setup: cli.setup,
            lang,
            exact_agents,
            min_agents,
            max_agents,
            layout,
            view_idx,
            tour,
            showcase,
            cue,
            scene_idx: scene
                .or(preferred
                    .filter(|_| cue.is_some() || explicit_mode.is_some() || tour || showcase))
                .map(Scene::index),
            use_scene_size,
            theme_idx,
            missions,
            mission_idx,
            allowed_personas,
            speed,
            fps,
            stealth,
            seed: cli.seed,
        })
    }
}

fn load_toml_file(path: &Path) -> Result<FileConfig, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("failed to read config '{}': {e}", path.display()))?;
    toml::from_str::<FileConfig>(&raw)
        .map_err(|e| format!("failed to parse TOML in '{}': {e}", path.display()))
}

pub(crate) fn default_config_path() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("imbusy").join("config.toml"));
    }
    std::env::home_dir().map(|home| home.join(".config").join("imbusy").join("config.toml"))
}

/// A direct launch may select a Git root. Configured workflows and
/// explicit sources take precedence. Never walk up to a parent directory.
fn resolve_local(
    cli: &CliArgs,
    cfg: &FileConfig,
    l: crate::content::Language,
    root: Option<&Path>,
) -> Result<Option<crate::local::Plan>, String> {
    use crate::local::{Plan, Profile, recognize};
    let other = cli.scene.is_some()
        || cli.mission.is_some()
        || cli.cue.is_some()
        || cli.tour
        || cli.showcase
        || cli.board.is_some();
    let cwd = root.unwrap_or(Path::new("."));
    let mut source = cli
        .local
        .as_deref()
        .or((cli.use_cwd && !other).then_some(cwd));
    let mut guessed = None;
    let saved = cfg
        .work
        .as_ref()
        .filter(|_| !other && source.is_none() && cli.tasks.is_none() && cli.profile.is_none());
    let preset = cli.profile.or_else(|| {
        cfg.profile
            .filter(|_| !other && source.is_none() && cli.tasks.is_none())
    });
    if saved.is_none() && source.is_none() && cli.tasks.is_none() && preset.is_none() {
        if !cli.setup && (cli.volume.is_some() || cli.unit.is_some()) {
            return Err(l
                .pick(
                    "Batch settings require --setup, --profile, --local or --tasks.",
                    "请配合 --setup、--profile、--local 或 --tasks 设置模拟批量和单位。",
                )
                .into());
        }
        let auto = !cli.no_auto_git
            && !other
            && !cli.list
            && cli.volume.is_none()
            && cli.unit.is_none()
            && cfg.scene.is_none()
            && cfg.mission.is_none()
            && cfg.board.is_none()
            && cfg.cue.is_none()
            && !cfg.showcase.unwrap_or(false)
            && !cfg.tour.unwrap_or(false);
        if auto {
            if cfg.use_cwd == Some(true) {
                source = Some(cwd);
            } else if cfg.auto_git.unwrap_or(cli.config.is_none()) {
                guessed = root.and_then(crate::local::repository);
            }
        }
        if !cli.setup && guessed.is_none() && source.is_none() {
            return Ok(None);
        }
    }
    let config = cli.config.clone().or_else(default_config_path);
    for path in [source, cli.tasks.as_deref(), config.as_deref()]
        .into_iter()
        .flatten()
    {
        if let Some(out) = &cli.dump_svg
            && out.exists()
            && crate::local::aliases(path, out)
        {
            return Err(l
                .pick(
                    "Choose a different SVG output file.",
                    "请另选一个文件保存 SVG，避免覆盖输入文件",
                )
                .into());
        }
    }
    let mut plan = match (source, saved, guessed) {
        (Some(path), _, _) => Plan::detected(recognize(path, l)?),
        (_, Some(saved), _) => saved.clone(),
        (_, _, Some(d)) => Plan::detected(d),
        _ => Plan::new(preset.unwrap_or(if cli.setup && cli.tasks.is_none() {
            Profile::Warehouse
        } else {
            Profile::Office
        })),
    };
    if let Some(p) = preset {
        plan.set_profile(p);
    }
    if plan.profile == Profile::Software {
        if cli.volume.is_some() || cli.unit.is_some() {
            return Err(l
                .pick(
                    "Software uses tasks. Set the team size with -n.",
                    "软件开发按任务展示，请用 -n 设置助手人数。",
                )
                .into());
        }
        plan.software.get_or_insert_default();
    } else if let Some(n) = cli.volume.or(cfg.volume) {
        plan.volume = n;
    }
    if let Some(unit) = &cli.unit {
        plan.unit = Some(unit.clone());
    } else if plan.software.is_none()
        && saved.is_none()
        && preset == cfg.profile
        && cfg.profile.is_some()
    {
        plan.unit = cfg.unit.clone();
    }
    if let Some(path) = &cli.tasks {
        plan.load_tasks(path, l)?;
    }
    plan.validate(l)?;
    Ok(Some(plan))
}
