pub mod atlas;
pub mod bus;
pub mod dag;
pub mod progress;
mod review;
pub mod rng;
pub mod worker;

use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    agents::{BUILTIN_PERSONAS, default_persona_for_modality},
    content::{AgentModality, MissionSpec, PipelineStage},
};

pub use bus::{
    BundleNode, ConvergenceBundle, GateTriggerRecord, HandoffEvent, InFlightPacket, StoryBeat,
    StoryBeatKind, SynergyBus,
};
pub use dag::{DagNodeState, GATE_SHORT, GateHudSummary, GateStatus, SprintDag};
pub use progress::{AsymptoticProgress, WIRE_CEILING};
pub use review::{ReleaseReview, ReviewStage};
pub use rng::FastRng;
pub use worker::{AgentPhase, AgentWorker, TaskAlert};

pub const MIN_DEFAULT_AGENTS: usize = 2;
pub const MAX_DEFAULT_AGENTS: usize = 20;
pub const HARD_MAX_AGENTS: usize = 24;
pub const MERGE_HOLD_MS: u32 = 1_100;

/// A project either awaits inputs, may merge, or has joined a shared release
/// and must keep that revision on display until the rest of the teams finish.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MergeGate {
    Waiting,
    Ready,
    Parked,
}

/// Top-level multi-agent startup cluster simulation state driven by a causal `SprintDag`.
pub struct Simulation {
    pub rng: FastRng,
    pub seed: u64,
    pub layout_seed: u64,
    pub missions: Arc<[MissionSpec]>,
    pub mission_idx: usize,
    pub bus: SynergyBus,
    pub dag: SprintDag,
    pub review: Option<ReleaseReview>,
    pub workers: Vec<AgentWorker>,
    pub allowed_personas: Vec<usize>,
    next_persona_cursor: usize,
    clock_start: u64,
}

impl Simulation {
    pub fn new(
        seed: Option<u64>,
        initial_count: usize,
        missions: impl Into<Arc<[MissionSpec]>>,
        mission_idx: usize,
        allowed_personas: Vec<usize>,
    ) -> Self {
        // A fixed seed also fixes the clock used by event labels and animation.
        // Interactive runs without a seed keep the current time as their origin.
        let clock_start = if seed.is_some() {
            0
        } else {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs())
        };
        Self::from_start(
            seed,
            initial_count,
            missions.into(),
            mission_idx,
            allowed_personas,
            clock_start,
        )
    }

    /// Partners get their own random stream, but share the session's clock origin.
    pub(crate) fn new_team(&self, seed: u64, count: usize, mission_idx: usize) -> Self {
        Self::from_start(
            Some(seed),
            count,
            self.missions.clone(),
            mission_idx,
            self.allowed_personas.clone(),
            self.clock_start,
        )
    }

    fn from_start(
        seed: Option<u64>,
        initial_count: usize,
        missions: Arc<[MissionSpec]>,
        mission_idx: usize,
        allowed_personas: Vec<usize>,
        clock_start: u64,
    ) -> Self {
        let (mut rng, actual_seed) = match seed {
            Some(s) => (FastRng::from_seed(s), s),
            None => FastRng::from_entropy(),
        };
        let layout_seed = rng.next_u64();
        let mission_idx = mission_idx % missions.len().max(1);
        let bus = SynergyBus::new(missions[mission_idx].clone(), clock_start);

        let mut sim = Self {
            rng,
            seed: actual_seed,
            layout_seed,
            missions,
            mission_idx,
            bus,
            dag: SprintDag::build(&[]),
            review: None,
            workers: Vec::new(),
            allowed_personas,
            next_persona_cursor: 0,
            clock_start,
        };

        sim.respawn_team(initial_count.clamp(1, HARD_MAX_AGENTS));
        sim
    }

    pub fn current_mission(&self) -> &MissionSpec {
        &self.missions[self.mission_idx]
    }

    /// Spawns `count` agents and initializes the causal Sprint DAG (`Done -> Active Key Gate -> Waiting`).
    pub fn respawn_team(&mut self, count: usize) {
        let count = count.clamp(1, HARD_MAX_AGENTS);
        self.layout_seed = self.rng.next_u64();
        self.workers.clear();

        let mut code_persona_bag: Vec<usize> = if self.allowed_personas.is_empty() {
            (0..BUILTIN_PERSONAS.len()).collect()
        } else {
            self.allowed_personas.clone()
        };
        self.rng.shuffle(&mut code_persona_bag);
        self.next_persona_cursor = 0;

        let mission = self.missions[self.mission_idx].clone();
        for idx in 0..count {
            let role = mission.role_at(idx);
            let p_idx = if !self.allowed_personas.is_empty() || role.modality == AgentModality::Code
            {
                let chosen = code_persona_bag[self.next_persona_cursor % code_persona_bag.len()];
                self.next_persona_cursor += 1;
                chosen
            } else {
                default_persona_for_modality(role.modality, idx)
            };

            let worker_rng = self.rng.fork();
            let worker = AgentWorker::new(idx + 1, role, p_idx, &mission, worker_rng);
            self.workers.push(worker);
        }

        self.rebuild_causal_dag_and_seed_history();
    }

    fn rebuild_causal_dag_and_seed_history(&mut self) {
        self.review = None;
        let stages: Vec<PipelineStage> = self.workers.iter().map(|w| w.role.stage).collect();
        self.dag = SprintDag::build(&stages);
        let mission = self.missions[self.mission_idx].clone();
        self.dag.parallel_finish = mission
            .local
            .as_ref()
            .is_none_or(|p| p.software.is_some() && p.checklist.is_empty());

        self.bus.handoffs.clear();
        self.bus.in_flight.clear();
        self.bus.triggers.clear();
        self.bus.wave_chain.clear();
        self.bus.beats.clear();

        if self.dag.waves.is_empty() {
            return;
        }

        {
            let w0 = &self.dag.waves[0];
            let gk = &self.workers[w0.gatekeeper_idx];
            self.bus.record_beat(
                StoryBeatKind::StoryBegins,
                w0.gate_short,
                w0.stage,
                gk.slot_id,
                gk.persona().glyph,
                gk.role.handle,
                mission.sprint_goal.clone(),
                self.bus.sprint_number,
            );
        }

        let frontier = self.dag.frontier_wave_indices();
        let first_frontier = frontier[0];
        let downstream_waiting = self.dag.count_downstream_dependents();

        // 1. Pre-warm completed upstream waves (`w_i < first_frontier`) as `GateDone`
        let mut prev_gate_handle = "@arch";
        let mut prev_gate_slot = 1usize;
        let mut prev_gate_persona = self.workers[0].persona().id;
        let mut prev_gate_label = "G1";
        let mut prev_artifact = mission
            .artifacts
            .first()
            .map(|s| worker::short_filename(s))
            .unwrap_or("brief.md")
            .to_string();

        for w_i in 0..first_frontier {
            let wave = self.dag.waves[w_i].clone();
            let next_members: Vec<(usize, &'static str, &'static str)> = self.dag.waves
                [first_frontier]
                .member_indices
                .iter()
                .map(|&ti| {
                    (
                        self.workers[ti].slot_id,
                        self.workers[ti].persona().glyph,
                        self.workers[ti].role.handle,
                    )
                })
                .collect();
            let unlocked_names: Vec<String> = next_members
                .iter()
                .take(3)
                .map(|t| format!("#{:02} {}", t.0, t.2))
                .collect();
            let unlocked_desc = format!("unblocked {}", unlocked_names.join(", "));

            for &m_idx in &wave.member_indices {
                self.workers[m_idx].init_for_dag_state(
                    DagNodeState::GateDone {
                        gate_label: wave.gate_short,
                        artifact: String::new(),
                        unlocked_count: next_members.len(),
                    },
                    &mission,
                    prev_gate_handle,
                    &prev_artifact,
                    100,
                    &unlocked_desc,
                );
            }

            let gk = wave.gatekeeper_idx;
            prev_gate_handle = self.workers[gk].role.handle;
            prev_gate_slot = self.workers[gk].slot_id;
            prev_gate_persona = self.workers[gk].persona().id;
            let prev_gate_glyph = self.workers[gk].persona().glyph;
            prev_gate_label = wave.gate_short;
            prev_artifact = worker::short_filename(&self.workers[gk].active_file).to_string();

            self.bus.record_gate_fanout(
                wave.gate_short,
                wave.stage,
                prev_gate_slot,
                prev_gate_glyph,
                prev_gate_handle,
                prev_gate_persona,
                prev_artifact.clone(),
                next_members,
            );
        }

        // 2. Initialize Active Frontier Wave(s)
        // Primary Key Gatekeeper starts with its progressive wire at ~58% (already emerging from
        // `〘 ❖ LOOM 〙` and creeping toward waiting targets), so within ~2.8s of launch the user
        // sees live variable-speed wire growth followed by a rapid post-completion sprint!
        let mut active_gatekeeper_idx = self.dag.waves[first_frontier].gatekeeper_idx;

        for &f_w in &frontier {
            let wave = self.dag.waves[f_w].clone();
            active_gatekeeper_idx = wave.gatekeeper_idx;

            for &m_idx in &wave.member_indices {
                let is_gk = m_idx == wave.gatekeeper_idx;
                let pct = if is_gk { 58 } else { 36 };
                self.workers[m_idx].init_for_dag_state(
                    DagNodeState::Active {
                        gate_label: wave.gate_short,
                        is_key_gate: is_gk,
                        dependents_waiting: if is_gk { downstream_waiting } else { 0 },
                    },
                    &mission,
                    prev_gate_handle,
                    &prev_artifact,
                    pct,
                    "",
                );
                if first_frontier > 0 {
                    let from_slot = prev_gate_slot;
                    let from_handle = prev_gate_handle;
                    let from_persona = prev_gate_persona;
                    let art = prev_artifact.clone();
                    self.workers[m_idx]
                        .rows
                        .push_front(worker::TranscriptRow::GateUnblocked {
                            gate_label: prev_gate_label,
                            from_slot,
                            from_handle,
                            from_persona,
                            artifact: art,
                        });
                }
            }
        }

        // 3. Initialize all Downstream Waves (`> last_frontier`) as strictly `Waiting` on their upstream Gatekeeper!
        let gk_pct = self.workers[active_gatekeeper_idx].task_progress_pct();
        let last_f = *frontier.last().unwrap_or(&first_frontier);
        for w_i in (last_f + 1)..self.dag.waves.len() {
            // Each downstream wave depends on the immediately preceding causal wave's gatekeeper!
            let parent_w = self.parent_wave_of(w_i);
            let blocker_idx = self.dag.waves[parent_w].gatekeeper_idx;
            let on_gate = self.dag.waves[parent_w].gate_short;
            let blocker_slot = self.workers[blocker_idx].slot_id;
            let blocker_handle = self.workers[blocker_idx].role.handle;
            let expected_art =
                worker::short_filename(&self.workers[blocker_idx].active_file).to_string();
            let b_pct = if parent_w <= last_f { gk_pct } else { 0 };

            let wave = self.dag.waves[w_i].clone();
            for &m_idx in &wave.member_indices {
                self.workers[m_idx].init_for_dag_state(
                    DagNodeState::Waiting {
                        gate_label: wave.gate_short,
                        on_gate_label: on_gate,
                        blocker_idx,
                        blocker_slot,
                        blocker_handle,
                        expected_artifact: expected_art.clone(),
                        blocker_pct: b_pct,
                    },
                    &mission,
                    blocker_handle,
                    &expected_art,
                    0,
                    "",
                );
            }
        }

        // Seed 1 historical converged bundle in the Causal Chronicle so the ledger shows past sprint context
        if self.bus.bundles.is_empty() && self.dag.waves.len() >= 2 {
            let mut past_nodes = Vec::new();
            for w in self.dag.waves.iter().take(3) {
                let gk = w.gatekeeper_idx;
                past_nodes.push(BundleNode {
                    gate_label: w.gate_short,
                    glyph: self.workers[gk].persona().glyph,
                    handle: self.workers[gk].role.handle,
                    persona: self.workers[gk].persona().id,
                    stage: w.stage,
                    action: format!(
                        "{} ✓",
                        worker::short_filename(&self.workers[gk].active_file)
                    ),
                });
            }
            self.bus.bundles.push_back(ConvergenceBundle {
                weave_id: bus::FIRST_RELEASE - 1,
                commit_hash: "063f3f5".into(),
                title: mission
                    .milestones
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "Initial wire contract".into()),
                nodes: past_nodes,
                tests_delta: 28,
            });
        }

        self.schedule_frontier_check();
        self.sync_stage_progress_bars();
    }

    /// A failed check must have consumers. Map small teams to the last
    /// available parent, and keep the clean and evidence-only runs clean.
    fn schedule_frontier_check(&mut self) {
        if self.dag.waves.len() < 2 {
            return;
        }
        let last_parent = self.parent_wave_of(self.dag.waves.len() - 1);
        let target = match self.scenario() {
            review::Scenario::CoreRetry => last_parent.min(1),
            review::Scenario::ApiRetry => last_parent.min(2),
            _ => return,
        };
        if self.dag.active_wave_idx != target {
            return;
        }
        let wave = &self.dag.waves[target];
        let check = self.current_mission().check_scenario(wave.stage);
        self.workers[wave.gatekeeper_idx].schedule_check(check);
    }

    fn parent_wave_of(&self, wave_idx: usize) -> usize {
        if wave_idx == 0 {
            return 0;
        }
        // If `wave_idx` is a parallel sibling of `wave_idx - 1` (e.g. G5:QA runs in parallel with G4:UI),
        // both depend on `wave_idx - 2` (`G3:API`)!
        if self.dag.are_parallel_sibling_waves(wave_idx - 1, wave_idx) && wave_idx >= 2 {
            wave_idx - 2
        } else {
            wave_idx - 1
        }
    }

    pub fn add_agent(&mut self) -> bool {
        if self.workers.len() >= HARD_MAX_AGENTS {
            return false;
        }
        let idx = self.workers.len();
        let mission = self.missions[self.mission_idx].clone();
        let role = mission.role_at(idx);
        let p_idx = if !self.allowed_personas.is_empty() {
            let chosen =
                self.allowed_personas[self.next_persona_cursor % self.allowed_personas.len()];
            self.next_persona_cursor += 1;
            chosen
        } else if role.modality == AgentModality::Code {
            let chosen = self.next_persona_cursor % BUILTIN_PERSONAS.len();
            self.next_persona_cursor += 1;
            chosen
        } else {
            default_persona_for_modality(role.modality, idx)
        };

        let worker_rng = self.rng.fork();
        let worker = AgentWorker::new(idx + 1, role, p_idx, &mission, worker_rng);
        self.workers.push(worker);
        self.rebuild_causal_dag_and_seed_history();
        self.workers[idx].pulse_ms = 1_200;
        true
    }

    pub fn remove_agent(&mut self) -> bool {
        if self.workers.len() <= MIN_DEFAULT_AGENTS {
            return false;
        }
        self.workers.pop();
        self.bus.prune_for_team_size(self.workers.len());
        self.rebuild_causal_dag_and_seed_history();
        true
    }

    pub fn set_team_size(&mut self, target_count: usize) -> bool {
        let clamped = target_count.clamp(MIN_DEFAULT_AGENTS, HARD_MAX_AGENTS);
        if clamped == self.workers.len() {
            return false;
        }
        self.respawn_team(clamped);
        true
    }

    pub fn select_mission(&mut self, idx: usize) -> bool {
        if self.missions.is_empty() {
            return false;
        }
        let next_idx = idx % self.missions.len();
        if next_idx == self.mission_idx {
            return false;
        }
        self.mission_idx = next_idx;
        let next = self.missions[self.mission_idx].clone();
        self.bus.switch_mission(next);
        let count = self.workers.len();
        self.respawn_team(count);
        true
    }

    pub fn cycle_mission(&mut self) {
        self.cycle_mission_dir(false);
    }

    pub fn cycle_mission_dir(&mut self, reverse: bool) {
        if self.missions.is_empty() {
            return;
        }
        let len = self.missions.len();
        let next_idx = if reverse {
            (self.mission_idx + len - 1) % len
        } else {
            (self.mission_idx + 1) % len
        };
        let _ = self.select_mission(next_idx);
    }

    pub fn randomize_all_personas(&mut self) {
        let mut bag: Vec<usize> = if self.allowed_personas.is_empty() {
            (0..crate::agents::ALL_PERSONAS.len()).collect()
        } else {
            self.allowed_personas.clone()
        };
        self.rng.shuffle(&mut bag);
        for (i, w) in self.workers.iter_mut().enumerate() {
            w.set_persona(bag[i % bag.len()]);
            w.pulse_ms = 900;
        }
    }

    /// Steps the Chrono-Loom comets, wakes up agents whose unlocking comet physically arrived,
    /// advances active workers, and triggers multi-agent fan-out bursts when Key Gates finish!
    pub fn tick(&mut self, dt_ms: u32) -> bool {
        self.tick_project(dt_ms, MergeGate::Ready)
    }

    /// A partner's export is a prerequisite for merging, not for starting
    /// independent local work. Only the atlas coordinates that extra barrier.
    fn tick_project(&mut self, dt_ms: u32, gate: MergeGate) -> bool {
        if dt_ms == 0 {
            return false;
        }
        let (mut any_dirty, arrived_packets) = self.bus.tick_loom(dt_ms);

        // A standalone review cannot authorize a newly connected partner release.
        if gate == MergeGate::Waiting && self.pending_review().is_some() {
            self.review = None;
        }

        // 1. Physical Comet Arrival -> Wake up `Unlocking` agents!
        let downstream_waiting = self.dag.count_downstream_dependents();
        for pkt in arrived_packets {
            if pkt.to_idx >= self.workers.len() {
                continue;
            }
            let matches_seq = matches!(
                self.workers[pkt.to_idx].dag_state,
                DagNodeState::Unlocking { packet_seq, .. } if packet_seq == pkt.seq
            );
            if matches_seq {
                // Determine this worker's own gate & whether it is the Key Gatekeeper of its wave
                let (own_gate, is_gk) = self.worker_gate_role(pkt.to_idx);
                self.workers[pkt.to_idx].activate_from_gate(
                    own_gate,
                    is_gk,
                    if is_gk { downstream_waiting } else { 0 },
                    Some((
                        pkt.gate_label,
                        pkt.from_slot,
                        pkt.from_handle,
                        pkt.from_persona,
                        &pkt.artifact,
                    )),
                    &self.missions[self.mission_idx],
                );
                if is_gk && downstream_waiting > 0 {
                    self.schedule_frontier_check();
                }
                any_dirty = true;
            }
        }

        // 2. If all waves converged into `main`, hold the golden Mainline Convergence state briefly
        // before launching the next Sprint Wave (`G1`)!
        if self.dag.convergence_hold_ms > 0 {
            self.dag.convergence_hold_ms = self
                .dag
                .convergence_hold_ms
                .saturating_sub(dt_ms)
                .max(u32::from(gate == MergeGate::Parked));
            if self.dag.convergence_hold_ms == 0 {
                self.start_next_sprint_wave();
                any_dirty = true;
            }
            return any_dirty;
        }

        // 3. Step all workers (Waiting/Unlocking/Done workers only tick gentle spinners; Active workers stream!)
        let mut finished: Vec<(usize, worker::CompletedArtifact)> = Vec::new();
        let mut checks = Vec::new();
        // The person responsible for a local stage signs off only after
        // everyone in that group has finished their share of the list.
        let wait_for_group = self
            .current_mission()
            .local
            .as_ref()
            .filter(|p| p.software.is_none() || !p.checklist.is_empty())
            .and_then(|_| self.dag.waves.get(self.dag.active_wave_idx))
            .filter(|wave| {
                wave.member_indices
                    .iter()
                    .any(|&i| i != wave.gatekeeper_idx && !self.workers[i].dag_state.is_done())
            })
            .map(|wave| wave.gatekeeper_idx);
        for (idx, w) in self.workers.iter_mut().enumerate() {
            let before = w.alert;
            let (dirty, completed) = if Some(idx) == wait_for_group {
                w.tick_before_signoff(dt_ms)
            } else {
                w.tick(dt_ms)
            };
            if before != w.alert {
                match w.alert {
                    Some(TaskAlert::Failed(_)) => checks.push((idx, StoryBeatKind::NexusEvent)),
                    Some(TaskAlert::Retrying(_)) => checks.push((idx, StoryBeatKind::CheckRetry)),
                    None => checks.push((idx, StoryBeatKind::CheckPassed)),
                    Some(TaskAlert::Blocked(_)) => {}
                }
            }
            if dirty {
                any_dirty = true;
            }
            if let Some(art) = completed {
                finished.push((idx, art));
            }
        }

        for (idx, kind) in checks {
            let (gate, _) = self.worker_gate_role(idx);
            let w = &self.workers[idx];
            let (slot, glyph, handle, stage) =
                (w.slot_id, w.persona().glyph, w.role.handle, w.role.stage);
            let detail = if kind == StoryBeatKind::NexusEvent {
                w.last_nexus.to_string()
            } else {
                w.task.title.to_string()
            };
            self.bus
                .record_beat(kind, gate, stage, slot, glyph, handle, detail, 0);
        }

        // 4. Process task completions & Key-Gate Fan-Out Triggers!
        for (done_idx, art) in finished {
            self.bus.record_diff(art.added, art.removed);
            self.bus.record_task_verified(art.verified_tests);

            let (own_gate, is_gk) = self.worker_gate_role(done_idx);
            let next_waves = self.dag.next_downstream_waves();

            if is_gk && !next_waves.is_empty() && self.worker_is_in_frontier(done_idx) {
                // ★ CRITICAL KEY GATE COMPLETED! Fan-out trigger all agents in `next_waves`!
                self.trigger_downstream_waves(done_idx, own_gate, &art.artifact, &next_waves);
            } else {
                // Non-gatekeeper sibling worker (or final-wave worker) completed its task
                self.workers[done_idx].mark_gate_done(
                    own_gate,
                    0,
                    "ready for mainline weave".to_string(),
                );
            }
            any_dirty = true;
        }

        // 5. Check Fan-In Mainline Convergence Barrier (when on the final wave(s) and every agent is `GateDone`!)
        if gate == MergeGate::Ready
            && self.dag.next_downstream_waves().is_empty()
            && !self.workers.is_empty()
            && self.workers.iter().all(|w| w.dag_state.is_done())
        {
            if !self.approve_release(dt_ms) {
                self.sync_waiting_percentages_and_bars();
                return true;
            }
            // Record final wave gatekeepers into wave_chain before fusing into `main`
            for &fw in &self.dag.frontier_wave_indices() {
                let wave = &self.dag.waves[fw];
                let gk = wave.gatekeeper_idx;
                let short_art = worker::short_filename(&self.workers[gk].active_file).to_string();
                self.bus.record_gate_fanout(
                    wave.gate_short,
                    wave.stage,
                    self.workers[gk].slot_id,
                    self.workers[gk].persona().glyph,
                    self.workers[gk].role.handle,
                    self.workers[gk].persona().id,
                    short_art,
                    Vec::new(),
                );
            }
            let tests_delta = self.rng.range_inclusive(18, 46) as u32;
            self.bus.finalize_wave_convergence(tests_delta);
            self.dag.convergence_hold_ms = MERGE_HOLD_MS;
            any_dirty = true;
        }

        // 6. Keep every `Waiting` agent's displayed `blocker_pct` & HUD bars synced 1:1 with its live upstream Gatekeeper!
        self.sync_waiting_percentages_and_bars();

        any_dirty
    }

    fn trigger_downstream_waves(
        &mut self,
        from_idx: usize,
        gate_label: &'static str,
        raw_artifact: &str,
        next_waves: &[usize],
    ) {
        let short_art = worker::short_filename(raw_artifact).to_string();
        let from_slot = self.workers[from_idx].slot_id;
        let from_glyph = self.workers[from_idx].persona().glyph;
        let from_handle = self.workers[from_idx].role.handle;
        let from_persona = self.workers[from_idx].persona().id;
        let from_stage = self.workers[from_idx].role.stage;

        let mut target_indices = Vec::new();
        for &nw in next_waves {
            for &m_idx in &self.dag.waves[nw].member_indices {
                target_indices.push(m_idx);
            }
        }

        let target_meta: Vec<(usize, &'static str, &'static str)> = target_indices
            .iter()
            .map(|&ti| {
                (
                    self.workers[ti].slot_id,
                    self.workers[ti].persona().glyph,
                    self.workers[ti].role.handle,
                )
            })
            .collect();

        let unlocked_names: Vec<String> = target_meta
            .iter()
            .take(4)
            .map(|t| format!("#{:02} {}", t.0, t.2))
            .collect();
        let suffix = if target_meta.len() > 4 {
            format!(" +{}", target_meta.len() - 4)
        } else {
            String::new()
        };
        let unlocked_desc = format!("triggered {}{suffix}", unlocked_names.join(", "));

        // Capture the exact progressive wire reach (`< WIRE_CEILING`) before marking GateDone
        // so the post-completion catch-up sprint continues seamlessly from where the glowing wire tip already was!
        let reach_at_finish = self.workers[from_idx]
            .progress
            .value()
            .clamp(0.18, WIRE_CEILING);

        self.workers[from_idx].mark_gate_done(gate_label, target_indices.len(), unlocked_desc);

        // Advance DAG frontier to `next_waves[0]`!
        self.dag.active_wave_idx = next_waves[0];

        // Rapidly sprint the remaining `[reach_at_finish .. 1.0]` wire segment into every waiting target!
        for (volley_i, &to_idx) in target_indices.iter().enumerate() {
            let to_slot = self.workers[to_idx].slot_id;
            let to_handle = self.workers[to_idx].role.handle;
            let to_persona = self.workers[to_idx].persona().id;
            let start_pos = (reach_at_finish - (volley_i.min(4) as f32) * 0.024).max(0.12);

            let seq = self.bus.spawn_unlock_packet(
                gate_label,
                from_idx,
                from_slot,
                from_handle,
                from_persona,
                to_idx,
                to_slot,
                to_handle,
                to_persona,
                from_stage,
                short_art.clone(),
                format!("{gate_label} unlocked {to_handle}"),
                start_pos,
            );

            self.workers[to_idx].begin_unlocking(
                gate_label,
                from_idx,
                from_slot,
                from_handle,
                from_persona,
                short_art.clone(),
                seq,
            );
        }

        self.bus.record_gate_fanout(
            gate_label,
            from_stage,
            from_slot,
            from_glyph,
            from_handle,
            from_persona,
            short_art,
            target_meta,
        );
    }

    /// Starts a fresh Sprint Wave at `Wave 0 (G1)` after the previous wave converged into `main`!
    fn start_next_sprint_wave(&mut self) {
        self.review = None;
        if self.dag.waves.is_empty() {
            return;
        }
        self.dag.active_wave_idx = 0;
        let mission = self.missions[self.mission_idx].clone();
        let frontier = self.dag.frontier_wave_indices();
        let downstream_waiting = self.dag.count_downstream_dependents();

        {
            let w0 = &self.dag.waves[0];
            let gk = &self.workers[w0.gatekeeper_idx];
            self.bus.record_beat(
                StoryBeatKind::StoryBegins,
                w0.gate_short,
                w0.stage,
                gk.slot_id,
                gk.persona().glyph,
                gk.role.handle,
                mission.sprint_goal.clone(),
                self.bus.sprint_number,
            );
        }

        for &fw in &frontier {
            let wave = self.dag.waves[fw].clone();
            for &m_idx in &wave.member_indices {
                let is_gk = m_idx == wave.gatekeeper_idx;
                self.workers[m_idx].activate_from_gate(
                    wave.gate_short,
                    is_gk,
                    if is_gk { downstream_waiting } else { 0 },
                    None,
                    &mission,
                );
            }
        }

        let last_f = *frontier.last().unwrap_or(&0);
        for w_i in (last_f + 1)..self.dag.waves.len() {
            let parent_w = self.parent_wave_of(w_i);
            let blocker_idx = self.dag.waves[parent_w].gatekeeper_idx;
            let on_gate = self.dag.waves[parent_w].gate_short;
            let blocker_slot = self.workers[blocker_idx].slot_id;
            let blocker_handle = self.workers[blocker_idx].role.handle;
            let expected_art =
                worker::short_filename(&self.workers[blocker_idx].active_file).to_string();
            let b_pct = self.workers[blocker_idx].task_progress_pct();

            let wave = self.dag.waves[w_i].clone();
            for &m_idx in &wave.member_indices {
                self.workers[m_idx].dag_state = DagNodeState::Waiting {
                    gate_label: wave.gate_short,
                    on_gate_label: on_gate,
                    blocker_idx,
                    blocker_slot,
                    blocker_handle,
                    expected_artifact: expected_art.clone(),
                    blocker_pct: b_pct,
                };
                self.workers[m_idx].phase = AgentPhase::Exploring;
                self.workers[m_idx].alert = None;
            }
        }
        self.schedule_frontier_check();
        self.sync_stage_progress_bars();
    }

    fn worker_gate_role(&self, worker_idx: usize) -> (&'static str, bool) {
        for wave in &self.dag.waves {
            if wave.member_indices.contains(&worker_idx) {
                return (wave.gate_short, wave.gatekeeper_idx == worker_idx);
            }
        }
        ("G1", false)
    }

    fn worker_is_in_frontier(&self, worker_idx: usize) -> bool {
        self.dag
            .frontier_wave_indices()
            .into_iter()
            .any(|wi| self.dag.waves[wi].member_indices.contains(&worker_idx))
    }

    fn sync_waiting_percentages_and_bars(&mut self) {
        let pcts: Vec<u8> = self
            .workers
            .iter()
            .map(AgentWorker::task_progress_pct)
            .collect();
        let active_files: Vec<String> = self
            .workers
            .iter()
            .map(|w| worker::short_filename(&w.active_file).to_string())
            .collect();

        for idx in 0..self.workers.len() {
            if let DagNodeState::Waiting { blocker_idx, .. } = self.workers[idx].dag_state {
                // Follow actual parents up the DAG, including the shared API
                // parent of UI and QA. A failing sibling cannot block them.
                let mut root = &self.workers[blocker_idx];
                while let DagNodeState::Waiting { blocker_idx, .. } = root.dag_state {
                    root = &self.workers[blocker_idx];
                }
                self.workers[idx].alert = root.alert.map(|_| TaskAlert::Blocked(root.task.short));
            }
            let w = &mut self.workers[idx];
            if let DagNodeState::Waiting {
                blocker_idx,
                blocker_pct,
                expected_artifact,
                ..
            } = &mut w.dag_state
                && let Some(&p) = pcts.get(*blocker_idx)
            {
                *blocker_pct = p;
                if let Some(f) = active_files.get(*blocker_idx)
                    && expected_artifact != f
                {
                    expected_artifact.clone_from(f);
                }
            }
        }
        self.sync_stage_progress_bars();
    }

    fn sync_stage_progress_bars(&mut self) {
        for stage in PipelineStage::ALL {
            let members: Vec<&AgentWorker> = self
                .workers
                .iter()
                .filter(|w| w.role.stage == stage)
                .collect();
            if members.is_empty() {
                self.bus.stage_progress[stage as usize] = 0;
            } else {
                let sum: u32 = members
                    .iter()
                    .map(|w| u32::from(w.task_progress_pct()))
                    .sum();
                self.bus.stage_progress[stage as usize] = (sum / (members.len() as u32)) as u8;
            }
        }
    }

    /// Builds the 5-Gate Causal Dependency Matrix summaries for the Chrono-Loom HUD!
    pub fn gate_hud_summaries(&self) -> [GateHudSummary; 5] {
        let frontier = self.dag.frontier_wave_indices();
        std::array::from_fn(|s_idx| {
            let stage = PipelineStage::ALL[s_idx];
            let gate_label = GATE_SHORT[s_idx];
            let Some((w_i, wave)) = self
                .dag
                .waves
                .iter()
                .enumerate()
                .find(|(_, w)| w.stage == stage)
            else {
                return GateHudSummary {
                    gate_label,
                    stage,
                    status: GateStatus::Absent,
                    lead_slot: None,
                    lead_handle: "-",
                    progress_pct: 0,
                    progress_f32: 0.0,
                    worker_count: 0,
                    waiting_downstream: 0,
                };
            };

            let is_frontier = frontier.contains(&w_i);
            let gk = &self.workers[wave.gatekeeper_idx];
            let (pct, prog_f32) = if is_frontier && gk.dag_state.is_active() {
                (gk.task_progress_pct(), gk.progress_value())
            } else {
                let p = self.bus.stage_progress[s_idx];
                (p, f32::from(p) / 100.0)
            };

            let any_active = wave
                .member_indices
                .iter()
                .any(|&i| self.workers[i].dag_state.is_active());
            let any_unlocking = wave
                .member_indices
                .iter()
                .any(|&i| self.workers[i].dag_state.is_unlocking());
            let all_done = wave
                .member_indices
                .iter()
                .all(|&i| self.workers[i].dag_state.is_done());

            let status = if all_done {
                GateStatus::LockedDone
            } else if any_active && is_frontier {
                GateStatus::ActiveGate
            } else if any_active || (gk.dag_state.is_done() && !is_frontier) {
                GateStatus::TailFinishing
            } else if any_unlocking {
                GateStatus::UnlockingInFlight
            } else {
                let parent_w = self.parent_wave_of(w_i);
                GateStatus::BlockedOn(self.dag.waves[parent_w].gate_short)
            };

            let waiting_downstream = if is_frontier
                && matches!(
                    status,
                    GateStatus::ActiveGate | GateStatus::UnlockingInFlight
                ) {
                self.dag.count_downstream_dependents()
            } else {
                0
            };

            GateHudSummary {
                gate_label,
                stage,
                status,
                lead_slot: Some(gk.slot_id),
                lead_handle: gk.role.handle,
                progress_pct: pct,
                progress_f32: prog_f32,
                worker_count: wave.member_indices.len(),
                waiting_downstream,
            }
        })
    }

    pub fn stage_counts(&self) -> [usize; 5] {
        let mut counts = [0usize; 5];
        for w in &self.workers {
            counts[w.role.stage as usize] += 1;
        }
        counts
    }
}
