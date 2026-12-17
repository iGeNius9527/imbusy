//! The World Tree is a projection of the current portfolio. A shared
//! employer gives projects a common root, never an implicit dependency.

use crate::sim::atlas::{Delivery, DeliveryState};

use super::atlas::AtlasSnapshot;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Branch {
    /// First project in this organization, stable across focus changes.
    pub root: usize,
    pub incoming: usize,
    pub accepted: usize,
    pub outgoing: usize,
    pub sent: usize,
}

impl Branch {
    pub fn independent(self) -> bool {
        self.incoming == 0 && self.outgoing == 0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub delivery: Delivery,
    pub cross_org: bool,
    /// Age of this particular receipt or merge. A revoked receipt must
    /// immediately stop lighting a junction, even during the same tick.
    pub arrival_ms: Option<u64>,
}

pub struct WorldTree {
    pub branches: Vec<Branch>,
    pub paths: Vec<Crossing>,
    /// Index of the exchange to annotate. An independent project has no
    /// path to highlight, even if another project in its company is busy.
    pub spotlight: Option<usize>,
}

// The snapshot resolves a missing export gate to the final worker on
// small teams. The log retains the authored gate. Both describe one event.
fn same_event(a: Delivery, b: Delivery) -> bool {
    Delivery {
        stage: b.stage,
        ..a
    } == b
}

impl WorldTree {
    pub fn project(atlas: &AtlasSnapshot<'_>) -> Self {
        use DeliveryState::*;
        let mut branches: Vec<_> = (0..atlas.projects.len())
            .map(|i| {
                let (accepted, incoming) = atlas.inputs(i);
                let root = atlas.projects[..i]
                    .iter()
                    .position(|p| p.mission.company == atlas.projects[i].mission.company)
                    .unwrap_or(i);
                Branch {
                    root,
                    accepted,
                    incoming,
                    ..Branch::default()
                }
            })
            .collect();
        let paths: Vec<_> = atlas
            .links
            .iter()
            .map(|&d| {
                branches[d.from].outgoing += 1;
                branches[d.from].sent += usize::from(d.state != Waiting);
                let arrival_ms = if matches!(d.state, Received | Integrated) {
                    atlas
                        .history
                        .iter()
                        .rev()
                        .find(|e| same_event(e.delivery, d))
                        .map(|e| atlas.elapsed_ms.saturating_sub(e.at_ms))
                } else {
                    None
                };
                Crossing {
                    delivery: d,
                    cross_org: branches[d.from].root != branches[d.to].root,
                    arrival_ms,
                }
            })
            .collect();
        let spotlight = paths
            .iter()
            .enumerate()
            .filter(|(_, p)| [p.delivery.from, p.delivery.to].contains(&atlas.active))
            .min_by_key(|(_, p)| {
                let d = p.delivery;
                let rank = match d.state {
                    Repairing(_) if atlas.recovery.is_some_and(|r| same_event(r.delivery, d)) => 0,
                    Repairing(_) => 1,
                    InTransit(_) => 2,
                    Received | Integrated if p.arrival_ms.is_some_and(|ms| ms < 1800) => 3,
                    Waiting
                        if atlas.projects[d.to]
                            .waiting_for
                            .is_some_and(|w| same_event(*w, d)) =>
                    {
                        4
                    }
                    Received => 5,
                    Waiting => 6,
                    Integrated => 7,
                };
                (rank, p.arrival_ms.unwrap_or(u64::MAX))
            })
            .map(|(i, _)| i);
        Self {
            branches,
            paths,
            spotlight,
        }
    }
}
