//! Shared answers to "who owns this", "what is waiting" and "where next".
//! The boards consume these facts without inferring dependencies from position.
use super::{
    CollabNode, CollabSnapshot, FlowLane, NodeLifecycle,
    atlas::{AtlasSnapshot, ProjectSummary, RecoverySummary},
};
use crate::sim::{
    AgentPhase, ReleaseReview, ReviewStage, Simulation, TaskAlert,
    atlas::{Delivery, DeliveryState},
};

/// One slot keeps its ticket through CI retries, evidence requests and the
/// merge animation. Different releases in the same sprint need different IDs.
pub fn ticket(sim: &Simulation, slot: usize) -> String {
    format!(
        "{}-{}{:02}",
        sim.current_mission().ticket_prefix,
        sim.release_id(),
        slot
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectPhase {
    Fix,
    Review,
    Waiting,
    Working,
    Shipped,
}

impl ProjectSummary<'_> {
    pub fn phase(&self) -> ProjectPhase {
        if self.repair.is_some()
            || self.alert.is_some()
            || self.review.is_some_and(|j| j.stage == ReviewStage::Changes)
        {
            ProjectPhase::Fix
        } else if self.review.is_some() {
            ProjectPhase::Review
        } else if self.waiting_for.is_some() {
            ProjectPhase::Waiting
        } else if self.progress >= 1.0 {
            ProjectPhase::Shipped
        } else {
            ProjectPhase::Working
        }
    }

    pub fn handle(&self, worker: usize) -> &'static str {
        self.staff[worker].role.handle
    }
}

/// Shared triage bucket counts across a single project or an entire portfolio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriageSummary {
    pub action: usize,
    pub review: usize,
    pub running: usize,
    pub waiting: usize,
    pub done: usize,
}

/// Counts visible to the control desk. The scenario knows this cohort at
/// launch, but a receiving team must validate the manifest before counting it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckoutProgress {
    pub reserved: Option<u16>,
    pub authorized: Option<u16>,
    pub packed: Option<u16>,
    pub tracked: Option<u16>,
    pub notified: Option<u16>,
}

impl AtlasSnapshot<'_> {
    pub fn checkout(&self) -> Option<CheckoutProgress> {
        let cohort = self.orders?;
        let accepted = |file| {
            self.links
                .iter()
                .find(|d| {
                    d.file == file
                        && matches!(d.state, DeliveryState::Received | DeliveryState::Integrated)
                })
                .and_then(|d| cohort.manifest(*d))
                .filter(|m| m.matches())
                .map(|m| m.records)
        };
        let tracked = accepted("track.csv");
        Some(CheckoutProgress {
            reserved: accepted("holds.csv"),
            authorized: accepted("auth.ndj"),
            packed: accepted("packed.csv"),
            tracked,
            notified: tracked.filter(|_| self.completed_at.is_some()),
        })
    }

    /// Files originate at the declared gate, including when that engineer
    /// has already moved on to other work. The release owner takes receipt.
    pub fn endpoints(&self, d: Delivery) -> [(usize, usize); 2] {
        let source = &self.projects[d.from];
        let worker = source
            .staff
            .iter()
            .position(|w| w.role.stage == d.stage)
            .unwrap_or(source.receiver);
        [(d.from, worker), (d.to, self.projects[d.to].receiver)]
    }

    pub fn count(&self, phase: ProjectPhase) -> usize {
        self.projects.iter().filter(|p| p.phase() == phase).count()
    }

    pub fn moving(&self) -> usize {
        self.links
            .iter()
            .filter(|d| matches!(d.state, DeliveryState::InTransit(_)))
            .count()
    }

    pub fn triage_summary(&self) -> TriageSummary {
        let mut summary = TriageSummary::default();
        for p in &self.projects {
            for (worker, w) in p.staff.iter().take(p.total).enumerate() {
                let duty = Assignment::for_worker(Some(p), p.review, worker);
                let is_action = match duty {
                    Assignment::Repair(_) | Assignment::Intake(_) => true,
                    Assignment::Check(j) => j.stage == ReviewStage::Changes,
                    Assignment::Build => {
                        matches!(w.alert, Some(TaskAlert::Failed(_) | TaskAlert::Retrying(_)))
                    }
                };
                if is_action {
                    summary.action += 1;
                } else if matches!(duty, Assignment::Check(_))
                    || (matches!(duty, Assignment::Build)
                        && (w.dag_state.is_unlocking()
                            || (w.dag_state.is_active()
                                && (w.progress.is_finishing()
                                    || matches!(
                                        w.phase,
                                        AgentPhase::Verifying | AgentPhase::Syncing
                                    )))))
                {
                    summary.review += 1;
                } else if w.dag_state.is_done() {
                    summary.done += 1;
                } else if w.dag_state.is_active() {
                    summary.running += 1;
                } else {
                    summary.waiting += 1;
                }
            }
        }
        summary
    }

    pub fn actionable_projects(&self) -> (usize, usize) {
        (
            self.count(ProjectPhase::Fix),
            self.count(ProjectPhase::Review),
        )
    }
}

/// One visible assignment per slot. A release duty may temporarily take
/// precedence over a finished local ticket without changing its history.
#[derive(Clone, Copy)]
pub enum Assignment {
    Build,
    Intake(Delivery),
    Repair(RecoverySummary),
    Check(ReleaseReview),
}

impl Assignment {
    pub fn for_worker(
        project: Option<&ProjectSummary<'_>>,
        review: Option<ReleaseReview>,
        worker: usize,
    ) -> Self {
        if let Some(r) = project
            .and_then(|p| p.repair)
            .filter(|r| r.worker == worker)
        {
            Self::Repair(r)
        } else if let Some(job) = review.filter(|job| job.owner() == worker) {
            Self::Check(job)
        } else if let Some(d) = project
            .filter(|p| p.receiver == worker)
            .and_then(|p| p.waiting_for)
        {
            Self::Intake(*d)
        } else {
            Self::Build
        }
    }

    pub fn lane(self, node: &CollabNode<'_>) -> FlowLane {
        match self {
            Self::Intake(_) => FlowLane::Blocked,
            Self::Repair(r) if !r.job.verifying() => FlowLane::InProgress,
            Self::Check(j) if j.stage == ReviewStage::Changes => FlowLane::InProgress,
            Self::Check(_) | Self::Repair(_) => FlowLane::VerifyingHandoff,
            Self::Build
                if matches!(
                    node.alert,
                    Some(TaskAlert::Failed(_) | TaskAlert::Retrying(_))
                ) =>
            {
                FlowLane::InProgress
            }
            Self::Build => node.lane,
        }
    }

    pub fn status(self, node: &CollabNode<'_>) -> &'static str {
        match self {
            Self::Build => node.status(),
            Self::Intake(_) => "HOLD",
            Self::Repair(r) => r.job.label(),
            Self::Check(j) => j.stage.label(),
        }
    }

    pub fn task(self, node: &CollabNode<'_>) -> &'static str {
        match self {
            Self::Build => node.task.short,
            Self::Intake(d) => d.file,
            Self::Repair(r) => r.delivery.file,
            Self::Check(j) if j.stage == ReviewStage::Changes => "Add evidence",
            Self::Check(_) => "Release check",
        }
    }

    pub fn percent(self, node: &CollabNode<'_>) -> u32 {
        match self {
            Self::Repair(r) => r.job.percent(),
            Self::Check(j) => j.percent(),
            Self::Intake(_) => 0,
            Self::Build => match node.lifecycle {
                NodeLifecycle::Working { .. } => node.progress_pct.into(),
                NodeLifecycle::Receiving { transfer_reach, .. } => (transfer_reach * 100.) as u32,
                NodeLifecycle::Completed { .. } => 100,
                NodeLifecycle::Blocked { .. } => 0,
            },
        }
    }
}

impl<'a> CollabSnapshot<'a> {
    pub fn assignment(&self, node: &CollabNode<'_>) -> Assignment {
        Assignment::for_worker(
            self.atlas.as_ref().map(|a| &a.projects[a.active]),
            self.review,
            node.index,
        )
    }

    /// True only when this worker owns an actionable root issue (repair, intake
    /// hold, requested review changes, or a failed/retrying build), excluding
    /// passively blocked downstream tasks.
    pub fn is_action_root(&self, worker: usize) -> bool {
        let Some(node) = self.nodes.get(worker) else {
            return false;
        };
        match self.assignment(node) {
            Assignment::Repair(_) | Assignment::Intake(_) => true,
            Assignment::Check(j) => j.stage == ReviewStage::Changes,
            Assignment::Build => {
                matches!(
                    node.alert,
                    Some(TaskAlert::Failed(_) | TaskAlert::Retrying(_))
                )
            }
        }
    }

    /// Number of downstream teammates currently held back by this worker.
    pub fn blast_radius(&self, worker: usize) -> usize {
        let Some(node) = self.nodes.get(worker) else {
            return 0;
        };
        let direct = match node.lifecycle {
            NodeLifecycle::Working {
                downstream_blocked, ..
            } => downstream_blocked,
            _ => 0,
        };
        let blocked_others = self
            .nodes
            .iter()
            .filter(|other| {
                other.index != worker
                    && (matches!(other.alert, Some(TaskAlert::Blocked(cause)) if cause == node.task.short)
                        || (other.lane == FlowLane::Blocked
                            && self.parent(other.index).is_some_and(|p| p.index == worker)))
            })
            .count();
        direct.max(blocked_others)
    }

    /// Upstream task holding back a blocked worker and its current percent (0..=100).
    pub fn upstream_progress(&self, worker: usize) -> Option<(&CollabNode<'a>, u32)> {
        let node = self.nodes.get(worker)?;
        let upstream = if let Some(TaskAlert::Blocked(cause)) = node.alert {
            self.nodes
                .iter()
                .find(|other| other.index != worker && other.task.short == cause)
        } else if node.lane == FlowLane::Blocked {
            self.parent(worker)
        } else {
            None
        }?;
        Some((
            upstream,
            self.assignment(upstream).percent(upstream).min(100),
        ))
    }

    pub fn triage_summary(&self) -> TriageSummary {
        let mut summary = TriageSummary::default();
        for node in &self.nodes {
            if self.is_action_root(node.index) {
                summary.action += 1;
            } else {
                match self.assignment(node).lane(node) {
                    FlowLane::VerifyingHandoff => summary.review += 1,
                    FlowLane::MergedDone => summary.done += 1,
                    FlowLane::InProgress => summary.running += 1,
                    FlowLane::Blocked => summary.waiting += 1,
                }
            }
        }
        summary
    }

    pub fn downstream(&self, worker: usize) -> Vec<&CollabNode<'a>> {
        self.children(worker).collect()
    }

    pub fn parent(&self, worker: usize) -> Option<&CollabNode<'a>> {
        self.edges
            .iter()
            .find(|e| e.is_primary_gate_edge && e.to_idx == Some(worker))
            .map(|e| &self.nodes[e.from_idx])
    }

    pub fn children(&self, worker: usize) -> impl Iterator<Item = &CollabNode<'a>> {
        self.edges
            .iter()
            .filter(move |e| e.is_primary_gate_edge && e.from_idx == worker)
            .filter_map(|e| e.to_idx.map(|i| &self.nodes[i]))
    }

    pub fn repair_crew(&self, worker: usize) -> Option<RecoverySummary> {
        let a = self.atlas.as_ref()?;
        a.projects[a.active]
            .repair
            .filter(|r| r.crew.contains(&worker))
    }

    /// A review temporarily hands work back and forth without rewriting
    /// the original local build graph.
    pub fn neighbor(&self, worker: usize, upstream: bool) -> Option<usize> {
        if let Some(r) = self.repair_crew(worker) {
            let [from, to] = r.crew;
            if from != to && ((upstream && worker == to) || (!upstream && worker == from)) {
                return Some(if upstream { from } else { to });
            }
        }
        if let Some(job) = self.review
            && let [Some(from), Some(to)] = job.handoff()
        {
            if upstream && worker == to {
                return Some(from);
            }
            if !upstream && worker == from {
                return Some(to);
            }
        }
        if upstream {
            self.parent(worker).map(|n| n.index)
        } else {
            self.children(worker).next().map(|n| n.index)
        }
    }

    pub fn receiving(&self) -> Option<Delivery> {
        let atlas = self.atlas.as_ref()?;
        atlas.projects[atlas.active].waiting_for.copied()
    }
}

impl CollabNode<'_> {
    /// Normal queued work never inherits the failure label of another worker.
    pub fn status(&self) -> &'static str {
        if let Some(alert) = self.alert {
            return alert.label();
        }
        match self.lifecycle {
            NodeLifecycle::Blocked { .. } => "QUEUED",
            NodeLifecycle::Receiving { .. } => "HANDOFF",
            NodeLifecycle::Working { .. } => self.phase.badge(),
            NodeLifecycle::Completed { .. } => "DONE",
        }
    }

    pub fn checking(&self) -> bool {
        matches!(self.lifecycle, NodeLifecycle::Working { .. })
            && matches!(self.phase, AgentPhase::Verifying | AgentPhase::Syncing)
            && !matches!(self.alert, Some(TaskAlert::Failed(_)))
    }
}
