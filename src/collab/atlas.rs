//! A compact overview of all six releases. Only the foreground project needs
//! the complete per-worker ticket, transcript and causal edge projection.

use std::collections::VecDeque;

use crate::{
    content::{MissionSpec, TaskName, atlas::Scene},
    sim::{
        HARD_MAX_AGENTS, MERGE_HOLD_MS, Simulation, TaskAlert,
        atlas::{Atlas, Delivery, Exchange, PROJECT_COUNT},
    },
};

pub struct ProjectSummary<'a> {
    pub mission: &'a MissionSpec,
    pub total: usize,
    pub completed: usize,
    pub running: usize,
    pub blocked: usize,
    pub progress: f32,
    pub worker_progress: [f32; HARD_MAX_AGENTS],
    pub task: TaskName,
    pub alert: Option<TaskAlert>,
    pub waiting_for: Option<&'a Delivery>,
    /// Fraction of the merge animation remaining, or zero between releases.
    pub merge: f32,
    pub release: u32,
    pub pulse: f32,
}

/// Prefer failed gates to active ones. During the parallel tail follow the
/// remaining worker, even after its gatekeeper has finished.
pub fn lead(sim: &Simulation) -> usize {
    let final_gate = sim.dag.waves.last().map(|w| w.gatekeeper_idx);
    sim.workers
        .iter()
        .enumerate()
        .min_by_key(|(index, w)| {
            if matches!(w.alert, Some(TaskAlert::Failed(_) | TaskAlert::Retrying(_))) {
                0
            } else if w.dag_state.is_unlocking() {
                1
            } else if w.dag_state.is_key_gate() {
                2
            } else if w.dag_state.is_active() {
                3
            } else if Some(*index) == final_gate {
                4
            } else {
                5
            }
        })
        .map_or(0, |(idx, _)| idx)
}

pub struct AtlasSnapshot<'a> {
    pub projects: [ProjectSummary<'a>; PROJECT_COUNT],
    pub active: usize,
    pub scene: &'static Scene,
    pub links: Vec<Delivery>,
    pub recovery: Option<(Delivery, usize, usize)>,
    pub shipped: [bool; PROJECT_COUNT],
    pub round: u32,
    pub completed_at: Option<u64>,
    pub history: &'a VecDeque<Exchange>,
    pub elapsed_ms: u64,
    /// Signed fraction of a page turn remaining. Zero when the spread is still.
    pub turn: f32,
    pub orgs: usize,
    pub agents: usize,
    pub running: usize,
}

impl<'a> AtlasSnapshot<'a> {
    pub fn capture(atlas: &'a Atlas, foreground: &'a Simulation) -> Self {
        let teams = atlas.teams(foreground);
        let projects: [_; PROJECT_COUNT] = std::array::from_fn(|i| {
            let team = teams[i];
            let workers = &team.workers;
            let owner = &workers[lead(team)];
            let waiting_for = atlas.waiting_for(i, team);
            let merging = team.dag.convergence_hold_ms > 0;
            let mut completed = 0;
            let mut blocked = 0;
            let mut running = 0;
            let mut progress = 0.;
            let mut worker_progress = [0.; HARD_MAX_AGENTS];
            for (i, worker) in workers.iter().enumerate() {
                worker_progress[i] = worker.progress_value();
                progress += worker_progress[i];
                completed += usize::from(worker.dag_state.is_done());
                blocked += usize::from(matches!(worker.alert, Some(TaskAlert::Blocked(_))));
                running += usize::from(
                    worker.dag_state.is_active()
                        && !matches!(worker.alert, Some(TaskAlert::Failed(_))),
                );
            }
            // The final percent belongs to the merge, including the external
            // barrier. A team waiting at that barrier must never read 100%.
            progress = if merging {
                1.
            } else {
                (progress / workers.len() as f32).min(0.99)
            };
            ProjectSummary {
                mission: team.current_mission(),
                total: workers.len(),
                completed,
                running,
                blocked,
                progress,
                worker_progress,
                task: owner.task,
                alert: owner.alert,
                waiting_for,
                merge: team.dag.convergence_hold_ms as f32 / MERGE_HOLD_MS as f32,
                release: team.bus.next_weave_id().wrapping_sub(u32::from(merging)),
                pulse: team.bus.core_flare,
            }
        });
        let orgs = projects
            .iter()
            .enumerate()
            .filter(|(i, project)| {
                !projects[..*i]
                    .iter()
                    .any(|prev| prev.mission.company == project.mission.company)
            })
            .count();
        Self {
            active: atlas.active(),
            scene: atlas.scene,
            recovery: atlas
                .recovery()
                .and_then(|d| d.owner(&teams).map(|(slot, worker)| (*d, slot, worker))),
            shipped: atlas.shipped,
            round: atlas.round,
            completed_at: atlas.completed_at,
            links: atlas
                .links
                .iter()
                .copied()
                .map(|mut link| {
                    if let Some(wave) = link.export_gate(teams[link.from]) {
                        link.stage = wave.stage;
                    }
                    link
                })
                .collect(),
            history: &atlas.history,
            elapsed_ms: atlas.elapsed_ms,
            turn: 0.,
            orgs,
            agents: projects.iter().map(|p| p.total).sum(),
            running: projects.iter().map(|p| p.running).sum(),
            projects,
        }
    }
}
