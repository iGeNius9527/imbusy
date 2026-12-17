//! Human-facing work items. A task belongs to a role within a mission, so it
//! keeps its name when the worker changes files, switches reports or retries.

use super::{MissionSpec, PipelineStage, RoleSpec};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskName {
    pub short: &'static str,
    pub title: &'static str,
}

impl TaskName {
    pub fn fitting(self, width: usize) -> &'static str {
        if crate::util::display_width(self.title) <= width {
            self.title
        } else {
            self.short
        }
    }
}

/// A simulated validation step before a dependent task may start.
#[derive(Clone, Copy, Debug)]
pub struct CheckScenario {
    pub command: &'static str,
    pub problem: &'static str,
    pub recovery: &'static str,
}

impl MissionSpec {
    pub fn task(&self, role: RoleSpec) -> TaskName {
        if let Some(task) = self.project().and_then(|p| p.task(role.handle)) {
            return task;
        }
        let (short, title) = match (self.id.as_str(), role.handle) {
            ("nebula-db", "@arch") => ("Log format", "Define the write-ahead log format"),
            ("nebula-db", "@core-rs") => ("Batch writes", "Batch log writes with checksums"),
            ("nebula-db", "@api-go") => ("Snapshot sync", "Resume interrupted snapshot streams"),
            ("nebula-db", "@web-ts") => ("Replica health", "Show replication lag by region"),
            ("nebula-db", "@qa-fuzz") => ("Failover tests", "Check for lost writes after failover"),
            ("nebula-db", "@storage") => ("Crash recovery", "Replay the log after a crash"),
            ("nebula-db", "@sdk-py") => ("Client retries", "Retry reads after a leader change"),
            ("nebula-db", "@kernel-cc") => ("Vector search", "Accelerate vector distance scoring"),
            ("nebula-db", "@sre-infra") => ("Lag alerts", "Alert on stalled replica catch-up"),
            ("nebula-db", "@proto-idl") => ("Wire format", "Version the replication protocol"),
            ("nebula-db", "@data-sql") => ("Index rebuild", "Rebuild vector index partitions"),

            ("vortex-llm", "@arch") => ("Token policy", "Define draft token acceptance rules"),
            ("vortex-llm", "@core-rs") => ("Prefix routing", "Route requests to cached prefixes"),
            ("vortex-llm", "@api-go") => ("Token stream", "Stream tokens with backpressure"),
            ("vortex-llm", "@web-ts") => ("Latency chart", "Chart time to first token"),
            ("vortex-llm", "@qa-fuzz") => ("Output parity", "Compare draft and baseline output"),
            ("vortex-llm", "@storage") => ("Cache eviction", "Reclaim idle attention cache pages"),
            ("vortex-llm", "@sdk-py") => ("Batch verifier", "Verify speculative token batches"),
            ("vortex-llm", "@kernel-cc") => ("Paged attention", "Fuse paged attention reductions"),

            ("pulse-pay", "@arch") => ("Retry policy", "Define duplicate payment handling"),
            ("pulse-pay", "@core-rs") => ("Ledger posting", "Post balanced ledger entries"),
            ("pulse-pay", "@api-go") => ("Risk scoring", "Score settlement risk in real time"),
            ("pulse-pay", "@web-ts") => ("Dispute review", "Review flagged transfers by risk"),
            ("pulse-pay", "@qa-fuzz") => ("Balance checks", "Reconcile balances after a retry"),
            ("pulse-pay", "@storage") => ("Deduplication", "Persist payment idempotency keys"),
            ("pulse-pay", "@sdk-py") => ("Refunds", "Expose partial refunds in Python"),
            ("pulse-pay", "@data-sql") => ("Reconciliation", "Reconcile hourly clearing totals"),

            ("aether-canvas", "@arch") => ("Merge rules", "Specify concurrent layer moves"),
            ("aether-canvas", "@core-rs") => ("Layer merging", "Merge concurrent scene edits"),
            ("aether-canvas", "@api-go") => ("Room sync", "Relay scene changes between peers"),
            ("aether-canvas", "@web-ts") => ("Live cursors", "Show collaborator cursor positions"),
            ("aether-canvas", "@qa-fuzz") => ("Offline edits", "Test merging after offline edits"),
            ("aether-canvas", "@storage") => ("Edit history", "Compact the scene operation log"),
            ("aether-canvas", "@gpu-wgsl") => {
                ("Tile rendering", "Redraw only changed canvas tiles")
            }

            ("hyperion-mesh", "@arch") => ("Trust policy", "Define identity renewal rules"),
            ("hyperion-mesh", "@core-rs") => {
                ("Cert rotation", "Rotate certificates without downtime")
            }
            ("hyperion-mesh", "@api-go") => {
                ("Route updates", "Distribute incremental route changes")
            }
            ("hyperion-mesh", "@web-ts") => ("Service map", "Map service traffic and latency"),
            ("hyperion-mesh", "@qa-fuzz") => ("Packet loss", "Measure recovery after packet loss"),
            ("hyperion-mesh", "@zig-io") => {
                ("Socket proxy", "Forward traffic without extra copies")
            }

            ("sentinel-sec", "@arch") => ("Access policy", "Define sandbox access boundaries"),
            ("sentinel-sec", "@core-rs") => {
                ("File isolation", "Isolate each job's temporary files")
            }
            ("sentinel-sec", "@api-go") => ("Build records", "Attach provenance to build outputs"),
            ("sentinel-sec", "@web-ts") => ("Audit timeline", "Display denied operations by job"),
            ("sentinel-sec", "@qa-fuzz") => ("Policy tests", "Test sandbox permission boundaries"),
            ("sentinel-sec", "@sdk-py") => {
                ("Policy builder", "Validate policies before submission")
            }

            ("lumina-film", "@script") => ("Opening scene", "Write the sixty-second launch script"),
            ("lumina-film", "@keyframe") => ("Hero keyframe", "Compose the opening hero frame"),
            ("lumina-film", "@motion") => ("Reveal shot", "Render the product reveal at 24 fps"),
            ("lumina-film", "@score") => ("Spatial mix", "Mix the score around the narration"),
            ("lumina-film", "@web-stage") => ("Film player", "Sync playback with page scrolling"),
            ("lumina-film", "@master-qa") => {
                ("Final master", "Verify audio levels and frame timing")
            }
            ("nova-keynote", "@script") => ("Keynote story", "Write the product demo narrative"),
            ("nova-keynote", "@keyframe") => ("Launch artwork", "Compose keynote title artwork"),
            ("nova-keynote", "@motion") => ("Demo reel", "Composite the 60 fps demo reel"),
            ("nova-keynote", "@score") => ("Walk-on music", "Time music cues to speaker entrances"),
            ("nova-keynote", "@web-stage") => ("Live slides", "Synchronize slides with the stage"),
            ("nova-keynote", "@master-qa") => ("Rehearsal", "Verify playback on the stage display"),

            // Shared roles also give custom missions meaningful, stable names.
            (_, "@arch") => ("Design review", "Document interface guarantees"),
            (_, "@core-rs") => ("Batch processing", "Bound memory use in batch processing"),
            (_, "@api-go") => ("Stream handling", "Handle interrupted client streams"),
            (_, "@web-ts") => ("Live dashboard", "Refresh the dashboard incrementally"),
            (_, "@qa-fuzz") => ("Failure tests", "Test recovery from partial failures"),
            (_, "@storage") => ("Data recovery", "Restore the last consistent snapshot"),
            (_, "@sdk-py") => ("Python client", "Handle timeouts in the Python client"),
            (_, "@kernel-cc") => ("GPU batching", "Batch parallel compute requests"),
            (_, "@sre-infra") => ("Canary rollout", "Pause rollout on elevated errors"),
            (_, "@proto-idl") => ("Schema review", "Check wire schema compatibility"),
            (_, "@zig-io") => ("Async I/O", "Coalesce asynchronous writes"),
            (_, "@data-sql") => ("Query tuning", "Remove full scans from reports"),
            (_, "@docs-rfc") => ("Upgrade guide", "Document migration and rollback"),
            (_, "@sec-audit") => ("Access review", "Review service account permissions"),
            (_, "@mac-swift") => ("Desktop sync", "Resume sync after the Mac wakes"),
            (_, "@edge-kt") => ("Offline queue", "Replay queued actions on reconnect"),
            (_, "@gpu-wgsl") => ("GPU rendering", "Reuse buffers between frames"),
            (_, "@perf-bench") => ("Load testing", "Measure tail latency under load"),
            (_, "@dx-cli") => ("CLI diagnostics", "Explain failed configuration checks"),
            (_, "@field-rfc") => (
                "Field notes",
                "Collect operating constraints from partner teams",
            ),
            (_, "@oracle-rs") => (
                "Reference model",
                "Compare outputs to the reference implementation",
            ),
            (_, "@compat-go") => ("Older clients", "Replay responses with the previous client"),
            (_, "@a11y-ts") => ("Screen reader", "Announce changes without stealing focus"),
            (_, "@release") => ("Rollback drill", "Rehearse rollback before release"),
            (_, "@storyboard") => ("Shot sequence", "Plan transitions between scenes"),
            (_, "@voice-vo") => ("Voiceover", "Align narration with picture cuts"),
            (_, "@copy-deck") => ("Launch copy", "Edit the product launch page"),
            (_, "@brief") => ("Creative brief", "Agree on audience and key message"),
            (_, "@lookdev") => ("Lighting pass", "Match lighting across shots"),
            (_, "@vfx-comp") => ("Compositing", "Blend visual effects into footage"),
            (_, "@shader-fx") => ("Color grading", "Match the player to the master"),
            (_, "@lufs-gate") => ("Loudness check", "Verify broadcast loudness targets"),
            (_, "@hero-art") => ("Cover image", "Prepare artwork for large displays"),
            (_, "@trailer") => ("Teaser cut", "Cut a short preview for social feeds"),
            (_, "@sfx-stem") => ("Interface audio", "Mix interaction sound effects"),
            (_, "@subtitles") => ("Subtitles", "Align translated captions with speech"),
            (_, "@cdn-edge") => ("Stream delivery", "Package adaptive streaming renditions"),
            (_, "@clearance") => ("Clip rights", "Check licensing for each source clip"),
            (_, "@matte") => ("Set extension", "Extend the background beyond the set"),
            (_, "@sound-edit") => ("Dialogue edit", "Remove room noise between spoken lines"),
            (_, "@delivery") => ("Playback check", "Review the export on a second display"),
            (_, "@research") => ("Audience study", "Summarize audience interviews"),
            _ => (role.title, role.title),
        };
        TaskName { short, title }
    }

    pub fn check_scenario(&self, stage: PipelineStage) -> CheckScenario {
        use PipelineStage::*;
        if let Some(check) = self.project().and_then(|p| p.check(stage)) {
            return check;
        }
        let (command, problem, recovery) = match (self.id.as_str(), stage) {
            ("nebula-db", CoreEngine) => (
                "cargo test wal_replay",
                "Checksum mismatch after replay",
                "Recompute the checksum after the final write.",
            ),
            ("nebula-db", ApiSdk) => (
                "go test ./gateway -run TestResume",
                "Snapshot offset skipped a chunk",
                "Resume from the last acknowledged chunk.",
            ),
            ("vortex-llm", CoreEngine) => (
                "cargo test prefix_route",
                "Stale cache entry selected",
                "Drop expired prefixes before routing.",
            ),
            ("vortex-llm", ApiSdk) => (
                "go test ./stream -run TestCancel",
                "Stream stayed open after cancel",
                "Close the stream when the client disconnects.",
            ),
            ("pulse-pay", CoreEngine) => (
                "cargo test duplicate_payment",
                "Duplicate debit on replay",
                "Reuse the original payment key on retry.",
            ),
            ("pulse-pay", ApiSdk) => (
                "go test ./risk -run TestLateEvent",
                "Late event changed a final score",
                "Ignore events older than the final decision.",
            ),
            ("aether-canvas", CoreEngine) => (
                "cargo test concurrent_move",
                "Layer order diverged after merge",
                "Break equal timestamps by author ID.",
            ),
            ("aether-canvas", ApiSdk) => (
                "go test ./relay -run TestReconnect",
                "Peer missed edits on reconnect",
                "Replay changes since the last acknowledgement.",
            ),
            ("hyperion-mesh", CoreEngine) => (
                "cargo test renew_identity",
                "Certificate chain expired",
                "Refresh the certificate before switching traffic.",
            ),
            ("hyperion-mesh", ApiSdk) => (
                "go test ./xds -run TestRouteUpdate",
                "Route version out of date",
                "Refresh the base version before applying changes.",
            ),
            ("sentinel-sec", CoreEngine) => (
                "cargo test temp_cleanup",
                "Temporary files outlived the job",
                "Run cleanup on the cancellation path.",
            ),
            ("sentinel-sec", ApiSdk) => (
                "go test ./attest -run TestManifest",
                "Missing artifact digest",
                "Regenerate the manifest from the final output.",
            ),
            ("lumina-film" | "nova-keynote", CoreEngine) => (
                "check-frame --safe-area",
                "Title outside the safe area",
                "Reframe the title inside the delivery margins.",
            ),
            ("lumina-film" | "nova-keynote", ApiSdk) => (
                "check-timing --sync",
                "Audio drifts by two frames",
                "Align the source timecodes and render again.",
            ),
            _ => (
                "check-contract --compat",
                "Missing required field",
                "Restore the required field in the specification.",
            ),
        };
        CheckScenario {
            command,
            problem,
            recovery,
        }
    }
}
