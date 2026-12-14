//! Built-in read-only reports. Keep the engineering reports first so
//! seeded mission selection remains independent of the creative layouts.
use ratatui::style::Color;
use serde::{Deserialize, Serialize};

use super::{EventFormat, PersonaSpec};
use crate::content::AgentModality;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BuiltinPersona {
    Outline,
    Panel,
    Steps,
    Compact,
    Sidebar,
    Journal,
    Cards,
    Queue,
    Rail,
    Patch,
    Shell,
    Thread,
    Script,
    Image,
    Video,
    Audio,
}

pub const BUILTIN_PERSONAS: &[PersonaSpec] = ALL_PERSONAS_ARRAY.split_at(12).0;
pub const MULTIMODAL_PERSONAS: &[PersonaSpec] = ALL_PERSONAS_ARRAY.split_at(12).1;
pub const ALL_PERSONAS: &[PersonaSpec] = &ALL_PERSONAS_ARRAY;

const fn report(
    layout: BuiltinPersona,
    id: &'static str,
    name: &'static str,
    description: &'static str,
    glyph: &'static str,
    accent: Color,
    format: EventFormat,
) -> PersonaSpec {
    use BuiltinPersona::*;
    let modality = match layout {
        Script => AgentModality::Text,
        Image => AgentModality::Image,
        Video => AgentModality::Video,
        Audio => AgentModality::Audio,
        _ => AgentModality::Code,
    };
    PersonaSpec {
        layout,
        id,
        display_name: name,
        description,
        glyph,
        accent,
        format,
        modality,
        secondary: match format {
            EventFormat::Columns => Color::Rgb(151, 193, 251),
            EventFormat::Brief => Color::Rgb(176, 211, 144),
            EventFormat::Sequence => Color::Rgb(255, 191, 116),
            EventFormat::Evidence => Color::Rgb(196, 173, 235),
        },
        models: match modality {
            AgentModality::Code => &["sim-build", "sim-review", "sim-test"],
            AgentModality::Text => &["sim-prose", "sim-edit"],
            AgentModality::Image => &["sim-image", "sim-still"],
            AgentModality::Video => &["sim-motion", "sim-edit"],
            AgentModality::Audio => &["sim-stems", "sim-mix"],
        },
        spinner_frames: &["▁", "▃", "▅", "▇", "▅", "▃"],
    }
}

use BuiltinPersona::*;
use Color::Rgb;
use EventFormat::*;

const ALL_PERSONAS_ARRAY: [PersonaSpec; 16] = [
    report(
        Outline,
        "outline",
        "Work outline",
        "File reads, changes and checks",
        "≡",
        Rgb(246, 185, 109),
        Columns,
    ),
    report(
        Panel,
        "panel",
        "File detail",
        "Artifact, owner and branch",
        "▥",
        Rgb(177, 218, 121),
        Evidence,
    ),
    report(
        Steps,
        "steps",
        "Milestones",
        "Stage of the active assignment",
        "▰",
        Rgb(104, 212, 196),
        Sequence,
    ),
    report(
        Compact,
        "compact",
        "Short log",
        "Dense log with a small gutter",
        "∷",
        Rgb(240, 157, 169),
        Brief,
    ),
    report(
        Sidebar,
        "sidebar",
        "Task index",
        "Task sheet beside the event log",
        "▤",
        Rgb(250, 193, 127),
        Columns,
    ),
    report(
        Journal,
        "journal",
        "Field notes",
        "Numbered records and elapsed time",
        "§",
        Rgb(126, 205, 240),
        Sequence,
    ),
    report(
        Cards,
        "cards",
        "Check results",
        "Most recent command and outcome",
        "◇",
        Rgb(239, 171, 150),
        Evidence,
    ),
    report(
        Queue,
        "queue",
        "Dispatch",
        "Incoming work and pending handoffs",
        "⇄",
        Rgb(168, 215, 133),
        Columns,
    ),
    report(
        Rail,
        "rail",
        "Activity",
        "Recent events by category",
        "┆",
        Rgb(127, 208, 217),
        Sequence,
    ),
    report(
        Patch,
        "patch",
        "Change review",
        "Before and after source lines",
        "±",
        Rgb(191, 180, 251),
        Evidence,
    ),
    report(
        Shell,
        "shell",
        "Command log",
        "Recorded commands and exit status",
        "⌁",
        Rgb(240, 200, 115),
        Brief,
    ),
    report(
        Thread,
        "thread",
        "Handoffs",
        "Route from source to destination",
        "↳",
        Rgb(157, 199, 255),
        Sequence,
    ),
    report(
        Script,
        "script",
        "Script editor",
        "Scene notes and narration",
        "¶",
        Rgb(244, 197, 117),
        Columns,
    ),
    report(
        Image,
        "image",
        "Image preview",
        "Still frames and color studies",
        "◩",
        Rgb(237, 161, 201),
        Brief,
    ),
    report(
        Video,
        "video",
        "Video timeline",
        "Shot list and filmstrips",
        "▶",
        Rgb(115, 214, 220),
        Sequence,
    ),
    report(
        Audio,
        "audio",
        "Audio mix",
        "Stems and level meters",
        "♫",
        Rgb(161, 214, 139),
        Evidence,
    ),
];
