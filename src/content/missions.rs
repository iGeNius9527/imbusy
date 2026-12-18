use super::{
    CodeLang,
    modality::{AgentModality, MissionKind},
};

/// The 5 macro causal waves of a coordinated multi-agent sprint or production pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PipelineStage {
    SpecArch = 0,
    CoreEngine = 1,
    ApiSdk = 2,
    UiDocs = 3,
    QaInfra = 4,
}

impl PipelineStage {
    pub const ALL: [Self; 5] = [
        Self::SpecArch,
        Self::CoreEngine,
        Self::ApiSdk,
        Self::UiDocs,
        Self::QaInfra,
    ];

    pub fn short_name(self) -> &'static str {
        match self {
            Self::SpecArch => "SPEC",
            Self::CoreEngine => "CORE",
            Self::ApiSdk => "API/SDK",
            Self::UiDocs => "UI/DOCS",
            Self::QaInfra => "QA/SHIP",
        }
    }

    pub fn studio_short_name(self, kind: MissionKind) -> &'static str {
        match (kind, self) {
            (MissionKind::Engineering, _) => self.short_name(),
            (MissionKind::MultimodalStudio, Self::SpecArch) => "SCRIPT",
            (MissionKind::MultimodalStudio, Self::CoreEngine) => "VISUAL",
            (MissionKind::MultimodalStudio, Self::ApiSdk) => "AV-SYN",
            (MissionKind::MultimodalStudio, Self::UiDocs) => "WEB/UX",
            (MissionKind::MultimodalStudio, Self::QaInfra) => "MASTER",
        }
    }

    pub fn next_downstream(self) -> Self {
        match self {
            Self::SpecArch => Self::CoreEngine,
            Self::CoreEngine => Self::ApiSdk,
            Self::ApiSdk => Self::UiDocs,
            Self::UiDocs => Self::QaInfra,
            Self::QaInfra => Self::CoreEngine,
        }
    }
}

/// A specialized specialist role within the simulated engineering or multimodal studio team.
#[derive(Debug, Clone, Copy)]
pub struct RoleSpec {
    pub handle: &'static str,
    pub title: &'static str,
    pub stage: PipelineStage,
    pub modality: AgentModality,
    pub primary_lang: CodeLang,
    pub prefers_docs: bool,
}

/// Twenty distinct software startup engineering roles (`AgentModality::Code`).
pub const STARTUP_ROLES: &[RoleSpec] = &[
    RoleSpec {
        handle: "@arch",
        title: "Staff Architect",
        stage: PipelineStage::SpecArch,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@core-rs",
        title: "Core Systems",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Rust,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@api-go",
        title: "RPC Gateway",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Go,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@web-ts",
        title: "Frontend Console",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Code,
        primary_lang: CodeLang::TypeScript,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@qa-fuzz",
        title: "Verification & Fuzz",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Python,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@storage",
        title: "Storage Engine",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Rust,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@sdk-py",
        title: "Python SDK",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Python,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@kernel-cc",
        title: "SIMD / CUDA Kernel",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Cpp,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@sre-infra",
        title: "Cloud & Mesh SRE",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Shell,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@proto-idl",
        title: "Wire Contracts",
        stage: PipelineStage::SpecArch,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Proto,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@zig-io",
        title: "Async I/O Runtime",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Zig,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@data-sql",
        title: "Query & Indexing",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Sql,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@docs-rfc",
        title: "Tech Specs & Docs",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@sec-audit",
        title: "Security Eng",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@mac-swift",
        title: "Native Desktop",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Swift,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@edge-kt",
        title: "Mobile & Edge SDK",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Kotlin,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@gpu-wgsl",
        title: "Compute Shaders",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Wgsl,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@perf-bench",
        title: "Latency Benchmarks",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Rust,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@dx-cli",
        title: "Developer CLI",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Code,
        primary_lang: CodeLang::TypeScript,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@release",
        title: "Release & Canary",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Shell,
        prefers_docs: false,
    },
];

/// Twenty-four cross-modal studio roles (`Text` → `Image` → `Video` + `Audio` → `Code` → `Master QA`)
/// demonstrating seamless multi-modal agent orchestration on the exact same causal DAG!
pub const MULTIMODAL_STUDIO_ROLES: &[RoleSpec] = &[
    RoleSpec {
        handle: "@script",
        title: "Lead Screenwriter",
        stage: PipelineStage::SpecArch,
        modality: AgentModality::Text,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@keyframe",
        title: "Concept Keyframe",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Image,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@motion",
        title: "Cinema Video Gen",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Video,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@score",
        title: "Spatial Score & Foley",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Audio,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@web-stage",
        title: "Interactive WebGL Cut",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Code,
        primary_lang: CodeLang::TypeScript,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@master-qa",
        title: "Color & Loudness Gate",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Video,
        primary_lang: CodeLang::Shell,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@storyboard",
        title: "Storyboard Artist",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Image,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@voice-vo",
        title: "Voiceover Synthesis",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Audio,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@copy-deck",
        title: "Launch Copywriter",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Text,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@brief",
        title: "Creative Director",
        stage: PipelineStage::SpecArch,
        modality: AgentModality::Text,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@lookdev",
        title: "Lighting & LookDev",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Image,
        primary_lang: CodeLang::Wgsl,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@vfx-comp",
        title: "Shot Compositor",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Video,
        primary_lang: CodeLang::Python,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@shader-fx",
        title: "WGSL Post-FX",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Wgsl,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@lufs-gate",
        title: "Broadcast Audio QA",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Audio,
        primary_lang: CodeLang::Shell,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@hero-art",
        title: "Keynote Hero Visuals",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Image,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@trailer",
        title: "Teaser Sequence",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Video,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@sfx-stem",
        title: "UI Micro-SFX",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Audio,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@subtitles",
        title: "Multilingual Subs",
        stage: PipelineStage::UiDocs,
        modality: AgentModality::Text,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@cdn-edge",
        title: "HLS Stream Packager",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Code,
        primary_lang: CodeLang::Rust,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@research",
        title: "Audience Insights",
        stage: PipelineStage::SpecArch,
        modality: AgentModality::Text,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@clearance",
        title: "Media Rights",
        stage: PipelineStage::SpecArch,
        modality: AgentModality::Text,
        primary_lang: CodeLang::Markdown,
        prefers_docs: true,
    },
    RoleSpec {
        handle: "@matte",
        title: "Set Extensions",
        stage: PipelineStage::CoreEngine,
        modality: AgentModality::Image,
        primary_lang: CodeLang::Markdown,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@sound-edit",
        title: "Dialogue Editor",
        stage: PipelineStage::ApiSdk,
        modality: AgentModality::Audio,
        primary_lang: CodeLang::Shell,
        prefers_docs: false,
    },
    RoleSpec {
        handle: "@delivery",
        title: "Playback Checks",
        stage: PipelineStage::QaInfra,
        modality: AgentModality::Video,
        primary_lang: CodeLang::Shell,
        prefers_docs: false,
    },
];

/// A cohesive engineering or multi-modal creative production sprint shared across all running agents.
#[derive(Debug, Clone)]
pub struct MissionSpec {
    /// Set only for a local work session. The source path is discarded at import.
    pub local: Option<std::sync::Arc<crate::local::Plan>>,
    pub id: String,
    pub kind: MissionKind,
    /// Short 3–4 letter issue key prefix (e.g. `"NEB"`, `"VTX"`, `"LUM"`).
    pub ticket_prefix: String,
    pub company: String,
    pub repo_name: String,
    pub branch: String,
    pub sprint_goal: String,
    pub milestones: Vec<String>,
    pub artifacts: Vec<String>,
}

impl MissionSpec {
    pub fn development(&self) -> Option<crate::local::Software> {
        self.local.as_ref()?.software
    }

    pub fn is_software(&self) -> bool {
        self.id == "order-service" || self.development().is_some()
    }

    pub fn is_shift(&self) -> bool {
        self.local.as_ref().is_some_and(|p| p.software.is_none())
    }

    pub fn role_index(&self, role: RoleSpec) -> usize {
        self.role_pool()
            .iter()
            .position(|r| r.handle == role.handle)
            .unwrap_or(0)
    }

    pub fn role_at(&self, i: usize) -> RoleSpec {
        let roles = self.role_pool();
        let mut role = roles[i % roles.len()];
        if let Some(plan) = &self.local {
            role.stage = plan.stage_for(i);
            if let Some(software) = plan.software {
                software.role(i, &mut role);
            }
        }
        role
    }

    pub fn role_pool(&self) -> &'static [RoleSpec] {
        match self.kind {
            MissionKind::Engineering => super::atlas::ATLAS_ROLES,
            MissionKind::MultimodalStudio => MULTIMODAL_STUDIO_ROLES,
        }
    }
}

pub fn builtin_missions() -> Vec<MissionSpec> {
    let mut missions: Vec<_> = super::atlas::all_projects().map(|p| p.mission()).collect();
    missions.push(MissionSpec {
        local: None,
        id: "store-video".into(),
        kind: MissionKind::MultimodalStudio,
        ticket_prefix: "AD".into(),
        company: "Shop".into(),
        repo_name: "store-video".into(),
        branch: "promo/shop-video".into(),
        sprint_goal: "Make a short video for the weekend sale".into(),
        milestones: vec![
            "Explain the offer in one sentence".into(),
            "Draw a clear product shot".into(),
            "Edit the shop video and check the timing".into(),
            "Check that the offer is readable on a phone".into(),
        ],
        artifacts: vec![
            "scripts/weekend-sale.txt".into(),
            "art/mug-pair.png".into(),
            "video/weekend-sale.mp4".into(),
            "audio/weekend-music.wav".into(),
            "web/src/player/InteractiveFilmStage.tsx".into(),
            "audio/voiceover.flac".into(),
        ],
    });
    missions
}
