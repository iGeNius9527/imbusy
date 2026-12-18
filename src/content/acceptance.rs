//! Simulated release criteria and the evidence that can be requested on review.
//! Each pair describes the same business rule at two levels of detail.
use super::MissionSpec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acceptance {
    pub condition: &'static str,
    pub evidence: &'static str,
}

impl MissionSpec {
    pub fn acceptance(&self) -> Acceptance {
        if let Some(local) = &self.local {
            return Acceptance {
                condition: local.profile.rule(super::Language::En),
                evidence: local.profile.proof(super::Language::En),
            };
        }
        let (condition, evidence) = match self.id.as_str() {
            "order-service" => (
                "A second click returns the original order",
                "Run the double-click regression test",
            ),
            "store-video" => (
                "The offer is readable before the video ends",
                "Show the final frame at phone size",
            ),
            "order-hub" => (
                "1,200 distinct orders after deduplication",
                "Replay the checkout that timed out",
            ),
            "stock-hold" => (
                "No line overdrafts warehouse stock",
                "Attach the two requests for the last unit",
            ),
            "pay-guard" => (
                "One authorization per accepted payment",
                "Match the gateway receipts to intent IDs",
            ),
            "pick-wave" => (
                "Pack only reserved and authorized orders",
                "Intersect hold IDs with unique payment IDs",
            ),
            "label-desk" => (
                "One carrier booking per sealed carton",
                "Attach the reprint with its original tracking ID",
            ),
            "ship-notice" => (
                "Every notice has a packed and tracked order",
                "Compare sent IDs to the carrier manifest",
            ),
            _ => (
                "All acceptance checks pass",
                "Attach the release test report",
            ),
        };
        Acceptance {
            condition,
            evidence,
        }
    }
}
