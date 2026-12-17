use std::collections::HashSet;

use clap::Parser;
use imbusy::{
    app::{App, SynergyMode},
    cli::CliArgs,
    collab::{CollabSnapshot, project_task_tickets, project_workflow_columns},
    config::ResolvedConfig,
    content::{PipelineStage, builtin_missions},
    sim::{Simulation, StoryBeatKind, TaskAlert},
};
use ratatui::{Terminal, backend::TestBackend};

#[test]
fn every_builtin_role_has_distinct_names_that_survive_cli_switches() {
    for mission in builtin_missions() {
        assert_eq!(mission.role_pool().len(), imbusy::sim::HARD_MAX_AGENTS);
        let mut names = HashSet::new();
        let mut short_names = HashSet::new();
        for role in mission.role_pool() {
            let task = mission.task(*role);
            assert!(names.insert(task.title), "{} {}", mission.id, task.title);
            assert!(
                short_names.insert(task.short),
                "{} {}",
                mission.id,
                task.short
            );
            assert!(task.title.split_whitespace().count() >= 3, "{}", task.title);
            assert!(!task.short.contains('@') && task.short.len() <= 16);
        }
        let mut sim = Simulation::new(Some(42), 10, vec![mission], 0, vec![]);
        let before = sim.workers[1].task;
        sim.randomize_all_personas();
        assert_eq!(before, sim.workers[1].task);
    }
}

#[test]
fn failure_freezes_only_the_affected_branch_until_the_rerun_passes() {
    let mut sim = Simulation::new(Some(42), 10, builtin_missions(), 0, vec![]);
    let gate = sim.dag.waves[1].gatekeeper_idx;
    let sibling = sim.dag.waves[1].member_indices[1];
    let dependents: Vec<_> = sim.dag.waves[2..]
        .iter()
        .flat_map(|wave| wave.member_indices.iter().copied())
        .collect();
    let initial: Vec<_> = sim.workers.iter().map(|w| w.rows.len()).collect();
    for _ in 0..300 {
        sim.tick(50);
        if matches!(sim.workers[gate].alert, Some(TaskAlert::Failed(_))) {
            break;
        }
    }
    assert_eq!(
        sim.workers[gate].alert,
        Some(TaskAlert::Failed("Two clicks created two orders"))
    );
    let frozen = sim.workers[gate].progress_value();
    let sibling_before = sim.workers[sibling].progress_value();
    let mut failed_ticks = 0;
    let mut retry_ticks = 0;
    for _ in 0..200 {
        match sim.workers[gate].alert {
            Some(TaskAlert::Failed(_)) => failed_ticks += 1,
            Some(TaskAlert::Retrying(_)) => retry_ticks += 1,
            _ => break,
        }
        assert_eq!(sim.workers[gate].progress_value(), frozen);
        assert!(sim.bus.in_flight.is_empty());
        assert!(!sim.workers[gate].dag_state.is_done());
        for &idx in &dependents {
            let w = &sim.workers[idx];
            assert_eq!(w.alert, Some(TaskAlert::Blocked("Fix duplicates")));
            assert_eq!(w.rows.len(), initial[idx]);
            assert!(w.dag_state.is_waiting());
        }
        let snap = CollabSnapshot::capture(&sim, 0);
        assert_eq!(snap.blocked_count(), dependents.len());
        let tickets = project_task_tickets(&snap);
        assert_eq!(tickets[0].task, sim.workers[gate].task);
        assert_eq!(tickets[0].alert, sim.workers[gate].alert);
        let columns = project_workflow_columns(&snap);
        assert_eq!(columns[1].nodes[0].alert, tickets[0].alert);
        sim.tick(50);
    }
    assert!(failed_ticks >= 40 && retry_ticks >= 20);
    assert!(sim.workers[sibling].progress_value() > sibling_before);
    assert!(dependents.iter().all(|&i| sim.workers[i].alert.is_none()));
    for _ in 0..150 {
        sim.tick(50);
        if sim.workers[gate].dag_state.is_done() {
            break;
        }
    }
    let beats: Vec<_> = sim
        .bus
        .beats
        .iter()
        .filter(|b| b.actor_slot == gate + 1)
        .map(|b| b.kind)
        .collect();
    assert_eq!(
        beats,
        [
            StoryBeatKind::NexusEvent,
            StoryBeatKind::CheckRetry,
            StoryBeatKind::CheckPassed,
            StoryBeatKind::ChapterSealed
        ]
    );
    assert!(
        sim.workers[sim.dag.waves[2].gatekeeper_idx]
            .dag_state
            .is_unlocking()
    );
}

#[test]
fn different_checkpoints_recover_and_converge_across_runs() {
    for mission in builtin_missions() {
        let mut sim = Simulation::new(Some(42), 10, vec![mission], 0, vec![]);
        let mut stages = Vec::new();
        let mut completions = 0;
        let mut last = 0;
        for _ in 0..5000 {
            sim.tick(50);
            for beat in sim.bus.beats.iter().rev().take_while(|b| b.seq > last) {
                if beat.kind == StoryBeatKind::NexusEvent && [2, 3].contains(&beat.actor_slot) {
                    stages.push(beat.stage);
                }
                if beat.kind == StoryBeatKind::MainlineWeave {
                    completions += 1;
                }
            }
            last = sim.bus.beats.back().map_or(last, |b| b.seq);
            if completions == 2 {
                break;
            }
        }
        assert_eq!(completions, 2, "{}", sim.current_mission().id);
        assert_eq!(
            stages,
            [PipelineStage::CoreEngine, PipelineStage::ApiSdk],
            "{}",
            sim.current_mission().id
        );
    }
}

#[test]
fn every_view_reports_the_same_failure_and_rebuilds_clear_it() {
    let args = CliArgs::parse_from([
        "imbusy",
        "-n",
        "10",
        "--mission",
        "order-service",
        "--seed",
        "42",
    ]);
    let mut app = App::from_config(ResolvedConfig::load(&args).unwrap());
    for _ in 0..40 {
        app.sim.tick(50);
    }
    for view in SynergyMode::ALL {
        app.synergy_mode = view;
        for (cols, rows) in [(80, 24), (176, 48)] {
            let mut terminal = Terminal::new(TestBackend::new(cols, rows)).unwrap();
            terminal.draw(|frame| app.render_frame(frame)).unwrap();
            let buf = terminal.backend().buffer();
            let row = |y| (0..cols).map(|x| buf[(x, y)].symbol()).collect::<String>();
            assert!(!row(0).contains("CI ✓"));
            let visible = (0..rows)
                .map(row)
                .collect::<Vec<_>>()
                .join("\n")
                .to_ascii_lowercase();
            assert!(
                visible.contains("failed") && visible.contains("5 blocked"),
                "{view:?} {cols} {visible}"
            );
            assert!(
                visible.contains("two clicks created two orders"),
                "{view:?} {cols} {visible}"
            );
            let snap = CollabSnapshot::capture(&app.sim, app.focused);
            assert_eq!(snap.blocked_count(), 5);
            assert!(matches!(snap.nodes[1].alert, Some(TaskAlert::Failed(_))));
        }
    }
    app.sim.select_mission(2);
    assert!(app.sim.workers.iter().all(|w| w.alert.is_none()));
    assert_eq!(app.sim.workers[1].task.short, "Set stock aside");
}
