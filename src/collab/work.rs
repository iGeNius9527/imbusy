//! Shared answers to "who owns this", "what is waiting" and "where next".
//! The boards consume these facts without inferring dependencies from position.
use super::{
    CollabNode, CollabSnapshot, NodeLifecycle,
    atlas::{AtlasSnapshot, ProjectSummary},
};
use crate::sim::{
    AgentPhase, ReviewStage, Simulation, TaskAlert,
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
}

impl<'a> CollabSnapshot<'a> {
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

    /// A review temporarily hands the work back and forth. It never rewrites
    /// the original build graph, which is still visible in the tree.
    pub fn neighbor(&self, worker: usize, upstream: bool) -> Option<usize> {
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
