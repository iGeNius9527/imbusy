//! A scene fixes the cast and the exchange graph. A relay can publish
//! only after merging its inputs.
use super::{PROJECTS, PipelineStage, Project, check};
use PipelineStage::{ApiSdk, CoreEngine, QaInfra};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    Compass,
    Eclipse,
    Festival,
    Cutover,
    Skyward,
    Rush,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovery {
    Rebuild,
    Resync,
    Rollback,
    Replay,
}

impl Recovery {
    pub fn label(self) -> &'static str {
        match self {
            Self::Rebuild => "REBUILD",
            Self::Resync => "RESYNC",
            Self::Rollback => "ROLLBACK",
            Self::Replay => "REPLAY",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Incident {
    pub kind: Recovery,
    pub failure: &'static str,
    pub action: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub from: usize,
    pub to: usize,
    pub file: &'static str,
    pub stage: PipelineStage,
    pub incident: Option<Incident>,
}

const fn send(from: usize, to: usize, file: &'static str, stage: PipelineStage) -> Route {
    Route {
        from,
        to,
        file,
        stage,
        incident: None,
    }
}

impl Route {
    const fn risk(mut self, kind: Recovery, failure: &'static str, action: &'static str) -> Self {
        self.incident = Some(Incident {
            kind,
            failure,
            action,
        });
        self
    }
}

/// A bookmark is matched against simulated events, never a frame number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Handoff,
    Fork,
    Join,
    Incident,
    Repair(Recovery),
    Review,
    Changes,
    Release,
}

impl std::str::FromStr for Cue {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "handoff" => Ok(Self::Handoff),
            "fork" | "split" => Ok(Self::Fork),
            "join" => Ok(Self::Join),
            "incident" => Ok(Self::Incident),
            "review" => Ok(Self::Review),
            "changes" => Ok(Self::Changes),
            "release" => Ok(Self::Release),
            "rebuild" => Ok(Self::Repair(Recovery::Rebuild)),
            "resync" => Ok(Self::Repair(Recovery::Resync)),
            "rollback" => Ok(Self::Repair(Recovery::Rollback)),
            "replay" => Ok(Self::Repair(Recovery::Replay)),
            _ => Err(format!(
                "unknown cue '{value}'. Choose handoff, fork, join, incident, rebuild, resync, rollback, replay, review, changes or release"
            )),
        }
    }
}

impl Cue {
    pub fn available_in(self, scene: &Scene) -> bool {
        match self {
            Self::Handoff => !scene.routes.is_empty(),
            Self::Fork => scene.routes.iter().any(|r| scene.outputs(r.from) > 1),
            Self::Join => scene.routes.iter().any(|r| scene.inputs(r.to) > 1),
            Self::Review | Self::Changes | Self::Release => true,
            Self::Incident => scene.routes.iter().any(|r| r.incident.is_some()),
            Self::Repair(kind) => scene
                .routes
                .iter()
                .any(|r| r.incident.is_some_and(|i| i.kind == kind)),
        }
    }
}

pub struct Scene {
    pub id: &'static str,
    pub title: &'static str,
    pub motif: Motif,
    pub objective: &'static str,
    pub outcome: &'static str,
    pub projects: &'static [Project; 6],
    /// The last team seals the joint release. Independent portfolios keep
    /// shipping at their own pace and have no shared final gate.
    pub finale: Option<usize>,
    pub routes: &'static [Route],
    pub tour: [usize; 6],
    pub warmup_ms: [u32; 6],
}

impl Scene {
    pub fn inputs(&self, slot: usize) -> usize {
        self.routes.iter().filter(|r| r.to == slot).count()
    }

    pub fn outputs(&self, slot: usize) -> usize {
        self.routes.iter().filter(|r| r.from == slot).count()
    }

    pub fn find(id: &str) -> Option<&'static Self> {
        SCENES.iter().find(|s| s.id.eq_ignore_ascii_case(id))
    }

    pub fn locate(mission: &str) -> Option<(&'static Self, usize)> {
        SCENES.iter().find_map(|s| {
            s.projects
                .iter()
                .position(|p| p.id.eq_ignore_ascii_case(mission))
                .map(|slot| (s, slot))
        })
    }

    pub fn index(&self) -> usize {
        SCENES
            .iter()
            .position(|s| s.id == self.id)
            .expect("registered scene")
    }
}

pub fn all_projects() -> impl Iterator<Item = &'static Project> {
    SCENES.iter().flat_map(|s| s.projects.iter())
}

// Keep tickets, checks and the code the agents show together in each brief.
// The snippets below are display text. None of the commands or patches run.
macro_rules! project {
    (
        $id:literal, $org:literal, $prefix:literal, $file:literal, $goal:literal,
        arch: $arch:literal => $design:literal,
        core: $core:literal => $build:literal,
        api: $api:literal => $publish:literal,
        web: $web:literal => $view:literal,
        qa: $qa:literal => $test:literal,
        store: $store:literal => $persist:literal,
        sdk: $sdk:literal => $client:literal,
        kernel: $kernel:literal => $vector:literal,
        specialists: { $($role:literal : $short:literal => $title:literal,)+ },
        spec_check: $spec_fault:literal => $spec_fix:literal,
        core_check: $core_fault:literal => $core_fix:literal,
        api_check: $api_fault:literal => $api_fix:literal,
        rust: $rs_before:literal => $rs_after:literal,
        go: $go_before:literal => $go_after:literal,
        expect: $assertion:literal,
        archive: $archive:literal,
        python: $py:literal $(,)?
    ) => {
        Project {
            id: $id,
            company: $org,
            prefix: $prefix,
            goal: $goal,
            milestones: [$design, $build, $publish, $test],
            files: [
                concat!("docs/", $file, ".md"),
                concat!("src/", $file, ".rs"),
                concat!("api/", $file, ".go"),
                concat!("web/", $file, ".tsx"),
                concat!("tests/test_", $file, ".py"),
                concat!("proto/", $file, ".proto"),
                concat!("kernels/", $file, ".cpp"),
            ],
            tasks: &[
                ("@arch", $arch, $design),
                ("@core-rs", $core, $build),
                ("@api-go", $api, $publish),
                ("@web-ts", $web, $view),
                ("@qa-fuzz", $qa, $test),
                ("@storage", $store, $persist),
                ("@sdk-py", $sdk, $client),
                ("@kernel-cc", $kernel, $vector),
                $(($role, $short, $title),)+
            ],
            checks: [
                check(concat!("just review ", $id), $spec_fault, $spec_fix),
                check(concat!("cargo test ", $file), $core_fault, $core_fix),
                check(
                    concat!("go test ./api -run ", $prefix),
                    $api_fault,
                    $api_fix,
                ),
            ],
            core: &[
                concat!(" // ", $build),
                concat!("-", $rs_before),
                concat!("+", $rs_after),
            ],
            api: &[
                concat!(" // ", $publish),
                concat!("-", $go_before),
                concat!("+", $go_after),
            ],
            qa: &[
                concat!(" def test_", $file, "(replay):"),
                "     run = replay.from_checkpoint()",
                "-    assert run.finished",
                concat!("+    assert ", $assertion),
            ],
            storage: &[
                concat!(" // ", $persist),
                "-store.put(id, payload)?;",
                concat!("+let key = ", $archive, ";"),
                "+store.put_once(key, payload)?;",
            ],
            sdk: &[
                concat!(" def ", $file, "(session):"),
                "-    return session.latest()",
                concat!("+    return ", $py),
            ],
        }
    };
}

mod cutover;
mod eclipse;
mod festival;
mod rush;
mod skyward;

pub static SCENES: [Scene; 6] = [
    Scene {
        id: "meridian",
        title: "Meridian Works",
        motif: Motif::Compass,
        objective: "Ship the ocean, rail and planetarium releases",
        outcome: "Ocean, rail and sky releases delivered",
        projects: &PROJECTS,
        finale: None,
        routes: &[
            send(0, 3, "currents.bin", CoreEngine),
            send(0, 4, "tides.csv", ApiSdk),
            send(2, 5, "stars.arrow", ApiSdk),
        ],
        tour: [0, 3, 4, 1, 2, 5],
        warmup_ms: [0, 12_500, 8_000, 28_000, 16_000, 21_000],
    },
    Scene {
        id: "eclipse",
        title: "Chasing Totality",
        motif: Motif::Eclipse,
        objective: "Stack 12 observatories into one eclipse mosaic",
        outcome: "Corona mosaic published with its shadow track",
        projects: &eclipse::PROJECTS,
        finale: Some(5),
        routes: &[
            send(0, 3, "track.csv", CoreEngine),
            send(1, 3, "cloud.tif", ApiSdk),
            send(2, 4, "light.fits", CoreEngine).risk(
                Recovery::Rebuild,
                "Bad exposure checksum",
                "Restack raw exposures",
            ),
            send(3, 4, "mask.bin", QaInfra),
            send(3, 5, "path.geo", ApiSdk),
            send(4, 5, "corona.avif", QaInfra).risk(
                Recovery::Replay,
                "Seam at station 07",
                "Compare 12 tile edges",
            ),
        ],
        tour: [0, 2, 1, 3, 4, 5],
        warmup_ms: [0, 9_500, 18_000, 17_500, 12_000, 8_000],
    },
    Scene {
        id: "festival",
        title: "Midnight Encore",
        motif: Motif::Festival,
        objective: "Take four stages live on a single beat",
        outcome: "Encore cut ready in six languages",
        projects: &festival::PROJECTS,
        finale: Some(5),
        routes: &[
            send(0, 1, "beat.ltc", CoreEngine),
            send(0, 2, "tempo.mid", CoreEngine),
            send(0, 3, "bars.csv", ApiSdk),
            send(1, 4, "mix.opus", QaInfra),
            send(2, 4, "lights.dmx", QaInfra),
            send(3, 4, "lyrics.vtt", QaInfra).risk(
                Recovery::Resync,
                "Captions late by 8 frames",
                "Relock on the next downbeat",
            ),
            send(4, 5, "show.m3u8", QaInfra).risk(
                Recovery::Rebuild,
                "Encore segment missing",
                "Restore segment 218",
            ),
        ],
        tour: [0, 1, 2, 3, 4, 5],
        warmup_ms: [0, 14_000, 22_000, 19_000, 12_500, 7_000],
    },
    Scene {
        id: "cutover",
        title: "The Last Write",
        motif: Motif::Cutover,
        objective: "Move 64 shards without losing a write",
        outcome: "All 64 shards agree on the new primary",
        projects: &cutover::PROJECTS,
        finale: Some(5),
        routes: &[
            send(0, 3, "tail.wal", ApiSdk),
            send(1, 3, "base.parq", CoreEngine),
            send(2, 3, "keys.csv", ApiSdk).risk(
                Recovery::Rebuild,
                "Two keys share a target",
                "Reindex shard 31",
            ),
            send(3, 4, "proof.json", QaInfra),
            send(0, 4, "fence.lsn", ApiSdk),
            send(3, 5, "digest.bin", QaInfra),
            send(4, 5, "trial.rpt", QaInfra).risk(
                Recovery::Rollback,
                "Canary lag 920 ms",
                "Restore primary and retry",
            ),
        ],
        tour: [0, 2, 1, 3, 4, 5],
        warmup_ms: [0, 16_000, 23_000, 12_000, 7_500, 21_000],
    },
    Scene {
        id: "skyward",
        title: "Isles of Zephyr",
        motif: Motif::Skyward,
        objective: "Open a floating world to 128 explorers",
        outcome: "All islands open for co-op exploration",
        projects: &skyward::PROJECTS,
        finale: Some(5),
        routes: &[
            send(0, 1, "map.vox", CoreEngine),
            send(0, 3, "chunks.bin", ApiSdk),
            send(1, 3, "paths.nav", QaInfra),
            send(2, 3, "rules.lua", CoreEngine),
            send(2, 4, "items.db", ApiSdk),
            send(3, 4, "replay.log", QaInfra).risk(
                Recovery::Replay,
                "World hashes differ",
                "Replay tick 6144 on both peers",
            ),
            send(4, 5, "lobby.pkg", QaInfra).risk(
                Recovery::Resync,
                "Lobby clock out of step",
                "Wait for a shared server tick",
            ),
        ],
        tour: [0, 1, 3, 2, 4, 5],
        warmup_ms: [0, 19_000, 12_000, 13_000, 23_000, 6_000],
    },
    Scene {
        id: "rush",
        title: "Checkout Rush",
        motif: Motif::Rush,
        objective: "Match 1,200 orders to stock and payment holds",
        outcome: "One notice per tracked parcel",
        projects: &rush::PROJECTS,
        finale: Some(5),
        routes: &[
            send(0, 1, "lines.csv", CoreEngine),
            send(0, 2, "orders.json", ApiSdk),
            send(1, 3, "holds.csv", QaInfra),
            send(2, 3, "auth.ndj", QaInfra).risk(
                Recovery::Replay,
                "Duplicate payment callback",
                "Deduplicate by order ID",
            ),
            send(3, 4, "boxes.csv", QaInfra),
            send(3, 5, "packed.csv", QaInfra),
            send(4, 5, "track.csv", QaInfra).risk(
                Recovery::Rebuild,
                "One tracking ID missing",
                "Recover the carrier receipt",
            ),
        ],
        tour: [0, 1, 2, 3, 4, 5],
        warmup_ms: [0, 13_500, 9_000, 5_000, 16_000, 2_500],
    },
];
