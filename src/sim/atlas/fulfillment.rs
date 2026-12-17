//! Checkout Rush runs one cohort per round. The inventory and payment
//! decisions are independent for each ID. Store the resulting counts so
//! painting the animation never rescans 1,200 orders or draws random numbers.
use super::Delivery;
use crate::sim::FastRng;

pub const ORDER_COUNT: u16 = 1_200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderBatch {
    seed: u64,
    pub reserved: u16,
    pub authorized: u16,
    pub packed: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Manifest {
    pub records: u16,
    pub expected: u16,
}

impl Manifest {
    pub fn matches(self) -> bool {
        self.records == self.expected
    }
}

impl OrderBatch {
    pub fn generate(seed: u64, round: u32) -> Self {
        let mut rng = FastRng::from_seed(seed ^ u64::from(round).rotate_left(32));
        let mut batch = Self {
            seed,
            reserved: 0,
            authorized: 0,
            packed: 0,
        };
        for id in 1..=ORDER_COUNT {
            // The first order is a known-good control for the carrier replay.
            let held = id == 1 || rng.ratio(95, 100);
            let paid = id == 1 || rng.ratio(97, 100);
            batch.reserved += u16::from(held);
            batch.authorized += u16::from(paid);
            batch.packed += u16::from(held && paid);
        }
        batch
    }

    pub(super) fn next(self, round: u32) -> Self {
        Self::generate(self.seed, round)
    }

    /// The first gateway batch contains one repeated callback. One label
    /// later loses its tracking ID. A retry uses the same cohort and revision.
    pub fn manifest(self, delivery: Delivery) -> Option<Manifest> {
        if delivery.attempt == 0 {
            return None;
        }
        let first = u16::from(delivery.attempt == 1);
        let (records, expected) = match delivery.file {
            "lines.csv" | "orders.json" => (ORDER_COUNT, ORDER_COUNT),
            "holds.csv" => (self.reserved, self.reserved),
            "auth.ndj" => (self.authorized + first, self.authorized),
            "boxes.csv" | "packed.csv" => (self.packed, self.packed),
            "track.csv" => (self.packed - first, self.packed),
            _ => return None,
        };
        Some(Manifest { records, expected })
    }
}
