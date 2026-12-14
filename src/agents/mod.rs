//! Layouts for the imbusy event stream. A layout changes how work is
//! inspected. It never chooses an executable or a remote service.
pub mod catalog;
pub mod chrome;

use ratatui::style::Color;

use crate::content::AgentModality;

pub use catalog::{ALL_PERSONAS, BUILTIN_PERSONAS, BuiltinPersona, MULTIMODAL_PERSONAS};
pub use chrome::{AgentChromeTelemetry, Transfer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Read,
    Edit,
    Write,
    Bash,
    Search,
}

/// The event format is independent of the summary shown above the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventFormat {
    Columns,
    Brief,
    Sequence,
    Evidence,
}

#[derive(Debug, Clone, Copy)]
pub struct PersonaSpec {
    pub layout: BuiltinPersona,
    pub id: &'static str,
    pub display_name: &'static str,
    pub description: &'static str,
    pub modality: AgentModality,
    pub glyph: &'static str,
    pub accent: Color,
    pub secondary: Color,
    pub models: &'static [&'static str],
    pub spinner_frames: &'static [&'static str],
    pub format: EventFormat,
}

fn find_in(catalog: &[PersonaSpec], query: &str) -> Option<usize> {
    let key = query.trim();
    catalog
        .iter()
        .position(|p| p.id.eq_ignore_ascii_case(key) || p.display_name.eq_ignore_ascii_case(key))
}

pub fn find_persona_index(query: &str) -> Option<usize> {
    find_in(BUILTIN_PERSONAS, query)
}

pub fn find_any_persona_index(query: &str) -> Option<usize> {
    find_in(ALL_PERSONAS, query)
}

pub fn find_persona_by_id(query: &str) -> Option<&'static PersonaSpec> {
    find_any_persona_index(query).map(|idx| &ALL_PERSONAS[idx])
}

pub fn default_persona_for_modality(modality: AgentModality, slot_seed: usize) -> usize {
    if modality == AgentModality::Code {
        return slot_seed % BUILTIN_PERSONAS.len();
    }
    ALL_PERSONAS
        .iter()
        .position(|p| p.modality == modality)
        .unwrap_or(slot_seed % BUILTIN_PERSONAS.len())
}
