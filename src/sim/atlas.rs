//! Six concurrent project DAGs, with versioned exports between organizations.
//! One simulation always lives in the foreground so every existing board,
//! report and control can keep working on that exact team.

use std::collections::VecDeque;

use super::Simulation;
use crate::content::{PipelineStage, atlas::PROJECTS};

pub const PROJECT_COUNT: usize = PROJECTS.len();
pub const ROUTE_COUNT: usize = 3;
pub const INDEPENDENT: usize = 1;
pub const HISTORY_LIMIT: usize = 24;
pub const TRANSIT_MS: u32 = 3_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryState {
    Waiting,
    InTransit(u32),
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
}

impl Delivery {
    fn new(from: usize, to: usize, file: &'static str, stage: PipelineStage) -> Self {
        Self {
            from,
            to,
            file,
            stage,
            revision: None,
            state: DeliveryState::Waiting,
        }
    }

    /// On a team too small to have the requested gate, the final worker
    /// publishes the export. The atlas displays this same effective gate.
    pub fn export_gate<'a>(&self, source: &'a Simulation) -> Option<&'a super::dag::DagWave> {
        let waves = &source.dag.waves;
        waves
            .iter()
            .find(|w| w.stage == self.stage)
            .or(waves.last())
    }

    /// During the merge hold the bus already points at the *next* revision,
    /// but its workers still belong to the previous one.
    fn publication(&self, source: &Simulation) -> Option<u32> {
        let wave = self.export_gate(source)?;
        let done = source.workers[wave.gatekeeper_idx].dag_state.is_done();
        let merged = u32::from(source.dag.convergence_hold_ms > 0);
        done.then(|| source.bus.next_weave_id().wrapping_sub(merged))
    }

    /// One mailbox per recipient. Never overwrite a payload the consumer is
    /// still verifying, and never reuse a delivery for a second merge.
    fn advance(&mut self, source: &Simulation, integrated: bool, dt_ms: u32) {
        self.state = match self.state {
            DeliveryState::Waiting | DeliveryState::Integrated => {
                let revision = self.publication(source);
                if revision.is_some() && revision != self.revision {
                    self.revision = revision;
                    DeliveryState::InTransit(0)
                } else {
                    self.state
                }
            }
            DeliveryState::InTransit(ms) if ms.saturating_add(dt_ms) >= TRANSIT_MS => {
                DeliveryState::Received
            }
            DeliveryState::InTransit(ms) => DeliveryState::InTransit(ms + dt_ms),
            DeliveryState::Received if integrated => DeliveryState::Integrated,
            DeliveryState::Received => DeliveryState::Received,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exchange {
    pub at_ms: u64,
    pub delivery: Delivery,
}

pub struct Atlas {
    // The only empty slot is `active`. A switch swaps the foreground session
    // into its slot, including its PRNG, scroll position and in-flight packets.
    teams: [Option<Simulation>; PROJECT_COUNT],
    active: usize,
    pub links: [Delivery; ROUTE_COUNT],
    pub history: VecDeque<Exchange>,
    pub elapsed_ms: u64,
}

impl Atlas {
    pub fn new(foreground: &Simulation) -> Self {
        let active = Self::slot(&foreground.current_mission().id);
        let teams = std::array::from_fn(|i| {
            if i == active {
                return None;
            }
            let mission = &PROJECTS[i];
            let index = foreground
                .missions
                .iter()
                .position(|m| m.id == mission.id)
                .expect("the built-in atlas missions are in the application catalog");
            let seed = foreground.seed ^ 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(i as u64 + 1);
            let mut team = Simulation::new(
                Some(seed),
                foreground.workers.len(),
                foreground.missions.clone(),
                index,
                foreground.allowed_personas.clone(),
            );
            // Join different points of the first release. Advance the real
            // queues instead of fabricating percentages, checks or log entries.
            let warmup_ms = [0, 12_500, 8_000, 28_000, 16_000, 21_000][i];
            for _ in 0..warmup_ms / 50 {
                team.tick_project(50, false);
            }
            Some(team)
        });

        let mut atlas = Self {
            active,
            teams,
            links: [
                Delivery::new(0, 3, "currents.bin", PipelineStage::CoreEngine),
                Delivery::new(0, 4, "tides.csv", PipelineStage::ApiSdk),
                Delivery::new(2, 5, "stars.arrow", PipelineStage::ApiSdk),
            ],
            history: VecDeque::with_capacity(HISTORY_LIMIT),
            elapsed_ms: 0,
        };
        atlas.route(foreground, [false; PROJECT_COUNT], 0);
        atlas
    }

    /// A standalone mission can occupy the independent slot. It never
    /// inherits a fictitious dependency on a built-in partner.
    pub fn slot(mission_id: &str) -> usize {
        PROJECTS
            .iter()
            .position(|p| p.id == mission_id)
            .unwrap_or(INDEPENDENT)
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn teams<'a>(&'a self, foreground: &'a Simulation) -> [&'a Simulation; PROJECT_COUNT] {
        self.teams
            .each_ref()
            .map(|t| t.as_ref().unwrap_or(foreground))
    }

    pub fn focus(&mut self, foreground: &mut Simulation, slot: usize) -> bool {
        let Some(next) = self.teams.get_mut(slot).and_then(Option::take) else {
            return false;
        };
        self.teams[self.active] = Some(std::mem::replace(foreground, next));
        self.active = slot;
        true
    }

    pub fn incoming(&self, slot: usize) -> Option<&Delivery> {
        self.links.iter().find(|d| d.to == slot)
    }

    pub fn waiting_for(&self, slot: usize, team: &Simulation) -> Option<&Delivery> {
        self.incoming(slot).filter(|d| {
            team.dag.convergence_hold_ms == 0
                && d.state != DeliveryState::Received
                && team.workers.iter().all(|w| w.dag_state.is_done())
        })
    }

    pub fn tick(&mut self, foreground: &mut Simulation, dt_ms: u32) -> bool {
        if dt_ms == 0 {
            return false;
        }
        self.elapsed_ms = self.elapsed_ms.saturating_add(u64::from(dt_ms));
        // All teams read the same pre-tick mailboxes. Publish only after every
        // team's turn, so route timing is independent of which team is visible.
        let mut merged = [false; PROJECT_COUNT];
        for (i, slot) in self.teams.iter_mut().enumerate() {
            let can_merge = self
                .links
                .iter()
                .filter(|d| d.to == i)
                .all(|d| d.state == DeliveryState::Received);
            let team = slot.as_mut().unwrap_or(&mut *foreground);
            let revision = team.bus.next_weave_id();
            team.tick_project(dt_ms, can_merge);
            merged[i] = revision != team.bus.next_weave_id();
            if merged[i]
                && let Some(gate) = team.dag.waves.last()
            {
                for d in self.links.iter().filter(|d| d.to == i) {
                    if let Some(version) = d.revision {
                        team.workers[gate.gatekeeper_idx].note_partner_merge(
                            PROJECTS[d.from].id,
                            d.file,
                            version,
                        );
                    }
                }
            }
        }
        self.route(foreground, merged, dt_ms);
        true
    }

    fn route(&mut self, foreground: &Simulation, merged: [bool; PROJECT_COUNT], dt_ms: u32) {
        for delivery in &mut self.links {
            let target = self.teams[delivery.to].as_ref().unwrap_or(foreground);
            if delivery.state == DeliveryState::Integrated && target.dag.convergence_hold_ms == 0 {
                // Keep the version for deduplication, but show the new wait.
                // The last merge remains in the history, never as a new event.
                delivery.state = DeliveryState::Waiting;
            }
            let previous = delivery.state;
            let source = self.teams[delivery.from].as_ref().unwrap_or(foreground);
            delivery.advance(source, merged[delivery.to], dt_ms);
            if std::mem::discriminant(&previous) != std::mem::discriminant(&delivery.state) {
                if self.history.len() == HISTORY_LIMIT {
                    self.history.pop_front();
                }
                self.history.push_back(Exchange {
                    at_ms: self.elapsed_ms,
                    delivery: *delivery,
                });
            }
        }
    }
}
