//! First-class Multi-Modal Agent Capabilities & Domain-Native Telemetry Primitives.
//!
//! Decouples the simulation and collaboration bus from source-code-only assumptions so
//! Code, Text/Copywriting, Image, Video, and Audio agents share a single causal architecture.

use serde::{Deserialize, Serialize};

/// Primary output & execution modality of an autonomous agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentModality {
    /// Software engineering agents (polyglot code, unified diffs, compiler/test loops).
    #[default]
    Code,
    /// Structured text, screenplays, research synthesis, PRDs & copywriting agents.
    Text,
    /// Latent diffusion, keyframe concept art, UI mockups & texture synthesis agents.
    Image,
    /// Multi-shot motion generation, storyboard camera animation & video compositing agents.
    Video,
    /// Voiceover TTS, spatial foley, soundtrack stems & loudness mastering agents.
    Audio,
}

impl AgentModality {
    pub const ALL: [Self; 5] = [
        Self::Code,
        Self::Text,
        Self::Image,
        Self::Video,
        Self::Audio,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Text => "text",
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
        }
    }

    /// Compact 3–4 char uppercase tag for issue tables, Workflow ports, and Kanban cards.
    pub fn badge(self) -> &'static str {
        match self {
            Self::Code => "CODE",
            Self::Text => "TEXT",
            Self::Image => "IMG",
            Self::Video => "VID",
            Self::Audio => "AUD",
        }
    }

    /// Single-column terminal glyph representing this modality.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Code => "⌘",
            Self::Text => "¶",
            Self::Image => "◩",
            Self::Video => "▶",
            Self::Audio => "♫",
        }
    }

    /// Infers artifact modality from a file path or URI extension.
    pub fn from_artifact_path(path: &str) -> Self {
        let lower = path.to_ascii_lowercase();
        if lower.ends_with(".png")
            || lower.ends_with(".webp")
            || lower.ends_with(".exr")
            || lower.ends_with(".jpg")
        {
            Self::Image
        } else if lower.ends_with(".mp4") || lower.ends_with(".mov") || lower.ends_with(".webm") {
            Self::Video
        } else if lower.ends_with(".wav")
            || lower.ends_with(".flac")
            || lower.ends_with(".ogg")
            || lower.ends_with(".mp3")
        {
            Self::Audio
        } else if lower.ends_with(".txt")
            || lower.ends_with(".fountain")
            || lower.contains("script")
            || lower.contains("copy")
            || lower.contains("brief")
        {
            Self::Text
        } else {
            Self::Code
        }
    }
}

/// Team composition template of a [`crate::content::MissionSpec`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MissionKind {
    /// Software startup sprint staffed by the 12 simulated coding layouts (`STARTUP_ROLES`).
    #[default]
    Engineering,
    /// Cross-disciplinary AI media & product studio staffed across Text, Image, Video, Audio & Code.
    #[serde(alias = "multimodal", alias = "creative", alias = "studio")]
    MultimodalStudio,
}

/// Modality-native output metric replacing code-only `+added/-removed` assumptions in collaboration UIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalityTelemetry {
    CodeDiff {
        added: u32,
        removed: u32,
    },
    TextDraft {
        words: u32,
        sections: u8,
    },
    ImageCanvas {
        width: u16,
        height: u16,
        steps: u8,
    },
    VideoClip {
        frames: u16,
        fps: u8,
        secs_tenths: u16,
    },
    AudioMaster {
        khz: u8,
        lufs_tenths: i16,
        secs_tenths: u16,
    },
}

impl ModalityTelemetry {
    pub fn modality(self) -> AgentModality {
        match self {
            Self::CodeDiff { .. } => AgentModality::Code,
            Self::TextDraft { .. } => AgentModality::Text,
            Self::ImageCanvas { .. } => AgentModality::Image,
            Self::VideoClip { .. } => AgentModality::Video,
            Self::AudioMaster { .. } => AgentModality::Audio,
        }
    }

    /// Compact 1-token summary suitable for issue, workflow and kanban cells.
    pub fn compact_badge(self) -> String {
        match self {
            Self::CodeDiff { added, removed } => format!("+{added}/-{removed}"),
            Self::TextDraft { words, sections } => format!("{words}w · {sections}§"),
            Self::ImageCanvas {
                width,
                height,
                steps,
            } => format!("{width}×{height} · {steps}st"),
            Self::VideoClip {
                fps, secs_tenths, ..
            } => {
                format!("{:.1}s@{fps}fps", f32::from(secs_tenths) / 10.0)
            }
            Self::AudioMaster {
                khz,
                lufs_tenths,
                secs_tenths,
            } => format!(
                "{khz}kHz · {:.1}s ({:.1}LUFS)",
                f32::from(secs_tenths) / 10.0,
                f32::from(lufs_tenths) / 10.0
            ),
        }
    }
}
