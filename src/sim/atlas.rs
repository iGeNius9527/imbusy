//! Concurrent project DAGs, with versioned exports between organizations.
//! All teams see the same mailboxes at the start of a tick. Publish after
//! everyone has worked so timing is independent of the foreground project.

mod delivery;
mod fulfillment;

pub use fulfillment::{Manifest, ORDER_COUNT, OrderBatch};

use std::collections::VecDeque;

use super::{MergeGate, Simulation};
use crate::content::atlas::{Cue, Motif, PROJECTS, Recovery, SCENES, Scene};

pub use delivery::{Delivery, DeliveryState, Repair, TRANSIT_MS};

pub const PROJECT_COUNT: usize = PROJECTS.len();

pub const HISTORY_LIMIT: usize = 24;
pub const OUTCOME_MS: u64 = 4_500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exchange {
    pub at_ms: u64,
    pub delivery: Delivery,
}

pub struct Atlas {
    // The only empty slot is `active`. A switch swaps the foreground session
    // into its slot, including its PRNG, scroll position and in-flight packets.
    teams: Vec<Option<Simulation>>,
    active: usize,
    pub scene: &'static Scene,
    pub orders: Option<OrderBatch>,
    pub links: Vec<Delivery>,
    pub history: VecDeque<Exchange>,
    pub elapsed_ms: u64,
    pub round: u32,
    pub shipped: Vec<bool>,
    pub completed_at: Option<u64>,
}

impl Atlas {
    pub fn new(foreground: &Simulation) -> Self {
        let (scene, _) = Self::location(&foreground.current_mission().id);
        Self::for_scene(foreground, scene)
    }

    pub fn for_scene(foreground: &Simulation, scene: &'static Scene) -> Self {
        let active = scene
            .projects
            .iter()
            .position(|&id| id == foreground.current_mission().id)
            .unwrap_or(0);
        let count = scene.projects.len();
        let teams = (0..count)
            .map(|i| {
                if i == active {
                    return None;
                }
                let mission = scene.projects[i];
                let index = foreground
                    .missions
                    .iter()
                    .position(|m| m.id == mission)
                    .expect("the built-in atlas missions are in the application catalog");
                let seed = foreground.seed ^ 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(i as u64 + 1);
                let mut team = foreground.new_team(seed, foreground.workers.len(), index);
                // Warm the actual queues without permitting a premature merge.
                for _ in 0..scene.warmup_ms[i] / 50 {
                    team.tick_project(50, MergeGate::Waiting);
                }
                Some(team)
            })
            .collect();
        let mut atlas = Self {
            scene,
            orders: (scene.motif == Motif::Rush).then(|| OrderBatch::generate(foreground.seed, 1)),
            active,
            teams,
            links: scene.routes.iter().map(Delivery::new).collect(),
            history: VecDeque::with_capacity(HISTORY_LIMIT),
            elapsed_ms: 0,
            round: 1,
            shipped: vec![false; count],
            completed_at: None,
        };
        atlas.route(foreground, [false; PROJECT_COUNT], 0);
        atlas
    }

    /// Custom work runs on its own, with no invented peers.
    pub fn location(mission_id: &str) -> (&'static Scene, usize) {
        Scene::locate(mission_id).unwrap_or((&SCENES[1], 0))
    }

    pub fn slot(mission_id: &str) -> usize {
        Self::location(mission_id).1
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn teams<'a>(&'a self, foreground: &'a Simulation) -> Vec<&'a Simulation> {
        self.teams
            .iter()
            .map(|t| t.as_ref().unwrap_or(foreground))
            .collect()
    }

    pub fn focus(&mut self, foreground: &mut Simulation, slot: usize) -> bool {
        let Some(next) = self.teams.get_mut(slot).and_then(Option::take) else {
            return false;
        };
        self.teams[self.active] = Some(std::mem::replace(foreground, next));
        self.active = slot;
        true
    }

    pub fn waiting_for(&self, slot: usize, team: &Simulation) -> Option<&Delivery> {
        if team.dag.convergence_hold_ms != 0 || !team.workers.iter().all(|w| w.dag_state.is_done())
        {
            return None;
        }
        self.links
            .iter()
            .filter(|d| d.to == slot && !d.accepted(self.orders))
            .min_by_key(|d| d.repair().is_none())
    }

    pub fn recovery(&self) -> Option<&Delivery> {
        // During a rollback, highlight the canary that caused the reset.
        self.links
            .iter()
            .zip(self.scene.routes)
            .find(|(d, r)| r.incident.is_some() && d.repair().is_some())
            .map(|(d, _)| d)
    }

    /// The first tick of a story event is a bookmark. A named cue can
    /// target a particular repair, while interactive stepping stops at
    /// each incident and the release. A simple handoff stops at the export.
    pub fn cue_target(
        &self,
        foreground: &Simulation,
        cue: Option<Cue>,
    ) -> Option<(usize, Option<usize>)> {
        if matches!(cue, Some(Cue::Review | Cue::Changes)) {
            let target = if cue == Some(Cue::Review) {
                super::ReviewStage::Review
            } else {
                super::ReviewStage::Changes
            };
            // Review follows the requested project. A request for evidence
            // can originate in any team, even one outside the current route.
            return self
                .teams(foreground)
                .iter()
                .enumerate()
                .find_map(|(i, sim)| {
                    let job = sim.pending_review()?;
                    (job.stage == target
                        && job.elapsed_ms == 0
                        && (cue == Some(Cue::Changes) || i == self.active))
                        .then(|| (i, Some(job.owner())))
                });
        }
        if matches!(cue, None | Some(Cue::Release)) && self.completed_at == Some(self.elapsed_ms) {
            return Some((self.scene.finale.unwrap_or(self.active), None));
        }
        if cue.is_none() && self.links.is_empty() {
            return self.cue_target(foreground, Some(Cue::Review));
        }
        if cue == Some(Cue::Handoff) || (cue.is_none() && self.links.len() == 1) {
            let d = self
                .links
                .iter()
                .find(|d| d.state == DeliveryState::InTransit(0))?;
            return Some((d.from, None));
        }
        if cue == Some(Cue::Fork) {
            // Stop as a producer opens its first path. A resend after a
            // rollback is part of the original fork.
            let d = self.links.iter().find(|d| {
                d.state == DeliveryState::InTransit(0)
                    && d.attempt == 1
                    && self.scene.outputs(d.from) > 1
                    && self.links.iter().filter(|p| p.from == d.from).all(|p| {
                        matches!(
                            p.state,
                            DeliveryState::Waiting | DeliveryState::InTransit(0)
                        )
                    })
            })?;
            return Some((d.from, None));
        }
        if cue == Some(Cue::Join) {
            // A receipt that immediately triggers a repair is not a join.
            // Check the settled mailboxes after the whole tick, so replay
            // and resync can complete an input set as well.
            let d =
                self.history
                    .iter()
                    .rev()
                    .take_while(|e| e.at_ms == self.elapsed_ms)
                    .map(|e| &e.delivery)
                    .find(|d| {
                        d.state == DeliveryState::Received
                            && self.scene.inputs(d.to) > 1
                            && self.links.iter().filter(|p| p.to == d.to).all(|p| {
                                p.state == DeliveryState::Received && p.accepted(self.orders)
                            })
                    })?;
            return Some((d.to, None));
        }
        let d = self.recovery()?;
        let job = d.repair()?;
        if job.elapsed_ms != 0
            || !matches!(cue, None | Some(Cue::Incident))
                && cue != Some(Cue::Repair(job.incident.kind))
        {
            return None;
        }
        let (slot, worker) = d.owner(&self.teams(foreground))?;
        Some((slot, Some(worker)))
    }

    /// A shared camera target for guided playback and single-step navigation.
    pub fn junction_target(&self, foreground: &Simulation) -> Option<usize> {
        self.cue_target(foreground, Some(Cue::Join))
            .or_else(|| self.cue_target(foreground, Some(Cue::Fork)))
            .map(|(slot, _)| slot)
    }

    pub fn tick(&mut self, foreground: &mut Simulation, dt_ms: u32) -> bool {
        if dt_ms == 0 {
            return false;
        }
        self.elapsed_ms = self.elapsed_ms.saturating_add(u64::from(dt_ms));
        if self
            .completed_at
            .is_some_and(|t| self.elapsed_ms - t >= OUTCOME_MS)
        {
            self.round = self.round.saturating_add(1);
            self.orders = self.orders.map(|batch| batch.next(self.round));
            self.shipped.fill(false);
            self.completed_at = None;
        }

        let mut merged = [false; PROJECT_COUNT];
        for (i, slot) in self.teams.iter_mut().enumerate() {
            let gate = if self.scene.finale.is_some() && self.shipped[i] {
                MergeGate::Parked
            } else if self
                .links
                .iter()
                .filter(|d| d.to == i)
                .all(|d| d.state == DeliveryState::Received && d.accepted(self.orders))
            {
                MergeGate::Ready
            } else {
                MergeGate::Waiting
            };
            let team = slot.as_mut().unwrap_or(&mut *foreground);
            let revision = team.bus.next_weave_id();
            team.tick_project(dt_ms, gate);
            merged[i] = revision != team.bus.next_weave_id();
            self.shipped[i] |= merged[i];
            if merged[i] {
                let receiver = team.release_owner();
                for d in self.links.iter().filter(|d| d.to == i) {
                    if let Some(version) = d.revision {
                        team.workers[receiver].note_partner_merge(
                            self.scene.projects[d.from],
                            d.file,
                            version,
                        );
                    }
                }
            }
        }
        self.route(foreground, merged, dt_ms);
        self.record_assignments(foreground);
        if self.shipped.iter().all(|done| *done) {
            self.completed_at.get_or_insert(self.elapsed_ms);
        }
        true
    }

    fn record(&mut self, delivery: Delivery) {
        if self.history.len() == HISTORY_LIMIT {
            self.history.pop_front();
        }
        self.history.push_back(Exchange {
            at_ms: self.elapsed_ms,
            delivery,
        });
    }

    fn route(&mut self, foreground: &Simulation, merged: [bool; PROJECT_COUNT], dt_ms: u32) {
        use DeliveryState::*;
        for i in 0..self.links.len() {
            let mut d = self.links[i];
            let target = self.teams[d.to].as_ref().unwrap_or(foreground);
            if d.state == Integrated
                && target.dag.convergence_hold_ms == 0
                && (!self.shipped[d.to] || self.scene.finale.is_none())
            {
                // Retain the revision for deduplication. The history already
                // contains the merge, so clearing is not a new exchange.
                d.state = Waiting;
                d.attempt = 0;
            }
            let previous = d.state;
            let source = self.teams[d.from].as_ref().unwrap_or(foreground);
            let revision = if self.scene.routes.iter().any(|r| r.to == d.from) {
                // A relay's local gate alone cannot attest to its inputs.
                self.shipped[d.from].then(|| source.bus.next_weave_id().wrapping_sub(1))
            } else {
                d.publication(source)
            };
            d.advance(revision, merged[d.to], dt_ms);
            if d.state == Received
                && d.attempt == 1
                && let Some(risk) = self.scene.routes[i].incident
                && risk.kind == Recovery::Rebuild
                && !self
                    .orders
                    .and_then(|b| b.manifest(d))
                    .is_some_and(Manifest::matches)
            {
                d.state = Repairing(Repair::new(risk, self.elapsed_ms));
            }
            self.links[i] = d;
            if std::mem::discriminant(&previous) != std::mem::discriminant(&d.state)
                || matches!((previous, d.state), (Repairing(a), Repairing(b)) if a.verifying() != b.verifying())
            {
                self.record(d);
            }
        }

        // Validate a set only once it is complete, before the next merge.
        // Rollback revokes every input and replays the very same revisions.
        for (i, route) in self.scene.routes.iter().enumerate() {
            let Some(risk) = route.incident else { continue };
            if risk.kind == Recovery::Rebuild
                || self.links[i].attempt != 1
                || self
                    .orders
                    .and_then(|b| b.manifest(self.links[i]))
                    .is_some_and(Manifest::matches)
                || !self
                    .links
                    .iter()
                    .filter(|d| d.to == route.to)
                    .all(|d| d.state == Received)
            {
                continue;
            }
            for j in 0..self.links.len() {
                if i == j || (risk.kind == Recovery::Rollback && self.links[j].to == route.to) {
                    self.links[j].state = Repairing(Repair::new(risk, self.elapsed_ms));
                    self.record(self.links[j]);
                }
            }
        }
    }

    fn record_assignments(&mut self, foreground: &mut Simulation) {
        for exchange in self
            .history
            .iter()
            .rev()
            .take_while(|x| x.at_ms == self.elapsed_ms)
        {
            let d = exchange.delivery;
            if let Some(version) = d.revision
                && matches!(
                    d.state,
                    DeliveryState::InTransit(0) | DeliveryState::Received
                )
            {
                let teams = self.teams(foreground);
                let sender = d.export_gate(teams[d.from]).unwrap().gatekeeper_idx;
                let receiver = teams[d.to].release_owner();
                let rows = self
                    .orders
                    .and_then(|b| b.manifest(d))
                    .map_or(String::new(), |m| format!(" ({} rows)", m.records));
                let (slot, idx, verb, peer, peer_idx) = if d.state == DeliveryState::Received {
                    (d.to, receiver, "Received", d.from, sender)
                } else {
                    (d.from, sender, "Sent", d.to, receiver)
                };
                let direction = if slot == d.from { "to" } else { "from" };
                let peer_id = &teams[peer].current_mission().id;
                let handle = teams[peer].workers[peer_idx].role.handle;
                let detail = format!(
                    "{verb} {} v{version}{rows} {direction} {peer_id} {handle}.",
                    d.file
                );
                let team = self.teams[slot].as_mut().unwrap_or(&mut *foreground);
                team.workers[idx].note_partner_task(detail);
                continue;
            }
            let Some(job) = d.repair() else { continue };
            let Some((slot, idx)) = d.owner(&self.teams(foreground)) else {
                continue;
            };
            let team = self.teams[slot].as_mut().unwrap_or(&mut *foreground);
            let reason = if job.verifying() {
                "Review"
            } else {
                job.incident.failure
            };
            team.workers[idx].note_partner_task(format!("{reason} / {} / {}.", d.file, job.task()));
        }
    }
}
