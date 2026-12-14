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
        default_path: "scripts/scene01_opening_monologue.fountain",
        prompt: "Draft 60s launch film screenplay & shot-by-shot visual cues aligned with {artifact} from {peer}",
        words: 1420,
        sections: 4,
        blocks: &[
            (
                Some("SCENE 01 — INT. SUBTERRANEAN SERVER VAULT — NIGHT"),
                "Cold blue status LEDs ripple across obsidian racks. Camera glides toward a warm amber oscilloscope screen.",
            ),
            (
                Some("NARRATOR (V.O.) [calm, intimate, 118 WPM]"),
                "\"Every great product begins as a thousand parallel hypotheses—until one shared thread locks into place.\"",
            ),
            (
                Some("VISUAL CUE → @keyframe / @motion"),
                "Match-cut glowing copper filament into 16:9 widescreen hero product silhouette; hold 1.8s before title card.",
            ),
            (
                Some("PACING & CONTINUITY CHECK"),
                "Beat markers locked at 00:04.2, 00:11.8, and 00:19.5 for 48kHz spatial score stems.",
            ),
        ],
    },
    TextScriptTask {
        default_path: "briefs/keynote_narrative_arc.md",
        prompt: "Synthesize keynote narrative arc, headline positioning & demo transition beats consuming {artifact}",
        words: 1860,
        sections: 5,
        blocks: &[
            (
                Some("1. CORE POSITIONING THESIS"),
                "Lead with instant tactile clarity: show twenty autonomous specialists converging on one artifact in real time.",
            ),
            (
                Some("2. HERO HEADLINE VARIANTS (A/B LOCKED)"),
                "Primary: \"Orchestrate Every Modality from One Living Canvas.\" · Subhead: \"Zero latency from script to cut.\"",
            ),
            (
                Some("3. DEMO HANDOFF CONTRACT → @ui-mock & @web-exp"),
                "Hero viewport opens at 1536×1024 warm daylight editorial palette; interactive scrub triggers spatial stem mix.",
            ),
        ],
    },
];

pub const IMAGE_SYNTH_TASKS: &[ImageSynthTask] = &[
    ImageSynthTask {
        default_path: "assets/keyframes/shot01_chrono_loom_hero.png",
        prompt: "Anamorphic 35mm film frame, warm amber vector filaments weaving through glass monoliths, Dieter Rams studio lighting, ultra-detailed 8k",
        negative_prompt: "blurry, oversaturated neon clutter, watermark, chromatic aberration",
        sampler: "flow_euler_cfg4.2",
        width: 1536,
        height: 1024,
        steps: 32,
        palette_id: 0,
        caption: "LATENT DECODE ✓ · 1536×1024 RGBA16F · CLIP-score 0.94",
    },
    ImageSynthTask {
        default_path: "assets/keyframes/shot02_daylight_atelier.png",
        prompt: "Architectural daylight creative studio, brushed anodized aluminum control deck, crisp paper storyboards, soft rim light, kodak portra 400",
        negative_prompt: "harsh shadows, low contrast, noisy grain, distorted geometry",
        sampler: "dpmpp_2m_sde",
        width: 1920,
        height: 1080,
        steps: 28,
        palette_id: 1,
        caption: "LATENT DECODE ✓ · 1920×1080 Linear-sRGB · Depth+Normal pass attached",
    },
    ImageSynthTask {
        default_path: "assets/ui/keynote_bento_hero_v4.webp",
        prompt: "Minimalist high-PPI editorial product hero card, emerald & warm gold dataflow traces over ivory vellum surface, studio macro",
        negative_prompt: "cluttered text, low-res aliasing, plastic sheen",
        sampler: "flow_heun_fast",
        width: 1600,
        height: 1200,
        steps: 24,
        palette_id: 2,
        caption: "LATENT DECODE ✓ · 1600×1200 Lossless WebP · WCAG contrast verified",
    },
];

pub const VIDEO_RENDER_TASKS: &[VideoRenderTask] = &[
    VideoRenderTask {
        default_path: "renders/shots/seq01_filament_reveal_24fps.mp4",
        prompt: " conditioned on {artifact}: slow anamorphic dolly-in, golden light threads igniting across dark glass, physically accurate bokeh",
        fps: 24,
        frames: 192,
        secs_tenths: 80,
        shots: &[
            ("cam: dolly-in +2.4m · f/2.0 · motion-flow 0.98", 0),
            ("subject: filament ignition wave · optical lock ✓", 1),
            ("lighting: volumetric rim shift 3200K -> 4800K", 2),
        ],
    },
    VideoRenderTask {
        default_path: "renders/shots/seq02_studio_montage_60fps.mp4",
        prompt: " conditioned on {artifact}: crisp macro pan across physical control dials into live holographic timeline convergence",
        fps: 60,
        frames: 360,
        secs_tenths: 60,
        shots: &[
            ("cam: lateral slider 1.1m/s · shutter 180deg", 1),
            ("temporal-consistency: warp-error 0.0014 (PASS)", 2),
            ("color-grade: ACEScg -> Rec.709 LUT v3 locked", 0),
        ],
    },
];

pub const AUDIO_SYNTH_TASKS: &[AudioSynthTask] = &[
    AudioSynthTask {
        default_path: "stems/master/scene01_spatial_score_48k.wav",
        prompt: "Compose warm analog modular arpeggio + subtle glass pulse synced to {artifact} beat markers (96 BPM, D Dorian)",
        khz: 48,
        lufs_tenths: -140,
        secs_tenths: 160,
        stems: &[
            ("STEM-A │ Analog Prophet Arp (96 BPM)", 1),
            ("STEM-B │ Warm Sub-Bass & Felt Piano", 3),
            ("MASTER │ True-Peak -1.1 dBTP · -14.0 LUFS", 5),
        ],
    },
    AudioSynthTask {
        default_path: "stems/vo/narrator_take04_deessed.flac",
        prompt: "Synthesize studio voiceover narration from {artifact} with natural breath pacing & room tone match",
        khz: 48,
        lufs_tenths: -160,
        secs_tenths: 125,
        stems: &[
            ("VO-DRY │ Studio Condenser Close-Mic", 2),
            ("FOLEY  │ Subtle Tape & Mechanical Click", 4),
            ("MASTER │ Broadcast Dialogue Gate ✓", 6),
        ],
    },
];
