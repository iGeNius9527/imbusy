//! A scene fixes the cast and the exchange graph. A relay can publish
//! only after merging its inputs.
use super::{PipelineStage, Project, check};
use PipelineStage::{ApiSdk, CoreEngine, QaInfra};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    Compass,
    Studio,
    Orders,
    Handoff,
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
            "replay" => Ok(Self::Repair(Recovery::Replay)),
            _ => Err(format!(
                "unknown cue '{value}'. Choose handoff, fork, join, incident, rebuild, replay, review, changes or release"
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
    /// Project ids may recur in different examples. Each example owns
    /// its schedule independently of the list of available projects.
    pub projects: &'static [&'static str],
    pub board: &'static str,
    pub agents: usize,
    pub category: &'static str,
    /// The last team seals the joint release. Independent portfolios keep
    /// shipping at their own pace and have no shared final gate.
    pub finale: Option<usize>,
    pub routes: &'static [Route],
    pub tour: &'static [usize],
    pub warmup_ms: &'static [u32],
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
        // The full checkout is the default context for a shared project.
        SCENES.iter().rev().find_map(|s| {
            s.projects
                .iter()
                .position(|p| p.eq_ignore_ascii_case(mission))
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
    std::iter::once(&software::SOFTWARE).chain(PROJECTS.iter())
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

mod rush;
mod software;
pub use rush::PROJECTS;

pub const DEFAULT_SCENE: &Scene = &SCENES[4];

/// The five examples progress from one task to a joint delivery. The store
/// reuses the same teams, so visitors can follow people across examples.
pub static SCENES: [Scene; 5] = [
    Scene {
        id: "simple",
        title: "Store video",
        category: "One task",
        motif: Motif::Studio,
        objective: "Write, illustrate and edit a short shop video",
        outcome: "The shop video is ready to show",
        projects: &["store-video"],
        board: "stories",
        agents: 3,
        finale: Some(0),
        routes: &[],
        tour: &[0],
        warmup_ms: &[0],
    },
    Scene {
        id: "software",
        title: "Order system",
        category: "Software development",
        motif: Motif::Orders,
        objective: "Fix duplicate orders when a customer clicks twice",
        outcome: "The fix is live. Each payment creates one order",
        projects: &["order-service"],
        board: "kanban",
        agents: 8,
        finale: Some(0),
        routes: &[],
        tour: &[0],
        warmup_ms: &[0],
    },
    Scene {
        id: "parallel",
        title: "Shop preparations",
        category: "Parallel work",
        motif: Motif::Compass,
        objective: "Prepare checkout, stock and delivery messages separately",
        outcome: "All three teams have finished their preparations",
        projects: &["order-hub", "stock-hold", "ship-notice"],
        board: "world",
        agents: 5,
        finale: None,
        routes: &[],
        tour: &[0, 1, 2],
        warmup_ms: &[0, 3_600, 7_500],
    },
    Scene {
        id: "handoff",
        title: "Reserve stock",
        category: "Team handoff",
        motif: Motif::Handoff,
        objective: "The sales team sends the order list to the stock team",
        outcome: "The stock team has set the ordered items aside",
        projects: &["order-hub", "stock-hold"],
        board: "world",
        agents: 5,
        finale: Some(1),
        routes: &[send(0, 1, "lines.csv", ApiSdk)],
        tour: &[0, 1],
        warmup_ms: &[0, 6_500],
    },
    Scene {
        id: "rush",
        title: "From order to delivery",
        category: "Partner companies",
        board: "world",
        agents: 8,
        motif: Motif::Rush,
        objective: "Pack paid orders with stock and tell customers when they ship",
        outcome: "One notice per tracked parcel",
        projects: &[
            "order-hub",
            "stock-hold",
            "pay-guard",
            "pick-wave",
            "label-desk",
            "ship-notice",
        ],
        finale: Some(5),
        routes: &[
            send(0, 1, "lines.csv", ApiSdk),
            send(0, 2, "orders.json", CoreEngine),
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
        tour: &[0, 1, 2, 3, 4, 5],
        warmup_ms: &[0, 4_500, 1_750, 2_500, 800, 5_000],
    },
];
