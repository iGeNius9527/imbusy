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
    pub fn role_pool(&self) -> &'static [RoleSpec] {
        match self.kind {
            MissionKind::Engineering => super::atlas::ATLAS_ROLES,
            MissionKind::MultimodalStudio => MULTIMODAL_STUDIO_ROLES,
        }
    }
}

pub fn builtin_missions() -> Vec<MissionSpec> {
    let mut missions = vec![
        MissionSpec {
            id: "nebula-db".into(),
            kind: MissionKind::Engineering,
            ticket_prefix: "NEB".into(),
            company: "NebulaLabs".into(),
            repo_name: "nebula-db".into(),
            branch: "feat/zero-copy-raft-v2.4".into(),
            sprint_goal: "v2.4 Zero-Copy Raft WAL & SIMD Vector Index".into(),
            milestones: vec![
                "Lock 64B cache-aligned WAL frame header in RFC-042".into(),
                "Zero-copy mmap segment reader + CRC32C SIMD batching".into(),
                "Streaming gRPC SnapshotSync & TypeScript admin console".into(),
                "Jepsen partition fuzzing & p99 < 1.8ms benchmark gate".into(),
            ],
            artifacts: vec![
                "docs/rfc-042-zero-copy-wal.md".into(),
                "crates/wal/src/segment.rs".into(),
                "crates/vector/src/hnsw_simd.rs".into(),
                "proto/nebula/raft/v3/replication.proto".into(),
                "pkg/gateway/replication_stream.go".into(),
                "console/src/hooks/useClusterTopology.ts".into(),
                "python/tests/test_linearizability_fuzz.py".into(),
                "sql/migrations/20261207_hnsw_partitions.sql".into(),
            ],
        },
        MissionSpec {
            id: "vortex-llm".into(),
            kind: MissionKind::Engineering,
            ticket_prefix: "VTX".into(),
            company: "VortexAI".into(),
            repo_name: "vortex-runtime".into(),
            branch: "feat/eagle3-paged-kv".into(),
            sprint_goal: "Speculative Decoding Router & Paged FP8 KV-Cache".into(),
            milestones: vec![
                "Finalize draft-tree verification token acceptance spec".into(),
                "FP8 paged KV-cache warp reduction CUDA/C++ kernel".into(),
                "Rust radix-prefix token router and streaming SSE endpoint".into(),
                "Multi-node throughput soak test (4,800 tok/s cluster)".into(),
            ],
            artifacts: vec![
                "docs/adr-019-radix-kv-eviction.md".into(),
                "csrc/kernels/paged_kv_fp8.cu".into(),
                "crates/router/src/radix_scheduler.rs".into(),
                "vortex/engine/speculative_verifier.py".into(),
                "pkg/controlplane/autoscale_pool.go".into(),
                "dashboard/src/components/TokenLatencyFlame.tsx".into(),
                "deploy/k8s/gpu-canary-rollout.sh".into(),
            ],
        },
        MissionSpec {
            id: "pulse-pay".into(),
            kind: MissionKind::Engineering,
            ticket_prefix: "PLS".into(),
            company: "PulseFin".into(),
            repo_name: "pulse-ledger".into(),
            branch: "feat/double-entry-fastpath".into(),
            sprint_goal: "Sub-Millisecond Double-Entry Clearing & Fraud Scoring".into(),
            milestones: vec![
                "Idempotency state-machine & ISO-20022 wire contract".into(),
                "Lock-free tiger-style batch ledger commit loop".into(),
                "Kotlin mobile settlement SDK & React live risk triage UI".into(),
                "Deterministic crash-recovery & SOX audit attestation".into(),
            ],
            artifacts: vec![
                "proto/clearing/v2/settlement.proto".into(),
                "crates/ledger/src/batch_commit.rs".into(),
                "services/risk/stream_scorer.go".into(),
                "sdk-kotlin/src/main/kotlin/PulseClient.kt".into(),
                "sql/reconcile_hourly_balances.sql".into(),
                "web/src/features/risk/LiveDecisionFeed.tsx".into(),
                "docs/security/zero-trust-mtls-audit.md".into(),
            ],
        },
        MissionSpec {
            id: "aether-canvas".into(),
            kind: MissionKind::Engineering,
            ticket_prefix: "AET".into(),
            company: "AetherWorks".into(),
            repo_name: "aether-studio".into(),
            branch: "feat/webgpu-crdt-scene".into(),
            sprint_goal: "Local-First WebGPU Vector Studio & Delta-CRDT Sync".into(),
            milestones: vec![
                "Fractional-index CRDT tree move conflict proof".into(),
                "WGSL compute tile SDF rasterizer at 120Hz".into(),
                "Rust->WASM scene graph bridge & Swift Metal shell".into(),
                "10,000-cursor multiplayer stress soak & memory budget".into(),
            ],
            artifacts: vec![
                "shaders/sdf_tile_raster.wgsl".into(),
                "crates/crdt/src/oplog_merge.rs".into(),
                "packages/canvas/src/gpu/RenderGraph.ts".into(),
                "macos/AetherHost/MetalSurfaceActor.swift".into(),
                "services/sync-relay/room_hub.go".into(),
                "docs/rfc-031-causal-tree-compaction.md".into(),
            ],
        },
        MissionSpec {
            id: "hyperion-mesh".into(),
            kind: MissionKind::Engineering,
            ticket_prefix: "HYP".into(),
            company: "HyperionCloud".into(),
            repo_name: "hyperion-dataplane".into(),
            branch: "feat/io-uring-mtls-splice".into(),
            sprint_goal: "Zero-Trust eBPF/io_uring Service Mesh & Control Plane".into(),
            milestones: vec![
                "SPIFFE workload identity x509 rotation specification".into(),
                "Zig io_uring zero-copy socket splice proxy core".into(),
                "Go xDS delta-config control plane & CLI topology inspector".into(),
                "Chaos packet-loss soak & p999 tail latency audit".into(),
            ],
            artifacts: vec![
                "dataplane/src/uring_splice.zig".into(),
                "crates/tls/src/spiffe_verifier.rs".into(),
                "controlplane/xds/delta_distributor.go".into(),
                "ui/src/views/ServiceTopologyMap.tsx".into(),
                "docs/benchmarks/proxy-tail-latency-v3.md".into(),
                "scripts/canary_chaos_netem.sh".into(),
            ],
        },
        MissionSpec {
            id: "sentinel-sec".into(),
            kind: MissionKind::Engineering,
            ticket_prefix: "SNT".into(),
            company: "SentinelLabs".into(),
            repo_name: "sentinel-sandbox".into(),
            branch: "feat/landlock-abi5-attest".into(),
            sprint_goal: "Micro-Sandbox Agent Execution & SLSA-3 Attestation".into(),
            milestones: vec![
                "Landlock ABI v5 + seccomp-bpf capability matrix".into(),
                "Rust ephemeral rootfs overlay & syscall ring monitor".into(),
                "Python policy SDK & real-time violation telemetry UI".into(),
                "Escape corpus regression suite (340/340 blocked)".into(),
            ],
            artifacts: vec![
                "crates/sandbox/src/landlock_guard.rs".into(),
                "pkg/attest/sigstore_bundle.go".into(),
                "sdk/sentinel/policy_builder.py".into(),
                "console/src/pages/AuditTimeline.tsx".into(),
                "docs/security/sandbox-threat-model.md".into(),
                "ci/verify_sbom_provenance.sh".into(),
            ],
        },
        // --- Multi-Modal Creative + Engineering Studio Missions (`Text -> Image -> Video + Audio -> Code`) ---
        MissionSpec {
            id: "lumina-film".into(),
            kind: MissionKind::MultimodalStudio,
            ticket_prefix: "LUM".into(),
            company: "LuminaStudio".into(),
            repo_name: "launch-film-v3".into(),
            branch: "prod/anamorphic-cut-v3".into(),
            sprint_goal: "Multi-Modal Launch Film: Script → Keyframes → 24fps Video & Spatial Audio → Web Cut".into(),
            milestones: vec![
                "Lock 60s screenplay & beat sheet (Text Synthesis)".into(),
                "Generate 1536×1024 hero keyframes & lookdev plates (Image)".into(),
                "Render 24fps motion shots & 48kHz spatial score stems (Video + Audio)".into(),
                "Interactive WebGL microsite player & -14 LUFS master gate".into(),
            ],
            artifacts: vec![
                "scripts/scene01_opening_monologue.fountain".into(),
                "assets/keyframes/shot01_chrono_loom_hero.png".into(),
                "renders/shots/seq01_filament_reveal_24fps.mp4".into(),
                "stems/master/scene01_spatial_score_48k.wav".into(),
                "web/src/player/InteractiveFilmStage.tsx".into(),
                "stems/vo/narrator_take04_deessed.flac".into(),
            ],
        },
        MissionSpec {
            id: "nova-keynote".into(),
            kind: MissionKind::MultimodalStudio,
            ticket_prefix: "NVA".into(),
            company: "NovaLabs".into(),
            repo_name: "keynote-2027".into(),
            branch: "main/keynote-rehearsal".into(),
            sprint_goal: "Keynote Media Pipeline: Narrative → Hero Art → 60fps Demo Reel & VO → Live App".into(),
            milestones: vec![
                "Lock keynote narrative arc & positioning copy (Text)".into(),
                "Synthesize editorial hero visuals & bento cards (Image)".into(),
                "Composite 60fps product reel & studio voiceover (Video + Audio)".into(),
                "Deploy interactive keynote stage & HLS edge stream (Code)".into(),
            ],
            artifacts: vec![
                "briefs/keynote_narrative_arc.md".into(),
                "assets/ui/keynote_bento_hero_v4.webp".into(),
                "renders/shots/seq02_studio_montage_60fps.mp4".into(),
                "stems/vo/narrator_take04_deessed.flac".into(),
                "packages/stage/src/KeynoteDeck.tsx".into(),
            ],
        },
    ];
    missions.extend(super::atlas::all_projects().map(|p| p.mission()));
    missions
}
