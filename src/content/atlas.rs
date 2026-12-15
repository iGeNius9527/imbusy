//! The six repositories in the time atlas. Each is also a standalone mission.
//! Keep the brief, examples and checks together so reports tell the same story
//! as the collaboration map.

use super::{
    CheckScenario, CodeLang, CodeSnippet, MissionKind, MissionSpec, PipelineStage, TaskName,
};

pub struct Project {
    pub id: &'static str,
    pub company: &'static str,
    pub prefix: &'static str,
    pub goal: &'static str,
    pub milestones: [&'static str; 4],
    files: [&'static str; 7],
    tasks: [(&'static str, &'static str, &'static str); 8],
    checks: [CheckScenario; 2],
    core: &'static [&'static str],
    api: &'static [&'static str],
}

impl Project {
    pub fn mission(&self) -> MissionSpec {
        MissionSpec {
            id: self.id.into(),
            kind: MissionKind::Engineering,
            ticket_prefix: self.prefix.into(),
            company: self.company.into(),
            repo_name: self.id.into(),
            branch: format!(
                "feat/{}",
                self.files[1]
                    .trim_start_matches("src/")
                    .trim_end_matches(".rs")
            ),
            sprint_goal: self.goal.into(),
            milestones: self.milestones.iter().map(|s| (*s).into()).collect(),
            artifacts: self.files.iter().map(|s| (*s).into()).collect(),
        }
    }

    pub fn task(&self, handle: &str) -> Option<TaskName> {
        self.tasks
            .iter()
            .find(|t| t.0 == handle)
            .map(|&(_, short, title)| TaskName { short, title })
    }

    pub fn check(&self, stage: PipelineStage) -> Option<CheckScenario> {
        match stage {
            PipelineStage::CoreEngine => Some(self.checks[0]),
            PipelineStage::ApiSdk => Some(self.checks[1]),
            _ => None,
        }
    }

    pub fn patch(&self, lang: CodeLang) -> Option<CodeSnippet> {
        let (default_path, start_line, lines): (_, _, &[&str]) = match lang {
            CodeLang::Rust => (self.files[1], 86, self.core),
            CodeLang::Go => (self.files[2], 41, self.api),
            CodeLang::TypeScript => (
                self.files[3],
                54,
                &[
                    " function paint(frame: Frame) {",
                    "-  draw(frame)",
                    "+  if (frame.epoch <= visibleEpoch) return",
                    "+  visibleEpoch = frame.epoch",
                    "+  cancelAnimationFrame(pending)",
                    "+  pending = requestAnimationFrame(() => draw(frame))",
                    " }",
                ],
            ),
            CodeLang::Python => (
                self.files[4],
                32,
                &[
                    " def test_replay(sample):",
                    "-    assert replay(sample)",
                    "+    expected = replay(sample)",
                    "+    for i in range(len(sample)):",
                    "+        state = checkpoint(sample[:i])",
                    "+        actual = restore(state, sample[i:])",
                    "+        assert actual == expected, i",
                ],
            ),
            CodeLang::Proto => (
                self.files[5],
                12,
                &[
                    " message Sample {",
                    "   bytes payload = 1;",
                    "-  int32 timestamp = 2;",
                    "+  reserved 2;",
                    "+  int64 epoch_ms = 3;",
                    "+  uint64 revision = 4;",
                    " }",
                ],
            ),
            CodeLang::Cpp => (
                self.files[6],
                63,
                &[
                    " for (size_t i = 0; i < count; i += lanes) {",
                    "-    out.store(i, eval(input.load(i)));",
                    "+    auto n = std::min(lanes, count - i);",
                    "+    auto mask = first_n(n);",
                    "+    auto v = input.load(i, mask);",
                    "+    out.store(i, eval(v), mask);",
                    " }",
                ],
            ),
            _ => return None,
        };
        Some(CodeSnippet {
            default_path,
            lang,
            start_line,
            lines,
            added: lines.iter().filter(|line| line.starts_with('+')).count() as u32,
            removed: lines.iter().filter(|line| line.starts_with('-')).count() as u32,
        })
    }
}

pub const NOTES: &[&str] = &[
    "Checking the boundary cases in {file}.",
    "Comparing the output with the previous release.",
    "Checking the sample in {artifact} from {peer}.",
    "Replaying a partial batch before the full run.",
    "Checking the oldest input record against the new format.",
    "Confirming that replay gives the same result twice.",
];

impl MissionSpec {
    pub fn project(&self) -> Option<&'static Project> {
        PROJECTS.iter().find(|p| p.id == self.id)
    }
}

const fn check(
    command: &'static str,
    problem: &'static str,
    recovery: &'static str,
) -> CheckScenario {
    CheckScenario {
        command,
        problem,
        recovery,
    }
}

/// Left page first, then right page. Night Rail is an independent workstream.
pub static PROJECTS: [Project; 6] = [
    Project {
        id: "tidal-core",
        company: "Meridian",
        prefix: "TID",
        goal: "Reconstruct ocean currents from drifting sensors",
        milestones: [
            "Agree on UTC sample windows across 48 buoys",
            "Fuse current vectors across the date line",
            "Publish hourly current tiles and tide tables",
            "Replay a spring tide against the harbor gauges",
        ],
        files: [
            "docs/buoy-clock.md",
            "src/current_field.rs",
            "tiles/stream.go",
            "web/DriftMap.tsx",
            "tests/test_tides.py",
            "proto/buoy.proto",
            "kernels/stencil.cpp",
        ],
        tasks: [
            ("@arch", "Buoy clocks", "Define the buoy sampling windows"),
            (
                "@core-rs",
                "Current vectors",
                "Blend currents across the date line",
            ),
            ("@api-go", "Tide tables", "Publish tide tables in UTC order"),
            ("@web-ts", "Drift map", "Trace drifting buoys on the map"),
            (
                "@qa-fuzz",
                "Tide replay",
                "Replay a spring tide against gauges",
            ),
            (
                "@storage",
                "Buoy history",
                "Compact a month of buoy readings",
            ),
            (
                "@sdk-py",
                "Flow samples",
                "Expose hourly vector samples in Python",
            ),
            (
                "@kernel-cc",
                "Ocean stencil",
                "Tile the shallow water stencil",
            ),
        ],
        checks: [
            check(
                "cargo test date_line",
                "Current flips at longitude 180",
                "Wrap the neighbor index before interpolation.",
            ),
            check(
                "go test ./tiles -run TestEpoch",
                "Two tide tables share an epoch",
                "Keep the newest revision per UTC hour.",
            ),
        ],
        core: &[
            " fn sample(&self, lon: f32) -> Flow {",
            "     let x = self.column(lon);",
            "-    let i = x as usize;",
            "-    self.mix(i, i + 1, x.fract())",
            "+    let x = x.rem_euclid(self.width as f32);",
            "+    let west = x.floor() as usize;",
            "+    let east = (west + 1) % self.width;",
            "+    self.mix(west, east, x.fract())",
            " }",
        ],
        api: &[
            " for _, t := range tables {",
            "-    out = append(out, t)",
            "+    hour := t.UTC.Truncate(time.Hour)",
            "+    old, ok := latest[hour]",
            "+    if !ok || t.Rev > old.Rev {",
            "+        latest[hour] = t",
            "+    }",
            " }",
            "+return inTimeOrder(latest)",
        ],
    },
    Project {
        id: "night-rail",
        company: "Meridian",
        prefix: "NRL",
        goal: "Plan overnight train connections across six time zones",
        milestones: [
            "Define station clocks and overnight service dates",
            "Fit sleeper trains into shared platform windows",
            "Replan affected connections after a delay",
            "Verify transfers across daylight saving changes",
        ],
        files: [
            "docs/service-day.md",
            "src/platform_slots.rs",
            "routes/replan.go",
            "web/Timetable.tsx",
            "tests/test_midnight.py",
            "proto/stop.proto",
            "solver/paths.cpp",
        ],
        tasks: [
            ("@arch", "Service day", "Define the overnight service day"),
            (
                "@core-rs",
                "Platform slots",
                "Allocate platforms across midnight",
            ),
            (
                "@api-go",
                "Delay routing",
                "Reroute missed sleeper connections",
            ),
            ("@web-ts", "Timetable", "Show local departure times by city"),
            (
                "@qa-fuzz",
                "Clock changes",
                "Replay both daylight saving transitions",
            ),
            ("@storage", "Trip archive", "Index journeys by service day"),
            (
                "@sdk-py",
                "Seat swaps",
                "Exchange berths on connecting trains",
            ),
            (
                "@kernel-cc",
                "Path solver",
                "Prune dominated transfer paths",
            ),
        ],
        checks: [
            check(
                "cargo test midnight",
                "Platform booked twice at midnight",
                "Carry the service date into the next day.",
            ),
            check(
                "go test ./routes -run TestDelay",
                "Transfer leaves before arrival",
                "Apply the station transfer buffer after each delay.",
            ),
        ],
        core: &[
            " fn window(trip: &Trip) -> Range<Minute> {",
            "-    trip.arrival..trip.departure",
            "+    let mut end = trip.departure;",
            "+    if end < trip.arrival {",
            "+        end += MINUTES_PER_DAY;",
            "+    }",
            "+    trip.arrival..end",
            " }",
        ],
        api: &[
            " for _, leg := range outbound {",
            "-    if leg.Departure.After(arrival) {",
            "+    ready := arrival.Add(stop.Transfer)",
            "+    if !leg.Departure.Before(ready) {",
            "         return leg, nil",
            "     }",
            " }",
        ],
    },
    Project {
        id: "star-vault",
        company: "Meridian",
        prefix: "STR",
        goal: "Build a star catalog from overlapping glass plates",
        milestones: [
            "Record plate epoch and exposure metadata",
            "Fit the lens distortion model on reference stars",
            "Deduplicate detections along plate seams",
            "Ship a magnitude-sorted catalog to the dome",
        ],
        files: [
            "docs/plate-epoch.md",
            "src/plate_fit.rs",
            "catalog/match.go",
            "web/PlateViewer.tsx",
            "tests/test_catalog.py",
            "proto/star.proto",
            "fit/centroid.cpp",
        ],
        tasks: [
            (
                "@arch",
                "Plate epochs",
                "Describe exposure times and plate epochs",
            ),
            (
                "@core-rs",
                "Lens model",
                "Fit radial distortion on reference stars",
            ),
            (
                "@api-go",
                "Star catalog",
                "Merge duplicate stars across plate seams",
            ),
            (
                "@web-ts",
                "Sky viewer",
                "Compare plates with the modern sky",
            ),
            ("@qa-fuzz", "Orbit replay", "Measure drift over a century"),
            ("@storage", "Plate archive", "Index glass plates by field"),
            ("@sdk-py", "Cone search", "Query stars inside a sky cone"),
            (
                "@kernel-cc",
                "Centroid fit",
                "Locate stellar centroids in parallel",
            ),
        ],
        checks: [
            check(
                "cargo test plate_edge",
                "Corner drift exceeds one pixel",
                "Fit the second radial coefficient.",
            ),
            check(
                "go test ./catalog -run TestSeam",
                "Duplicate star on a plate seam",
                "Cross-match the neighboring plate before export.",
            ),
        ],
        core: &[
            " fn undistort(p: Point, lens: Lens) -> Point {",
            "     let r2 = p.dot(p);",
            "-    p / (1.0 + lens.k1 * r2)",
            "+    let radial = lens.k1 + lens.k2 * r2;",
            "+    let gain = 1.0 + r2 * radial;",
            "+    p / gain",
            " }",
        ],
        api: &[
            " for _, star := range plate.Sources {",
            "-    stars.Add(star)",
            "+    match := index.Nearest(star, radius)",
            "+    if match != nil {",
            "+        match.Merge(star)",
            "+    } else {",
            "+        index.Insert(star)",
            "+    }",
            " }",
        ],
    },
    Project {
        id: "reef-atlas",
        company: "Pelagos",
        prefix: "RFA",
        goal: "Stitch reef surveys into a moving underwater map",
        milestones: [
            "Align depth samples and survey timestamps",
            "Blend overlapping sonar passes into a depth grid",
            "Drape Meridian current tiles over the reef",
            "Package offline charts for the survey team",
        ],
        files: [
            "docs/depth-grid.md",
            "src/reef_mosaic.rs",
            "charts/overlay.go",
            "web/Contours.tsx",
            "tests/test_seams.py",
            "proto/survey.proto",
            "sonar/blend.cpp",
        ],
        tasks: [
            (
                "@arch",
                "Depth grid",
                "Standardize depth and survey timestamps",
            ),
            ("@core-rs", "Reef mosaic", "Blend overlapping sonar passes"),
            (
                "@api-go",
                "Flow overlay",
                "Join current tiles with reef contours",
            ),
            (
                "@web-ts",
                "Depth contours",
                "Draw depth contours at each zoom",
            ),
            ("@qa-fuzz", "Survey seams", "Check adjacent tiles for seams"),
            ("@storage", "Chart packs", "Pack charts for offline surveys"),
            (
                "@sdk-py",
                "Survey reader",
                "Load compressed surveys in Python",
            ),
            ("@kernel-cc", "Sonar blend", "Blend parallel sonar tracks"),
        ],
        checks: [
            check(
                "cargo test no_return",
                "Missing depth rendered as zero",
                "Exclude empty sonar returns before blending.",
            ),
            check(
                "go test ./charts -run TestZoom",
                "Overlay offset by one tile",
                "Match the origin at each zoom level.",
            ),
        ],
        core: &[
            " fn depth(pass: &[Echo]) -> Option<f32> {",
            "-    Some(mean(pass))",
            "+    let (mut sum, mut n) = (0.0, 0);",
            "+    for z in pass.iter().filter_map(Echo::depth) {",
            "+        sum += z;",
            "+        n += 1;",
            "+    }",
            "+    (n > 0).then(|| sum / n as f32)",
            " }",
        ],
        api: &[
            " func overlay(tile Tile, flow Field) Layer {",
            "-    return flow.At(tile.X, tile.Y)",
            "+    base := flow.Origin(tile.Zoom)",
            "+    x, y := tile.X-base.X, tile.Y-base.Y",
            "+    return flow.At(x, y)",
            " }",
        ],
    },
    Project {
        id: "port-flow",
        company: "Pelagos",
        prefix: "PRT",
        goal: "Schedule a container terminal around the tide",
        milestones: [
            "Model berth length and crane availability",
            "Reserve adjacent berths for large vessels",
            "Ingest hourly tide windows from Meridian",
            "Simulate the morning cargo backlog",
        ],
        files: [
            "docs/berth-plan.md",
            "src/berth_queue.rs",
            "arrivals/windows.go",
            "web/PierBoard.tsx",
            "tests/test_berths.py",
            "proto/cargo.proto",
            "yard/slots.cpp",
        ],
        tasks: [
            ("@arch", "Berth plan", "Define berth and crane constraints"),
            (
                "@core-rs",
                "Cargo queue",
                "Allocate berths by vessel length",
            ),
            (
                "@api-go",
                "Arrival windows",
                "Match arrivals to tide windows",
            ),
            ("@web-ts", "Pier board", "Show crane occupancy by pier"),
            (
                "@qa-fuzz",
                "Queue replay",
                "Replay the morning cargo backlog",
            ),
            (
                "@storage",
                "Crane history",
                "Archive crane reservations by shift",
            ),
            (
                "@sdk-py",
                "Berth client",
                "Expose berth reservations in Python",
            ),
            (
                "@kernel-cc",
                "Yard planner",
                "Optimize container placement in parallel",
            ),
        ],
        checks: [
            check(
                "cargo test twin_berth",
                "One crane assigned to two piers",
                "Lock crane and berth reservations together.",
            ),
            check(
                "go test ./arrivals -run TestSlack",
                "Expired tide window reused",
                "Discard windows that close before arrival.",
            ),
        ],
        core: &[
            " fn book(&mut self, job: Job) -> Result<Slot> {",
            "-    self.berths.take(job.length)",
            "+    let mut plan = self.begin();",
            "+    let pier = plan.reserve(job.length)?;",
            "+    plan.assign_crane(pier, job.time)?;",
            "+    plan.commit(pier)",
            " }",
        ],
        api: &[
            " for _, w := range tide.Windows {",
            "-    if w.Open.Before(eta) {",
            "+    if !eta.Before(w.Open) && eta.Before(w.Close) {",
            "         return w, nil",
            "     }",
            " }",
        ],
    },
    Project {
        id: "lumen-dome",
        company: "Parallax",
        prefix: "DOM",
        goal: "Synchronize twelve projectors for a planetarium premiere",
        milestones: [
            "Calibrate projector overlap and black levels",
            "Warp the sky onto a hemispherical screen",
            "Stream the star catalog at rehearsal speed",
            "Run a frame-accurate dress rehearsal",
        ],
        files: [
            "docs/dome-rig.md",
            "src/dome_warp.rs",
            "show/cues.go",
            "web/Preview.tsx",
            "tests/test_playback.py",
            "proto/cue.proto",
            "blend/warp.cpp",
        ],
        tasks: [
            (
                "@arch",
                "Rig geometry",
                "Define overlapping projector regions",
            ),
            (
                "@core-rs",
                "Dome warp",
                "Project the star field onto a dome",
            ),
            ("@api-go", "Cue stream", "Stream star catalog cues in sync"),
            ("@web-ts", "Show preview", "Preview the sky from each seat"),
            (
                "@qa-fuzz",
                "Frame timing",
                "Check timing across twelve projectors",
            ),
            ("@storage", "Cue cache", "Prefetch the next sky sequence"),
            ("@sdk-py", "Scene cues", "Schedule transitions from Python"),
            (
                "@kernel-cc",
                "Edge blending",
                "Blend projector edges in parallel",
            ),
        ],
        checks: [
            check(
                "cargo test zenith",
                "Dark pixel at the dome zenith",
                "Handle the center ray before normalizing.",
            ),
            check(
                "go test ./show -run TestCue",
                "Projectors drift by two frames",
                "Schedule cues against the shared frame counter.",
            ),
        ],
        core: &[
            " fn warp(ray: Vec3) -> Vec2 {",
            "-    ray.xy().normalize() * ray.z.acos()",
            "+    let xy = ray.xy();",
            "+    if xy.length_squared() < EPSILON {",
            "+        return Vec2::ZERO;",
            "+    }",
            "+    xy.normalize() * ray.z.clamp(-1.0, 1.0).acos()",
            " }",
        ],
        api: &[
            " for _, cue := range show.Cues {",
            "-    time.Sleep(cue.Delay)",
            "+    if err := clock.Await(ctx, cue.Frame); err != nil {",
            "+        return err",
            "+    }",
            "     rig.Play(cue)",
            " }",
        ],
    },
];
