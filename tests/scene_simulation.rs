use imbusy::{
    content::{
        atlas::{Recovery, SCENES, Scene},
        builtin_missions,
    },
    sim::{
        Simulation,
        atlas::{Atlas, DeliveryState, HISTORY_LIMIT},
        worker::TranscriptRow,
    },
};

fn launch(s: &'static Scene, slot: usize, n: usize) -> (Simulation, Atlas) {
    let missions = builtin_missions();
    let index = missions
        .iter()
        .position(|m| m.id == s.projects[slot % s.projects.len()])
        .unwrap();
    let team = Simulation::new(Some(42), n, missions, index, vec![]);
    let atlas = Atlas::for_scene(&team, s);
    (team, atlas)
}

#[test]
fn chains_fan_in_once_per_round_even_on_small_teams_and_uneven_ticks() {
    use DeliveryState::*;
    for s in &SCENES {
        for (slot, count) in [8, 1, 2, 3, 5, 24].into_iter().enumerate() {
            let (mut sim, mut atlas) = launch(s, slot, count);
            let mut versions = vec![None; s.routes.len()];
            let mut outcomes = 0;
            let mut incidents = vec![0; s.routes.len()];
            let mut reviews = vec![0; s.routes.len()];
            let dt = if count == 8 { 50 } else { 137 };
            for step in 0..(360_000 / dt) {
                if step % 31 == 0 {
                    atlas.focus(&mut sim, (step as usize / 31) % s.projects.len());
                }
                let previous = atlas.completed_at;
                let old = atlas.links.clone();
                atlas.tick(&mut sim, dt);
                assert!(atlas.history.len() <= HISTORY_LIMIT);
                for (i, d) in atlas.links.iter().enumerate() {
                    if !matches!(d.state, Waiting) && s.routes.iter().any(|r| r.to == d.from) {
                        assert!(atlas.shipped[d.from], "relay {} sent too early", d.file);
                    }
                    if let Some(job) = d.repair() {
                        assert!(!atlas.shipped[d.to]);
                        let (owner, idx) = d.owner(&atlas.teams(&sim)).unwrap();
                        if old[i]
                            .repair()
                            .is_none_or(|p| p.verifying() != job.verifying())
                        {
                            if job.verifying() {
                                reviews[i] += 1
                            } else {
                                incidents[i] += 1
                            }
                            assert!(atlas.teams(&sim)[owner].workers[idx].rows.iter().any(|row| {
                                matches!(row, TranscriptRow::ThinkingTrace(text) if text.contains(d.file) && text.contains(job.task()))
                            }));
                        }
                    }
                    if d.state == Integrated && old[i].state != Integrated {
                        assert!(
                            old.iter()
                                .filter(|l| l.to == d.to)
                                .all(|l| l.state == Received)
                        );
                        assert!(
                            d.revision > versions[i],
                            "reused {} {:?}",
                            d.file,
                            d.revision
                        );
                        versions[i] = d.revision;
                        if s.routes[i].incident.is_some() {
                            assert_eq!(d.attempt, 2);
                        }
                    }
                }
                if previous.is_none() && atlas.completed_at.is_some() {
                    outcomes += 1;
                    assert!(atlas.links.iter().all(|d| d.state == Integrated));
                    assert!(atlas.shipped.iter().all(|yes| *yes));
                    assert_eq!(atlas.round, outcomes);
                    if outcomes == 2 {
                        break;
                    }
                }
            }
            assert_eq!(outcomes, 2, "{} team size {count} {:?}", s.id, atlas.links);
            assert_eq!(incidents, reviews);
            for (i, r) in s.routes.iter().enumerate() {
                if r.incident.is_some() {
                    assert_eq!(incidents[i], 2, "{}", r.file);
                }
            }
        }
    }
}

#[test]
fn rollback_revokes_both_inputs_and_only_then_retries_the_same_versions() {
    let (mut sim, mut atlas) = launch(Scene::find("cutover").unwrap(), 0, 8);
    for _ in 0..1_600 {
        atlas.tick(&mut sim, 50);
        if let Some(trigger) = atlas.recovery()
            && trigger.repair().unwrap().incident.kind == Recovery::Rollback
        {
            let to = trigger.to;
            let inputs = atlas
                .links
                .iter()
                .filter(|d| d.to == to)
                .copied()
                .collect::<Vec<_>>();
            assert_eq!(inputs.len(), 2);
            assert!(
                inputs
                    .iter()
                    .all(|d| d.repair().is_some() && d.attempt == 1)
            );
            assert_eq!(trigger.file, "trial.rpt");
            let duration = trigger.repair().unwrap().duration_ms;
            for _ in 0..duration / 50 {
                atlas.tick(&mut sim, 50);
                assert!(!atlas.shipped[to]);
            }
            for d in inputs {
                let retry = atlas.links.iter().find(|l| l.file == d.file).unwrap();
                assert_eq!(retry.revision, d.revision);
                assert_eq!(retry.attempt, 2);
                assert_eq!(retry.state, DeliveryState::InTransit(0));
            }
            return;
        }
    }
    panic!("no rollback");
}

#[test]
fn a_parked_project_can_change_crew_and_rejoin_the_next_release() {
    for scene in &SCENES {
        let (mut sim, mut atlas) = launch(scene, 0, 7);
        let mut edited = false;
        for _ in 0..2_400 {
            atlas.tick(&mut sim, 100);
            if atlas.shipped[0] && !edited {
                assert!(sim.add_agent());
                edited = true;
            }
            if atlas.round == 2 && atlas.completed_at.is_some() {
                break;
            }
        }
        assert!(
            edited && atlas.completed_at.is_some() && atlas.round == 2,
            "{}",
            scene.id
        );
    }
}
