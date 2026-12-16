use std::collections::HashSet;

use imbusy::content::{
    PipelineStage,
    atlas::{Recovery, SCENES, Scene, all_projects},
};

#[test]
fn named_scenes_map_to_unique_projects_and_role_specific_work() {
    let mut ids = HashSet::new();
    let mut prefixes = HashSet::new();
    let mut titles = HashSet::new();
    let mut problems = HashSet::new();
    for (i, s) in SCENES.iter().enumerate() {
        assert_eq!(Scene::find(&s.id.to_uppercase()).unwrap().index(), i);
        let mut tour = s.tour;
        tour.sort_unstable();
        assert_eq!(tour, [0, 1, 2, 3, 4, 5]);
        for (j, p) in s.projects.iter().enumerate() {
            assert!(ids.insert(p.id));
            assert!(prefixes.insert(p.prefix));
            let (scene, slot) = Scene::locate(p.id).unwrap();
            assert_eq!((scene.id, slot), (s.id, j));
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
                if s.finale.is_some() || r < 8 {
                    let task = p
                        .task(role.handle)
                        .expect("each specialist has a project task");
                    assert_eq!(mission.task(*role), task);
                    assert!(titles.insert(task.title), "{}", task.title);
                    assert!(task.short.len() <= 16, "{}", task.short);
                }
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
    }
    assert_eq!(all_projects().count(), ids.len());
    assert_eq!(titles.len(), 6 * 8 + 24 * 24);
    assert_eq!(problems.len(), ids.len() * 3);
}

#[test]
fn exchanges_have_valid_endpoints_and_acyclic_dependencies() {
    for s in &SCENES {
        let mut files = HashSet::new();
        let mut reachable = [false; 6];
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
        if s.id != "meridian" {
            let mut upstream = [false; 6];
            upstream[5] = true;
            for _ in 0..s.projects.len() {
                for r in s.routes {
                    upstream[r.from] |= upstream[r.to];
                }
            }
            assert!(upstream.iter().all(|yes| *yes), "orphan in {}", s.id);
        }
    }
}
