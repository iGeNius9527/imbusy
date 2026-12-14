//! Project tasks and their input and output types onto pipeline stages.
//!
//! Projects [`super::CollabSnapshot`] into topological execution columns where each node exposes
//! typed multi-modal input/output ports (`TEXT -> IMG -> VID/AUD -> CODE -> MAIN`) and live
//! progressive pipe flow states.

use crate::content::{AgentModality, ModalityTelemetry, PipelineStage};

use super::{CollabSnapshot, EdgeFlowState, FlowLane, NodeLifecycle};

/// One processing node inside a [`WorkflowStageColumn`], exposing explicit typed I/O ports.
#[derive(Debug, Clone)]
pub struct WorkflowPortNode<'a> {
    pub node_idx: usize,
    pub task: crate::content::TaskName,
    pub alert: Option<crate::sim::TaskAlert>,
    pub slot_id: usize,
    pub ticket_key: &'a str,
    pub handle: &'static str,
    pub glyph: &'static str,
    pub cli_cmd: &'static str,
    pub model: &'static str,
    pub stage: PipelineStage,
    pub gate_label: &'static str,
    pub is_key_gate: bool,
    pub is_focused: bool,
    pub lane: FlowLane,

    /// Typed upstream input port (`Some((upstream_modality, upstream_handle, input_artifact))`),
    /// or `None` for Stage-0 root source nodes.
    pub input_port: Option<(AgentModality, &'static str, &'a str)>,

    /// Processor modality & native telemetry (`CODE +142/-31`, `IMG 1536×1024`, `VID 8.0s@24fps`, `AUD 48kHz`).
    pub output_modality: AgentModality,
    pub output_artifact: &'a str,
    pub telemetry: ModalityTelemetry,

    /// Outgoing pipe flow state toward the next workflow column (or `MAIN` output sink).
    pub pipe_state: EdgeFlowState,
}

/// A vertical topological column of parallel workflow processors at depth `depth_idx`.
#[derive(Debug, Clone)]
pub struct WorkflowStageColumn<'a> {
    pub depth_idx: usize,
    pub gate_header: String,
    pub stage: PipelineStage,
    pub nodes: Vec<WorkflowPortNode<'a>>,
    /// Aggregate pipe state leaving this stage column into `depth_idx + 1` (or `MAIN`).
    pub column_pipe: EdgeFlowState,
}

/// Projects `snap` into `1..=5` left-to-right typed workflow pipeline stage columns.
pub fn project_workflow_columns<'a>(snap: &'a CollabSnapshot<'a>) -> Vec<WorkflowStageColumn<'a>> {
    let n_depths = snap.num_depths.max(1);
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); n_depths];
    for node in &snap.nodes {
        buckets[node.topological_depth.min(n_depths - 1)].push(node.index);
    }

    let mut columns = Vec::with_capacity(n_depths);
    for (d_idx, member_indices) in buckets.into_iter().enumerate() {
        if member_indices.is_empty() {
            continue;
        }

        let first = &snap.nodes[member_indices[0]];
        use crate::content::{MissionKind::MultimodalStudio, PipelineStage::*};
        let gate_header = match (snap.mission.kind, first.stage) {
            (MultimodalStudio, SpecArch) => "Script",
            (MultimodalStudio, CoreEngine) => "Visual design",
            (MultimodalStudio, ApiSdk) => "Sound & motion",
            (MultimodalStudio, UiDocs | QaInfra) => "Delivery & mastering",
            (_, SpecArch) => "Architecture",
            (_, CoreEngine) => "Implementation",
            (_, ApiSdk) => "Integration",
            (_, UiDocs | QaInfra) => "Delivery & QA",
        }
        .to_owned();

        let mut wf_nodes = Vec::with_capacity(member_indices.len());
        let mut best_col_pipe = EdgeFlowState::Dormant;

        for m_i in member_indices {
            let node = &snap.nodes[m_i];

            let input_port = match &node.lifecycle {
                NodeLifecycle::Blocked {
                    blocker_idx,
                    blocker_handle,
                    expected_artifact,
                    ..
                } => {
                    let in_mod = snap
                        .nodes
                        .get(*blocker_idx)
                        .map_or(AgentModality::Code, |bn| bn.modality);
                    Some((in_mod, *blocker_handle, *expected_artifact))
                }
                NodeLifecycle::Receiving {
                    from_idx,
                    from_handle,
                    artifact,
                    ..
                } => {
                    let in_mod = snap
                        .nodes
                        .get(*from_idx)
                        .map_or(AgentModality::Code, |bn| bn.modality);
                    Some((in_mod, *from_handle, *artifact))
                }
                _ if d_idx > 0 => {
                    // Find incoming edge from upstream stage
                    snap.edges
                        .iter()
                        .find(|e| e.to_idx == Some(node.index))
                        .and_then(|e| snap.nodes.get(e.from_idx))
                        .map(|up| (up.modality, up.handle, up.short_file))
                }
                _ => None,
            };

            let pipe_state = match &node.lifecycle {
                NodeLifecycle::Completed { .. } => EdgeFlowState::Locked,
                NodeLifecycle::Working {
                    is_key_gate,
                    reach,
                    is_finishing_sprint,
                    ..
                } => {
                    if *is_finishing_sprint {
                        EdgeFlowState::Sprinting {
                            reach: *reach,
                            artifact: node.short_file.to_string(),
                        }
                    } else {
                        EdgeFlowState::Growing {
                            reach: *reach,
                            is_key_gate: *is_key_gate,
                            is_finishing: false,
                        }
                    }
                }
                NodeLifecycle::Receiving { .. } | NodeLifecycle::Blocked { .. } => {
                    EdgeFlowState::Dormant
                }
            };

            best_col_pipe = pick_stronger_pipe(best_col_pipe, &pipe_state);

            wf_nodes.push(WorkflowPortNode {
                node_idx: node.index,
                slot_id: node.slot_id,
                ticket_key: node.ticket_key.as_str(),
                task: node.task,
                alert: node.alert,
                handle: node.handle,
                glyph: node.glyph,
                cli_cmd: node.cli_cmd,
                model: node.model,
                stage: node.stage,
                gate_label: node.gate_label,
                is_key_gate: node.is_key_gate(),
                is_focused: node.is_focused,
                lane: node.lane,
                input_port,
                output_modality: node.modality,
                output_artifact: node.short_file,
                telemetry: node.telemetry,
                pipe_state,
            });
        }

        // Also check sprinting in-flight edges leaving this column!
        for edge in &snap.edges {
            if snap
                .nodes
                .get(edge.from_idx)
                .is_some_and(|n| n.topological_depth == d_idx)
                && matches!(edge.flow, EdgeFlowState::Sprinting { .. })
            {
                best_col_pipe = edge.flow.clone();
                break;
            }
        }

        wf_nodes.sort_by_key(|n| (n.alert.is_none(), !n.is_key_gate, !n.is_focused, n.slot_id));

        columns.push(WorkflowStageColumn {
            depth_idx: d_idx,
            gate_header,
            stage: first.stage,
            nodes: wf_nodes,
            column_pipe: best_col_pipe,
        });
    }

    columns
}

fn pick_stronger_pipe(cur: EdgeFlowState, cand: &EdgeFlowState) -> EdgeFlowState {
    let rank = |s: &EdgeFlowState| match s {
        EdgeFlowState::Sprinting { .. } => 3u8,
        EdgeFlowState::Growing {
            is_key_gate: true, ..
        } => 2u8,
        EdgeFlowState::Growing { .. } => 1u8,
        EdgeFlowState::Locked => 1u8,
        EdgeFlowState::Dormant => 0u8,
    };
    if rank(cand) > rank(&cur) {
        cand.clone()
    } else {
        cur
    }
}
