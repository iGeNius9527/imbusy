mod acceptance;
pub mod atlas;
pub mod demo;
pub mod docs;
pub mod lang;
pub mod missions;
pub mod modality;
pub mod multimodal;
pub mod snippets;
pub mod tasks;
pub mod thoughts;

pub use acceptance::Acceptance;
pub use demo::Language;
pub use docs::{ENGINEERING_DOCS, EngineeringDoc};
pub use lang::CodeLang;
pub use missions::{
    MULTIMODAL_STUDIO_ROLES, MissionSpec, PipelineStage, RoleSpec, STARTUP_ROLES, builtin_missions,
};
pub use modality::{AgentModality, MissionKind, ModalityTelemetry};
pub use multimodal::{
    AUDIO_SYNTH_TASKS, AudioSynthTask, IMAGE_SYNTH_TASKS, ImageSynthTask, TEXT_SCRIPT_TASKS,
    TextScriptTask, VIDEO_RENDER_TASKS, VideoRenderTask,
};
pub use snippets::{CODE_SNIPPETS, CodeSnippet};
pub use tasks::{CheckScenario, TaskName};
