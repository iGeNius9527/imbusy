//! Decoupled Multi-Agent Collaboration Snapshot & Pluggable UI View Architecture.
//!
//! `imbusy` separates **what** the simulated startup team is doing (`src/sim/` + `src/agents/`)
//! from **how** their multi-agent collaboration is visualized (`src/ui/views/*`):
//!
//! ```text
//!   [12 task reports] + [SprintDag & SynergyBus Simulation]
//!                                │
//!                                ▼
//!                     CollabSnapshot::capture(&sim)
//!                (UI-agnostic nodes, edges, lanes, transfers)
//!                                │
//!         ┌──────────────────────┼──────────────────────┐
//!         ▼                      ▼                      ▼
//!   BookSpineView         ObservatoryView        KanbanFlowView   ... (custom views!)
//!  (Temporal Loom)     (Topological Vector DAG)  (4-Lane Sprint Board)
//! ```
//!
//! To experiment with a brand-new multi-agent collaboration UI (e.g., sequence swimlanes,
//! pixel office floorplan, git commit rail, or war-room incident matrix), simply implement
//! [`view::CollabView`] against [`CollabSnapshot`] without touching `sim/` or `agents/`.

pub mod atlas;
pub mod board;
pub mod inbox;
pub mod task;
pub mod view;
pub mod work;
pub mod workflow;
pub mod world;

use ratatui::style::Color;

use crate::{
    content::{AgentModality, MissionSpec, ModalityTelemetry, PipelineStage, TaskName},
    sim::{
        AgentPhase, ConvergenceBundle, DagNodeState, GateHudSummary, GateTriggerRecord,
        InFlightPacket, Simulation, StoryBeat, TaskAlert,
        worker::{NEXUS_FLARE_MS, short_filename},
    },
};

pub use task::{TaskPriority, TaskTicket, project_task_tickets};
pub use view::{CollabPerspective, CollabStageLayout, CollabView, DisplayMode};
pub use workflow::{WorkflowPortNode, WorkflowStageColumn, project_workflow_columns};

/// High-level workflow lane enabling Kanban boards, swimlanes, and state-machine UIs
/// without forcing each UI to inspect low-level simulation states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlowLane {
    /// Blocked on an upstream Key-Gate deliverable (`◷ QUEUED / BLOCKED`).
    Blocked,
    /// Actively thinking, exploring, coding, or documenting (`★ / ● IN PROGRESS`).
    InProgress,
    /// Running final test verification, post-completion wire sprint, or receiving handoff (`↯ VERIFY & HANDOFF`).
    VerifyingHandoff,
    /// Deliverable verified & locked in the current sprint wave (`✓ LOCKED / MERGED`).
    MergedDone,
}

impl FlowLane {
    pub const ALL: [Self; 4] = [
        Self::Blocked,
        Self::InProgress,
        Self::VerifyingHandoff,
        Self::MergedDone,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Blocked => "◷ BLOCKED / QUEUED",
            Self::InProgress => "★ IN PROGRESS",
            Self::VerifyingHandoff => "↯ VERIFY & HANDOFF",
            Self::MergedDone => "✓ LOCKED / READY",
        }
    }
}

/// UI-agnostic execution lifecycle of one collaborating coding agent.
#[derive(Debug, Clone)]
pub enum NodeLifecycle<'a> {
    /// Waiting for an upstream key-node teammate to finish its deliverable.
    Blocked {
        on_gate: &'static str,
        blocker_idx: usize,
        blocker_slot: usize,
        blocker_handle: &'static str,
        expected_artifact: &'a str,
        /// Live progressive reach (`0.0 .. < 0.85`) of the upstream blocker's task.
        upstream_reach: f32,
    },
    /// Receiving an unlocked upstream artifact during the post-completion handoff burst.
    Receiving {
        from_gate: &'static str,
        from_idx: usize,
        from_slot: usize,
        from_handle: &'static str,
        artifact: &'a str,
        transfer_reach: f32,
    },
    /// Actively executing its bounded engineering task.
    Working {
        is_key_gate: bool,
        downstream_blocked: usize,
        /// Monotonic variable-speed asymptotic progression (`0.0 .. < 0.85` while working, `-> 1.0` on finish snap).
        reach: f32,
        is_finishing_sprint: bool,
    },
    /// Completed and locked its deliverable in this sprint wave.
    Completed {
        artifact: &'a str,
        unlocked_count: usize,
    },
}

/// Normalized snapshot of a single agent's collaboration metadata, modality & live status.
#[derive(Debug, Clone)]
pub struct CollabNode<'a> {
    pub index: usize,
    pub task: TaskName,
    pub alert: Option<TaskAlert>,
    pub slot_id: usize,
    /// Sprint ticket identifier (e.g. `"NEB-1901"`, `"LUM-1903"`).
    pub ticket_key: String,
    pub handle: &'static str,
    pub role_title: &'static str,
    pub stage: PipelineStage,
    pub gate_label: &'static str,
    pub topological_depth: usize,
    /// Logical/causal hop distance from this node's wave to Sacred Mainline convergence (`1..=5`).
    pub logical_distance_to_main: usize,
    pub is_wave_gatekeeper: bool,

    // Multi-Modal Agent Persona metadata
    pub modality: AgentModality,
    pub telemetry: ModalityTelemetry,
    pub persona_id: &'static str,
    pub persona_name: &'static str,
    pub cli_cmd: &'static str,
    pub glyph: &'static str,
    pub model: &'static str,
    pub accent: Color,

    // Live work item telemetry
    pub active_file: &'a str,
    pub short_file: &'a str,
    pub phase: AgentPhase,
    pub progress_pct: u8,
    pub spinner: &'static str,
    pub diff_added: u32,
    pub diff_removed: u32,
    pub is_focused: bool,

    pub lifecycle: NodeLifecycle<'a>,
    pub lane: FlowLane,
    /// `1.0 -> 0.0` decaying flare after a failed verification ("Nexus Event"), `0.0` when calm.
    pub nexus_heat: f32,
    /// `1.0 -> 0.0` decaying highlight right after this agent was woken up or sealed its deliverable.
    pub pulse: f32,
}

impl<'a> CollabNode<'a> {
    #[inline]
    pub fn is_key_gate(&self) -> bool {
        matches!(
            self.lifecycle,
            NodeLifecycle::Working {
                is_key_gate: true,
                ..
            }
        )
    }
}

/// Dynamic visual state of a directed causal dependency link between two nodes (or to `MAIN`).
#[derive(Debug, Clone)]
pub enum EdgeFlowState {
    /// Upstream agent hasn't started yet; dependency is dormant.
    Dormant,
    /// Upstream agent is actively working; progressive reach creeps monotonically (`0.0 .. < 0.85`).
    Growing {
        reach: f32,
        is_key_gate: bool,
        is_finishing: bool,
    },
    /// Upstream agent just completed; handoff burst rapidly sprints `[reach_at_finish .. 1.0]`!
    Sprinting { reach: f32, artifact: String },
    /// Causal link verified and locked in this sprint wave (`1.0`).
    Locked,
}

/// Normalized directed dependency edge in the multi-agent collaboration graph.
#[derive(Debug, Clone)]
pub struct CausalEdge {
    pub from_idx: usize,
    /// `Some(target_agent_idx)` for agent-to-agent dependencies, or `None` for final convergence into `MAIN`.
    pub to_idx: Option<usize>,
    pub stage: PipelineStage,
    /// Modality of the deliverable flowing across this dependency wire (`Code`, `Text`, `Image`, `Video`, `Audio`).
    pub payload_modality: AgentModality,
    /// `true` for primary Wave Gatekeeper fan-out edges; `false` for intra-wave co-worker merge edges.
    pub is_primary_gate_edge: bool,
    pub flow: EdgeFlowState,
}

/// Immutable, pre-computed frame snapshot consumed by any [`CollabView`] implementation.
pub struct CollabSnapshot<'a> {
    pub lang: crate::content::Language,
    pub atlas: Option<atlas::AtlasSnapshot<'a>>,
    pub waiting_for_partner: bool,
    pub review: Option<crate::sim::ReleaseReview>,
    pub release: u32,
    pub mission: &'a MissionSpec,
    pub sprint_number: u32,
    pub commits_landed: u32,
    pub tests_passed: u32,
    pub total_added: u64,
    pub total_removed: u64,
    pub clock_hms: String,

    pub active_count: usize,
    pub waiting_count: usize,
    pub sprinting_count: usize,
    pub done_count: usize,

    /// Number of distinct topological depth columns (`1..=5`, grouping parallel sibling stages).
    pub num_depths: usize,
    /// Indices of agents directly waiting on the currently active frontier wave(s).
    pub direct_frontier_dependents: Vec<usize>,
    /// `true` during the brief golden Mainline Convergence hold after all waves finish.
    pub converging_to_main: bool,

    pub anim_phase: f32,
    /// Continuous animation clock (seconds, wraps every ~68 min) for smooth, seam-free effects.
    pub anim_time: f32,
    pub pulse_flare: f32,
    pub headline: String,

    pub nodes: Vec<CollabNode<'a>>,
    pub edges: Vec<CausalEdge>,
    pub gates: [GateHudSummary; 5],
    pub in_flight: &'a std::collections::VecDeque<InFlightPacket>,
    pub triggers: &'a std::collections::VecDeque<GateTriggerRecord>,
    pub bundles: &'a std::collections::VecDeque<ConvergenceBundle>,
    /// Newest-last narrative chronicle (chapter seals, nexus events, mainline weaves).
    pub beats: &'a std::collections::VecDeque<StoryBeat>,
    /// Identifier the next Sacred Mainline weave will receive.
    pub next_weave_id: u32,
}

impl<'a> CollabSnapshot<'a> {
    pub fn incident(&self) -> Option<(&CollabNode<'a>, TaskAlert)> {
        primary_incident(&self.nodes)
    }

    pub fn blocked_count(&self) -> usize {
        self.nodes
            .iter()
            .filter(|n| matches!(n.alert, Some(TaskAlert::Blocked(_))))
            .count()
    }

    /// Projects the live `Simulation` state into a clean, UI-agnostic `CollabSnapshot`.
    pub fn capture(sim: &'a Simulation, focused_idx: usize) -> Self {
        let n = sim.workers.len();

        // 1. Compute topological depth per wave (grouping parallel sibling waves like G4:UI + G5:QA)
        let mut wave_depth = vec![0usize; sim.dag.waves.len()];
        let mut cur_depth = 0usize;
        for (w_i, depth_slot) in wave_depth.iter_mut().enumerate() {
            if w_i > 0 && !sim.dag.are_parallel_sibling_waves(w_i - 1, w_i) {
                cur_depth += 1;
            }
            *depth_slot = cur_depth;
        }
        let num_depths = if sim.dag.waves.is_empty() {
            1
        } else {
            cur_depth + 1
        };

        let mut worker_meta = vec![("G1", 0usize, false); n];
        for (w_i, wave) in sim.dag.waves.iter().enumerate() {
            for &m_idx in &wave.member_indices {
                if m_idx < n {
                    worker_meta[m_idx] = (
                        wave.gate_short,
                        wave_depth[w_i],
                        wave.gatekeeper_idx == m_idx,
                    );
                }
            }
        }

        // 2. Build normalized `CollabNode`s & lane classifications
        let mut active_count = 0usize;
        let mut waiting_count = 0usize;
        let mut sprinting_count = 0usize;
        let mut done_count = 0usize;
        let mut nodes = Vec::with_capacity(n);

        for (idx, w) in sim.workers.iter().enumerate() {
            let p = w.persona();
            let model = p.models[w.model_idx % p.models.len()];
            let spinner = p.spinner_frames[w.spinner_tick % p.spinner_frames.len()];
            let (gate_label, topological_depth, is_wave_gatekeeper) = worker_meta[idx];

            let (lifecycle, lane) = match &w.dag_state {
                DagNodeState::Waiting {
                    on_gate_label,
                    blocker_idx,
                    blocker_slot,
                    blocker_handle,
                    expected_artifact,
                    ..
                } => {
                    waiting_count += 1;
                    let upstream_reach = sim
                        .workers
                        .get(*blocker_idx)
                        .map_or(0.0, |bw| bw.progress_value());
                    (
                        NodeLifecycle::Blocked {
                            on_gate: on_gate_label,
                            blocker_idx: *blocker_idx,
                            blocker_slot: *blocker_slot,
                            blocker_handle,
                            expected_artifact: expected_artifact.as_str(),
                            upstream_reach,
                        },
                        FlowLane::Blocked,
                    )
                }
                DagNodeState::Unlocking {
                    gate_label: from_gate,
                    from_idx,
                    from_slot,
                    from_handle,
                    artifact,
                    packet_seq,
                    ..
                } => {
                    sprinting_count += 1;
                    let transfer_reach = sim
                        .bus
                        .in_flight
                        .iter()
                        .find(|pkt| pkt.seq == *packet_seq)
                        .map_or(0.88, |pkt| pkt.progress.clamp(0.0, 1.0));
                    (
                        NodeLifecycle::Receiving {
                            from_gate,
                            from_idx: *from_idx,
                            from_slot: *from_slot,
                            from_handle,
                            artifact: artifact.as_str(),
                            transfer_reach,
                        },
                        FlowLane::VerifyingHandoff,
                    )
                }
                DagNodeState::Active {
                    is_key_gate,
                    dependents_waiting,
                    ..
                } => {
                    active_count += 1;
                    let is_finishing_sprint = w.progress.is_finishing();
                    let lane = if is_finishing_sprint
                        || matches!(w.phase, AgentPhase::Verifying | AgentPhase::Syncing)
                    {
                        FlowLane::VerifyingHandoff
                    } else {
                        FlowLane::InProgress
                    };
                    (
                        NodeLifecycle::Working {
                            is_key_gate: *is_key_gate,
                            downstream_blocked: *dependents_waiting,
                            reach: w.progress_value(),
                            is_finishing_sprint,
                        },
                        lane,
                    )
                }
                DagNodeState::GateDone {
                    artifact,
                    unlocked_count,
                    ..
                } => {
                    done_count += 1;
                    let art = if artifact.is_empty() {
                        short_filename(&w.active_file)
                    } else {
                        artifact.as_str()
                    };
                    (
                        NodeLifecycle::Completed {
                            artifact: art,
                            unlocked_count: *unlocked_count,
                        },
                        FlowLane::MergedDone,
                    )
                }
            };

            let ticket_key = work::ticket(sim, w.slot_id);
            let logical_distance_to_main = num_depths.saturating_sub(topological_depth).max(1);

            nodes.push(CollabNode {
                index: idx,
                task: w.task,
                alert: w.alert,
                slot_id: w.slot_id,
                ticket_key,
                handle: w.role.handle,
                role_title: w.role.title,
                stage: w.role.stage,
                gate_label,
                topological_depth,
                logical_distance_to_main,
                is_wave_gatekeeper,
                modality: w.effective_modality(),
                telemetry: w.modality_telemetry,
                persona_id: p.id,
                persona_name: p.display_name,
                cli_cmd: p.id,
                glyph: p.glyph,
                model,
                accent: p.accent,
                active_file: &w.active_file,
                short_file: short_filename(&w.active_file),
                phase: w.phase,
                progress_pct: w.task_progress_pct(),
                spinner,
                diff_added: w.diff_added,
                diff_removed: w.diff_removed,
                is_focused: idx == focused_idx,
                lifecycle,
                lane,
                nexus_heat: (w.nexus_ms as f32 / NEXUS_FLARE_MS as f32).clamp(0.0, 1.0),
                pulse: (w.pulse_ms as f32 / 1_800.0).clamp(0.0, 1.0),
            });
        }

        // 3. Build normalized `CausalEdge`s across the entire DAG
        let mut edges = Vec::new();
        for w_i in 0..sim.dag.waves.len() {
            let wave = &sim.dag.waves[w_i];
            let gk_idx = wave.gatekeeper_idx;

            let mut child_waves = Vec::new();
            for cand_w in (w_i + 1)..sim.dag.waves.len() {
                let parent =
                    if sim.dag.are_parallel_sibling_waves(cand_w - 1, cand_w) && cand_w >= 2 {
                        cand_w - 2
                    } else {
                        cand_w - 1
                    };
                if parent == w_i {
                    child_waves.push(cand_w);
                }
            }

            if child_waves.is_empty() {
                // Final wave(s) connect directly into `MAIN` (`to_idx = None`)
                for &m_idx in &wave.member_indices {
                    let mw = &sim.workers[m_idx];
                    let flow = if mw.dag_state.is_done() {
                        EdgeFlowState::Locked
                    } else if mw.dag_state.is_active() {
                        EdgeFlowState::Growing {
                            reach: mw.progress_value(),
                            is_key_gate: mw.dag_state.is_key_gate(),
                            is_finishing: mw.progress.is_finishing(),
                        }
                    } else {
                        EdgeFlowState::Dormant
                    };
                    edges.push(CausalEdge {
                        from_idx: m_idx,
                        to_idx: None,
                        stage: mw.role.stage,
                        payload_modality: mw.effective_modality(),
                        is_primary_gate_edge: m_idx == gk_idx,
                        flow,
                    });
                }
            } else {
                // Intra-wave co-workers merge locally into `gk_idx`
                for &m_idx in &wave.member_indices {
                    if m_idx == gk_idx {
                        continue;
                    }
                    let mw = &sim.workers[m_idx];
                    let flow = if mw.dag_state.is_done() {
                        EdgeFlowState::Locked
                    } else if mw.dag_state.is_active() {
                        EdgeFlowState::Growing {
                            reach: mw.progress_value(),
                            is_key_gate: false,
                            is_finishing: mw.progress.is_finishing(),
                        }
                    } else {
                        EdgeFlowState::Dormant
                    };
                    edges.push(CausalEdge {
                        from_idx: m_idx,
                        to_idx: Some(gk_idx),
                        stage: mw.role.stage,
                        payload_modality: mw.effective_modality(),
                        is_primary_gate_edge: false,
                        flow,
                    });
                }

                // Authoritative Key-Gate fan-out edges (`gk_idx -> downstream targets`)
                let gk_w = &sim.workers[gk_idx];
                for cw in child_waves {
                    for &target_idx in &sim.dag.waves[cw].member_indices {
                        let flow = match &sim.workers[target_idx].dag_state {
                            DagNodeState::Active { .. } | DagNodeState::GateDone { .. } => {
                                EdgeFlowState::Locked
                            }
                            DagNodeState::Unlocking {
                                packet_seq,
                                artifact,
                                ..
                            } => {
                                let reach = sim
                                    .bus
                                    .in_flight
                                    .iter()
                                    .find(|p| p.seq == *packet_seq)
                                    .or_else(|| {
                                        sim.bus.in_flight.iter().find(|p| {
                                            p.from_idx == gk_idx && p.to_idx == target_idx
                                        })
                                    })
                                    .map_or(0.88, |p| p.progress.clamp(0.0, 1.0));
                                EdgeFlowState::Sprinting {
                                    reach,
                                    artifact: artifact.clone(),
                                }
                            }
                            DagNodeState::Waiting { .. } => {
                                if gk_w.dag_state.is_active() {
                                    EdgeFlowState::Growing {
                                        reach: gk_w.progress_value(),
                                        is_key_gate: true,
                                        is_finishing: gk_w.progress.is_finishing(),
                                    }
                                } else {
                                    EdgeFlowState::Dormant
                                }
                            }
                        };
                        edges.push(CausalEdge {
                            from_idx: gk_idx,
                            to_idx: Some(target_idx),
                            stage: wave.stage,
                            payload_modality: gk_w.effective_modality(),
                            is_primary_gate_edge: true,
                            flow,
                        });
                    }
                }
            }
        }

        let direct_frontier_dependents = sim
            .dag
            .next_downstream_waves()
            .into_iter()
            .flat_map(|nw| sim.dag.waves[nw].member_indices.iter().copied())
            .filter(|&ti| sim.workers[ti].dag_state.is_waiting())
            .collect();

        let headline = build_causal_headline(sim, &nodes);

        Self {
            lang: crate::content::Language::default(),
            atlas: None,
            waiting_for_partner: false,
            review: sim.pending_review(),
            release: sim.release_id(),
            mission: sim.current_mission(),
            sprint_number: sim.bus.sprint_number,
            commits_landed: sim.bus.commits_landed,
            tests_passed: sim.bus.tests_passed,
            total_added: sim.bus.total_added,
            total_removed: sim.bus.total_removed,
            clock_hms: sim.bus.formatted_clock(),
            active_count,
            waiting_count,
            sprinting_count,
            done_count,
            num_depths,
            direct_frontier_dependents,
            converging_to_main: sim.dag.convergence_hold_ms > 0,
            anim_phase: sim.bus.loom_phase,
            anim_time: sim.bus.anim_seconds(),
            pulse_flare: sim.bus.core_flare,
            headline,
            nodes,
            edges,
            gates: sim.gate_hud_summaries(),
            in_flight: &sim.bus.in_flight,
            triggers: &sim.bus.triggers,
            bundles: &sim.bus.bundles,
            beats: &sim.bus.beats,
            next_weave_id: sim.bus.next_weave_id(),
        }
    }
}

fn primary_incident<'s, 'a>(
    nodes: &'s [CollabNode<'a>],
) -> Option<(&'s CollabNode<'a>, TaskAlert)> {
    nodes
        .iter()
        .filter_map(|node| {
            let alert = node.alert?;
            (!matches!(alert, TaskAlert::Blocked(_))).then_some((node, alert))
        })
        .min_by_key(|(node, alert)| (!node.is_key_gate(), matches!(alert, TaskAlert::Retrying(_))))
}

fn build_causal_headline(sim: &Simulation, nodes: &[CollabNode<'_>]) -> String {
    if let Some((node, issue)) = primary_incident(nodes) {
        let blocked = nodes
            .iter()
            .filter(|n| matches!(n.alert, Some(TaskAlert::Blocked(_))))
            .count();
        let impact = if blocked == 0 {
            String::new()
        } else {
            format!(" · {blocked} blocked")
        };
        return format!("{} · {}{impact}", issue.label(), node.task.short);
    }
    for w in &sim.workers {
        if let DagNodeState::Active {
            is_key_gate: true,
            dependents_waiting,
            ..
        } = &w.dag_state
        {
            if *dependents_waiting > 0 {
                return format!("★ {} · {dependents_waiting} waiting", w.task.title);
            }
            return format!("★ {} → main", w.task.title);
        }
    }
    if !sim.bus.in_flight.is_empty() {
        return format!(
            "↯ SPRINTING: {} wires waking downstream agents",
            sim.bus.in_flight.len()
        );
    }
    if let Some(job) = sim.pending_review() {
        return format!(
            "{} v{} · {} · {}",
            job.stage.label(),
            job.revision,
            sim.workers[job.owner()].role.handle,
            job.action()
        );
    }
    if sim.dag.convergence_hold_ms > 0 {
        format!("v{} approved and merged into main", sim.release_id())
    } else {
        "Local tasks complete · awaiting release".into()
    }
}
