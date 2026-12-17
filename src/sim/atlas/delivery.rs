//! Versioned one-slot mailboxes and simulated recovery jobs. Recreating a
//! payload sends the same version again. Replaying or resyncing validates it
//! locally. Rollback is coordinated by the atlas across all inputs.

use crate::{
    content::{
        PipelineStage,
        atlas::{Incident, Recovery, Route},
    },
    sim::{Simulation, dag::DagWave},
};

pub const TRANSIT_MS: u32 = 3_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Repair {
    pub incident: Incident,
    pub elapsed_ms: u32,
    pub duration_ms: u32,
}

impl Repair {
    pub(super) fn new(incident: Incident, now: u64) -> Self {
        let duration_ms = match incident.kind {
            Recovery::Rebuild => 5_200,
            // Allow at least one full measure for recalibration. All peers
            // latch on the same four-second scene clock, regardless of focus.
            Recovery::Resync => 8_000 - (now % 4_000) as u32,
            Recovery::Rollback => 7_200,
            Recovery::Replay => 6_400,
        };
        Self {
            incident,
            elapsed_ms: 0,
            duration_ms,
        }
    }

    pub fn verifying(self) -> bool {
        self.elapsed_ms >= self.duration_ms / 2
    }

    pub fn percent(self) -> u32 {
        self.elapsed_ms * 100 / self.duration_ms
    }

    pub fn label(self) -> &'static str {
        self.incident.kind.label()
    }

    pub fn task(self) -> &'static str {
        if self.verifying() {
            self.review()
        } else {
            self.incident.action
        }
    }

    pub fn review(self) -> &'static str {
        match self.incident.kind {
            Recovery::Rebuild => "Verify replacement checksum",
            Recovery::Resync => "Confirm the shared clock",
            Recovery::Rollback => "Recheck the entire input set",
            Recovery::Replay => "Compare both replay digests",
        }
    }

    pub fn resend(self) -> bool {
        matches!(self.incident.kind, Recovery::Rebuild | Recovery::Rollback)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryState {
    Waiting,
    InTransit(u32),
    Repairing(Repair),
    Received,
    Integrated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delivery {
    pub from: usize,
    pub to: usize,
    pub file: &'static str,
    pub stage: PipelineStage,
    pub revision: Option<u32>,
    pub state: DeliveryState,
    pub attempt: u8,
}

impl Delivery {
    pub(super) fn new(route: &Route) -> Self {
        Self {
            from: route.from,
            to: route.to,
            file: route.file,
            stage: route.stage,
            revision: None,
            state: DeliveryState::Waiting,
            attempt: 0,
        }
    }

    /// On a team too small to have the requested gate, the final worker
    /// publishes the export. The atlas displays this same effective gate.
    pub fn export_gate<'a>(&self, source: &'a Simulation) -> Option<&'a DagWave> {
        let waves = &source.dag.waves;
        waves
            .iter()
            .find(|w| w.stage == self.stage)
            .or(waves.last())
    }

    /// During the merge hold the bus already points at the *next* revision,
    /// but its workers still belong to the previous one.
    pub(super) fn publication(&self, source: &Simulation) -> Option<u32> {
        let wave = self.export_gate(source)?;
        let done = source.workers[wave.gatekeeper_idx].dag_state.is_done();
        let merged = u32::from(source.dag.convergence_hold_ms > 0);
        done.then(|| source.bus.next_weave_id().wrapping_sub(merged))
    }

    /// A transport receipt alone cannot validate the contents of a file.
    pub fn accepted(self, orders: Option<super::OrderBatch>) -> bool {
        matches!(
            self.state,
            DeliveryState::Received | DeliveryState::Integrated
        ) && orders
            .and_then(|b| b.manifest(self))
            .is_none_or(super::Manifest::matches)
    }

    pub fn repair(self) -> Option<Repair> {
        if let DeliveryState::Repairing(job) = self.state {
            Some(job)
        } else {
            None
        }
    }

    /// A rebuild belongs to the sender. Other checks run where the inputs
    /// meet. Hand over to a second specialist midway through the repair.
    pub fn owner(self, teams: &[&Simulation]) -> Option<(usize, usize)> {
        let job = self.repair()?;
        let (team, role) = match job.incident.kind {
            Recovery::Rebuild => (self.from, "@storage"),
            Recovery::Resync => (self.to, "@api-go"),
            Recovery::Rollback => (self.to, "@sre-infra"),
            Recovery::Replay => (self.to, "@core-rs"),
        };
        let role = if job.verifying() { "@qa-fuzz" } else { role };
        let workers = &teams[team].workers;
        let index = workers
            .iter()
            .position(|w| w.role.handle == role)
            .or_else(|| {
                if job.verifying() {
                    return None;
                }
                workers.iter().position(|w| w.role.handle == "@storage")
            })
            .unwrap_or_else(|| {
                if job.verifying() {
                    workers.len() - 1
                } else {
                    0
                }
            });
        Some((team, index))
    }

    pub(super) fn advance(&mut self, revision: Option<u32>, integrated: bool, dt_ms: u32) {
        use DeliveryState::*;
        self.state = match self.state {
            Waiting if revision.is_some() && revision != self.revision => {
                self.revision = revision;
                self.attempt = 1;
                InTransit(0)
            }
            InTransit(ms) if ms.saturating_add(dt_ms) >= TRANSIT_MS => Received,
            InTransit(ms) => InTransit(ms + dt_ms),
            Repairing(mut job) => {
                job.elapsed_ms = job.elapsed_ms.saturating_add(dt_ms);
                if job.elapsed_ms < job.duration_ms {
                    Repairing(job)
                } else {
                    self.attempt += 1;
                    if job.resend() { InTransit(0) } else { Received }
                }
            }
            Received if integrated => Integrated,
            state => state,
        };
    }
}
