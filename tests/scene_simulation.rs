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
                            let first = atlas
                                .orders
                                .unwrap()
                                .manifest(imbusy::sim::atlas::Delivery { attempt: 1, ..*d })
                                .unwrap();
                            assert_eq!(d.attempt, if first.matches() { 1 } else { 2 });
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
                    assert!((1..=2).contains(&incidents[i]), "{}", r.file);
                }
            }
        }
    }
}

#[test]
fn replay_and_rebuild_keep_the_valid_input_and_retry_the_same_version() {
    let (mut sim, mut atlas) = launch(Scene::find("rush").unwrap(), 0, 8);
    let mut fixed = Vec::new();
    for _ in 0..2400 {
        atlas.tick(&mut sim, 50);
        let Some(&trigger) = atlas.recovery() else {
            continue;
        };
        let job = trigger.repair().unwrap();
        let to = trigger.to;
        let (owner, partner, resend) = match job.incident.kind {
            Recovery::Replay => (to, "holds.csv", false),
            Recovery::Rebuild => (trigger.from, "packed.csv", true),
        };
        let original = trigger.owner(&atlas.teams(&sim)).unwrap();
        assert_eq!(original.0, owner);
        assert_eq!(trigger.attempt, 1);
        assert!(!trigger.accepted(atlas.orders));
        let other = *atlas.links.iter().find(|d| d.file == partner).unwrap();
        assert!(other.accepted(atlas.orders));
        for _ in 0..job.duration_ms / 50 {
            let d = *atlas.recovery().unwrap();
            let (slot, worker) = d.owner(&atlas.teams(&sim)).unwrap();
            assert_eq!(slot, owner);
            assert_eq!(worker != original.1, d.repair().unwrap().verifying());
            assert!(!atlas.shipped[to] && atlas.teams(&sim)[to].review.is_none());
            assert!(atlas.links.contains(&other));
            atlas.tick(&mut sim, 50);
        }
        let retry = *atlas.links.iter().find(|l| l.file == trigger.file).unwrap();
        assert_eq!(retry.revision, trigger.revision);
        assert_eq!(retry.attempt, 2);
        assert_eq!(
            retry.state,
            if resend {
                DeliveryState::InTransit(0)
            } else {
                DeliveryState::Received
            }
        );
        fixed.push(trigger.file);
        if fixed.len() == 2 {
            break;
        }
    }
    assert_eq!(fixed, ["auth.ndj", "track.csv"]);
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
