use crate::content::PipelineStage;

/// Execution lifecycle state of an agent within the causal Sprint DAG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DagNodeState {
    /// Upstream key gate already finished in this sprint wave; artifact is locked.
    GateDone {
        gate_label: &'static str,
        artifact: String,
        unlocked_count: usize,
    },
    /// Actively working! If `is_key_gate` is true, downstream agents are blocked on this agent.
    Active {
        gate_label: &'static str,
        is_key_gate: bool,
        dependents_waiting: usize,
    },
    /// Upstream gate just finished and a glowing handoff comet is currently flying across the Loom
    /// toward this agent! This agent will wake up the exact moment the comet arrives (`progress >= 1.0`).
    Unlocking {
        gate_label: &'static str,
        from_idx: usize,
        from_slot: usize,
        from_handle: &'static str,
        from_persona: &'static str,
        artifact: String,
        packet_seq: u64,
    },
    /// Blocked waiting for an upstream key-node agent to finish its deliverable.
    Waiting {
        gate_label: &'static str,
        on_gate_label: &'static str,
        blocker_idx: usize,
        blocker_slot: usize,
        blocker_handle: &'static str,
        expected_artifact: String,
        blocker_pct: u8,
    },
}

impl DagNodeState {
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Active { .. })
    }

    pub fn is_key_gate(&self) -> bool {
        matches!(
            self,
            Self::Active {
                is_key_gate: true,
                ..
            }
        )
    }

    pub fn is_waiting(&self) -> bool {
        matches!(self, Self::Waiting { .. })
    }

    pub fn is_unlocking(&self) -> bool {
        matches!(self, Self::Unlocking { .. })
    }

    pub fn is_done(&self) -> bool {
        matches!(self, Self::GateDone { .. })
    }
}

/// Summary of one of the 5 macro causal gates (`G1`..`G5`) for the Chrono-Loom HUD.
#[derive(Debug, Clone)]
pub struct GateHudSummary {
    pub gate_label: &'static str,
    pub stage: PipelineStage,
    pub status: GateStatus,
    pub lead_slot: Option<usize>,
    pub lead_handle: &'static str,
    pub progress_pct: u8,
    pub progress_f32: f32,
    pub worker_count: usize,
    pub waiting_downstream: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateStatus {
    Absent,
    LockedDone,
    TailFinishing,
    ActiveGate,
    UnlockingInFlight,
    BlockedOn(&'static str),
}

pub const GATE_LABELS: [&str; 5] = ["G1:SPEC", "G2:CORE", "G3:API", "G4:UI", "G5:QA"];
pub const GATE_SHORT: [&str; 5] = ["G1", "G2", "G3", "G4", "G5"];

/// One causal wave inside a team's dynamic Sprint DAG (only includes stages that have >= 1 agent).
#[derive(Debug, Clone)]
pub struct DagWave {
    pub gate_short: &'static str,
    pub stage: PipelineStage,
    /// Primary key-node agent index whose completion unlocks the next wave(s).
    pub gatekeeper_idx: usize,
    /// All agent indices belonging to this wave (including `gatekeeper_idx`).
    pub member_indices: Vec<usize>,
}

/// Coordinates real causal dependencies: upstream key-node completion -> multi-comet fan-out ->
/// physical comet arrival -> downstream multi-agent activation -> fan-in mainline convergence!
#[derive(Debug, Clone)]
pub struct SprintDag {
    pub waves: Vec<DagWave>,
    /// Index into `waves` representing the frontier wave(s).
    /// Waves `< active_wave_idx` are `GateDone`; `active_wave_idx` is `Active` (or `Unlocking`);
    /// waves `> active_wave_idx` are `Waiting`!
    pub active_wave_idx: usize,
    /// Brief pause timer (ms) after the final wave finishes so the Mainline Convergence flare
    /// is clearly visible before rolling into the next Sprint Wave cycle.
    pub convergence_hold_ms: u32,
    // A shift has a single finishing sequence. Sign-off follows the recount.
    pub(super) parallel_finish: bool,
}

impl SprintDag {
    /// Builds a causal multi-wave DAG from the team's assigned stages (`workers_stages`).
    ///
    /// Note on topology:
    /// - Waves follow engineering causality: `SPEC (G1)` -> `CORE (G2)` -> `API/SDK (G3)` -> `UI/DOCS (G4) + QA/SHIP (G5)`.
    /// - When both `UI/DOCS` and `QA/SHIP` exist and `N >= 6`, `G3:API` fans out to unlock **BOTH**
    ///   `UI/DOCS` and `QA/SHIP` in parallel (so completing `G3` triggers a massive 3..8 agent parallel burst!),
    ///   after which their fan-in completion merges into `main`!
    pub fn build(worker_stages: &[PipelineStage]) -> Self {
        let mut by_stage: [Vec<usize>; 5] = Default::default();
        for (idx, &st) in worker_stages.iter().enumerate() {
            by_stage[st as usize].push(idx);
        }

        let mut waves = Vec::new();
        for stage in PipelineStage::ALL {
            let members = &by_stage[stage as usize];
            if !members.is_empty() {
                waves.push(DagWave {
                    gate_short: GATE_SHORT[stage as usize],
                    stage,
                    gatekeeper_idx: members[0],
                    member_indices: members.clone(),
                });
            }
        }

        // Edge case: if all N agents happened to share 1 stage (e.g. N=2 custom), split into 2 causal waves
        // so there is ALWAYS an upstream key-node unlocking a downstream teammate!
        if waves.len() == 1 && waves[0].member_indices.len() >= 2 {
            let all = waves[0].member_indices.clone();
            let st = waves[0].stage;
            let mid = (all.len() / 2).max(1);
            let left = all[..mid].to_vec();
            let right = all[mid..].to_vec();
            waves.clear();
            waves.push(DagWave {
                gate_short: "G1",
                stage: st,
                gatekeeper_idx: left[0],
                member_indices: left,
            });
            waves.push(DagWave {
                gate_short: "G2",
                stage: st.next_downstream(),
                gatekeeper_idx: right[0],
                member_indices: right,
            });
        }

        // Start on Wave 1 (G2: CORE active, G1: SPEC already lockedDone, G3..G5 waiting on G2!)
        // when >= 3 waves exist so Frame 0 immediately shows Done -> Active Key Gate -> Waiting chain!
        let initial_active = usize::from(waves.len() >= 3);

        Self {
            waves,
            active_wave_idx: initial_active,
            convergence_hold_ms: 0,
            parallel_finish: true,
        }
    }

    /// Returns true if `wave_b` unlocks concurrently alongside `wave_a` (specifically `G4:UI` + `G5:QA`
    /// both fan out in parallel once `G3:API` finishes!).
    pub fn are_parallel_sibling_waves(&self, wave_a: usize, wave_b: usize) -> bool {
        if wave_a == wave_b {
            return true;
        }
        let (Some(wa), Some(wb)) = (self.waves.get(wave_a), self.waves.get(wave_b)) else {
            return false;
        };
        matches!(
            (wa.stage, wb.stage),
            (PipelineStage::UiDocs, PipelineStage::QaInfra)
                | (PipelineStage::QaInfra, PipelineStage::UiDocs)
        ) && self.parallel_finish
            && self.waves.len() >= 4
    }

    /// Returns all wave indices currently at the active frontier (1 wave, or 2 when UI + QA run in parallel).
    pub fn frontier_wave_indices(&self) -> Vec<usize> {
        if self.waves.is_empty() {
            return Vec::new();
        }
        let primary = self.active_wave_idx.min(self.waves.len() - 1);
        let mut out = vec![primary];
        for idx in (primary + 1)..self.waves.len() {
            if self.are_parallel_sibling_waves(primary, idx) {
                out.push(idx);
            }
        }
        out
    }

    /// Returns the next wave indices immediately downstream of the current frontier.
    pub fn next_downstream_waves(&self) -> Vec<usize> {
        let frontier = self.frontier_wave_indices();
        let Some(&last_f) = frontier.last() else {
            return Vec::new();
        };
        let next_primary = last_f + 1;
        if next_primary >= self.waves.len() {
            return Vec::new();
        }
        let mut out = vec![next_primary];
        for idx in (next_primary + 1)..self.waves.len() {
            if self.are_parallel_sibling_waves(next_primary, idx) {
                out.push(idx);
            }
        }
        out
    }

    /// Counts how many total downstream agents are currently blocked waiting on the active frontier.
    pub fn count_downstream_dependents(&self) -> usize {
        let frontier = self.frontier_wave_indices();
        let Some(&last_f) = frontier.last() else {
            return 0;
        };
        self.waves[(last_f + 1)..]
            .iter()
            .map(|w| w.member_indices.len())
            .sum()
    }
}
