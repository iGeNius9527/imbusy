//! A compact overview of active releases. Only the foreground project needs
//! the complete per-worker ticket, transcript and causal edge projection.

use std::collections::VecDeque;

use crate::{
    content::{MissionSpec, TaskName, atlas::Scene},
    sim::{
        AgentWorker, HARD_MAX_AGENTS, MERGE_HOLD_MS, ReleaseReview, Simulation, TaskAlert,
        atlas::{Atlas, Delivery, Exchange, Repair},
    },
};

/// A compact, bounded status for each agent, including the background teams.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkerState {
    #[default]
    Queued,
    Running,
    Done,
    Attention,
}

pub struct ProjectSummary<'a> {
    pub mission: &'a MissionSpec,
    pub staff: &'a [AgentWorker],
    pub lead: usize,
    pub receiver: usize,
    pub review: Option<ReleaseReview>,
    pub total: usize,
    pub completed: usize,
    pub running: usize,
    pub blocked: usize,
    pub progress: f32,
    pub worker_progress: [f32; HARD_MAX_AGENTS],
    pub workers: [WorkerState; HARD_MAX_AGENTS],
    pub task: TaskName,
    pub alert: Option<TaskAlert>,
    pub repair: Option<RecoverySummary>,
    pub waiting_for: Option<&'a Delivery>,
    /// Fraction of the merge animation remaining, or zero between releases.
    pub merge: f32,
    pub release: u32,
    pub pulse: f32,
}

/// Prefer failed gates to active ones. During the parallel tail follow the
/// remaining worker, even after its gatekeeper has finished.
pub fn lead(sim: &Simulation) -> usize {
    if let Some(job) = sim.pending_review() {
        return job.owner();
    }
    let receiver = sim.release_owner();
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
            } else if *index == receiver {
                4
            } else {
                5
            }
        })
        .map_or(0, |(idx, _)| idx)
}

#[derive(Clone, Copy)]
pub struct RecoverySummary {
    pub delivery: Delivery,
    pub job: Repair,
    pub crew: [usize; 2],
    pub slot: usize,
    pub worker: usize,
    pub handle: &'static str,
}

pub struct AtlasSnapshot<'a> {
    pub projects: Vec<ProjectSummary<'a>>,
    pub active: usize,
    pub scene: &'static Scene,
    pub links: Vec<Delivery>,
    pub recovery: Option<RecoverySummary>,
    pub shipped: &'a [bool],
    pub round: u32,
    pub completed_at: Option<u64>,
    pub history: &'a VecDeque<Exchange>,
    pub elapsed_ms: u64,
    pub ledger: Option<&'a crate::local::Ledger>,
    pub orders: Option<crate::sim::atlas::OrderBatch>,
    pub orgs: usize,
    pub agents: usize,
    pub running: usize,
}

impl<'a> AtlasSnapshot<'a> {
    /// Count the matching inputs at the release barrier, including receipts
    /// that have already been consumed by the current merge.
    pub fn inputs(&self, slot: usize) -> (usize, usize) {
        let mut total = 0;
        let mut accepted = 0;
        for d in self.links.iter().filter(|d| d.to == slot) {
            total += 1;
            accepted += usize::from(d.accepted(self.orders));
        }
        (accepted, total)
    }

    pub fn capture(atlas: &'a Atlas, foreground: &'a Simulation) -> Self {
        let teams = atlas.teams(foreground);
        let recovery = atlas.recovery().and_then(|d| {
            let (slot, worker) = d.owner(&teams)?;
            Some(RecoverySummary {
                delivery: *d,
                crew: d.crew(&teams)?.1,
                job: d.repair()?,
                slot,
                worker,
                handle: teams[slot].workers[worker].role.handle,
            })
        });
        let projects: Vec<_> = teams
            .iter()
            .enumerate()
            .map(|(i, &team)| {
                let workers = &team.workers;
                let lead = lead(team);
                let owner = &workers[lead];
                let waiting_for = atlas.waiting_for(i, team);
                let merging = team.dag.convergence_hold_ms > 0;
                let mut completed = 0;
                let mut blocked = 0;
                let mut running = 0;
                let mut progress = 0.;
                let repair = recovery.filter(|r| r.slot == i);
                let review = team.pending_review().filter(|_| waiting_for.is_none());
                let mut worker_progress = [0.; HARD_MAX_AGENTS];
                let mut states = [WorkerState::Queued; HARD_MAX_AGENTS];
                for (i, worker) in workers.iter().enumerate() {
                    worker_progress[i] = worker.progress_value();
                    progress += worker_progress[i];
                    completed += usize::from(worker.dag_state.is_done());
                    let repairing = repair.is_some_and(|job| job.worker == i)
                        || review.is_some_and(|job| job.owner() == i);
                    states[i] = if repairing || worker.alert.is_some() {
                        WorkerState::Attention
                    } else if worker.dag_state.is_done() {
                        WorkerState::Done
                    } else if worker.dag_state.is_active() || worker.dag_state.is_unlocking() {
                        WorkerState::Running
                    } else {
                        WorkerState::Queued
                    };
                    if repairing {
                        running += 1;
                    } else {
                        blocked += usize::from(matches!(worker.alert, Some(TaskAlert::Blocked(_))));
                        running += usize::from(
                            worker.dag_state.is_active()
                                && !matches!(worker.alert, Some(TaskAlert::Failed(_))),
                        );
                    }
                }
                // One unit per ticket, one per accepted input and one for sign-off.
                let mut units = workers.len() + 1;
                for d in atlas.links.iter().filter(|d| d.to == i) {
                    units += 1;
                    progress += f32::from(d.accepted(atlas.orders));
                }
                progress = if merging { 1. } else { progress / units as f32 };
                ProjectSummary {
                    mission: team.current_mission(),
                    staff: workers,
                    receiver: team.release_owner(),
                    lead: repair.map_or(lead, |r| r.worker),
                    review,
                    total: workers.len(),
                    completed,
                    running,
                    blocked,
                    progress,
                    worker_progress,
                    workers: states,
                    task: owner.task,
                    alert: owner.alert,
                    repair,
                    waiting_for,
                    merge: team.dag.convergence_hold_ms.saturating_sub(1) as f32
                        / (MERGE_HOLD_MS - 1) as f32,
                    release: team.release_id(),
                    pulse: team.bus.core_flare,
                }
            })
            .collect();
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
            recovery,
            shipped: &atlas.shipped,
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
            ledger: atlas.ledger.as_ref(),
            orders: atlas.orders,
            orgs,
            agents: projects.iter().map(|p| p.total).sum(),
            running: projects.iter().map(|p| p.running).sum(),
            projects,
        }
    }
}
