//! Task-Centric Collaboration Lens (Sprint Backlog Projection).
//!
//! Projects the normalized [`super::CollabSnapshot`] into structured engineering/creative tickets
//! (`NEB-102`, `LUM-104`) with priorities, explicit issue-to-issue `BLOCKED BY` links, story points,
//! modality badges, and progressive completion filaments.

use crate::content::{AgentModality, ModalityTelemetry, PipelineStage};

use super::{CollabSnapshot, FlowLane, NodeLifecycle};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskPriority {
    /// Active or upstream Wave Gatekeeper whose completion unblocks downstream waves (`P0 ★`).
    P0Blocker = 0,
    /// Active frontier worker or sprinting handoff recipient (`P1 ▲`).
    P1Critical = 1,
    /// Queued downstream task or already-locked ticket (`P2 ●`).
    P2Standard = 2,
}

impl TaskPriority {
    pub fn badge(self) -> &'static str {
        match self {
            Self::P0Blocker => "P0 ★",
            Self::P1Critical => "P1 ▲",
            Self::P2Standard => "P2 ·",
        }
    }
}

/// Issue-tracker projection of one [`CollabNode`] for issue list collaboration UIs.
#[derive(Debug, Clone)]
pub struct TaskTicket<'a> {
    pub node_idx: usize,
    pub task: crate::content::TaskName,
    pub alert: Option<crate::sim::TaskAlert>,
    pub parent_task: Option<&'static str>,
    pub slot_id: usize,
    pub ticket_key: &'a str,
    pub priority: TaskPriority,
    pub stage: PipelineStage,
    pub gate_label: &'static str,
    pub modality: AgentModality,
    pub telemetry: ModalityTelemetry,
    pub lane: FlowLane,
    pub assignee_handle: &'static str,
    pub assignee_role: &'static str,
    pub agent_glyph: &'static str,
    pub agent_cli: &'static str,
    pub short_artifact: &'a str,
    pub blocker_ticket_key: Option<&'a str>,
    pub downstream_dependents: usize,
    pub flow_reach: f32,
    pub is_sprinting: bool,
    pub is_focused: bool,
    pub story_points: u8,
}

/// Projects `snap` into a prioritized sprint issue list (`P0` & active frontier first,
/// or topological sprint order).
pub fn project_task_tickets<'a>(snap: &'a CollabSnapshot<'a>) -> Vec<TaskTicket<'a>> {
    let mut tickets = Vec::with_capacity(snap.nodes.len());

    for node in &snap.nodes {
        let (priority, blocker_ticket_key, downstream_dependents, flow_reach, is_sprinting) =
            match &node.lifecycle {
                NodeLifecycle::Working {
                    is_key_gate: true,
                    downstream_blocked,
                    reach,
                    is_finishing_sprint,
                } => (
                    TaskPriority::P0Blocker,
                    None,
                    *downstream_blocked,
                    *reach,
                    *is_finishing_sprint,
                ),
                NodeLifecycle::Working {
                    is_key_gate: false,
                    downstream_blocked,
                    reach,
                    is_finishing_sprint,
                } => (
                    TaskPriority::P1Critical,
                    None,
                    *downstream_blocked,
                    *reach,
                    *is_finishing_sprint,
                ),
                NodeLifecycle::Receiving {
                    from_idx,
                    transfer_reach,
                    ..
                } => {
                    let b_key = snap.nodes.get(*from_idx).map(|n| n.ticket_key.as_str());
                    (TaskPriority::P1Critical, b_key, 0, *transfer_reach, true)
                }
                NodeLifecycle::Blocked {
                    blocker_idx,
                    upstream_reach,
                    ..
                } => {
                    let b_key = snap.nodes.get(*blocker_idx).map(|n| n.ticket_key.as_str());
                    let pri = if node.is_wave_gatekeeper {
                        TaskPriority::P1Critical
                    } else {
                        TaskPriority::P2Standard
                    };
                    (pri, b_key, 0, *upstream_reach, false)
                }
                NodeLifecycle::Completed { unlocked_count, .. } => {
                    let pri = if node.is_wave_gatekeeper {
                        TaskPriority::P0Blocker
                    } else {
                        TaskPriority::P2Standard
                    };
                    (pri, None, *unlocked_count, 1.0, false)
                }
            };

        let story_points = if node.is_wave_gatekeeper {
            8
        } else if matches!(
            node.modality,
            AgentModality::Video | AgentModality::Image | AgentModality::Code
        ) {
            5
        } else {
            3
        };

        tickets.push(TaskTicket {
            node_idx: node.index,
            task: node.task,
            alert: node.alert,
            parent_task: match node.lifecycle {
                NodeLifecycle::Blocked { blocker_idx, .. } => {
                    Some(snap.nodes[blocker_idx].task.short)
                }
                NodeLifecycle::Receiving { from_idx, .. } => Some(snap.nodes[from_idx].task.short),
                _ => None,
            },
            slot_id: node.slot_id,
            ticket_key: node.ticket_key.as_str(),
            priority,
            stage: node.stage,
            gate_label: node.gate_label,
            modality: node.modality,
            telemetry: node.telemetry,
            lane: node.lane,
            assignee_handle: node.handle,
            assignee_role: node.role_title,
            agent_glyph: node.glyph,
            agent_cli: node.cli_cmd,
            short_artifact: node.short_file,
            blocker_ticket_key,
            downstream_dependents,
            flow_reach,
            is_sprinting,
            is_focused: node.is_focused,
            story_points,
        });
    }

    // Order by active workflow immediacy: InProgress / Handoff P0 gates at top -> Blocked -> Done
    tickets.sort_by_key(|t: &TaskTicket<'_>| {
        let lane_rank = match t.lane {
            FlowLane::VerifyingHandoff => 0u8,
            FlowLane::InProgress => 1u8,
            FlowLane::Blocked => 2u8,
            FlowLane::MergedDone => 3u8,
        };
        (t.alert.is_none(), lane_rank, t.priority, t.slot_id)
    });

    tickets
}
