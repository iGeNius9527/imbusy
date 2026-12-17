use std::collections::HashSet;

use imbusy::content::{
    Language, PipelineStage,
    atlas::{Cue, Recovery, SCENES, Scene, all_projects},
    builtin_missions,
};

#[test]
fn named_scenes_map_to_unique_projects_and_role_specific_work() {
    let mut ids = HashSet::new();
    let mut prefixes = HashSet::new();
    let mut titles = HashSet::new();
    let mut problems = HashSet::new();
    for p in all_projects() {
        assert!(ids.insert(p.id));
        assert!(prefixes.insert(p.prefix));
        let (scene, slot) = Scene::locate(p.id).unwrap();
        assert_eq!(scene.projects[slot], p.id);
        let mission = p.mission();
        let mut paths = HashSet::new();
        assert_eq!(mission.role_pool().len(), imbusy::sim::HARD_MAX_AGENTS);
        let mut handles = HashSet::new();
        for (r, role) in mission.role_pool().iter().enumerate() {
            assert!(handles.insert(role.handle));
            let snippet = p.patch(*role);
            assert!(paths.insert(snippet.default_path));
            assert!(snippet.added > 0 && (role.prefers_docs || snippet.removed > 0));
            assert_eq!(mission.artifacts[r], snippet.default_path);
            let task = p
                .task(role.handle)
                .expect("each specialist has a project task");
            assert_eq!(mission.task(*role), task);
            assert!(titles.insert(task.title), "{}", task.title);
            assert!(task.short.len() <= 16, "{}", task.short);
        }
        for stage in [
            PipelineStage::SpecArch,
            PipelineStage::CoreEngine,
            PipelineStage::ApiSdk,
        ] {
            let check = p.check(stage).unwrap();
            assert!(problems.insert(check.problem), "{}", check.problem);
            assert!(!check.recovery.is_empty());
            assert_eq!(mission.check_scenario(stage).command, check.command);
        }
    }
    assert_eq!(all_projects().count(), ids.len());
    assert_eq!(titles.len(), ids.len() * imbusy::sim::HARD_MAX_AGENTS);
    assert_eq!(problems.len(), ids.len() * 3);
}

#[test]
fn exchanges_have_valid_endpoints_and_acyclic_dependencies() {
    for s in &SCENES {
        let mut files = HashSet::new();
        let mut reachable = vec![false; s.projects.len()];
        for r in s.routes {
            assert!(files.insert(r.file));
            assert!(r.from < s.projects.len() && r.to < s.projects.len());
            assert!(r.file.len() <= 12);
            if let Some(risk) = r.incident {
                assert!(!risk.action.is_empty() && !risk.failure.is_empty());
                if risk.kind == Recovery::Rollback {
                    assert!(s.routes.iter().any(|d| d.to == r.to && d.file != r.file));
                }
            }
        }
        for _ in 0..s.projects.len() {
            for i in 0..s.projects.len() {
                reachable[i] = s
                    .routes
                    .iter()
                    .filter(|d| d.to == i)
                    .all(|d| reachable[d.from]);
            }
        }
        assert!(reachable.iter().all(|yes| *yes), "cycle in {}", s.id);
        if let Some(end) = s.finale {
            let mut upstream = vec![false; s.projects.len()];
            upstream[end] = true;
            for _ in 0..s.projects.len() {
                for r in s.routes {
                    upstream[r.from] |= upstream[r.to];
                }
            }
            assert!(upstream.iter().all(|yes| *yes), "orphan in {}", s.id);
        }
    }
}

fn list(args: &[&str]) -> String {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_imbusy"))
        .args(["--list", "--config", "config/config.example.toml"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn catalog_exposes_every_route_and_its_playable_recovery_cue() {
    let index = list(&[]);
    let zh = list(&["--lang", "zh"]);
    for s in &SCENES {
        assert_eq!(index.matches(s.category).count(), 1);
        assert!(zh.contains(Language::Zh.category(s)));
        let out = list(&["--scene", s.id]);
        for p in s.projects {
            assert!(out.contains(*p));
        }
        for r in s.routes {
            assert!(out.contains(Language::En.file(r.file)));
            if let Some(risk) = r.incident {
                let label = risk.kind.label().to_ascii_lowercase();
                assert!(out.contains(&format!("--cue {label}")));
                assert!(label.parse::<Cue>().unwrap().available_in(s));
            }
        }
    }
}

#[test]
fn demos_cover_five_sizes_and_reuse_the_same_projects() {
    assert_eq!(
        SCENES
            .each_ref()
            .map(|s| (s.id, s.projects.len(), s.agents, s.routes.len())),
        [
            ("simple", 1, 3, 0),
            ("software", 1, 8, 0),
            ("parallel", 3, 5, 0),
            ("handoff", 2, 5, 1),
            ("rush", 6, 8, 7)
        ]
    );
    let missions = builtin_missions();
    let mut ids = HashSet::new();
    for (i, s) in SCENES.iter().enumerate() {
        assert_eq!(Scene::find(&s.id.to_uppercase()).unwrap().index(), i);
        let mut tour = s.tour.to_vec();
        tour.sort_unstable();
        assert_eq!(tour, (0..s.projects.len()).collect::<Vec<_>>());
        assert_eq!(s.warmup_ms.len(), tour.len());
        for p in s.projects {
            ids.insert(*p);
            assert!(missions.iter().any(|m| m.id == *p));
        }
    }
    assert_eq!((ids.len(), missions.len()), (8, 8));
}

#[test]
fn names_and_tasks_are_readable_in_both_languages_and_match_the_cli() {
    for m in builtin_missions() {
        for (lang, code) in [(Language::En, "en"), (Language::Zh, "zh")] {
            let mut tasks = HashSet::new();
            let mut people = HashSet::new();
            let report = list(&["--mission", &m.id, "--lang", code, "-n", "24"]);
            assert!(report.contains(lang.rule(&m)) && report.contains(lang.proof(&m)));
            for i in 0..24 {
                let name = lang.actor(&m, i);
                let task = lang.task(&m, i);
                assert!(people.insert(name), "{} {name}", m.id);
                assert!(tasks.insert(task), "{} {task}", m.id);
                assert!(
                    !name.contains(['@', '-', '#']) && !name.chars().any(|c| c.is_ascii_digit())
                );
                assert!(!task.is_empty() && !task.contains(['@', '#']));
                assert!(
                    report.contains(task) && report.contains(name),
                    "{} {task} {name}",
                    m.id
                );
                if lang == Language::Zh {
                    assert!(!task.is_ascii() && !name.is_ascii());
                }
            }
        }
    }
    let report = list(&["--mission", "order-service"]);
    assert!(report.contains("Regression test") && report.contains("8 agents"));
    assert!(!report.contains("@qa-fuzz") && !report.contains("Staged rollout"));
}
