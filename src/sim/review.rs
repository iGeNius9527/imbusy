//! The final release check is a separate job. Closing a local ticket, receiving
//! the last partner file and approving a release are three distinct events.
use super::{FastRng, Simulation, StoryBeatKind, bus::FIRST_RELEASE};
use crate::content::{Acceptance, PipelineStage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    Clear,
    CoreRetry,
    ApiRetry,
    ExtraEvidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewStage {
    Review,
    Changes,
    Recheck,
    Approved,
}

impl ReviewStage {
    pub fn label(self) -> &'static str {
        match self {
            Self::Review => "REVIEW",
            Self::Changes => "CHANGES",
            Self::Recheck => "RECHECK",
            Self::Approved => "APPROVED",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReleaseReview {
    pub revision: u32,
    pub author: usize,
    /// A one-person team has an automated check, never a fictional peer.
    pub reviewer: Option<usize>,
    pub acceptance: Acceptance,
    pub stage: ReviewStage,
    pub elapsed_ms: u32,
    duration_ms: u32,
    needs_evidence: bool,
}

impl ReleaseReview {
    /// The second endpoint has the next action. None means the CI service.
    pub fn handoff(self) -> [Option<usize>; 2] {
        let mut pair = [Some(self.author), self.reviewer];
        if self.stage == ReviewStage::Changes {
            pair.reverse();
        }
        pair
    }

    pub fn owner(self) -> usize {
        self.handoff()[1].unwrap_or(self.author)
    }

    pub fn percent(self) -> u32 {
        self.elapsed_ms * 100 / self.duration_ms
    }

    pub fn action(self) -> &'static str {
        if self.stage == ReviewStage::Changes {
            self.acceptance.evidence
        } else {
            self.acceptance.condition
        }
    }

    fn advance(&mut self, dt_ms: u32) -> bool {
        self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms).min(self.duration_ms);
        if self.elapsed_ms < self.duration_ms {
            return false;
        }
        match self.stage {
            ReviewStage::Review if self.needs_evidence => {
                self.stage = ReviewStage::Changes;
                self.duration_ms = 2_400;
            }
            ReviewStage::Changes => {
                self.stage = ReviewStage::Recheck;
                self.duration_ms = 1_900;
            }
            _ => {
                self.stage = ReviewStage::Approved;
                return true;
            }
        }
        self.elapsed_ms = 0;
        true
    }
}

impl Simulation {
    /// Shuffle a balanced set per team and four releases. Sampling this stream
    /// never consumes a draw from the workers or changes when the camera moves.
    pub(super) fn scenario(&self) -> Scenario {
        let sequence = self.bus.next_weave_id().wrapping_sub(FIRST_RELEASE);
        let mut rng = FastRng::from_seed(self.seed ^ u64::from(sequence / 4).rotate_left(32));
        let mut cases = [
            Scenario::Clear,
            Scenario::CoreRetry,
            Scenario::ApiRetry,
            Scenario::ExtraEvidence,
        ];
        rng.shuffle(&mut cases);
        cases[(sequence % 4) as usize]
    }

    /// Prefer the interface owner and a QA specialist. Small teams fall back
    /// to the builder and the author of the original specification.
    pub fn review_pair(&self) -> (usize, Option<usize>) {
        let gate = |stage| {
            self.dag
                .waves
                .iter()
                .find(|w| w.stage == stage)
                .map(|w| w.gatekeeper_idx)
        };
        let author = gate(PipelineStage::ApiSdk)
            .or_else(|| gate(PipelineStage::CoreEngine))
            .unwrap_or(0);
        let reviewer = gate(PipelineStage::QaInfra)
            .filter(|&i| i != author)
            .or_else(|| (0..self.workers.len()).find(|&i| i != author));
        (author, reviewer)
    }

    /// This person receives partner files and signs off on their use.
    pub fn release_owner(&self) -> usize {
        let (author, reviewer) = self.review_pair();
        reviewer.unwrap_or(author)
    }

    pub fn release_id(&self) -> u32 {
        self.bus
            .next_weave_id()
            .wrapping_sub(u32::from(self.dag.convergence_hold_ms > 0))
    }

    pub fn pending_review(&self) -> Option<ReleaseReview> {
        self.review
            .filter(|review| review.stage != ReviewStage::Approved)
    }

    pub(super) fn approve_release(&mut self, dt_ms: u32) -> bool {
        let job = if let Some(mut job) = self.review {
            if !job.advance(dt_ms) {
                self.review = Some(job);
                return false;
            }
            job
        } else {
            let (author, reviewer) = self.review_pair();
            ReleaseReview {
                author,
                reviewer,
                revision: self.bus.next_weave_id(),
                stage: ReviewStage::Review,
                acceptance: self.current_mission().acceptance(),
                elapsed_ms: 0,
                duration_ms: 2_400 + 50 * self.workers.len() as u32,
                needs_evidence: self.scenario() == Scenario::ExtraEvidence,
            }
        };
        self.review = Some(job);
        let author = self.workers[job.author].role.handle;
        let reviewer = job.reviewer.map_or("CI", |i| self.workers[i].role.handle);
        let direction = match job.stage {
            ReviewStage::Review | ReviewStage::Recheck => format!("{author} → {reviewer}"),
            ReviewStage::Changes => format!("{reviewer} → {author}"),
            ReviewStage::Approved => format!("{reviewer} → main"),
        };
        let detail = format!("{direction} · {}", job.action());
        let note = format!("{} v{} / {detail}", job.stage.label(), job.revision);
        self.workers[job.author].note_partner_task(note.clone());
        if let Some(i) = job.reviewer {
            self.workers[i].note_partner_task(note);
        }
        let owner = &self.workers[job.owner()];
        self.bus.record_beat(
            StoryBeatKind::Review(job.stage),
            "PR",
            owner.role.stage,
            owner.slot_id,
            owner.persona().glyph,
            owner.role.handle,
            detail,
            job.revision,
        );
        job.stage == ReviewStage::Approved
    }
}
