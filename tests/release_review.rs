use std::collections::HashSet;

use clap::Parser;
use imbusy::{
    app::{App, SynergyMode},
    cli::CliArgs,
    config::ResolvedConfig,
    content::{atlas::SCENES, builtin_missions},
    sim::{ReviewStage, Simulation, StoryBeatKind, atlas::DeliveryState, worker::TranscriptRow},
};

fn team(seed: u64, count: usize) -> Simulation {
    let missions = builtin_missions();
    let start = missions.iter().position(|m| m.id == "tidal-core").unwrap();
    Simulation::new(Some(seed), count, missions, start, vec![])
}

#[test]
fn clean_runs_retries_and_extra_evidence_share_a_reproducible_schedule() {
    fn sample(seed: u64, change_report: bool) -> Vec<(usize, bool)> {
        let mut sim = team(seed, 8);
        let mut runs = vec![];
        let mut failure = 0;
        let mut extra = false;
        let mut last = 0;
        for tick in 0..6000 {
            if change_report && tick % 87 == 0 {
                sim.randomize_all_personas();
            }
            sim.tick(50);
            for beat in sim.bus.beats.iter().filter(|b| b.seq > last) {
                match beat.kind {
                    StoryBeatKind::NexusEvent => failure = beat.actor_slot,
                    StoryBeatKind::Review(ReviewStage::Changes) => extra = true,
                    StoryBeatKind::MainlineWeave => {
                        assert_eq!(sim.review.unwrap().stage, ReviewStage::Approved);
                        runs.push((failure, extra));
                        failure = 0;
                        extra = false;
                    }
                    _ => {}
                }
            }
            last = sim.bus.beats.back().unwrap().seq;
            if runs.len() == 4 {
                break;
            }
        }
        let mut cases = runs.clone();
        cases.sort_unstable();
        assert_eq!(cases, [(0, false), (0, true), (2, false), (3, false)]);
        runs
    }
    let first = sample(42, false);
    assert_eq!(first, sample(42, true));
    assert_ne!(first, sample(19, false));
}

fn cue(scene: &str, name: &str, board: &str, size: &str) -> App {
    let cli = CliArgs::parse_from([
        "imbusy",
        "--config",
        "config/config.example.toml",
        "--seed",
        "42",
        "--scene",
        scene,
        "--cue",
        name,
        "--board",
        board,
        "-n",
        size,
    ]);
    App::from_config(ResolvedConfig::load(&cli).unwrap())
}

#[test]
fn reviewer_returns_to_the_same_author_and_approves_only_after_recheck() {
    for board in ["world", "stories", "kanban"] {
        let mut app = cue("festival", "changes", board, "12");
        assert_eq!(app.synergy_mode.view().id(), board);
        let job = app.sim.pending_review().unwrap();
        let peer = job.reviewer.unwrap();
        assert_eq!(job.stage, ReviewStage::Changes);
        assert_ne!(peer, job.author);
        assert_eq!(job.owner(), app.focused);
        for i in [peer, job.author] {
            assert!(matches!(app.sim.workers[i].rows.back(),
                Some(TranscriptRow::ThinkingTrace(note)) if note.contains(job.acceptance.evidence)));
        }
        let mut rechecked = false;
        for _ in 0..120 {
            let current = app.sim.review.unwrap();
            assert_eq!(app.sim.release_id(), job.revision);
            assert_eq!(current.author, job.author);
            assert_eq!(current.reviewer, job.reviewer);
            if current.stage == ReviewStage::Approved {
                break;
            }
            assert_eq!(app.sim.dag.convergence_hold_ms, 0);
            if current.stage == ReviewStage::Recheck {
                rechecked = true;
                assert_eq!(current.owner(), peer);
            }
            app.advance(50);
        }
        assert!(rechecked && app.sim.dag.convergence_hold_ms > 0);
        assert_eq!(app.sim.bus.bundles.back().unwrap().weave_id, job.revision);
    }
}

#[test]
fn review_belongs_to_this_release_and_all_current_inputs() {
    for scene in &SCENES {
        for n in ["1", "2", "8", "24"] {
            let mut app = cue(scene.id, "review", "world", n);
            assert_eq!(app.synergy_mode, SynergyMode::World);
            let job = app.sim.pending_review().unwrap();
            assert_eq!(job.stage, ReviewStage::Review);
            assert_eq!(job.reviewer.is_none(), n == "1");
            assert_eq!(app.sim.current_mission().id, scene.projects[0]);
            let mut reviewed = vec![false; scene.projects.len()];
            for _ in 0..1800 {
                let atlas = app.atlas.as_ref().unwrap();
                for (i, team) in atlas.teams(&app.sim).iter().enumerate() {
                    if let Some(job) = team.pending_review() {
                        reviewed[i] = true;
                        assert_eq!(job.revision, team.bus.next_weave_id());
                        assert!(team.workers.iter().all(|w| w.dag_state.is_done()));
                        assert!(
                            atlas
                                .links
                                .iter()
                                .filter(|d| d.to == i)
                                .all(|d| d.state == DeliveryState::Received)
                        );
                        if scene.finale.is_some() {
                            assert!(!atlas.shipped[i]);
                            if scene.inputs(i) > 0 {
                                assert!(
                                    atlas
                                        .links
                                        .iter()
                                        .filter(|d| d.from == i)
                                        .all(|d| d.state == DeliveryState::Waiting)
                                );
                            }
                        }
                    }
                }
                if reviewed.iter().all(|&seen| seen) {
                    break;
                }
                app.advance(50);
            }
            assert!(
                reviewed.iter().all(|&seen| seen),
                "{} {n} {reviewed:?}",
                scene.id
            );
        }
    }
}

#[test]
fn every_mission_has_its_own_criterion_and_resizing_discards_old_approvals() {
    let mut rules = HashSet::new();
    let mut evidence = HashSet::new();
    for mission in builtin_missions() {
        let a = mission.acceptance();
        assert!(
            rules.insert(a.condition) && evidence.insert(a.evidence),
            "{}",
            mission.id
        );
        assert!(!a.condition.is_empty() && !a.evidence.is_empty());
    }
    let mut app = cue("rush", "review", "world", "10");
    assert!(app.sim.pending_review().is_some());
    assert!(app.sim.set_team_size(1));
    assert!(app.sim.review.is_none());
}
