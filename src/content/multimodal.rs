//! Static `.rodata` corpus for Multi-Modal (`Text`, `Image`, `Video`, `Audio`) Studio Agents.
//!
//! Zero runtime file I/O, zero allocations for static slices, and deterministic procedural seeds
//! for terminal half-block (`▀`) image previews, filmstrip shot timelines, and stereo waveforms.

#[derive(Debug, Clone, Copy)]
pub struct TextScriptTask {
    pub default_path: &'static str,
    pub prompt: &'static str,
    pub words: u32,
    pub sections: u8,
    pub blocks: &'static [(Option<&'static str>, &'static str)],
}

#[derive(Debug, Clone, Copy)]
pub struct ImageSynthTask {
    pub default_path: &'static str,
    pub prompt: &'static str,
    pub negative_prompt: &'static str,
    pub sampler: &'static str,
    pub width: u16,
    pub height: u16,
    pub steps: u8,
    pub palette_id: u8,
    pub caption: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct VideoRenderTask {
    pub default_path: &'static str,
    pub prompt: &'static str,
    pub fps: u8,
    pub frames: u16,
    pub secs_tenths: u16,
    pub shots: &'static [(&'static str, u8)],
}

#[derive(Debug, Clone, Copy)]
pub struct AudioSynthTask {
    pub default_path: &'static str,
    pub prompt: &'static str,
    pub khz: u8,
    pub lufs_tenths: i16,
    pub secs_tenths: u16,
    pub stems: &'static [(&'static str, u8)],
}

pub const TEXT_SCRIPT_TASKS: &[TextScriptTask] = &[
    TextScriptTask {
        default_path: "scripts/weekend-sale.txt",
        prompt: "Write a short invitation to our weekend sale.",
        words: 42,
        sections: 3,
        blocks: &[
            (
                Some("Opening"),
                "A shopper lifts a blue mug from the shelf.",
            ),
            (
                Some("Offer"),
                "Pick any two mugs this weekend and get the second at half price.",
            ),
            (
                Some("Closing"),
                "Keep both mugs and the Sunday closing time on screen.",
            ),
        ],
    },
    TextScriptTask {
        default_path: "briefs/shop-video.md",
        prompt: "Check the wording of the mug offer against {artifact}.",
        words: 38,
        sections: 2,
        blocks: &[
            (
                Some("Offer"),
                "The discount applies to the second mug. Keep the first at full price.",
            ),
            (Some("Timing"), "Run the offer on Saturday and Sunday only."),
        ],
    },
];

pub const IMAGE_SYNTH_TASKS: &[ImageSynthTask] = &[
    ImageSynthTask {
        default_path: "art/mug-pair.png",
        prompt: "Illustrate two mugs on the shop counter with space for the sale price",
        negative_prompt: "crowded shelves, illegible signs",
        sampler: "illustration",
        width: 1080,
        height: 1920,
        steps: 24,
        palette_id: 1,
        caption: "Product shot ready for the editor",
    },
    ImageSynthTask {
        default_path: "art/window-display.png",
        prompt: "Show the shop window in morning light with a pair of blue mugs",
        negative_prompt: "reflections over the price",
        sampler: "illustration",
        width: 1080,
        height: 1920,
        steps: 20,
        palette_id: 2,
        caption: "Shop window ready for the closing shot",
    },
];

pub const VIDEO_RENDER_TASKS: &[VideoRenderTask] = &[VideoRenderTask {
    default_path: "video/weekend-sale.mp4",
    prompt: " from {artifact}. Hold the offer on screen long enough to read.",
    fps: 24,
    frames: 192,
    secs_tenths: 80,
    shots: &[
        ("Open on the mug display", 0),
        ("Bring the second mug into view", 1),
        ("Hold the price and weekend dates", 2),
    ],
}];

pub const AUDIO_SYNTH_TASKS: &[AudioSynthTask] = &[
    AudioSynthTask {
        default_path: "audio/weekend-music.wav",
        prompt: "Match soft piano notes to the two mugs in {artifact}.",
        khz: 48,
        lufs_tenths: -140,
        secs_tenths: 80,
        stems: &[
            ("STEM-A │ Analog Prophet Arp (96 BPM)", 1),
            ("STEM-B │ Warm Sub-Bass & Felt Piano", 3),
            ("MASTER │ True-Peak -1.1 dBTP · -14.0 LUFS", 5),
        ],
    },
    AudioSynthTask {
        default_path: "audio/voiceover.flac",
        prompt: "Synthesize studio voiceover narration from {artifact} with natural breath pacing & room tone match",
        khz: 48,
        lufs_tenths: -160,
        secs_tenths: 80,
        stems: &[
            ("VO-DRY │ Studio Condenser Close-Mic", 2),
            ("FOLEY  │ Subtle Tape & Mechanical Click", 4),
            ("MASTER │ Broadcast Dialogue Gate ✓", 6),
        ],
    },
];

use super::{AgentModality, MissionSpec, RoleSpec};

impl RoleSpec {
    pub(crate) fn studio_sample(self, modality: AgentModality) -> usize {
        usize::from(match modality {
            AgentModality::Text => self.handle != "@script",
            AgentModality::Image => matches!(self.handle, "@lookdev" | "@matte" | "@hero-art"),
            AgentModality::Audio => matches!(self.handle, "@voice-vo" | "@sound-edit"),
            _ => false,
        })
    }
}

impl MissionSpec {
    pub fn output_file(&self, role: RoleSpec) -> &str {
        if role.modality == AgentModality::Code {
            self.work_sample(role).1
        } else {
            self.studio_file(role, role.modality)
        }
    }

    /// The writer, artist and editor see their actual deliverable even
    /// before the first handoff. A review copy has a separate destination.
    pub(crate) fn studio_file(&self, role: RoleSpec, modality: AgentModality) -> &str {
        if modality == role.modality {
            match role.handle {
                "@storyboard" => return "art/storyboard.png",
                "@voice-vo" => return "audio/voiceover.flac",
                "@copy-deck" => return "copy/sale-page.txt",
                "@brief" => return "briefs/shop-video.md",
                "@lookdev" => return "art/lighting.png",
                "@vfx-comp" => return "video/composite.mp4",
                "@lufs-gate" => return "audio/level-check.wav",
                "@hero-art" => return "art/cover.png",
                "@trailer" => return "video/teaser.mp4",
                "@sfx-stem" => return "audio/effects.wav",
                "@subtitles" => return "copy/subtitles.txt",
                "@clearance" => return "copy/permissions.txt",
                "@research" => return "copy/viewer-notes.txt",
                "@matte" => return "art/window-display.png",
                "@sound-edit" => return "audio/dialogue.wav",
                "@delivery" => return "video/phone-preview.mp4",
                "@master-qa" => return "video/review.mp4",
                _ => {}
            }
        }
        if let Some(path) = self
            .artifacts
            .iter()
            .find(|p| AgentModality::from_artifact_path(p) == modality)
        {
            return path;
        }
        let index = role.studio_sample(modality);
        match modality {
            AgentModality::Image => IMAGE_SYNTH_TASKS[index].default_path,
            AgentModality::Text => TEXT_SCRIPT_TASKS[index].default_path,
            AgentModality::Video => VIDEO_RENDER_TASKS[index].default_path,
            AgentModality::Audio => AUDIO_SYNTH_TASKS[index].default_path,
            AgentModality::Code => self.work_sample(role).1,
        }
    }
}
