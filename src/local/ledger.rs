//! The two charts and the balance always describe the same simulated batch.
//! The only quantity supplied from outside is the chosen batch size.
use crate::sim::Simulation;
use std::collections::VecDeque;

pub const HISTORY_SECONDS: usize = 90;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sample {
    /// Whole seconds since the start of this batch, not wall time.
    pub second: u64,
    pub centisecond: u8,
    pub total: u32,
    pub logged: u32,
    pub checked: u32,
    pub log_pct: u8,
    pub check_pct: u8,
}

impl Sample {
    pub fn pending(self) -> u32 {
        self.logged - self.checked
    }
    pub fn untouched(self) -> u32 {
        self.total - self.logged
    }
}

pub struct Ledger {
    pub batch: u32,
    started: u64,
    samples: VecDeque<Sample>,
}

impl Ledger {
    pub(crate) fn new(team: &Simulation) -> Option<Self> {
        team.current_mission().local.as_ref()?;
        let mut ledger = Self {
            batch: 1,
            started: 0,
            samples: VecDeque::with_capacity(HISTORY_SECONDS),
        };
        ledger.observe(team, 0, 1);
        Some(ledger)
    }

    pub fn history(&self) -> &VecDeque<Sample> {
        &self.samples
    }

    pub fn latest(&self) -> Sample {
        *self
            .samples
            .back()
            .expect("every batch has an initial sample")
    }

    /// The first person prepares the list. Short checklists may combine
    /// preparation, recording and verification into one or two assignments.
    pub fn owners(count: usize) -> [usize; 2] {
        match count {
            0 | 1 => [0, 0],
            2 => [0, 1],
            _ => [1, 2],
        }
    }

    pub(crate) fn observe(&mut self, team: &Simulation, elapsed: u64, batch: u32) {
        let Some(plan) = &team.current_mission().local else {
            return;
        };
        if batch != self.batch {
            self.batch = batch;
            self.started = elapsed;
            self.samples.clear();
        }
        let second = (elapsed - self.started) / 1000;
        let [logger, checker] = Self::owners(team.workers.len());
        let prev = self.samples.back().copied().unwrap_or_default();
        // A failed check may roll back a worker's progress, but retrying the
        // same bin must neither erase a past entry nor count it twice.
        let log_pct = prev.log_pct.max(team.workers[logger].task_progress_pct());
        let check_pct = prev
            .check_pct
            .max(team.workers[checker].task_progress_pct())
            .min(log_pct);
        let total = plan.volume;
        let point = Sample {
            second,
            centisecond: (((elapsed - self.started) % 1000) / 10) as u8,
            total,
            logged: total * u32::from(log_pct) / 100,
            checked: total * u32::from(check_pct) / 100,
            log_pct,
            check_pct,
        };
        if let Some(last) = self.samples.back_mut()
            && last.second == second
        {
            *last = point;
            return;
        }
        if self.samples.len() == HISTORY_SECONDS {
            self.samples.pop_front();
        }
        self.samples.push_back(point);
    }
}
