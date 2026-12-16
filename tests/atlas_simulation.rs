use imbusy::{
    content::{PipelineStage, STARTUP_ROLES, atlas::PROJECTS, builtin_missions},
    sim::{
        MERGE_HOLD_MS, Simulation, TaskAlert,
        atlas::{Atlas, DeliveryState, HISTORY_LIMIT, PROJECT_COUNT, TRANSIT_MS},
        worker::TranscriptRow,
    },
};

fn launch(n: usize) -> (Simulation, Atlas) {
    let missions = builtin_missions();
    let start = missions.iter().position(|m| m.id == "tidal-core").unwrap();
    let team = Simulation::new(Some(42), n, missions, start, vec![]);
    let atlas = Atlas::new(&team);
    (team, atlas)
}

#[test]
fn project_briefs_have_matching_source_patches_and_checks() {
    let missions = builtin_missions();
    for (i, p) in PROJECTS.iter().enumerate() {
        let mission = missions.iter().find(|m| m.id == p.id).unwrap();
        assert_eq!(Atlas::slot(&mission.id), i);
        assert_eq!(mission.company, p.company);
        let mut unique_paths = std::collections::HashSet::new();
        let team = Simulation::new(
            Some(42),
            STARTUP_ROLES.len(),
            vec![mission.clone()],
            0,
            vec![],
        );
        for (worker, role) in team.workers.iter().zip(STARTUP_ROLES) {
            let patch = p.patch(*role);
            assert!(
                unique_paths.insert(patch.default_path),
                "{} {}",
                p.id,
                role.handle
            );
            assert!(
                mission
                    .artifacts
                    .iter()
                    .any(|path| path == patch.default_path)
            );
            assert_eq!(
                worker.active_file, patch.default_path,
                "{} {}",
                p.id, role.handle
            );
            assert!(patch.added > 0 && (role.prefers_docs || patch.removed > 0));
        }
        for stage in [
            PipelineStage::SpecArch,
            PipelineStage::CoreEngine,
            PipelineStage::ApiSdk,
        ] {
            assert_eq!(
                mission.check_scenario(stage).command,
                p.check(stage).unwrap().command
            );
        }
    }
}

#[test]
fn exports_cannot_bypass_a_failed_gate_or_merge_before_delivery() {
    let (mut sim, mut atlas) = launch(8);
    let mut saw_failure = false;
    let mut waiting = false;
    let mut departure = None;
    let mut arrival = None;
    let mut baseline = None;
    let mut rail_moved = false;
    for _ in 0..1200 {
        atlas.tick(&mut sim, 50);
        let teams = atlas.teams(&sim);
        let tide = &teams[0].workers[1];
        let rail_progress = teams[1]
            .workers
            .iter()
            .map(|w| w.task_progress_pct())
            .collect::<Vec<_>>();
        let first = atlas.links[0];
        if matches!(
            tide.alert,
            Some(TaskAlert::Failed(_) | TaskAlert::Retrying(_))
        ) {
            saw_failure = true;
            assert_eq!(first.state, DeliveryState::Waiting);
            assert_eq!(atlas.links[1].state, DeliveryState::Waiting);
            let initial = baseline.get_or_insert(rail_progress.clone());
            rail_moved |= rail_progress != *initial;
        }
        waiting |= atlas.waiting_for(3, teams[3]).is_some();
        match first.state {
            DeliveryState::Repairing(_) => panic!("Meridian does not inject delivery failures"),
            DeliveryState::Waiting => assert!(!tide.dag_state.is_done()),
            DeliveryState::InTransit(_) => {
                departure.get_or_insert(atlas.elapsed_ms);
                assert!(tide.dag_state.is_done());
            }
            DeliveryState::Received => {
                arrival.get_or_insert(atlas.elapsed_ms);
            }
            DeliveryState::Integrated => {
                assert_eq!(teams[3].bus.next_weave_id(), 20);
                break;
            }
        }
        assert_eq!(teams[3].bus.next_weave_id(), 19);
    }
    assert!(saw_failure && rail_moved);
    assert!(
        waiting,
        "the reef team should reach the merge barrier first"
    );
    assert_eq!(arrival.unwrap() - departure.unwrap(), u64::from(TRANSIT_MS));
    assert_eq!(atlas.links[0].state, DeliveryState::Integrated);
    let reef = atlas.teams(&sim)[3];
    let gate = reef.dag.waves.last().unwrap().gatekeeper_idx;
    assert!(
        matches!(reef.workers[gate].rows.back(), Some(TranscriptRow::ThinkingTrace(note))
        if note.contains("currents.bin v19 from tidal-core"))
    );
    for _ in 0..MERGE_HOLD_MS / 50 {
        atlas.tick(&mut sim, 50);
    }
    assert_eq!(atlas.links[0].state, DeliveryState::Waiting);
    assert_eq!(atlas.links[0].revision, Some(19));
    assert_eq!(
        atlas
            .history
            .iter()
            .rev()
            .find(|e| e.delivery.to == 3)
            .unwrap()
            .delivery
            .state,
        DeliveryState::Integrated
    );
}

#[test]
fn moving_the_foreground_never_changes_the_simulation() {
    let (mut one, mut a) = launch(10);
    let (mut two, mut b) = launch(10);
    for i in 0..1600 {
        if i % 29 == 0 {
            b.focus(&mut two, (i / 29) % PROJECT_COUNT);
        }
        a.tick(&mut one, 100);
        b.tick(&mut two, 100);
        assert_eq!(a.links, b.links);
        if i % 100 == 0 {
            for (s, t) in a.teams(&one).into_iter().zip(b.teams(&two)) {
                assert_eq!(s.mission_idx, t.mission_idx);
                assert_eq!(s.bus.next_weave_id(), t.bus.next_weave_id());
                for (v, w) in s.workers.iter().zip(&t.workers) {
                    assert_eq!(v.task_progress_pct(), w.task_progress_pct());
                    assert_eq!(v.alert, w.alert);
                    assert_eq!(v.rows.len(), w.rows.len());
                    assert_eq!(v.dag_state, w.dag_state);
                }
            }
        }
    }
    assert_eq!(a.history, b.history);
}

#[test]
fn repeated_releases_are_bounded_and_never_consume_an_export_twice() {
    for count in [1, 2, 7, 24] {
        let (mut sim, mut atlas) = launch(count);
        let mut consumed = [0; 3];
        for _ in 0..3600 {
            atlas.tick(&mut sim, 125);
            for exchange in atlas
                .history
                .iter()
                .rev()
                .take_while(|x| x.at_ms == atlas.elapsed_ms)
            {
                let d = exchange.delivery;
                if d.state == DeliveryState::Integrated {
                    let previous = &mut consumed[d.to - 3];
                    let rev = d.revision.unwrap();
                    assert!(rev > *previous);
                    *previous = rev;
                }
            }
            assert!(atlas.history.len() <= HISTORY_LIMIT);
        }
        assert!(
            consumed.iter().all(|&r| r >= 21),
            "{count} agents {consumed:?}"
        );
        assert!(atlas.teams(&sim).iter().all(|s| s.bus.next_weave_id() > 20));
    }
}
