use std::collections::VecDeque;

use crate::content::{MissionSpec, PipelineStage};

pub const FIRST_RELEASE: u32 = 19;

pub const MAX_HANDOFF_HISTORY: usize = 28;
pub const MAX_IN_FLIGHT_PACKETS: usize = 16;
pub const MAX_CONVERGENCE_BUNDLES: usize = 6;
pub const MAX_TRIGGER_LOGS: usize = 6;
pub const MAX_STORY_BEATS: usize = 24;

/// Narrative category of a [`StoryBeat`] recorded in the "Book of Time" chronicle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryBeatKind {
    /// A fresh sprint story begins (wave `G1` re-opens after a mainline weave).
    StoryBegins,
    /// A Key Gatekeeper sealed its chapter and woke `count` downstream timelines.
    ChapterSealed,
    /// A verification step failed (compiler/test error): the timeline branches into a Nexus Event.
    NexusEvent,
    CheckRetry,
    CheckPassed,
    Review(super::ReviewStage),
    /// Every chapter converged: the timelines were woven into the Sacred Mainline (`main`).
    MainlineWeave,
}

/// One timestamped narrative beat ("the story so far") consumed by Story-Tree collaboration views.
#[derive(Debug, Clone)]
pub struct StoryBeat {
    pub seq: u64,
    pub clock_hms: String,
    pub kind: StoryBeatKind,
    pub gate_label: &'static str,
    pub stage: PipelineStage,
    pub actor_slot: usize,
    pub actor_glyph: &'static str,
    pub actor_handle: &'static str,
    /// Artifact, diagnostic, or milestone title depending on [`StoryBeatKind`].
    pub detail: String,
    /// Woken timelines (`ChapterSealed`), tests added (`MainlineWeave`), or sprint number (`StoryBegins`).
    pub count: u32,
}

/// A directed collaboration event between two agents in the simulated startup.
#[derive(Debug, Clone)]
pub struct HandoffEvent {
    pub seq: u64,
    pub clock_hms: String,
    pub from_idx: usize,
    pub from_handle: &'static str,
    pub from_persona: &'static str,
    pub to_idx: usize,
    pub to_handle: &'static str,
    pub to_persona: &'static str,
    pub stage: PipelineStage,
    pub gate_label: &'static str,
    pub artifact: String,
    pub summary: String,
}

/// A live glowing artifact packet flying along the Chrono-Loom from an upstream Key-Gatekeeper
/// (`from_idx`) to a waiting downstream dependent (`to_idx`).
///
/// Downstream `to_idx` remains in `Unlocking` standby until this packet physically reaches `progress >= 1.0`!
#[derive(Debug, Clone)]
pub struct InFlightPacket {
    pub seq: u64,
    pub gate_label: &'static str,
    pub from_idx: usize,
    pub from_slot: usize,
    pub from_handle: &'static str,
    pub from_persona: &'static str,
    pub to_idx: usize,
    pub to_slot: usize,
    pub to_handle: &'static str,
    pub to_persona: &'static str,
    pub stage: PipelineStage,
    pub artifact: String,
    /// Can start slightly negative (e.g. `-0.08`) during multi-target fan-out volleys for staggered launches,
    /// advancing through `0.0 ..= 1.0`.
    pub progress: f32,
    crossed_core: bool,
}

/// Recorded `1 -> Many` key-gate fan-out trigger event displayed in the Causal Trigger Chronicle.
#[derive(Debug, Clone)]
pub struct GateTriggerRecord {
    pub gate_label: &'static str,
    pub stage: PipelineStage,
    pub from_slot: usize,
    pub from_glyph: &'static str,
    pub from_handle: &'static str,
    pub artifact: String,
    /// Downstream `(slot_id, glyph, handle)` agents woken up by this key gate!
    pub targets: Vec<(usize, &'static str, &'static str)>,
}

/// One agent's causal contribution inside a converged Sacred Mainline merge bundle.
#[derive(Debug, Clone)]
pub struct BundleNode {
    pub gate_label: &'static str,
    pub glyph: &'static str,
    pub handle: &'static str,
    pub persona: &'static str,
    pub stage: PipelineStage,
    pub action: String,
}

/// A multi-gate causal convergence commit woven into the Sacred Mainline (`main`) after all waves finish.
#[derive(Debug, Clone)]
pub struct ConvergenceBundle {
    pub weave_id: u32,
    pub commit_hash: String,
    pub title: String,
    pub nodes: Vec<BundleNode>,
    pub tests_delta: u32,
}

/// Central startup coordination bus & Temporal Loom physics state linking individual coding agents.
#[derive(Debug, Clone)]
pub struct SynergyBus {
    pub mission: MissionSpec,
    pub sprint_number: u32,
    pub sprint_progress_pct: u8,
    pub stage_progress: [u8; 5],
    pub completed_tasks: u32,
    pub tests_passed: u32,
    pub total_added: u64,
    pub total_removed: u64,
    pub commits_landed: u32,

    pub handoffs: VecDeque<HandoffEvent>,
    pub in_flight: VecDeque<InFlightPacket>,
    pub triggers: VecDeque<GateTriggerRecord>,
    pub bundles: VecDeque<ConvergenceBundle>,
    pub wave_chain: Vec<BundleNode>,
    /// Newest-last narrative chronicle of chapter seals, nexus events & mainline weaves.
    pub beats: VecDeque<StoryBeat>,

    /// Continuous phase (radians) driving the bioluminescent Yggdrasil timeline weave.
    pub loom_phase: f32,
    /// Radiant shockwave flare (`0.0 ..= 1.0`) ignited whenever timelines fuse at the Loom Core.
    pub core_flare: f32,

    next_seq: u64,
    next_weave_id: u32,
    sim_seconds: u64,
    clock_accum_ms: u64,
}

impl SynergyBus {
    pub fn new(mission: MissionSpec, base_seconds: u64) -> Self {
        Self {
            mission,
            sprint_number: 24,
            sprint_progress_pct: 42,
            stage_progress: [100, 76, 0, 0, 0],
            completed_tasks: 14,
            tests_passed: 184,
            total_added: 1_420,
            total_removed: 318,
            commits_landed: 19,
            handoffs: VecDeque::with_capacity(MAX_HANDOFF_HISTORY),
            in_flight: VecDeque::with_capacity(MAX_IN_FLIGHT_PACKETS),
            triggers: VecDeque::with_capacity(MAX_TRIGGER_LOGS),
            bundles: VecDeque::with_capacity(MAX_CONVERGENCE_BUNDLES),
            wave_chain: Vec::with_capacity(6),
            beats: VecDeque::with_capacity(MAX_STORY_BEATS),
            loom_phase: 0.85,
            core_flare: 0.75,
            next_seq: 1,
            next_weave_id: FIRST_RELEASE,
            sim_seconds: base_seconds,
            clock_accum_ms: 0,
        }
    }

    pub fn switch_mission(&mut self, mission: MissionSpec) {
        self.mission = mission;
        self.sprint_number = self.sprint_number.wrapping_add(1).max(1);
        self.sprint_progress_pct = 28;
        self.stage_progress = [100, 68, 0, 0, 0];
        self.handoffs.clear();
        self.in_flight.clear();
        self.triggers.clear();
        self.bundles.clear();
        self.wave_chain.clear();
        self.beats.clear();
        self.core_flare = 1.0;
    }

    /// Appends a narrative [`StoryBeat`] (bounded ring buffer, newest last).
    #[allow(clippy::too_many_arguments)]
    pub fn record_beat(
        &mut self,
        kind: StoryBeatKind,
        gate_label: &'static str,
        stage: PipelineStage,
        actor_slot: usize,
        actor_glyph: &'static str,
        actor_handle: &'static str,
        detail: String,
        count: u32,
    ) {
        if self.beats.len() >= MAX_STORY_BEATS {
            self.beats.pop_front();
        }
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        self.beats.push_back(StoryBeat {
            seq,
            clock_hms: self.formatted_clock(),
            kind,
            gate_label,
            stage,
            actor_slot,
            actor_glyph,
            actor_handle,
            detail,
            count,
        });
    }

    /// Identifier the *next* mainline weave will receive (`weave #N`).
    pub fn next_weave_id(&self) -> u32 {
        self.next_weave_id
    }

    pub fn prune_for_team_size(&mut self, team_len: usize) {
        if team_len == 0 {
            self.in_flight.clear();
            return;
        }
        self.in_flight
            .retain(|p| p.from_idx < team_len && p.to_idx < team_len);
    }

    /// Advances wall clock, bioluminescent Loom wave phase, and flying comet trajectories.
    /// Returns `(visual_changed, arrived_packets)` so downstream waiting agents wake up at the
    /// exact tick their incoming comet physically reaches their terminal port (`progress >= 1.0`)!
    pub fn tick_loom(&mut self, dt_ms: u32) -> (bool, Vec<InFlightPacket>) {
        if dt_ms == 0 {
            return (false, Vec::new());
        }

        self.clock_accum_ms = self.clock_accum_ms.saturating_add(u64::from(dt_ms));
        if self.clock_accum_ms >= 1_000 {
            self.sim_seconds = self.sim_seconds.wrapping_add(self.clock_accum_ms / 1_000);
            self.clock_accum_ms %= 1_000;
        }

        let dt_sec = (dt_ms as f32) / 1000.0;
        self.loom_phase = (self.loom_phase + dt_sec * 2.1) % std::f32::consts::TAU;

        if self.core_flare > 0.0 {
            self.core_flare = (self.core_flare - dt_sec * 0.90).max(0.0);
        }

        // Post-completion rapid catch-up sprint: accelerates smoothly across the remaining
        // `[progress .. 1.0]` unlit wire segment in ~400-550ms straight into downstream ports!
        let decay = (-3.4 * dt_sec).exp();
        let mut crossed_any = false;
        for pkt in &mut self.in_flight {
            pkt.progress = 1.0 - (1.0 - pkt.progress) * decay + 0.38 * dt_sec;
            if !pkt.crossed_core && pkt.progress >= 0.48 {
                pkt.crossed_core = true;
                crossed_any = true;
            }
        }
        if crossed_any {
            self.core_flare = self.core_flare.max(0.92);
        }

        let mut arrived = Vec::new();
        let mut idx = 0;
        while idx < self.in_flight.len() {
            if self.in_flight[idx].progress >= 1.0 {
                if let Some(done_pkt) = self.in_flight.remove(idx) {
                    arrived.push(done_pkt);
                }
            } else {
                idx += 1;
            }
        }

        (true, arrived)
    }

    /// Continuous, wrap-safe animation clock in seconds (`0.0 .. 4096.0`) for smooth shader-like effects.
    pub fn anim_seconds(&self) -> f32 {
        (self.sim_seconds % 4_096) as f32 + (self.clock_accum_ms as f32) / 1_000.0
    }

    pub fn formatted_clock(&self) -> String {
        let day_secs = self.sim_seconds % 86_400;
        let h = day_secs / 3600;
        let m = (day_secs % 3600) / 60;
        let s = day_secs % 60;
        format!("{h:02}:{m:02}:{s:02}")
    }

    pub fn record_diff(&mut self, added: u32, removed: u32) {
        self.total_added = self.total_added.saturating_add(u64::from(added));
        self.total_removed = self.total_removed.saturating_add(u64::from(removed));
    }

    pub fn record_task_verified(&mut self, new_tests: u32) {
        self.tests_passed = (self.tests_passed + new_tests).min(9_999);
        self.commits_landed = self.commits_landed.wrapping_add(1);
        self.completed_tasks = self.completed_tasks.wrapping_add(1);
    }

    /// Launches a glowing `InFlightPacket` comet from an upstream Key Gatekeeper to a downstream agent.
    /// Returns the assigned `packet_seq` so the downstream agent can bind its `Unlocking` state to it.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_unlock_packet(
        &mut self,
        gate_label: &'static str,
        from_idx: usize,
        from_slot: usize,
        from_handle: &'static str,
        from_persona: &'static str,
        to_idx: usize,
        to_slot: usize,
        to_handle: &'static str,
        to_persona: &'static str,
        stage: PipelineStage,
        artifact: String,
        summary: String,
        initial_progress: f32,
    ) -> u64 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);

        if self.in_flight.len() >= MAX_IN_FLIGHT_PACKETS {
            self.in_flight.pop_front();
        }
        self.in_flight.push_back(InFlightPacket {
            seq,
            gate_label,
            from_idx,
            from_slot,
            from_handle,
            from_persona,
            to_idx,
            to_slot,
            to_handle,
            to_persona,
            stage,
            artifact: artifact.clone(),
            progress: initial_progress,
            crossed_core: initial_progress >= 0.5,
        });

        if self.handoffs.len() >= MAX_HANDOFF_HISTORY {
            self.handoffs.pop_front();
        }
        self.handoffs.push_back(HandoffEvent {
            seq,
            clock_hms: self.formatted_clock(),
            from_idx,
            from_handle,
            from_persona,
            to_idx,
            to_handle,
            to_persona,
            stage,
            gate_label,
            artifact,
            summary,
        });

        seq
    }

    /// Logs a `1 -> Many` key-gate fan-out trigger (`#02 @core-rs -> unlocked #03, #06, #07`).
    #[allow(clippy::too_many_arguments)]
    pub fn record_gate_fanout(
        &mut self,
        gate_label: &'static str,
        stage: PipelineStage,
        from_slot: usize,
        from_glyph: &'static str,
        from_handle: &'static str,
        from_persona: &'static str,
        artifact: String,
        targets: Vec<(usize, &'static str, &'static str)>,
    ) {
        let unlocked_summary = if targets.is_empty() {
            format!("{artifact} → mainline")
        } else {
            let names: Vec<&str> = targets.iter().take(3).map(|t| t.2).collect();
            format!("{artifact} → {}", names.join(", "))
        };

        if self.wave_chain.len() < 6 {
            self.wave_chain.push(BundleNode {
                gate_label,
                glyph: from_glyph,
                handle: from_handle,
                persona: from_persona,
                stage,
                action: unlocked_summary,
            });
        }

        if !targets.is_empty() {
            self.record_beat(
                StoryBeatKind::ChapterSealed,
                gate_label,
                stage,
                from_slot,
                from_glyph,
                from_handle,
                artifact.clone(),
                targets.len() as u32,
            );
            if self.triggers.len() >= MAX_TRIGGER_LOGS {
                self.triggers.pop_front();
            }
            self.triggers.push_back(GateTriggerRecord {
                gate_label,
                stage,
                from_slot,
                from_glyph,
                from_handle,
                artifact,
                targets,
            });
        }

        self.core_flare = 1.0;
    }

    /// Fuses a full multi-gate DAG wave cycle (`G1 -> G2 -> G3 -> G4/G5`) into the Sacred Mainline (`main`)
    /// and advances Sprint Milestone progress!
    pub fn finalize_wave_convergence(&mut self, tests_delta: u32) {
        let nodes = std::mem::take(&mut self.wave_chain);
        if !nodes.is_empty() {
            let weave_id = self.next_weave_id;
            self.next_weave_id = self.next_weave_id.wrapping_add(1);
            let hash_val = (self.next_seq.wrapping_mul(0x9E37_79B9)
                ^ (u64::from(weave_id).wrapping_mul(0x517C_C1B7)))
                & 0x0FFF_FFFF;
            let ms_idx = self.completed_milestones();
            let title = self
                .mission
                .milestones
                .get(ms_idx)
                .cloned()
                .unwrap_or_else(|| "Sacred mainline convergence".to_string());

            let (lead_glyph, lead_handle, lead_stage, lead_gate) = nodes
                .last()
                .map_or(("◈", "@main", PipelineStage::QaInfra, "G5"), |n| {
                    (n.glyph, n.handle, n.stage, n.gate_label)
                });
            self.record_beat(
                StoryBeatKind::MainlineWeave,
                lead_gate,
                lead_stage,
                weave_id as usize,
                lead_glyph,
                lead_handle,
                title.clone(),
                tests_delta,
            );
            if self.bundles.len() >= MAX_CONVERGENCE_BUNDLES {
                self.bundles.pop_front();
            }
            self.bundles.push_back(ConvergenceBundle {
                weave_id,
                commit_hash: format!("{hash_val:07x}"),
                title,
                nodes,
                tests_delta,
            });
        }

        self.core_flare = 1.0;
        let next_pct = self.sprint_progress_pct.saturating_add(14);
        if next_pct >= 100 {
            self.sprint_number = self.sprint_number.wrapping_add(1);
            self.sprint_progress_pct = 18;
        } else {
            self.sprint_progress_pct = next_pct;
        }
    }

    /// Determines how many milestones (out of `mission.milestones.len()`) are marked complete.
    pub fn completed_milestones(&self) -> usize {
        let total = self.mission.milestones.len();
        if total == 0 {
            return 0;
        }
        ((usize::from(self.sprint_progress_pct) * total) / 100).min(total.saturating_sub(1))
    }

    /// Temporal coherence percentage (`98.4% .. 99.9%`) displayed in the Chrono-Loom header.
    pub fn coherence_score(&self) -> f32 {
        98.5 + (self.loom_phase.sin().abs() * 1.3)
    }
}
