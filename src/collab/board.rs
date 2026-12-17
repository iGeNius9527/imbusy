//! A slot occupies exactly one column, including while on release duty.
//! Drawing, windowing and arrow keys all use the same ordering.
use super::{CollabSnapshot, FlowLane, work::Assignment};
use crate::layout::NavDirection;

#[derive(Default, Debug)]
pub struct Board {
    pub lanes: [Vec<usize>; 4],
}

impl Board {
    pub fn project(s: &CollabSnapshot<'_>) -> Self {
        let mut board = Self::default();
        for n in &s.nodes {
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
                // work. Keep colleagues in slot order as their progress changes.
                (
                    matches!(s.assignment(n), Assignment::Build),
                    n.alert.is_none(),
                    !n.is_wave_gatekeeper,
                    n.slot_id,
                )
            });
        }
        board
    }

    pub fn neighbor(&self, current: usize, direction: NavDirection) -> usize {
        let Some((column, row)) = self
            .lanes
            .iter()
            .enumerate()
            .find_map(|(c, l)| l.iter().position(|&i| i == current).map(|r| (c, r)))
        else {
            return current;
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
