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
        if let Some(local) = &self.local {
            let i = self
                .role_pool()
                .iter()
                .position(|r| r.handle == role.handle)
                .unwrap_or(0);
            return TaskName {
                short: local.profile.task(super::Language::En, i),
                title: local.profile.detail(super::Language::En, i),
            };
        }
        if let Some(task) = self.project().and_then(|p| p.task(role.handle)) {
            return task;
        }
        let (short, title) = match (self.id.as_str(), role.handle) {
            ("store-video", "@script") => {
                ("Write the script", "Explain the weekend deal on two mugs")
            }
            ("store-video", "@keyframe") => (
                "Draw the mugs",
                "Draw the pair of mugs for the opening shot",
            ),
            ("store-video", "@motion") => (
                "Edit the video",
                "Edit the sale video and hold the final price",
            ),
            ("store-video", "@score") => ("Mix the music", "Mix the score around the narration"),
            ("store-video", "@web-stage") => {
                ("Set up playback", "Sync playback with page scrolling")
            }
            ("store-video", "@master-qa") => {
                ("Check the video", "Verify audio levels and frame timing")
            }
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
            (_, "@storyboard") => ("Plan the shots", "Plan transitions between scenes"),
            (_, "@voice-vo") => ("Record narration", "Align narration with picture cuts"),
            (_, "@copy-deck") => ("Write sale copy", "Edit the product launch page"),
            (_, "@brief") => ("Agree on a goal", "Agree on audience and key message"),
            (_, "@lookdev") => ("Light the scene", "Match lighting across shots"),
            (_, "@vfx-comp") => ("Combine layers", "Blend visual effects into footage"),
            (_, "@shader-fx") => ("Match colors", "Match the player to the master"),
            (_, "@lufs-gate") => ("Check volume", "Verify broadcast loudness targets"),
            (_, "@hero-art") => ("Draw the cover", "Prepare artwork for large displays"),
            (_, "@trailer") => ("Cut a trailer", "Cut a short preview for social feeds"),
            (_, "@sfx-stem") => ("Add sounds", "Mix interaction sound effects"),
            (_, "@subtitles") => ("Time subtitles", "Align translated captions with speech"),
            (_, "@cdn-edge") => ("Stream the video", "Package adaptive streaming renditions"),
            (_, "@clearance") => ("Check rights", "Check licensing for each source clip"),
            (_, "@matte") => ("Draw the shop", "Extend the background beyond the set"),
            (_, "@sound-edit") => ("Clean up speech", "Remove room noise between spoken lines"),
            (_, "@delivery") => ("Test on a phone", "Review the export on a second display"),
            (_, "@research") => ("Ask viewers", "Summarize audience interviews"),
            _ => (role.title, role.title),
        };
        TaskName { short, title }
    }

    pub fn check_scenario(&self, stage: PipelineStage) -> CheckScenario {
        if let Some(local) = &self.local {
            return local.profile.check();
        }
        use PipelineStage::*;
        if let Some(check) = self.project().and_then(|p| p.check(stage)) {
            return check;
        }
        let (command, problem, recovery) = match (self.id.as_str(), stage) {
            ("store-video", CoreEngine) => (
                "check-frame --safe-area",
                "Title outside the safe area",
                "Reframe the title inside the delivery margins.",
            ),
            ("store-video", ApiSdk) => (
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
