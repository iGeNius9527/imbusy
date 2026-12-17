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
        let (condition, evidence) = match self.id.as_str() {
            "nebula-db" => (
                "No acknowledged writes lost on failover",
                "Compare log offsets before and after failover",
            ),
            "vortex-llm" => (
                "Draft and baseline tokens agree",
                "Attach a replay with a rejected token",
            ),
            "pulse-pay" => (
                "One debit per payment key",
                "Reconcile both retry receipts against the ledger",
            ),
            "aether-canvas" => (
                "Peers agree after offline edits",
                "Compare layer order on both clients",
            ),
            "hyperion-mesh" => (
                "No failed calls during key rotation",
                "Replay an open stream across the rotation",
            ),
            "sentinel-sec" => (
                "Jobs cannot read a peer's files",
                "Attach the denied access trace from a second job",
            ),
            "lumina-film" => (
                "Audio and picture end on the same frame",
                "Compare the final mix and master timecodes",
            ),
            "nova-keynote" => (
                "Stage and presenter cues match",
                "Attach the rehearsal playback log",
            ),
            "tidal-core" => (
                "Current direction survives the date line",
                "Replay the buoy track from 179 E to 179 W",
            ),
            "night-rail" => (
                "Overnight stops keep their service day",
                "Attach the trip spanning midnight",
            ),
            "star-vault" => (
                "One ID per star across overlapping fields",
                "Match both field catalogs at the seam",
            ),
            "reef-atlas" => (
                "Depth tiles agree along shared edges",
                "Compare adjacent tiles at low tide",
            ),
            "port-flow" => (
                "No berth has overlapping reservations",
                "Replay two ships requesting the same slot",
            ),
            "lumen-dome" => (
                "Stars align across projector seams",
                "Attach the edge calibration frame",
            ),
            "solar-time" => (
                "Contact times remain ordered across midnight",
                "Attach the polar station timeline",
            ),
            "cloud-gap" => (
                "Missing forecasts use the camera fallback",
                "Attach a gap and its ground observation",
            ),
            "lens-array" => (
                "Exposure checksums match the source frames",
                "Compare the dark frames at dusk and dawn",
            ),
            "umbra-map" => (
                "The shadow track crosses the date line once",
                "Attach both contour endpoints",
            ),
            "ring-stack" => (
                "All 12 stations blend without a seam",
                "Compare brightness along all tile edges",
            ),
            "corona-web" => (
                "The mosaic loads offline",
                "Attach the cold cache replay in offline mode",
            ),
            "beat-grid" => (
                "Tempo ramps preserve bar boundaries",
                "Replay the bridge from 92 to 136 BPM",
            ),
            "stage-mix" => (
                "Vocals survive a mono downmix",
                "Attach the isolated vocal meter trace",
            ),
            "light-cues" => (
                "All dimmers close on blackout",
                "Capture the final lighting frame",
            ),
            "lyric-sync" => (
                "Captions land on the downbeat",
                "Attach the offset log for all six languages",
            ),
            "live-cast" => (
                "No audio gaps on a bitrate switch",
                "Compare timestamps across the chorus switch",
            ),
            "encore-cut" => (
                "All chapters seek with matching subtitles",
                "Attach a seek trace for every language",
            ),
            "delta-log" => (
                "Resume emits each write exactly once",
                "Compare tail offsets across a disconnect",
            ),
            "base-copy" => (
                "Resumed pages match the source",
                "Attach hashes around the torn page",
            ),
            "key-remap" => (
                "Every key maps back to one source",
                "Round-trip the colliding keys on shard 31",
            ),
            "row-audit" => (
                "Null and empty rows remain distinct",
                "Attach the mismatched row sample and rerun",
            ),
            "read-trial" => (
                "Shadow reads match the primary",
                "Compare reads during a replica delay",
            ),
            "zone-flip" => (
                "All 64 shards agree after rollback",
                "Reconcile the final write on both primaries",
            ),
            "sky-mesh" => (
                "The same seed produces identical islands",
                "Attach two independent terrain hashes",
            ),
            "cloud-nav" => (
                "A return path exists after the wind turns",
                "Replay the longest return flight",
            ),
            "rune-pack" => (
                "One reward per simultaneous claim",
                "Attach both claims and the single receipt",
            ),
            "world-sim" => (
                "Peers agree at different frame rates",
                "Compare both simulation hashes at tick 6144",
            ),
            "co-op-test" => (
                "Reconnect preserves inventory exactly once",
                "Attach inventories before and after rejoining",
            ),
            "isle-gate" => (
                "128 explorers land in unique places",
                "Attach the spawn occupancy map",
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
