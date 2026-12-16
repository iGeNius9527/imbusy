use std::collections::VecDeque;

pub use crate::util::short_filename;
use crate::{
    agents::{
        ALL_PERSONAS, AgentChromeTelemetry, PersonaSpec, ToolKind, Transfer, chrome::RecentEvents,
    },
    content::{
        AUDIO_SYNTH_TASKS, AgentModality, CODE_SNIPPETS, CheckScenario, CodeLang, ENGINEERING_DOCS,
        IMAGE_SYNTH_TASKS, MissionSpec, ModalityTelemetry, RoleSpec, TEXT_SCRIPT_TASKS, TaskName,
        VIDEO_RENDER_TASKS,
        thoughts::{SELF_HEAL_EVENTS, TASK_PROMPTS, THINKING_TEMPLATES, verification_command},
    },
    sim::{dag::DagNodeState, progress::AsymptoticProgress, rng::FastRng},
};

/// Fixed scrollback cap per agent terminal (`O(1)` steady-state memory even over multi-day runs).
pub const MAX_SCROLLBACK_ROWS: usize = 140;
/// Duration (ms) a failed verification keeps an agent's timeline flaring as a "Nexus Event".
pub const NEXUS_FLARE_MS: u32 = 2_600;

/// An exception to normal execution. Waiting for a healthy parent is not a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskAlert {
    Failed(&'static str),
    Retrying(&'static str),
    Blocked(&'static str),
}

impl TaskAlert {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Failed(_) => "✖",
            Self::Retrying(_) => "↻",
            Self::Blocked(_) => "!",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Failed(_) => "FAILED",
            Self::Retrying(_) => "RETRYING",
            Self::Blocked(_) => "BLOCKED",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::Failed(s) | Self::Retrying(s) | Self::Blocked(s) => s,
        }
    }
}

/// High-level execution phase of an individual simulated coding agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentPhase {
    Thinking,
    Exploring,
    Coding,
    Documenting,
    Verifying,
    Syncing,
}

impl AgentPhase {
    pub fn badge(self) -> &'static str {
        match self {
            Self::Thinking => "THINK",
            Self::Exploring => "READ",
            Self::Coding => "DIFF",
            Self::Documenting => "DOC",
            Self::Verifying => "TEST",
            Self::Syncing => "SYNC",
        }
    }

    pub fn is_plan_like(self) -> bool {
        matches!(self, Self::Thinking | Self::Exploring | Self::Documenting)
    }
}

/// Compact, allocation-frugal semantic transcript entry rendered lazily for the visible viewport.
#[derive(Debug, Clone)]
pub enum TranscriptRow {
    Blank,
    Prompt(String),
    GateUnblocked {
        gate_label: &'static str,
        from_slot: usize,
        from_handle: &'static str,
        from_persona: &'static str,
        artifact: String,
    },
    GateCompletedBanner {
        gate_label: &'static str,
        artifact: String,
        unlocked_desc: String,
    },
    ThinkingHeader {
        verb_idx: usize,
        secs_tenths: u16,
    },
    ThinkingTrace(String),
    Tool {
        kind: ToolKind,
        target: String,
        added: u32,
        removed: u32,
    },
    StaticCode {
        lang: CodeLang,
        line_no: Option<u32>,
        raw: &'static str,
    },
    ShellOut {
        text: &'static str,
        is_ok: bool,
        is_err: bool,
    },
    Commit {
        hash: String,
        summary: String,
    },
    /// Editorial screenplay, copywriting, or research prose block (`AgentModality::Text`).
    ProseSection {
        heading: Option<&'static str>,
        body: &'static str,
    },
    /// High-PPI RGB half-block (`▀`) latent-diffusion preview row (`AgentModality::Image`).
    ImageCanvasRow {
        palette_id: u8,
        row_idx: u8,
        total_rows: u8,
    },
    /// Multi-shot cinema filmstrip & optical-flow status row (`AgentModality::Video`).
    VideoFilmstripRow {
        shot_idx: u8,
        fps: u8,
        note: &'static str,
        seed: u8,
    },
    /// Multi-band stereo spectrum & mastering waveform row (`AgentModality::Audio`).
    AudioWaveformRow {
        label: &'static str,
        seed: u8,
    },
    /// Modality-native deliverable export confirmation (`Text` / `Image` / `Video` / `Audio`).
    ModalityExport {
        modality: AgentModality,
        uri: String,
        caption: String,
    },
}

#[derive(Debug, Clone)]
struct QueuedStep {
    phase: AgentPhase,
    row: TranscriptRow,
    pause_ms: u32,
    stream_chars: bool,
}

impl QueuedStep {
    fn stream_rate(&self, chars_per_sec: u32, key_gate: bool) -> u32 {
        let boost = if key_gate { 5 } else { 4 };
        match self.phase {
            AgentPhase::Thinking => chars_per_sec * 3 / 4,
            AgentPhase::Coding | AgentPhase::Documenting => chars_per_sec * boost / 3,
            _ => chars_per_sec,
        }
        .max(35)
    }

    fn streamed_ms(&self, revealed: usize, chars_per_sec: u32, key_gate: bool) -> u32 {
        if !self.stream_chars {
            return 0;
        }
        let n = revealed.min(self.row.plain_char_len()) as u32;
        (n * 1000) / self.stream_rate(chars_per_sec, key_gate)
    }
}

/// Output signal returned when an active agent finishes its finite DAG wave task!
#[derive(Debug, Clone)]
pub struct CompletedArtifact {
    pub artifact: String,
    pub added: u32,
    pub removed: u32,
    pub summary: String,
    pub verified_tests: u32,
}

/// Autonomous fake coding-agent terminal instance coupled to the causal `SprintDag`.
#[derive(Debug, Clone)]
pub struct AgentWorker {
    pub slot_id: usize,
    pub role: RoleSpec,
    pub task: TaskName,
    pub alert: Option<TaskAlert>,
    pub persona_idx: usize,
    pub model_idx: usize,
    pub session_code: String,
    pub active_file: String,
    pub phase: AgentPhase,

    /// Causal DAG execution state (`GateDone`, `Active`, `Unlocking`, or `Waiting`).
    pub dag_state: DagNodeState,
    /// Continuous asymptotic progress estimator: guaranteed `< 98.8%` while working,
    /// variable-velocity organic drift, and `~300ms` catch-up sprint upon task completion!
    pub progress: AsymptoticProgress,
    pending_completion: Option<CompletedArtifact>,
    total_cycle_steps: usize,
    completed_cycle_steps: usize,

    pub rows: VecDeque<TranscriptRow>,
    queue: VecDeque<QueuedStep>,

    /// Live partially-streamed row at the bottom of the terminal (`char` count revealed).
    active_step: Option<(QueuedStep, usize)>,
    wait_ms: u32,
    char_budget_fp: u32,
    chars_per_sec: u32,

    pub spinner_tick: usize,
    spinner_accum_ms: u32,
    /// Simulation time spent running this turn, excluding upstream waits.
    pub turn_elapsed_ms: u32,

    /// Visual highlight countdown (ms) when sending or receiving a causal gate trigger.
    pub pulse_ms: u32,

    /// "Nexus Event" countdown (ms): set whenever a verification step fails (compiler/test error)
    /// so collaboration views can flare the agent's timeline red while it self-heals.
    pub nexus_ms: u32,
    /// Monotonic count of Nexus Events raised by this agent (lets the coordinator log fresh ones).
    pub nexus_seq: u32,
    /// Diagnostic text of the most recent Nexus Event.
    pub last_nexus: &'static str,
    recovery: &'static str,

    /// Manual user scrollback offset (`0` = pinned to live auto-scroll tail).
    pub scroll_up: usize,

    // Simulated session metrics
    pub context_pct: u8,
    pub tokens_k: f32,
    pub diff_added: u32,
    pub diff_removed: u32,
    pub modality_telemetry: ModalityTelemetry,
    pub plan_step: u8,

    rng: FastRng,
}

impl AgentWorker {
    pub fn new(
        slot_id: usize,
        role: RoleSpec,
        persona_idx: usize,
        mission: &MissionSpec,
        mut rng: FastRng,
    ) -> Self {
        let persona_idx = persona_idx % ALL_PERSONAS.len();
        let persona = &ALL_PERSONAS[persona_idx];
        let model_idx = rng.gen_below(persona.models.len());
        let session_code = format!(
            "{:02x}{}",
            rng.range_inclusive(16, 254),
            (b'a' + (slot_id as u8 % 6)) as char
        );
        let active_file = pick_relevant_file(role, mission, &mut rng);
        let chars_per_sec = rng.range_inclusive(65, 155) as u32;
        // Preserve the seeded mission sequence after retiring two random diff counters.
        rng.next_u64();
        rng.next_u64();

        Self {
            slot_id,
            role,
            task: mission.task(role),
            alert: None,
            persona_idx,
            model_idx,
            session_code,
            active_file,
            phase: AgentPhase::Exploring,
            dag_state: DagNodeState::Active {
                gate_label: "G1",
                is_key_gate: false,
                dependents_waiting: 0,
            },
            progress: AsymptoticProgress::new(slot_id as f32 * 1.37),
            pending_completion: None,
            total_cycle_steps: 1,
            completed_cycle_steps: 0,
            rows: VecDeque::with_capacity(MAX_SCROLLBACK_ROWS),
            queue: VecDeque::with_capacity(48),
            active_step: None,
            wait_ms: 0,
            char_budget_fp: 0,
            chars_per_sec,
            spinner_tick: rng.gen_below(16),
            spinner_accum_ms: 0,
            turn_elapsed_ms: 0,
            pulse_ms: 0,
            nexus_ms: 0,
            nexus_seq: 0,
            last_nexus: "",
            recovery: "",
            scroll_up: 0,
            context_pct: rng.range_inclusive(18, 76) as u8,
            tokens_k: (rng.range_inclusive(120, 940) as f32) / 10.0,
            diff_added: 0,
            diff_removed: 0,
            modality_telemetry: ModalityTelemetry::CodeDiff {
                added: 0,
                removed: 0,
            },
            plan_step: rng.range_inclusive(1, 4) as u8,
            rng,
        }
    }

    /// Configures initial Frame-0 state so the workspace immediately displays a realistic mid-sprint
    /// causal snapshot (`GateDone` upstream -> `Active` key gatekeeper at ~75% -> `Waiting` downstream).
    #[allow(clippy::too_many_arguments)]
    pub fn init_for_dag_state(
        &mut self,
        mut state: DagNodeState,
        mission: &MissionSpec,
        upstream_peer: &'static str,
        upstream_artifact: &str,
        prewarm_progress_pct: u8,
        unlocked_desc_if_done: &str,
    ) {
        self.rows.clear();
        self.scroll_up = 0;
        self.diff_added = 0;
        self.diff_removed = 0;
        self.queue.clear();
        self.active_step = None;
        self.pending_completion = None;
        self.wait_ms = 0;
        self.turn_elapsed_ms = 0;
        self.nexus_ms = 0;
        self.alert = None;

        match &mut state {
            DagNodeState::GateDone {
                gate_label,
                artifact,
                ..
            } => {
                self.enqueue_bounded_task(mission, upstream_peer, upstream_artifact, false);
                while let Some(step) = self.queue.pop_front() {
                    self.phase = step.phase;
                    self.push_row(step.row);
                }
                let locked_file = short_filename(&self.active_file).to_string();
                if artifact.is_empty() {
                    *artifact = locked_file.clone();
                }
                self.completed_cycle_steps = self.total_cycle_steps;
                self.progress.mark_completed_instantly();
                self.phase = AgentPhase::Syncing;
                self.push_row(TranscriptRow::GateCompletedBanner {
                    gate_label,
                    artifact: locked_file,
                    unlocked_desc: unlocked_desc_if_done.to_string(),
                });
            }
            DagNodeState::Active { is_key_gate, .. } => {
                self.enqueue_bounded_task(mission, upstream_peer, upstream_artifact, !*is_key_gate);
                let target_done = ((self.total_cycle_steps * usize::from(prewarm_progress_pct))
                    / 100)
                    .min(self.total_cycle_steps.saturating_sub(3));
                for _ in 0..target_done {
                    if let Some(step) = self.queue.pop_front() {
                        self.phase = step.phase;
                        // A session opened mid-turn has already spent time streaming and pausing.
                        self.turn_elapsed_ms += step.pause_ms
                            + step.streamed_ms(usize::MAX, self.chars_per_sec, *is_key_gate);
                        self.push_row(step.row);
                        self.completed_cycle_steps += 1;
                    }
                }
                if let Some(step) = self.queue.pop_front() {
                    self.phase = step.phase;
                    let partial = self.rng.range_inclusive(4, 18);
                    self.turn_elapsed_ms +=
                        step.streamed_ms(partial, self.chars_per_sec, *is_key_gate);
                    self.active_step = Some((step, partial));
                }
                let init_pos = (f32::from(prewarm_progress_pct) / 100.0).clamp(0.05, 0.90);
                self.progress =
                    AsymptoticProgress::with_initial_pos(self.slot_id as f32 * 1.73, init_pos);
            }
            DagNodeState::Unlocking { .. } | DagNodeState::Waiting { .. } => {
                // Seed realistic prior preparation history (reading workspace context & checking types),
                // then pause cleanly awaiting the upstream key-node gate!
                self.enqueue_waiting_prep(mission);
                while let Some(step) = self.queue.pop_front() {
                    self.phase = step.phase;
                    self.push_row(step.row);
                }
                self.phase = AgentPhase::Exploring;
                self.completed_cycle_steps = 0;
                self.total_cycle_steps = 1;
                self.progress.reset(self.slot_id as f32 * 1.91);
            }
        }

        self.dag_state = state;
    }

    /// Transitions a `Waiting` agent into `Unlocking` when its upstream key gate finishes and launches a comet!
    #[allow(clippy::too_many_arguments)]
    pub fn begin_unlocking(
        &mut self,
        gate_label: &'static str,
        from_idx: usize,
        from_slot: usize,
        from_handle: &'static str,
        from_persona: &'static str,
        artifact: String,
        packet_seq: u64,
    ) {
        self.dag_state = DagNodeState::Unlocking {
            gate_label,
            from_idx,
            from_slot,
            from_handle,
            from_persona,
            artifact,
            packet_seq,
        };
        self.phase = AgentPhase::Syncing;
    }

    /// Wakes up an `Unlocking` (or `GateDone` next-wave) agent at the **exact tick** its incoming
    /// handoff comet hits its terminal port!
    #[allow(clippy::too_many_arguments)]
    pub fn activate_from_gate(
        &mut self,
        gate_label: &'static str,
        is_key_gate: bool,
        dependents_waiting: usize,
        from_info: Option<(&'static str, usize, &'static str, &'static str, &str)>,
        mission: &MissionSpec,
    ) {
        self.pulse_ms = 1_800;
        self.turn_elapsed_ms = 0;
        self.alert = None;
        self.nexus_ms = 0;
        self.queue.clear();
        self.active_step = None;
        self.pending_completion = None;
        self.wait_ms = 0;
        self.progress
            .reset(self.rng.next_f32() * std::f32::consts::TAU);

        let (peer_handle, ref_artifact) = if let Some((
            unlocked_gate,
            from_slot,
            from_handle,
            from_persona,
            artifact,
        )) = from_info
        {
            self.push_row(TranscriptRow::Blank);
            self.push_row(TranscriptRow::GateUnblocked {
                gate_label: unlocked_gate,
                from_slot,
                from_handle,
                from_persona,
                artifact: artifact.to_string(),
            });
            (from_handle, artifact.to_string())
        } else {
            ("@arch", short_filename(&self.active_file).to_string())
        };

        self.enqueue_bounded_task(mission, peer_handle, &ref_artifact, !is_key_gate);
        self.dag_state = DagNodeState::Active {
            gate_label,
            is_key_gate,
            dependents_waiting,
        };
    }

    /// Marks an `Active` agent as `GateDone` once its bounded task finishes, recording who it unlocked!
    pub fn mark_gate_done(
        &mut self,
        gate_label: &'static str,
        unlocked_count: usize,
        unlocked_desc: String,
    ) {
        self.pulse_ms = 1_600;
        self.phase = AgentPhase::Syncing;
        self.progress.mark_completed_instantly();
        let art = short_filename(&self.active_file).to_string();
        self.push_row(TranscriptRow::GateCompletedBanner {
            gate_label,
            artifact: art.clone(),
            unlocked_desc,
        });
        self.dag_state = DagNodeState::GateDone {
            gate_label,
            artifact: art,
            unlocked_count,
        };
    }

    /// Asymptotic integer percentage (`1..=98%` while working, `99%` during snap, `100%` when done).
    pub fn task_progress_pct(&self) -> u8 {
        match &self.dag_state {
            DagNodeState::GateDone { .. } => 100,
            DagNodeState::Waiting { .. } | DagNodeState::Unlocking { .. } => 0,
            DagNodeState::Active { .. } => self.progress.pct_u8(),
        }
    }

    /// Continuous normalized progress in `0.0 ..= 1.0` driving smooth `1/8`-block bars and Loom wire crawl!
    pub fn progress_value(&self) -> f32 {
        match &self.dag_state {
            DagNodeState::GateDone { .. } => 1.0,
            DagNodeState::Waiting { .. } | DagNodeState::Unlocking { .. } => 0.0,
            DagNodeState::Active { .. } => self.progress.value(),
        }
    }

    #[inline]
    pub fn persona(&self) -> &'static PersonaSpec {
        &ALL_PERSONAS[self.persona_idx % ALL_PERSONAS.len()]
    }

    /// Resolves this worker's active modality: explicit non-code studio personas (`Text`/`Image`/
    /// `Video`/`Audio`) override `role.modality`, allowing any window to be hot-swapped live!
    #[inline]
    pub fn effective_modality(&self) -> AgentModality {
        let p_mod = self.persona().modality;
        if p_mod != AgentModality::Code {
            p_mod
        } else {
            self.role.modality
        }
    }

    pub fn set_persona(&mut self, persona_idx: usize) {
        let prev_mod = self.effective_modality();
        self.persona_idx = persona_idx % ALL_PERSONAS.len();
        self.model_idx = self.rng.gen_below(self.persona().models.len());
        let next_mod = self.effective_modality();
        if next_mod != prev_mod {
            self.seed_modality_preview_on_swap(next_mod);
        }
    }

    pub fn cycle_persona(&mut self) {
        self.cycle_persona_dir(false);
    }

    pub fn cycle_persona_dir(&mut self, reverse: bool) {
        let len = ALL_PERSONAS.len();
        let next = if reverse {
            (self.persona_idx + len - 1) % len
        } else {
            (self.persona_idx + 1) % len
        };
        self.set_persona(next);
    }

    fn seed_modality_preview_on_swap(&mut self, modality: AgentModality) {
        match modality {
            AgentModality::Image => {
                let task = IMAGE_SYNTH_TASKS[self.slot_id % IMAGE_SYNTH_TASKS.len()];
                self.active_file = task.default_path.to_string();
                self.modality_telemetry = ModalityTelemetry::ImageCanvas {
                    width: task.width,
                    height: task.height,
                    steps: task.steps,
                };
                self.push_row(TranscriptRow::Prompt(task.prompt.to_string()));
                for r in 0..5 {
                    self.push_row(TranscriptRow::ImageCanvasRow {
                        palette_id: task.palette_id,
                        row_idx: r,
                        total_rows: 5,
                    });
                }
                self.push_row(TranscriptRow::ModalityExport {
                    modality: AgentModality::Image,
                    uri: self.active_file.clone(),
                    caption: task.caption.to_string(),
                });
            }
            AgentModality::Video => {
                let task = VIDEO_RENDER_TASKS[self.slot_id % VIDEO_RENDER_TASKS.len()];
                self.active_file = task.default_path.to_string();
                self.modality_telemetry = ModalityTelemetry::VideoClip {
                    frames: task.frames,
                    fps: task.fps,
                    secs_tenths: task.secs_tenths,
                };
                for (i, &(note, seed)) in task.shots.iter().enumerate() {
                    self.push_row(TranscriptRow::VideoFilmstripRow {
                        shot_idx: (i + 1) as u8,
                        fps: task.fps,
                        note,
                        seed,
                    });
                }
            }
            AgentModality::Audio => {
                let task = AUDIO_SYNTH_TASKS[self.slot_id % AUDIO_SYNTH_TASKS.len()];
                self.active_file = task.default_path.to_string();
                self.modality_telemetry = ModalityTelemetry::AudioMaster {
                    khz: task.khz,
                    lufs_tenths: task.lufs_tenths,
                    secs_tenths: task.secs_tenths,
                };
                for &(label, seed) in task.stems {
                    self.push_row(TranscriptRow::AudioWaveformRow { label, seed });
                }
            }
            AgentModality::Text => {
                let task = TEXT_SCRIPT_TASKS[self.slot_id % TEXT_SCRIPT_TASKS.len()];
                self.active_file = task.default_path.to_string();
                self.modality_telemetry = ModalityTelemetry::TextDraft {
                    words: task.words,
                    sections: task.sections,
                };
                for &(heading, body) in task.blocks.iter().take(3) {
                    self.push_row(TranscriptRow::ProseSection { heading, body });
                }
            }
            AgentModality::Code => {
                self.modality_telemetry = ModalityTelemetry::CodeDiff {
                    added: self.diff_added,
                    removed: self.diff_removed,
                };
            }
        }
    }

    /// Exposes the currently streaming incomplete bottom transcript row (`(row, revealed_chars)`),
    /// allowing `src/ui/transcript.rs` to render `AgentWorker` without coupling `sim` to `ratatui`.
    #[inline]
    pub fn active_streaming_row(&self) -> Option<(&TranscriptRow, usize)> {
        self.active_step
            .as_ref()
            .map(|(step, rev)| (&step.row, *rev))
    }

    pub fn scroll_by(&mut self, delta_up: isize) {
        if delta_up > 0 {
            let max_up = self.rows.len().saturating_sub(4);
            self.scroll_up = (self.scroll_up + delta_up as usize).min(max_up);
        } else {
            self.scroll_up = self.scroll_up.saturating_sub((-delta_up) as usize);
        }
    }

    /// Advances this agent's simulation state by `dt_ms`.
    ///
    /// **Strict Causal Invariant**:
    /// - If `dag_state` is `Waiting`, `Unlocking`, or `GateDone`, **zero code/task steps advance**!
    /// - Only `Active` agents execute their bounded task queue and emit `Some(CompletedArtifact)`
    ///   at the exact moment their final commit step completes!
    pub fn tick(&mut self, dt_ms: u32) -> (bool, Option<CompletedArtifact>) {
        let mut dirty = false;

        if self.pulse_ms > 0 {
            self.pulse_ms = self.pulse_ms.saturating_sub(dt_ms);
            if self.pulse_ms == 0 {
                dirty = true;
            }
        }
        if self.nexus_ms > 0 {
            self.nexus_ms = self.nexus_ms.saturating_sub(dt_ms);
            dirty = true;
        }

        // Spinners rotate faster for Active/Unlocking agents and breathe gently for Waiting agents
        let spin_period = if self.dag_state.is_active() || self.dag_state.is_unlocking() {
            110
        } else {
            320
        };
        self.spinner_accum_ms += dt_ms;
        if self.spinner_accum_ms >= spin_period {
            self.spinner_accum_ms %= spin_period;
            self.spinner_tick = self.spinner_tick.wrapping_add(1);
            dirty = true;
        }

        // Strict causal gate enforcement: non-Active agents NEVER advance code streaming!
        if !self.dag_state.is_active() {
            return (dirty, None);
        }
        self.turn_elapsed_ms = self.turn_elapsed_ms.saturating_add(dt_ms);

        // Advance continuous asymptotic progress EVERY tick while Active (slow during Thinking,
        // fast during Coding, never reaching 100% until `pending_completion` triggers the ~300ms finish snap!)
        let phase_speed = match self.phase {
            AgentPhase::Thinking => 0.36,
            AgentPhase::Exploring => 0.88,
            AgentPhase::Coding | AgentPhase::Documenting => 1.48,
            AgentPhase::Verifying => 1.12,
            AgentPhase::Syncing => 1.35,
        };
        let step_hint =
            (self.completed_cycle_steps as f32) / (self.total_cycle_steps.max(1) as f32);
        // A failed check runs its recovery script, but the dependency wire
        // cannot advance or deliver the artifact before the rerun passes.
        let snap_finished =
            self.alert.is_none() && self.progress.tick(dt_ms, phase_speed, step_hint);
        dirty = true;

        if self.pending_completion.is_some() {
            if snap_finished || self.progress.is_done() {
                return (true, self.pending_completion.take());
            }
            return (true, None);
        }

        if self.wait_ms > 0 {
            if dt_ms < self.wait_ms {
                self.wait_ms -= dt_ms;
                return (dirty, None);
            }
            let leftover = dt_ms - self.wait_ms;
            self.wait_ms = 0;
            return self.advance_active_stream(leftover, dirty);
        }

        self.advance_active_stream(dt_ms, dirty)
    }

    fn advance_active_stream(
        &mut self,
        dt_ms: u32,
        mut dirty: bool,
    ) -> (bool, Option<CompletedArtifact>) {
        if self.active_step.is_none() {
            if let Some(next) = self.queue.pop_front() {
                self.phase = next.phase;
                if !next.stream_chars {
                    let pause = next.pause_ms;
                    self.bump_telemetry(&next.row);
                    self.push_row(next.row);
                    self.completed_cycle_steps += 1;
                    self.wait_ms = pause;

                    if self.queue.is_empty() {
                        return self.begin_completion_or_fanout_handoff();
                    }
                    return (true, None);
                }
                self.active_step = Some((next, 0));
                dirty = true;
            } else {
                return self.begin_completion_or_fanout_handoff();
            }
        }

        if let Some((step, revealed)) = &mut self.active_step {
            let total_chars = step.row.plain_char_len();
            let rate = step.stream_rate(self.chars_per_sec, self.dag_state.is_key_gate());

            self.char_budget_fp += (dt_ms * rate * 256) / 1000;
            let add_chars = (self.char_budget_fp / 256) as usize;
            self.char_budget_fp %= 256;

            if add_chars > 0 {
                *revealed = (*revealed + add_chars).min(total_chars);
                dirty = true;
            }

            if *revealed >= total_chars {
                let (finished, _) = self.active_step.take().expect("checked Some");
                self.wait_ms = finished.pause_ms;
                self.bump_telemetry(&finished.row);
                self.push_row(finished.row);
                self.completed_cycle_steps += 1;
                dirty = true;

                if self.queue.is_empty() {
                    return self.begin_completion_or_fanout_handoff();
                }
            }
        }

        (dirty, None)
    }

    /// When an active agent finishes its final queued step:
    /// - If it is a Key Gatekeeper with downstream agents waiting, immediately hand off at its
    ///   current wire reach (`< WIRE_CEILING`) so the outgoing fan-out wires seamlessly sprint
    ///   across the remaining `[reach .. 1.0]` stretch into the downstream ports!
    /// - Otherwise (co-worker or final-wave agent), sprint its own wire `[reach .. 1.0]` via `begin_finish_snap()`.
    fn begin_completion_or_fanout_handoff(&mut self) -> (bool, Option<CompletedArtifact>) {
        let summary = self.finish_cycle_summary();
        let has_waiting_fanout = matches!(
            self.dag_state,
            DagNodeState::Active {
                is_key_gate: true,
                dependents_waiting,
                ..
            } if dependents_waiting > 0
        );
        if has_waiting_fanout {
            (true, Some(summary))
        } else {
            self.pending_completion = Some(summary);
            self.progress.begin_finish_snap();
            (true, None)
        }
    }

    fn bump_telemetry(&mut self, row: &TranscriptRow) {
        self.tokens_k += 0.05;
        if self.tokens_k > 240.0 {
            self.tokens_k = 28.4;
            self.context_pct = 16;
        } else if self.rng.ratio(1, 6) {
            self.context_pct = (self.context_pct + 1).min(94);
        }

        if matches!(row, TranscriptRow::Commit { .. }) {
            self.plan_step = (self.plan_step % 4) + 1;
        }
        if let TranscriptRow::ShellOut {
            text, is_err: true, ..
        } = row
        {
            self.alert = Some(TaskAlert::Failed(text));
            self.nexus_ms = NEXUS_FLARE_MS;
            self.nexus_seq = self.nexus_seq.wrapping_add(1);
            self.last_nexus = text;
        } else if self.alert.is_some() {
            match row {
                TranscriptRow::ThinkingTrace(_) => {
                    self.alert = Some(TaskAlert::Retrying(self.recovery));
                    self.nexus_ms = 0;
                }
                TranscriptRow::ShellOut { is_ok: true, .. } => {
                    self.alert = None;
                    self.nexus_ms = 0;
                }
                _ => {}
            }
        }
    }

    pub(super) fn note_partner_task(&mut self, detail: String) {
        self.push_row(TranscriptRow::ThinkingTrace(detail));
    }

    pub(super) fn note_partner_merge(&mut self, repo: &str, file: &str, version: u32) {
        self.push_row(TranscriptRow::ThinkingTrace(format!(
            "Merged {file} v{version} from {repo}."
        )));
    }

    fn push_row(&mut self, row: TranscriptRow) {
        // Preloaded and streamed rows both enter here. Keep the board's live
        // totals aligned with the report, including when older edits expire.
        if self.rows.len() >= MAX_SCROLLBACK_ROWS
            && let Some(TranscriptRow::Tool { added, removed, .. }) = self.rows.pop_front()
        {
            self.diff_added = self.diff_added.saturating_sub(added);
            self.diff_removed = self.diff_removed.saturating_sub(removed);
        }
        if let TranscriptRow::Tool { added, removed, .. } = &row {
            self.diff_added = self.diff_added.saturating_add(*added);
            self.diff_removed = self.diff_removed.saturating_add(*removed);
        }
        if let ModalityTelemetry::CodeDiff { added, removed } = &mut self.modality_telemetry {
            *added = self.diff_added;
            *removed = self.diff_removed;
        }
        self.rows.push_back(row);
    }

    fn finish_cycle_summary(&mut self) -> CompletedArtifact {
        let added = self.rng.range_inclusive(10, 46) as u32;
        let removed = self.rng.range_inclusive(2, 14) as u32;
        let tests = self.rng.range_inclusive(6, 28) as u32;
        let summary = match self.effective_modality() {
            AgentModality::Code if self.role.prefers_docs => format!(
                "locked {} spec (+{added} lines)",
                short_filename(&self.active_file)
            ),
            AgentModality::Code => format!(
                "verified {} (+{added} -{removed})",
                short_filename(&self.active_file)
            ),
            other => format!(
                "{} {} ({})",
                other.icon(),
                short_filename(&self.active_file),
                self.modality_telemetry.compact_badge()
            ),
        };
        CompletedArtifact {
            artifact: self.active_file.clone(),
            added,
            removed,
            summary,
            verified_tests: tests,
        }
    }

    /// Short workspace-inspection transcript shown in agents that are currently paused waiting on an upstream gate.
    fn enqueue_waiting_prep(&mut self, mission: &MissionSpec) {
        let modality = self.effective_modality();
        if modality != AgentModality::Code {
            self.active_file = pick_relevant_file(self.role, mission, &mut self.rng);
            self.update_telemetry_for_modality(modality);
            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Exploring,
                row: TranscriptRow::Tool {
                    kind: ToolKind::Read,
                    target: self.active_file.clone(),
                    added: 0,
                    removed: 0,
                },
                pause_ms: 0,
                stream_chars: false,
            });
            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Thinking,
                row: TranscriptRow::ThinkingTrace(format!(
                    "[{}] Pipeline staged for {}; awaiting upstream {} contract.",
                    modality.badge(),
                    short_filename(&self.active_file),
                    modality.icon()
                )),
                pause_ms: 0,
                stream_chars: false,
            });
            return;
        }

        let snippet = pick_snippet(self.role, mission, &mut self.rng);
        self.active_file = pick_file_for_snippet(&snippet, mission);
        self.modality_telemetry = ModalityTelemetry::CodeDiff {
            added: self.diff_added,
            removed: self.diff_removed,
        };

        let (question, note) = if mission.project().is_some() {
            (self.task.title, "Waiting for the input revision.")
        } else {
            crate::content::thoughts::inspection(snippet.lang)
        };
        // Only report the lines we actually show in this short read.
        let excerpt = snippet
            .lines
            .iter()
            .filter(|l| !l.starts_with("@@") && (snippet.removed == 0 || !l.starts_with('+')))
            .take(4);
        let last_line = snippet.start_line + excerpt.clone().count().saturating_sub(1) as u32;
        self.queue.push_back(QueuedStep {
            phase: AgentPhase::Exploring,
            row: TranscriptRow::Prompt(question.to_owned()),
            pause_ms: 0,
            stream_chars: false,
        });
        self.queue.push_back(QueuedStep {
            phase: AgentPhase::Exploring,
            row: TranscriptRow::Tool {
                kind: ToolKind::Read,
                target: format!("{}:{}..{last_line}", self.active_file, snippet.start_line),
                added: 0,
                removed: 0,
            },
            pause_ms: 0,
            stream_chars: false,
        });
        // A read shows file contents, without patch headers or diff signs.
        for (i, &raw) in excerpt.enumerate() {
            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Exploring,
                row: TranscriptRow::StaticCode {
                    lang: snippet.lang,
                    line_no: Some(snippet.start_line + i as u32),
                    raw: raw.strip_prefix(['+', '-', ' ']).unwrap_or(raw),
                },
                pause_ms: 0,
                stream_chars: false,
            });
        }
        self.queue.push_back(QueuedStep {
            phase: AgentPhase::Thinking,
            row: TranscriptRow::ThinkingTrace(note.to_owned()),
            pause_ms: 0,
            stream_chars: false,
        });
    }

    /// Enqueues a single bounded, self-contained task cycle explicitly consuming `upstream_artifact` from `upstream_peer`.
    fn enqueue_bounded_task(
        &mut self,
        mission: &MissionSpec,
        upstream_peer: &'static str,
        upstream_artifact: &str,
        allow_random_failure: bool,
    ) {
        let modality = self.effective_modality();
        if modality != AgentModality::Code {
            self.enqueue_multimodal_task(modality, mission, upstream_peer, upstream_artifact);
            self.total_cycle_steps = self.queue.len().max(1);
            self.completed_cycle_steps = 0;
            return;
        }
        self.modality_telemetry = ModalityTelemetry::CodeDiff {
            added: self.diff_added,
            removed: self.diff_removed,
        };
        let project = mission.project();
        let notes = if project.is_some() {
            crate::content::atlas::NOTES
        } else {
            THINKING_TEMPLATES
        };
        let do_doc = self.role.prefers_docs;

        if do_doc {
            let lines = if let Some(p) = project {
                let doc = p.patch(self.role);
                self.active_file = doc.default_path.to_owned();
                doc.lines
            } else {
                let doc = self.rng.choose(ENGINEERING_DOCS);
                self.active_file = mission
                    .artifacts
                    .iter()
                    .find(|a| a.ends_with(".md"))
                    .cloned()
                    .unwrap_or_else(|| doc.default_path.to_owned());
                doc.lines
            };

            let prompt_tpl = *self.rng.choose(TASK_PROMPTS);
            let prompt = interpolate(
                prompt_tpl,
                &self.active_file,
                upstream_peer,
                upstream_artifact,
            )
            .replace("{task}", self.task.title);

            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Exploring,
                row: TranscriptRow::Prompt(prompt),
                pause_ms: 160,
                stream_chars: true,
            });
            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Thinking,
                row: TranscriptRow::ThinkingHeader {
                    verb_idx: self.rng.gen_below(8),
                    secs_tenths: self.rng.range_inclusive(12, 38) as u16,
                },
                pause_ms: 120,
                stream_chars: false,
            });

            let base_t = self.rng.gen_below(notes.len());
            for step_i in 0..2 {
                let tpl = notes[(base_t + step_i * 3 + 1) % notes.len()];
                let t = interpolate(tpl, &self.active_file, upstream_peer, upstream_artifact);
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Thinking,
                    row: TranscriptRow::ThinkingTrace(t),
                    pause_ms: 110,
                    stream_chars: true,
                });
            }

            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Documenting,
                row: TranscriptRow::Tool {
                    kind: ToolKind::Write,
                    target: self.active_file.clone(),
                    added: lines.len() as u32,
                    removed: 0,
                },
                pause_ms: 110,
                stream_chars: false,
            });

            for &line in lines {
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Documenting,
                    row: TranscriptRow::StaticCode {
                        lang: CodeLang::Markdown,
                        line_no: None,
                        raw: line,
                    },
                    pause_ms: if line.is_empty() { 25 } else { 65 },
                    stream_chars: !line.is_empty(),
                });
            }

            let hash = format!("{:07x}", self.rng.next_u64() & 0x0FFF_FFFF);
            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Syncing,
                row: TranscriptRow::Commit {
                    hash,
                    summary: format!(
                        "docs({}): lock {} contract",
                        self.role.handle.trim_start_matches('@'),
                        short_filename(&self.active_file)
                    ),
                },
                pause_ms: 180,
                stream_chars: true,
            });
        } else {
            let snippet = pick_snippet(self.role, mission, &mut self.rng);
            self.active_file = pick_file_for_snippet(&snippet, mission);

            let prompt_tpl = *self.rng.choose(TASK_PROMPTS);
            let prompt = interpolate(
                prompt_tpl,
                &self.active_file,
                upstream_peer,
                upstream_artifact,
            )
            .replace("{task}", self.task.title);

            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Exploring,
                row: TranscriptRow::Prompt(prompt),
                pause_ms: 150,
                stream_chars: true,
            });

            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Exploring,
                row: TranscriptRow::Tool {
                    kind: ToolKind::Read,
                    target: format!(
                        "{}:{}..{}",
                        self.active_file,
                        snippet.start_line,
                        snippet.start_line + 28
                    ),
                    added: 0,
                    removed: 0,
                },
                pause_ms: 120,
                stream_chars: false,
            });

            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Thinking,
                row: TranscriptRow::ThinkingHeader {
                    verb_idx: self.rng.gen_below(8),
                    secs_tenths: self.rng.range_inclusive(14, 48) as u16,
                },
                pause_ms: 110,
                stream_chars: false,
            });

            let base_t = self.rng.gen_below(notes.len());
            for step_i in 0..2 {
                let tpl = notes[(base_t + step_i * 3 + 1) % notes.len()];
                let t = interpolate(tpl, &self.active_file, upstream_peer, upstream_artifact);
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Thinking,
                    row: TranscriptRow::ThinkingTrace(t),
                    pause_ms: 95,
                    stream_chars: true,
                });
            }

            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Coding,
                row: TranscriptRow::Tool {
                    kind: ToolKind::Edit,
                    target: self.active_file.clone(),
                    added: snippet.added,
                    removed: snippet.removed,
                },
                pause_ms: 100,
                stream_chars: false,
            });

            let mut old_line = snippet.start_line;
            let mut cur_line = snippet.start_line;
            for &raw in snippet.lines {
                let number = if raw.starts_with("@@") {
                    None
                } else {
                    let n = if raw.starts_with('-') {
                        old_line
                    } else {
                        cur_line
                    };
                    if !raw.starts_with('+') {
                        old_line += 1;
                    }
                    if !raw.starts_with('-') {
                        cur_line += 1;
                    }
                    Some(n)
                };
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Coding,
                    row: TranscriptRow::StaticCode {
                        lang: snippet.lang,
                        line_no: number,
                        raw,
                    },
                    pause_ms: 55,
                    stream_chars: true,
                });
            }

            if allow_random_failure
                && project.is_none()
                && self.rng.ratio(1, 5)
                && let Some(&(diag, aha, patch)) = match snippet.lang {
                    CodeLang::Rust => SELF_HEAL_EVENTS.first(),
                    CodeLang::Go => SELF_HEAL_EVENTS.get(1),
                    CodeLang::TypeScript => SELF_HEAL_EVENTS.get(2),
                    _ => None,
                }
            {
                self.recovery = aha;
                let (cmd, _) = verification_command(snippet.lang, &self.active_file);
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Verifying,
                    row: TranscriptRow::Tool {
                        kind: ToolKind::Bash,
                        target: cmd.to_string(),
                        added: 0,
                        removed: 0,
                    },
                    pause_ms: 140,
                    stream_chars: false,
                });
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Verifying,
                    row: TranscriptRow::ShellOut {
                        text: diag,
                        is_ok: false,
                        is_err: true,
                    },
                    pause_ms: 1_800,
                    stream_chars: false,
                });
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Thinking,
                    row: TranscriptRow::ThinkingTrace(aha.to_string()),
                    pause_ms: 120,
                    stream_chars: true,
                });
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Coding,
                    row: TranscriptRow::StaticCode {
                        lang: snippet.lang,
                        line_no: Some(cur_line),
                        raw: patch,
                    },
                    pause_ms: 110,
                    stream_chars: true,
                });
            }

            let (cmd, outs) = if let Some(p) = project {
                p.verify(self.role)
            } else {
                verification_command(snippet.lang, &self.active_file)
            };
            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Verifying,
                row: TranscriptRow::Tool {
                    kind: ToolKind::Bash,
                    target: cmd.to_string(),
                    added: 0,
                    removed: 0,
                },
                pause_ms: 150,
                stream_chars: false,
            });
            for (idx, &out_line) in outs.iter().enumerate() {
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Verifying,
                    row: TranscriptRow::ShellOut {
                        text: out_line,
                        is_ok: idx + 1 == outs.len(),
                        is_err: false,
                    },
                    pause_ms: 65,
                    stream_chars: false,
                });
            }

            let hash = format!("{:07x}", self.rng.next_u64() & 0x0FFF_FFFF);
            self.queue.push_back(QueuedStep {
                phase: AgentPhase::Syncing,
                row: TranscriptRow::Commit {
                    hash,
                    summary: format!(
                        "feat({}): ship {} (+{} -{})",
                        self.role.handle.trim_start_matches('@'),
                        short_filename(&self.active_file),
                        snippet.added,
                        snippet.removed
                    ),
                },
                pause_ms: 180,
                stream_chars: true,
            });
        }

        self.total_cycle_steps = self.queue.len().max(1);
        self.completed_cycle_steps = 0;
    }

    /// Insert the check after prewarming, ahead of the normal test suite or
    /// export. Neither the commit nor a handoff can bypass these queue entries.
    pub(super) fn schedule_check(&mut self, check: CheckScenario) {
        self.recovery = check.recovery;
        let at = self
            .queue
            .iter()
            .position(|step| matches!(step.phase, AgentPhase::Verifying | AgentPhase::Syncing))
            .unwrap_or(self.queue.len());
        let command = || TranscriptRow::Tool {
            kind: ToolKind::Bash,
            target: check.command.to_owned(),
            added: 0,
            removed: 0,
        };
        let steps = [
            (command(), 150),
            (
                TranscriptRow::ShellOut {
                    text: check.problem,
                    is_err: true,
                    is_ok: false,
                },
                2_600,
            ),
            (TranscriptRow::ThinkingTrace(check.recovery.to_owned()), 850),
            (command(), 1_200),
            (
                TranscriptRow::ShellOut {
                    text: "PASS  Check passed on retry",
                    is_ok: true,
                    is_err: false,
                },
                350,
            ),
        ];
        self.total_cycle_steps += steps.len();
        for (i, (row, pause_ms)) in steps.into_iter().enumerate() {
            self.queue.insert(
                at + i,
                QueuedStep {
                    phase: AgentPhase::Verifying,
                    row,
                    pause_ms,
                    stream_chars: false,
                },
            );
        }
    }

    pub fn chrome_telemetry<'a>(&'a self, mission: &'a MissionSpec) -> AgentChromeTelemetry<'a> {
        let (gate, transfer) = match &self.dag_state {
            DagNodeState::Waiting {
                gate_label,
                blocker_handle,
                expected_artifact,
                blocker_pct,
                ..
            } => (
                *gate_label,
                Transfer::Queued {
                    owner: blocker_handle,
                    file: expected_artifact,
                    progress: *blocker_pct,
                },
            ),
            DagNodeState::Unlocking {
                gate_label,
                from_handle,
                artifact,
                ..
            } => (
                *gate_label,
                Transfer::Incoming {
                    owner: from_handle,
                    file: artifact,
                },
            ),
            DagNodeState::Active {
                gate_label,
                dependents_waiting,
                ..
            } => (
                *gate_label,
                Transfer::Running {
                    waiting: *dependents_waiting,
                },
            ),
            DagNodeState::GateDone {
                gate_label,
                unlocked_count,
                ..
            } => (
                *gate_label,
                Transfer::Sent {
                    recipients: *unlocked_count,
                },
            ),
        };
        AgentChromeTelemetry {
            repo_name: &mission.repo_name,
            branch: &mission.branch,
            active_file: &self.active_file,
            role_tag: self.role.handle,
            phase_label: self.phase.badge(),
            gate,
            transfer,
            recent: self.recent_events(),
            progress: self.task_progress_pct(),
            elapsed_secs: self.turn_elapsed_ms / 1000,
            session_code: &self.session_code,
        }
    }

    /// Count only events that have actually appeared. A pending command has
    /// no outcome until we receive its own output, even after an earlier pass.
    fn recent_events(&self) -> RecentEvents<'_> {
        let mut events = RecentEvents::default();
        let visible = self.rows.len().saturating_sub(self.scroll_up);
        for (i, row) in self.rows.iter().take(visible).enumerate() {
            let level = match row {
                TranscriptRow::Tool {
                    kind: ToolKind::Bash,
                    target,
                    ..
                } => {
                    events.commands += 1;
                    events.latest_command = Some(target);
                    events.latest_result = None;
                    5
                }
                TranscriptRow::Tool {
                    kind: ToolKind::Read | ToolKind::Search,
                    ..
                } => {
                    events.reads += 1;
                    2
                }
                TranscriptRow::Tool { added, removed, .. } => {
                    events.edits += 1;
                    events.added = events.added.saturating_add(*added);
                    events.removed = events.removed.saturating_add(*removed);
                    4
                }
                TranscriptRow::ShellOut { is_ok, is_err, .. } => {
                    if events.latest_command.is_some() && (*is_ok || *is_err) {
                        events.latest_result = Some(!*is_err);
                    }
                    if *is_err { 8 } else { 6 }
                }
                TranscriptRow::StaticCode { .. } => 3,
                TranscriptRow::Commit { .. } | TranscriptRow::GateCompletedBanner { .. } => 7,
                _ => 1,
            };
            if let Some(x) = events.levels.len().checked_sub(visible - i) {
                events.levels[x] = level;
            }
        }
        events
    }
}

impl TranscriptRow {
    fn plain_char_len(&self) -> usize {
        match self {
            Self::Blank => 0,
            Self::Prompt(s) | Self::ThinkingTrace(s) => s.chars().count(),
            Self::GateUnblocked { artifact, .. } => artifact.chars().count() + 28,
            Self::GateCompletedBanner {
                artifact,
                unlocked_desc,
                ..
            } => artifact.chars().count() + unlocked_desc.chars().count() + 18,
            Self::ThinkingHeader { .. } => 18,
            Self::Tool { target, .. } => target.chars().count() + 12,
            Self::StaticCode { raw, .. } => raw.chars().count(),
            Self::ShellOut { text, .. } => text.chars().count(),
            Self::Commit { summary, .. } => summary.chars().count() + 10,
            Self::ProseSection { body, .. } => body.chars().count(),
            Self::ImageCanvasRow { .. } => 32,
            Self::VideoFilmstripRow { note, .. } => note.chars().count() + 18,
            Self::AudioWaveformRow { label, .. } => label.chars().count() + 22,
            Self::ModalityExport { caption, .. } => caption.chars().count() + 16,
        }
    }
}

impl AgentWorker {
    fn update_telemetry_for_modality(&mut self, modality: AgentModality) {
        self.modality_telemetry = match modality {
            AgentModality::Code => ModalityTelemetry::CodeDiff {
                added: self.diff_added,
                removed: self.diff_removed,
            },
            AgentModality::Text => {
                let t = TEXT_SCRIPT_TASKS[self.slot_id % TEXT_SCRIPT_TASKS.len()];
                ModalityTelemetry::TextDraft {
                    words: t.words,
                    sections: t.sections,
                }
            }
            AgentModality::Image => {
                let t = IMAGE_SYNTH_TASKS[self.slot_id % IMAGE_SYNTH_TASKS.len()];
                ModalityTelemetry::ImageCanvas {
                    width: t.width,
                    height: t.height,
                    steps: t.steps,
                }
            }
            AgentModality::Video => {
                let t = VIDEO_RENDER_TASKS[self.slot_id % VIDEO_RENDER_TASKS.len()];
                ModalityTelemetry::VideoClip {
                    frames: t.frames,
                    fps: t.fps,
                    secs_tenths: t.secs_tenths,
                }
            }
            AgentModality::Audio => {
                let t = AUDIO_SYNTH_TASKS[self.slot_id % AUDIO_SYNTH_TASKS.len()];
                ModalityTelemetry::AudioMaster {
                    khz: t.khz,
                    lufs_tenths: t.lufs_tenths,
                    secs_tenths: t.secs_tenths,
                }
            }
        };
    }

    fn enqueue_multimodal_task(
        &mut self,
        modality: AgentModality,
        mission: &MissionSpec,
        upstream_peer: &'static str,
        upstream_artifact: &str,
    ) {
        match modality {
            AgentModality::Text => {
                let task = *self.rng.choose(TEXT_SCRIPT_TASKS);
                self.active_file = pick_matching_mission_artifact(
                    mission,
                    &[".fountain", ".md", ".txt"],
                    task.default_path,
                );
                self.modality_telemetry = ModalityTelemetry::TextDraft {
                    words: task.words,
                    sections: task.sections,
                };
                let prompt = interpolate(
                    task.prompt,
                    &self.active_file,
                    upstream_peer,
                    upstream_artifact,
                );
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Exploring,
                    row: TranscriptRow::Prompt(prompt),
                    pause_ms: 140,
                    stream_chars: true,
                });
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Thinking,
                    row: TranscriptRow::ThinkingHeader {
                        verb_idx: self.rng.gen_below(4),
                        secs_tenths: self.rng.range_inclusive(12, 32) as u16,
                    },
                    pause_ms: 100,
                    stream_chars: false,
                });
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Documenting,
                    row: TranscriptRow::Tool {
                        kind: ToolKind::Write,
                        target: self.active_file.clone(),
                        added: task.words / 18,
                        removed: 0,
                    },
                    pause_ms: 95,
                    stream_chars: false,
                });
                for &(heading, body) in task.blocks {
                    self.queue.push_back(QueuedStep {
                        phase: AgentPhase::Documenting,
                        row: TranscriptRow::ProseSection { heading, body },
                        pause_ms: 85,
                        stream_chars: true,
                    });
                }
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Syncing,
                    row: TranscriptRow::ModalityExport {
                        modality: AgentModality::Text,
                        uri: self.active_file.clone(),
                        caption: format!(
                            "Locked {} words across {} narrative beats",
                            task.words, task.sections
                        ),
                    },
                    pause_ms: 160,
                    stream_chars: true,
                });
            }
            AgentModality::Image => {
                let task = *self.rng.choose(IMAGE_SYNTH_TASKS);
                self.active_file = pick_matching_mission_artifact(
                    mission,
                    &[".png", ".webp", ".jpg"],
                    task.default_path,
                );
                self.modality_telemetry = ModalityTelemetry::ImageCanvas {
                    width: task.width,
                    height: task.height,
                    steps: task.steps,
                };
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Exploring,
                    row: TranscriptRow::Prompt(format!(
                        "{} (ref: {} ← {})",
                        task.prompt,
                        short_filename(upstream_artifact),
                        upstream_peer
                    )),
                    pause_ms: 130,
                    stream_chars: true,
                });
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Thinking,
                    row: TranscriptRow::ThinkingTrace(format!(
                        "sampler={} · res={}×{} · steps={} · neg=\"{}\"",
                        task.sampler, task.width, task.height, task.steps, task.negative_prompt
                    )),
                    pause_ms: 95,
                    stream_chars: false,
                });
                let total_rows = 6u8;
                for r in 0..total_rows {
                    self.queue.push_back(QueuedStep {
                        phase: AgentPhase::Coding,
                        row: TranscriptRow::ImageCanvasRow {
                            palette_id: task.palette_id,
                            row_idx: r,
                            total_rows,
                        },
                        pause_ms: 90,
                        stream_chars: false,
                    });
                }
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Syncing,
                    row: TranscriptRow::ModalityExport {
                        modality: AgentModality::Image,
                        uri: self.active_file.clone(),
                        caption: task.caption.to_string(),
                    },
                    pause_ms: 165,
                    stream_chars: true,
                });
            }
            AgentModality::Video => {
                let task = *self.rng.choose(VIDEO_RENDER_TASKS);
                self.active_file = pick_matching_mission_artifact(
                    mission,
                    &[".mp4", ".mov", ".webm"],
                    task.default_path,
                );
                self.modality_telemetry = ModalityTelemetry::VideoClip {
                    frames: task.frames,
                    fps: task.fps,
                    secs_tenths: task.secs_tenths,
                };
                let prompt = format!(
                    "Render {} frames @ {}fps{}",
                    task.frames,
                    task.fps,
                    interpolate(
                        task.prompt,
                        &self.active_file,
                        upstream_peer,
                        upstream_artifact
                    )
                );
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Exploring,
                    row: TranscriptRow::Prompt(prompt),
                    pause_ms: 135,
                    stream_chars: true,
                });
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Thinking,
                    row: TranscriptRow::ThinkingHeader {
                        verb_idx: self.rng.gen_below(3),
                        secs_tenths: self.rng.range_inclusive(18, 44) as u16,
                    },
                    pause_ms: 100,
                    stream_chars: false,
                });
                for (idx, &(note, seed)) in task.shots.iter().enumerate() {
                    self.queue.push_back(QueuedStep {
                        phase: AgentPhase::Coding,
                        row: TranscriptRow::VideoFilmstripRow {
                            shot_idx: (idx + 1) as u8,
                            fps: task.fps,
                            note,
                            seed,
                        },
                        pause_ms: 120,
                        stream_chars: false,
                    });
                }
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Verifying,
                    row: TranscriptRow::ModalityExport {
                        modality: AgentModality::Video,
                        uri: self.active_file.clone(),
                        caption: format!(
                            "Encoded {}f ({:.1}s @ {}fps) · optical-flow seamless ✓",
                            task.frames,
                            f32::from(task.secs_tenths) / 10.0,
                            task.fps
                        ),
                    },
                    pause_ms: 170,
                    stream_chars: true,
                });
            }
            AgentModality::Audio => {
                let task = *self.rng.choose(AUDIO_SYNTH_TASKS);
                self.active_file = pick_matching_mission_artifact(
                    mission,
                    &[".wav", ".flac", ".ogg"],
                    task.default_path,
                );
                self.modality_telemetry = ModalityTelemetry::AudioMaster {
                    khz: task.khz,
                    lufs_tenths: task.lufs_tenths,
                    secs_tenths: task.secs_tenths,
                };
                let prompt = interpolate(
                    task.prompt,
                    &self.active_file,
                    upstream_peer,
                    upstream_artifact,
                );
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Exploring,
                    row: TranscriptRow::Prompt(prompt),
                    pause_ms: 135,
                    stream_chars: true,
                });
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Thinking,
                    row: TranscriptRow::ThinkingHeader {
                        verb_idx: self.rng.gen_below(3),
                        secs_tenths: self.rng.range_inclusive(14, 34) as u16,
                    },
                    pause_ms: 95,
                    stream_chars: false,
                });
                for &(label, seed) in task.stems {
                    self.queue.push_back(QueuedStep {
                        phase: AgentPhase::Coding,
                        row: TranscriptRow::AudioWaveformRow { label, seed },
                        pause_ms: 115,
                        stream_chars: false,
                    });
                }
                self.queue.push_back(QueuedStep {
                    phase: AgentPhase::Verifying,
                    row: TranscriptRow::ModalityExport {
                        modality: AgentModality::Audio,
                        uri: self.active_file.clone(),
                        caption: format!(
                            "Mastered {}kHz stereo ({:.1}s · {:.1} LUFS broadcast pass ✓)",
                            task.khz,
                            f32::from(task.secs_tenths) / 10.0,
                            f32::from(task.lufs_tenths) / 10.0
                        ),
                    },
                    pause_ms: 165,
                    stream_chars: true,
                });
            }
            AgentModality::Code => {}
        }
    }
}

fn pick_matching_mission_artifact(
    mission: &MissionSpec,
    exts: &[&str],
    fallback: &'static str,
) -> String {
    for art in &mission.artifacts {
        if exts.iter().any(|ext| art.ends_with(ext)) {
            return art.clone();
        }
    }
    fallback.to_string()
}

fn interpolate(tpl: &str, file: &str, peer: &str, artifact: &str) -> String {
    tpl.replace("{file}", short_filename(file))
        .replace("{peer}", peer)
        .replace("{artifact}", short_filename(artifact))
}

fn pick_snippet(
    role: RoleSpec,
    mission: &MissionSpec,
    rng: &mut FastRng,
) -> crate::content::CodeSnippet {
    if let Some(p) = mission.project() {
        return p.patch(role);
    }
    let preferred = role.primary_lang;
    // Prefer the actual repository example. Falling back to a different
    // language can turn a storage repair into an unrelated GPU patch.
    let mut exact = CODE_SNIPPETS.iter().filter(|s| s.lang == preferred);
    if let Some(found) = exact
        .clone()
        .find(|s| mission.artifacts.iter().any(|a| a == s.default_path))
    {
        return *found;
    }
    let count = exact.clone().count();
    if count == 0 {
        return *rng.choose(CODE_SNIPPETS);
    }
    *exact
        .nth(rng.gen_below(count))
        .expect("selected an existing snippet")
}

fn pick_relevant_file(role: RoleSpec, mission: &MissionSpec, rng: &mut FastRng) -> String {
    if let Some(p) = mission.project() {
        return p.patch(role).default_path.to_owned();
    }
    let ext = role.primary_lang.badge();
    for art in &mission.artifacts {
        if art.ends_with(ext) {
            return art.clone();
        }
    }
    if !mission.artifacts.is_empty() {
        rng.choose(&mission.artifacts).clone()
    } else {
        "src/lib.rs".to_string()
    }
}

fn pick_file_for_snippet(snippet: &crate::content::CodeSnippet, mission: &MissionSpec) -> String {
    if mission
        .artifacts
        .iter()
        .any(|art| art == snippet.default_path)
    {
        return snippet.default_path.to_owned();
    }
    mission
        .artifacts
        .iter()
        .find(|art| {
            let ext = art.rsplit('.').next().unwrap_or_default();
            ext == snippet.lang.badge()
                || matches!(
                    (snippet.lang, ext),
                    (CodeLang::TypeScript, "tsx") | (CodeLang::Cpp, "cu" | "cc")
                )
        })
        .cloned()
        .unwrap_or_else(|| snippet.default_path.to_owned())
}
