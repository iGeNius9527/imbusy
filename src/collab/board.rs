//! A slot occupies exactly one column, including while on release duty.
//! Drawing, windowing and arrow keys all use the same ordering.
use super::{CollabSnapshot, FlowLane, work::Assignment};
use crate::layout::NavDirection;

/// Filters change the projection only. A task can require attention while
/// still belonging to a real review column, for example during a repair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoardFilter {
    #[default]
    All,
    Open,
    Attention,
    Review,
}

impl BoardFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::Open, Self::Attention, Self::Review];
    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Open,
            Self::Open => Self::Attention,
            Self::Attention => Self::Review,
            Self::Review => Self::All,
        }
    }
    pub fn includes(self, s: &CollabSnapshot<'_>, index: usize) -> bool {
        let node = &s.nodes[index];
        let duty = s.assignment(node);
        match self {
            Self::All => true,
            Self::Open => duty.lane(node) != FlowLane::MergedDone,
            Self::Attention => {
                node.alert.is_some()
                    || match duty {
                        Assignment::Build => false,
                        Assignment::Check(job) => job.stage == crate::sim::ReviewStage::Changes,
                        Assignment::Intake(_) | Assignment::Repair(_) => true,
                    }
            }
            Self::Review => duty.lane(node) == FlowLane::VerifyingHandoff,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkType {
    Task,
    Bug,
    Review,
    Test,
    Delivery,
    Release,
}

impl WorkType {
    pub fn for_node(s: &CollabSnapshot<'_>, n: &super::CollabNode<'_>) -> Self {
        match s.assignment(n) {
            Assignment::Check(_) => Self::Review,
            Assignment::Repair(_) | Assignment::Intake(_) => Self::Delivery,
            Assignment::Build if s.mission.is_shift() => Self::Task,
            Assignment::Build if s.mission.is_software() => match n.handle {
                "@core-rs" | "@api-go" | "@web-ts" | "@sdk-py"
                    if s.mission
                        .development()
                        .is_none_or(|d| d.intent == crate::local::Intent::Fix) =>
                {
                    Self::Bug
                }
                "@qa-fuzz" | "@perf-bench" | "@compat-go" => Self::Test,
                "@oracle-rs" | "@sec-audit" => Self::Review,
                "@release" => Self::Release,
                _ => Self::Task,
            },
            Assignment::Build if n.stage == crate::content::PipelineStage::QaInfra => Self::Test,
            Assignment::Build => Self::Task,
        }
    }
}

#[derive(Default, Debug)]
pub struct Board {
    pub lanes: [Vec<usize>; 4],
}

impl Board {
    pub fn project(s: &CollabSnapshot<'_>) -> Self {
        Self::filtered(s, BoardFilter::All)
    }
    pub fn filtered(s: &CollabSnapshot<'_>, filter: BoardFilter) -> Self {
        let mut board = Self::default();
        for n in &s.nodes {
            if !filter.includes(s, n.index) {
                continue;
            }
            let lane = match s.assignment(n).lane(n) {
                FlowLane::Blocked => 0,
                FlowLane::InProgress => 1,
                FlowLane::VerifyingHandoff => 2,
                FlowLane::MergedDone => 3,
            };
            board.lanes[lane].push(n.index);
        }
        for lane in &mut board.lanes {
            lane.sort_by_key(|&idx| {
                let n = &s.nodes[idx];
                // A repair or check is visible even in a lane full of local
                // work. Root failures/repairs/changes appear ahead of passively
                // blocked cards; colleagues keep slot order as progress changes.
                (
                    matches!(s.assignment(n), Assignment::Build),
                    !s.is_action_root(idx),
                    n.alert.is_none(),
                    !n.is_wave_gatekeeper,
                    n.slot_id,
                )
            });
        }
        board
    }

    pub fn first(&self) -> Option<usize> {
        [1, 2, 0, 3]
            .into_iter()
            .find_map(|i| self.lanes[i].first().copied())
    }

    pub fn contains(&self, id: usize) -> bool {
        self.lanes.iter().any(|lane| lane.contains(&id))
    }

    pub fn cycle(&self, idx: usize, reverse: bool) -> usize {
        let mut ids = self.lanes.iter().flatten().copied().collect::<Vec<_>>();
        ids.sort_unstable();
        let Some(i) = ids.iter().position(|&i| i == idx) else {
            return self.first().unwrap_or(idx);
        };
        ids[(i + if reverse { ids.len() - 1 } else { 1 }) % ids.len()]
    }

    pub fn neighbor(&self, current: usize, direction: NavDirection) -> usize {
        let Some((column, row)) = self
            .lanes
            .iter()
            .enumerate()
            .find_map(|(c, l)| l.iter().position(|&i| i == current).map(|r| (c, r)))
        else {
            return self.first().unwrap_or(current);
        };
        let lane = &self.lanes[column];
        let len = lane.len();
        match direction {
            NavDirection::Up => lane[(row + len - 1) % len],
            NavDirection::Down => lane[(row + 1) % len],
            NavDirection::Left | NavDirection::Right => {
                let n = self.lanes.len();
                let step = if direction == NavDirection::Left {
                    n - 1
                } else {
                    1
                };
                (1..n)
                    .map(|i| &self.lanes[(column + i * step) % n])
                    .find(|l| !l.is_empty())
                    .map_or(current, |l| l[row.min(l.len() - 1)])
            }
        }
    }
}
