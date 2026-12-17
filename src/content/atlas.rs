//! Repository briefs for the multi-project simulation. Each is also a standalone mission.
//! Keep the brief, examples and checks together so reports tell the same story
//! as the collaboration map.

mod reports;
mod scenes;

pub use scenes::*;

use super::{
    CheckScenario, MissionKind, MissionSpec, PipelineStage, RoleSpec, STARTUP_ROLES, TaskName,
};

// At the largest team size, pair the first four engineers with independent
// reviewers. Reuse the language and wave, give each reviewer a separate file.
pub const ATLAS_ROLES: &[RoleSpec] = &{
    let base = STARTUP_ROLES.len();
    let mut roles = [STARTUP_ROLES[0]; STARTUP_ROLES.len() + 4];
    let mut i = 0;
    while i < base {
        roles[i] = STARTUP_ROLES[i];
        i += 1;
    }
    roles[base] = RoleSpec {
        handle: "@field-rfc",
        title: "Field Requirements",
        ..roles[0]
    };
    roles[base + 1] = RoleSpec {
        handle: "@oracle-rs",
        title: "Reference Model",
        ..roles[1]
    };
    roles[base + 2] = RoleSpec {
        handle: "@compat-go",
        title: "Client Compatibility",
        ..roles[2]
    };
    roles[base + 3] = RoleSpec {
        handle: "@a11y-ts",
        title: "Accessibility Review",
        ..roles[3]
    };
    roles
};

pub struct Project {
    pub id: &'static str,
    pub company: &'static str,
    pub prefix: &'static str,
    pub goal: &'static str,
    pub milestones: [&'static str; 4],
    files: [&'static str; 7],
    tasks: &'static [(&'static str, &'static str, &'static str)],
    checks: [CheckScenario; 3],
    storage: &'static [&'static str],
    sdk: &'static [&'static str],
    qa: &'static [&'static str],
    core: &'static [&'static str],
    api: &'static [&'static str],
}

impl Project {
    pub fn mission(&'static self) -> MissionSpec {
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
            artifacts: ATLAS_ROLES
                .iter()
                .map(|role| self.patch(*role).default_path.into())
                .collect(),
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
            PipelineStage::SpecArch => Some(self.checks[0]),
            PipelineStage::CoreEngine => Some(self.checks[1]),
            PipelineStage::ApiSdk => Some(self.checks[2]),
            _ => None,
        }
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
        all_projects().find(|p| p.id == self.id)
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
        tasks: &[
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
            (
                "@sre-infra",
                "Buoy silence",
                "Page the operator after two missing samples",
            ),
            (
                "@proto-idl",
                "Probe schema",
                "Add drift quality to the sensor message",
            ),
            (
                "@zig-io",
                "Radio bursts",
                "Buffer incomplete satellite transmissions",
            ),
            (
                "@data-sql",
                "Missing hours",
                "Locate gaps in the hourly current series",
            ),
            (
                "@docs-rfc",
                "Tide migration",
                "Migrate consumers to UTC tide records",
            ),
            (
                "@sec-audit",
                "Probe access",
                "Restrict buoy updates to the assigned fleet",
            ),
            (
                "@mac-swift",
                "Lab notebook",
                "Reopen the last saved current profile",
            ),
            (
                "@edge-kt",
                "Sea queue",
                "Forward stored samples when boats dock",
            ),
            (
                "@gpu-wgsl",
                "Vector field",
                "Shade currents by direction and speed",
            ),
            (
                "@perf-bench",
                "Storm load",
                "Replay peak readings during a storm",
            ),
            (
                "@dx-cli",
                "Clock offset",
                "Explain why a buoy skipped its window",
            ),
            (
                "@release",
                "Gauge rollback",
                "Restore the last verified tide model",
            ),
            (
                "@field-rfc",
                "Pilot survey",
                "Collect constraints from harbor pilots",
            ),
            (
                "@oracle-rs",
                "Drift baseline",
                "Check current vectors against a drifting float",
            ),
            (
                "@compat-go",
                "Old sensors",
                "Decode packets without a quality field",
            ),
            (
                "@a11y-ts",
                "Flow narration",
                "Describe flow direction for the selected buoy",
            ),
        ],
        checks: [
            check(
                "just check buoy-clock",
                "Two buoys disagree on the sample minute",
                "Convert station time to UTC before bucketing.",
            ),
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
        storage: &[
            " for sample in month {",
            "-    log.append(sample)?;",
            "+    let key = (sample.buoy, sample.hour());",
            "+    bins.entry(key).or_default().add(sample);",
            " }",
            "+archive.write_sorted(bins)?;",
        ],
        sdk: &[
            " def vectors(buoy, start, end):",
            "-    return fetch(buoy, start)",
            "+    for hour in utc_hours(start, end):",
            "+        x, y = fetch(buoy, hour)",
            "+        yield Flow(hour, east=x, north=y)",
        ],
        qa: &[
            " def test_spring_tide(gauges):",
            "-    assert simulate(gauges)",
            "+    model = simulate(gauges)",
            "+    for reading in gauges:",
            "+        error = model[reading.utc] - reading.level",
            "+        assert abs(error) < 0.05",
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
        tasks: &[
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
            (
                "@sre-infra",
                "Missed changes",
                "Alert on impossible overnight transfers",
            ),
            (
                "@proto-idl",
                "Station codes",
                "Version the station time zone lookup",
            ),
            (
                "@zig-io",
                "Board updates",
                "Batch platform changes before departure",
            ),
            (
                "@data-sql",
                "Through fares",
                "Identify journeys charged twice at midnight",
            ),
            (
                "@docs-rfc",
                "Zone migration",
                "Document the timetable time zone change",
            ),
            (
                "@sec-audit",
                "Crew rights",
                "Limit platform edits to station dispatchers",
            ),
            (
                "@mac-swift",
                "Ticket desk",
                "Restore a reserved sleeper after sleep",
            ),
            (
                "@edge-kt",
                "Offline tickets",
                "Queue tickets scanned outside coverage",
            ),
            (
                "@gpu-wgsl",
                "Route ribbon",
                "Draw connections crossing the service day",
            ),
            (
                "@perf-bench",
                "Hub load",
                "Measure routing time during the last transfer",
            ),
            (
                "@dx-cli",
                "Trip doctor",
                "Explain an unreachable overnight connection",
            ),
            (
                "@release",
                "Schedule revert",
                "Restore the timetable before a line closure",
            ),
            (
                "@field-rfc",
                "Crew breaks",
                "Collect overnight layover requirements",
            ),
            (
                "@oracle-rs",
                "Train baseline",
                "Compare travel times to the printed schedule",
            ),
            (
                "@compat-go",
                "Old tickets",
                "Interpret reservations without a service date",
            ),
            (
                "@a11y-ts",
                "Platform audio",
                "Announce the next platform before a change",
            ),
        ],
        checks: [
            check(
                "just check service-day",
                "Overnight stop has no service date",
                "Use the date at the origin station.",
            ),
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
        storage: &[
            " for trip in arrivals {",
            "-    archive.put(trip.id, trip)?;",
            "+    let day = trip.origin.service_date();",
            "+    archive.put((day, trip.id), trip)?;",
            " }",
        ],
        sdk: &[
            " def swap_berths(first, onward):",
            "-    first.release()",
            "-    return onward.reserve()",
            "+    with exchange() as tx:",
            "+        tx.reserve(onward)",
            "+        tx.release(first)",
            "+        return tx.commit()",
        ],
        qa: &[
            " def test_service_day(schedule):",
            "-    assert schedule.valid()",
            "+    for clock in [spring_jump, autumn_fold]:",
            "+        trip = schedule.crossing(clock)",
            "+        assert trip.elapsed_utc() > 0",
            "+        assert trip.service_day == trip.origin.date()",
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
        tasks: &[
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
            (
                "@sre-infra",
                "Plate backlog",
                "Watch for scans stalled in the darkroom",
            ),
            (
                "@proto-idl",
                "Epoch tags",
                "Record the observation year on every source",
            ),
            (
                "@zig-io",
                "Scan chunks",
                "Preserve line boundaries in glass plate scans",
            ),
            (
                "@data-sql",
                "Star aliases",
                "Find multiple names for a single star",
            ),
            (
                "@docs-rfc",
                "Catalog upgrade",
                "Document coordinate epoch conversions",
            ),
            (
                "@sec-audit",
                "Archive rights",
                "Limit raw plate scans to the catalog team",
            ),
            (
                "@mac-swift",
                "Plate viewer",
                "Reopen the last pair of compared plates",
            ),
            (
                "@edge-kt",
                "Field uploads",
                "Resume a plate scan after the link returns",
            ),
            (
                "@gpu-wgsl",
                "Halo masking",
                "Shade saturated stars on the plate",
            ),
            (
                "@perf-bench",
                "Dense fields",
                "Benchmark matching in the galactic center",
            ),
            (
                "@dx-cli",
                "Epoch doctor",
                "Explain a mismatched observation year",
            ),
            (
                "@release",
                "Catalog revert",
                "Restore the previous star index on drift",
            ),
            (
                "@field-rfc",
                "Plate logs",
                "Collect known exposure defects from curators",
            ),
            (
                "@oracle-rs",
                "Orbit baseline",
                "Compare positions with a reference star list",
            ),
            (
                "@compat-go",
                "Old plates",
                "Handle plates without digitized metadata",
            ),
            (
                "@a11y-ts",
                "Star reader",
                "Read out the visible star magnitude and name",
            ),
        ],
        checks: [
            check(
                "just check plate-epoch",
                "Plate scan is missing an epoch",
                "Use the exposure date from the plate log.",
            ),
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
        storage: &[
            " for plate in survey {",
            "-    plates.put(plate.id, plate)?;",
            "+    for field in plate.covered_fields() {",
            "+        index.add(field, plate.id)?;",
            "+    }",
            "+    plates.put(plate.id, plate)?;",
            " }",
        ],
        sdk: &[
            " def cone(center, radius):",
            "-    return nearest(center)",
            "+    for field in cover(center, radius):",
            "+        for star in scan(field):",
            "+            if center.angle(star) <= radius:",
            "+                yield star",
        ],
        qa: &[
            " def test_century(plate):",
            "-    assert plate.stars",
            "+    for star in plate.reference_stars:",
            "+        past = star.at(plate.epoch)",
            "+        now = past.at(plate.epoch + 100)",
            "+        assert now.error_mas() < 5",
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
        tasks: &[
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
            (
                "@sre-infra",
                "Sonar backlog",
                "Detect gaps between survey passes",
            ),
            (
                "@proto-idl",
                "Depth schema",
                "Add tide reference to each depth sample",
            ),
            (
                "@zig-io",
                "Beam frames",
                "Assemble sonar frames from partial reads",
            ),
            (
                "@data-sql",
                "Tile gaps",
                "Find grid cells with no depth sample",
            ),
            (
                "@docs-rfc",
                "Map migration",
                "Document changes to the chart projection",
            ),
            (
                "@sec-audit",
                "Survey rights",
                "Keep unpublished reef locations private",
            ),
            (
                "@mac-swift",
                "Lab preview",
                "Restore the open depth cross section",
            ),
            (
                "@edge-kt",
                "Dive outbox",
                "Upload sonar tracks after surfacing",
            ),
            (
                "@gpu-wgsl",
                "Depth shading",
                "Draw the seabed using corrected depths",
            ),
            (
                "@perf-bench",
                "Pass speed",
                "Benchmark the longest sonar transect",
            ),
            (
                "@dx-cli",
                "Seam doctor",
                "Locate the surveys behind a visible seam",
            ),
            (
                "@release",
                "Chart rollback",
                "Restore the chart before an invalid pass",
            ),
            (
                "@field-rfc",
                "Diver notes",
                "Collect observations about missing coral",
            ),
            (
                "@oracle-rs",
                "Depth baseline",
                "Compare tide corrected depths to survey pins",
            ),
            (
                "@compat-go",
                "Old charts",
                "Load maps without the current correction",
            ),
            (
                "@a11y-ts",
                "Depth voice",
                "Speak the depth range under the pointer",
            ),
        ],
        checks: [
            check(
                "just check depth-grid",
                "Survey lists depth in two units",
                "Convert soundings to metres at import.",
            ),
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
        storage: &[
            " for tile in region {",
            "-    cache.insert(tile.id, tile);",
            "+    let offset = pack.append(tile.bytes())?;",
            "+    offsets.insert(tile.id, offset);",
            " }",
            "+pack.finish(offsets)?;",
        ],
        sdk: &[
            " def read_survey(path):",
            "-    return decode(path.read_bytes())",
            "+    with gzip.open(path, 'rb') as data:",
            "+        for block in chunks(data):",
            "+            yield from decode(block)",
        ],
        qa: &[
            " def test_seam(west, east):",
            "-    assert west and east",
            "+    a = west.edge('right')",
            "+    b = east.edge('left')",
            "+    assert len(a) == len(b)",
            "+    assert max_delta(a, b) < 0.1",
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
        tasks: &[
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
            (
                "@sre-infra",
                "Tide alert",
                "Warn when a departure misses high water",
            ),
            (
                "@proto-idl",
                "Crane schema",
                "Attach lift limits to each crane message",
            ),
            (
                "@zig-io",
                "Dock bursts",
                "Flush crane events at shift boundaries",
            ),
            (
                "@data-sql",
                "Dock audit",
                "Find overlaps across adjacent booking windows",
            ),
            (
                "@docs-rfc",
                "Berth upgrade",
                "Document the change to tide based booking",
            ),
            (
                "@sec-audit",
                "Crane access",
                "Limit booking overrides to the duty planner",
            ),
            (
                "@mac-swift",
                "Pier console",
                "Restore an unfinished berth reassignment",
            ),
            (
                "@edge-kt",
                "Yard scans",
                "Upload container scans after a radio outage",
            ),
            (
                "@gpu-wgsl",
                "Quay heatmap",
                "Shade quays by estimated unloading delay",
            ),
            (
                "@perf-bench",
                "Shift load",
                "Benchmark a vessel arriving at shift change",
            ),
            (
                "@dx-cli",
                "Slot conflicts",
                "Explain why a vessel cannot use its berth",
            ),
            (
                "@release",
                "Pier fallback",
                "Restore the schedule before a crane outage",
            ),
            (
                "@field-rfc",
                "Draft limits",
                "Confirm vessel clearance by pier",
            ),
            (
                "@oracle-rs",
                "Slot baseline",
                "Compare available windows to the harbor log",
            ),
            (
                "@compat-go",
                "Old bookings",
                "Read reservations without a tide reference",
            ),
            (
                "@a11y-ts",
                "Crane voice",
                "Announce crane changes at the selected pier",
            ),
        ],
        checks: [
            check(
                "just check berth-plan",
                "Crane reach is missing from the plan",
                "Require a reach limit for each crane.",
            ),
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
        storage: &[
            " for booking in reservations {",
            "-    archive.add(booking.job, booking)?;",
            "+    let crane = booking.crane_id;",
            "+    let shift = roster.shift(booking.start);",
            "+    archive.add((shift, crane), booking)?;",
            " }",
        ],
        sdk: &[
            " def reserve(vessel, arrival):",
            "-    return assign(vessel)",
            "+    window = tides.next_high(arrival)",
            "+    slot = assign(vessel, window)",
            "+    return Booking(slot.pier, slot.crane)",
        ],
        qa: &[
            " def test_backlog(morning):",
            "-    assert schedule(morning)",
            "+    plan = schedule(morning)",
            "+    assert no_double_booking(plan.cranes)",
            "+    assert plan.queue_depth_at_noon < 4",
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
        tasks: &[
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
            (
                "@sre-infra",
                "Lamp drift",
                "Alert on a projector losing sync",
            ),
            (
                "@proto-idl",
                "Cue schema",
                "Add frame offsets to each projector message",
            ),
            (
                "@zig-io",
                "Frame bursts",
                "Batch cues for the next screen refresh",
            ),
            (
                "@data-sql",
                "Seat audit",
                "Find seats where an edge appears twice",
            ),
            (
                "@docs-rfc",
                "Dome upgrade",
                "Document the calibration file conversion",
            ),
            (
                "@sec-audit",
                "Booth rights",
                "Restrict live cues to the projection booth",
            ),
            (
                "@mac-swift",
                "Console wake",
                "Restore the paused planetarium show",
            ),
            (
                "@edge-kt",
                "Remote cues",
                "Replay tablet cues after reconnecting",
            ),
            (
                "@gpu-wgsl",
                "Seam overlay",
                "Tint overlapping projector footprints",
            ),
            (
                "@perf-bench",
                "Sky load",
                "Benchmark the densest star field",
            ),
            (
                "@dx-cli",
                "Lamp doctor",
                "Explain a projector timing discrepancy",
            ),
            (
                "@release",
                "Show rollback",
                "Return to the last synchronized cue",
            ),
            (
                "@field-rfc",
                "Seat survey",
                "Collect viewing angles from the front row",
            ),
            (
                "@oracle-rs",
                "Dome baseline",
                "Compare projection rays to the surveyed dome",
            ),
            (
                "@compat-go",
                "Old cue files",
                "Play sequences without individual offsets",
            ),
            (
                "@a11y-ts",
                "Show narration",
                "Describe the current constellation between cues",
            ),
        ],
        checks: [
            check(
                "just check dome-rig",
                "One overlap has no black level",
                "Calibrate both sides of each projector pair.",
            ),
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
        storage: &[
            " for cue in sequence {",
            "-    render(load(cue)?);",
            "+    cache.prefetch(cue.next());",
            "+    render(cache.get(cue.id)?);",
            " }",
        ],
        sdk: &[
            " def fade(scene, start, duration):",
            "-    play(scene)",
            "+    end = start + duration",
            "+    for frame in range(start, end):",
            "+        alpha = (frame - start + 1) / duration",
            "+        schedule(scene, frame, alpha)",
        ],
        qa: &[
            " def test_sync(dome):",
            "-    assert dome.playing",
            "+    ticks = dome.latch_all()",
            "+    assert len(ticks) == 12",
            "+    assert max(ticks) - min(ticks) < 1",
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
