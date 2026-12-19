use clap::Parser;
use imbusy::{
    action::AppAction,
    app::App,
    cli::CliArgs,
    collab::{
        CollabSnapshot, FlowLane,
        atlas::AtlasSnapshot,
        board::{Board, BoardFilter},
        inbox::{InboxFilter, Priority},
    },
    config::ResolvedConfig,
    sim::TaskAlert,
};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

fn app(args: &[&str]) -> App {
    let cli = CliArgs::parse_from(
        ["imbusy", "--seed", "42", "-n", "24"]
            .into_iter()
            .chain(args.iter().copied()),
    );
    App::from_config(ResolvedConfig::load(&cli).unwrap())
}

fn key(a: &mut App, code: KeyCode) {
    a.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

fn type_in(a: &mut App, text: &str) {
    for c in text.chars() {
        key(a, KeyCode::Char(c));
    }
}

fn click(a: &mut App, column: u16, row: u16) {
    a.handle_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    });
}

#[test]
fn a_frozen_search_finds_both_sides_of_a_receipt_and_traces_it_back() {
    let mut a = app(&["--scene", "rush", "--cue", "replay"]);
    let clock = a.atlas.as_ref().unwrap().elapsed_ms;
    type_in(&mut a, "!");
    let list = a.inbox.as_ref().unwrap();
    assert_eq!(list.results(), 6 * 24);
    assert_eq!(list.entry(0).unwrap().priority, Priority::Repair);
    assert!(!a.advance(5_000));
    type_in(&mut a, "auth.ndj");
    // The two exchange endpoints plus the engineer repairing the import.
    let list = a.inbox.as_ref().unwrap();
    assert_eq!(list.results(), 3);
    assert_eq!(list.entry(0).unwrap().handle, "@core-rs");
    type_in(&mut a, " @qa-fuzz PCK-");
    assert!(!a.should_quit);
    let list = a.inbox.as_ref().unwrap();
    assert_eq!(list.results(), 1);
    let row = list.entry(0).unwrap();
    assert_eq!(row.company, "Warehouse");
    assert!(row.files.contains("Payments"));
    let ticket = row.key.clone();
    key(&mut a, KeyCode::Enter);
    assert!(a.inbox.is_none());
    assert_eq!(a.sim.current_mission().id, "pick-wave");
    assert_eq!(a.focused, a.sim.release_owner());
    assert_eq!(
        CollabSnapshot::capture(&a.sim, a.focused).nodes[a.focused].ticket_key,
        ticket
    );
    type_in(&mut a, "<");
    assert_eq!(a.sim.current_mission().id, "pay-guard");
    assert_eq!(a.sim.workers[a.focused].role.handle, "@qa-fuzz");
    type_in(&mut a, ">");
    assert_eq!(a.sim.current_mission().id, "pick-wave");
    assert_eq!(a.atlas.as_ref().unwrap().elapsed_ms, clock);
    assert!(a.advance(50));
}

#[test]
fn inbox_owns_its_mouse_and_keyboard_and_respects_a_manual_pause() {
    let mut a = app(&["--scene", "rush", "--board", "kanban"]);
    assert!(a.atlas.is_some());
    type_in(&mut a, " Fzzz");
    assert!(a.paused);
    key(&mut a, KeyCode::Enter);
    assert!(a.render_svg_snapshot(80, 24).contains("No matches"));
    click(&mut a, 0, 0);
    assert!(a.inbox.is_some());
    key(&mut a, KeyCode::Esc);
    assert!(a.paused && a.inbox.is_none());
    type_in(&mut a, "!zzz");
    a.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL));
    type_in(&mut a, "courier");
    assert_eq!(a.inbox.as_ref().unwrap().results(), 24);
    key(&mut a, KeyCode::End);
    for (w, h) in [(40, 10), (80, 24), (150, 42)] {
        let svg = a.render_svg_snapshot(w, h);
        assert!(svg.contains("DEMO"));
        let (x, y) = (0..w)
            .flat_map(|x| (0..h).map(move |y| (x, y)))
            .find(|&(x, y)| a.hit_map.hit_test_action(x, y) == Some(AppAction::InboxSelect(23)))
            .unwrap();
        if w == 150 {
            click(&mut a, x, y);
        }
    }
    assert!(a.inbox.is_none() && a.paused);
    assert_eq!(a.sim.current_mission().id, "label-desk");
    assert!(!a.advance(200));
}

#[test]
fn project_trace_tracks_real_gates_and_review_reverses_the_direction() {
    let mut a = app(&["--mission", "order-service"]);
    assert!(a.atlas.is_none());
    a.dispatch(AppAction::FocusPane(0));
    type_in(&mut a, ">>");
    assert_eq!(a.sim.workers[a.focused].role.handle, "@api-go");
    type_in(&mut a, "<");
    assert_eq!(a.sim.workers[a.focused].role.handle, "@core-rs");
    type_in(&mut a, "!");
    assert_eq!(a.inbox.as_ref().unwrap().results(), 24);
    for board in ["stories", "kanban"] {
        let mut a = app(&["--scene", "rush", "--board", board, "--cue", "changes"]);
        let j = a.sim.pending_review().unwrap();
        let snapshot = AtlasSnapshot::capture(a.atlas.as_ref().unwrap(), &a.sim);
        assert_eq!(snapshot.projects[snapshot.active].review, Some(j));
        assert_eq!(a.focused, j.author);
        type_in(&mut a, "<");
        assert_eq!(Some(a.focused), j.reviewer);
        type_in(&mut a, ">");
        assert_eq!(a.focused, j.author);
    }
}

#[test]
fn the_named_world_path_has_clickable_owners_and_a_reconciled_batch() {
    let mut a = app(&["--scene", "rush", "--cue", "replay"]);
    let svg = a.render_svg_snapshot(154, 44);
    for phrase in [
        "1,200 orders",
        "expected",
        "Find work",
        "Packing",
        "Payments",
        "Receipts",
    ] {
        assert!(svg.contains(phrase), "{phrase}");
    }
    let s = AtlasSnapshot::capture(a.atlas.as_ref().unwrap(), &a.sim);
    let d = *s.links.iter().find(|d| d.file == "auth.ndj").unwrap();
    let endpoints = s.endpoints(d);
    for (project, worker) in endpoints {
        a.render_svg_snapshot(154, 44);
        let col = (0..154)
            .find(|&x| {
                a.hit_map.hit_test_action(x, 41)
                    == Some(AppAction::FocusAssignment { project, worker })
            })
            .unwrap();
        click(&mut a, col, 41);
        assert_eq!(
            (a.atlas.as_ref().unwrap().active(), a.focused),
            (project, worker)
        );
    }
    let mut b = app(&["--scene", "rush", "--cue", "release"]);
    let frame = b.render_svg_snapshot(154, 44);
    assert_eq!(frame.matches("One notice per tracked parcel").count(), 1);
    assert!(frame.contains("114 on hold") && frame.contains("Notified 1,086"));
}

#[test]
fn team_tree_traces_the_repair_crew_and_shows_the_actual_review_record() {
    let mut a = app(&["--scene", "rush", "--board", "stories", "--cue", "replay"]);
    let svg = a.render_svg_snapshot(80, 24);
    assert!(svg.contains("Josh") && svg.contains("Rob") && svg.contains("Receipts"));
    assert!(!svg.contains("coherence"));
    let initial = a.focused;
    type_in(&mut a, ">");
    assert_eq!(a.sim.workers[a.focused].role.handle, "@qa-fuzz");
    type_in(&mut a, "<");
    assert_eq!(a.focused, initial);
    let mut b = app(&["--scene", "rush", "--board", "stories", "--cue", "changes"]);
    let check = b.sim.pending_review().unwrap();
    key(&mut b, KeyCode::Enter);
    let report = b.render_svg_snapshot(144, 40);
    assert!(report.contains("EVIDENCE"));
    assert!(report.contains(check.acceptance.condition));
    assert!(report.contains(check.acceptance.evidence));
    key(&mut b, KeyCode::Esc);
    let view = b.render_svg_snapshot(144, 40);
    assert!(view.contains("Changes") && view.contains("Add evidence"));
    assert!(!view.contains("approved → main"));
}

#[test]
fn next_attention_jumps_to_root_blockers_across_projects_while_paused() {
    let mut a = app(&["--scene", "rush", "--cue", "replay"]);
    key(&mut a, KeyCode::Char(' '));
    assert!(a.paused);
    let clock = a.atlas.as_ref().unwrap().elapsed_ms;

    // Collect every Tier 0 root action across all projects.
    let mut expected_roots = Vec::new();
    {
        let atlas = a.atlas.as_ref().unwrap();
        for (project, team) in atlas.teams(&a.sim).into_iter().enumerate() {
            let mut portfolio = AtlasSnapshot::capture(atlas, &a.sim);
            portfolio.active = project;
            let mut snap = CollabSnapshot::capture(team, 0);
            snap.atlas = Some(portfolio);
            for node in &snap.nodes {
                if snap.is_action_root(node.index) {
                    expected_roots.push((project, node.index));
                }
            }
        }
    }
    assert!(
        expected_roots.len() >= 2,
        "expected multiple root issues in rush replay"
    );

    // Cycle `;` once per root and verify it visits each root without advancing time.
    let mut visited = Vec::new();
    for _ in 0..expected_roots.len() {
        key(&mut a, KeyCode::Char(';'));
        assert!(a.paused);
        assert_eq!(a.atlas.as_ref().unwrap().elapsed_ms, clock);
        visited.push((a.atlas.as_ref().unwrap().active(), a.focused));
    }
    visited.sort_unstable();
    assert_eq!(visited, expected_roots);

    // Check shared portfolio triage helpers stay consistent and match per-project CollabSnapshot totals.
    let portfolio = AtlasSnapshot::capture(a.atlas.as_ref().unwrap(), &a.sim);
    let summary = portfolio.triage_summary();
    assert_eq!(
        summary.action + summary.review + summary.running + summary.waiting + summary.done,
        portfolio.agents
    );
    let (fix_projects, _review_projects) = portfolio.actionable_projects();
    assert!(fix_projects >= 1);
    for cue in ["replay", "review"] {
        let b = app(&["--scene", "rush", "--cue", cue]);
        let atlas = b.atlas.as_ref().unwrap();
        let pf = AtlasSnapshot::capture(atlas, &b.sim);
        let mut combined = imbusy::collab::work::TriageSummary::default();
        for (project, team) in atlas.teams(&b.sim).into_iter().enumerate() {
            let mut sub = AtlasSnapshot::capture(atlas, &b.sim);
            sub.active = project;
            let mut s = CollabSnapshot::capture(team, 0);
            s.review = sub.projects[project].review;
            s.atlas = Some(sub);
            let local = s.triage_summary();
            combined.action += local.action;
            combined.review += local.review;
            combined.running += local.running;
            combined.waiting += local.waiting;
            combined.done += local.done;
        }
        assert_eq!(
            pf.triage_summary(),
            combined,
            "AtlasSnapshot and CollabSnapshot triage_summary diverged on rush --cue {cue}"
        );
    }

    // In software at 1800ms, `;` jumps straight to the single root failure and
    // skips all 4 passively blocked downstream cards.
    let mut sw = app(&["--scene", "software", "--mode", "kanban"]);
    for _ in 0..36 {
        sw.advance(50);
    }
    key(&mut sw, KeyCode::Char(' '));
    let sw_clock = sw.atlas.as_ref().unwrap().elapsed_ms;
    let mut snap = CollabSnapshot::capture(&sw.sim, sw.focused);
    let sw_atlas = AtlasSnapshot::capture(sw.atlas.as_ref().unwrap(), &sw.sim);
    let atlas_summary = sw_atlas.triage_summary();
    snap.atlas = Some(sw_atlas);
    let blocked_idx = snap
        .nodes
        .iter()
        .find(|n| matches!(n.alert, Some(TaskAlert::Blocked(_))))
        .unwrap()
        .index;
    let root_idx = snap
        .nodes
        .iter()
        .find(|n| snap.is_action_root(n.index))
        .unwrap()
        .index;
    assert!(!snap.is_action_root(blocked_idx));
    assert!(snap.blast_radius(root_idx) >= 1);
    assert!(snap.upstream_progress(blocked_idx).is_some());
    let local_summary = snap.triage_summary();
    assert_eq!(atlas_summary, local_summary);
    assert_eq!(local_summary.action, 1);
    assert_eq!(
        local_summary.action
            + local_summary.review
            + local_summary.running
            + local_summary.waiting
            + local_summary.done,
        snap.nodes.len()
    );

    // Default software team size at 1800ms (matching preview-blocked.svg): action == 1, running == 0.
    let cli_default = CliArgs::parse_from([
        "imbusy", "--seed", "42", "--scene", "software", "--mode", "kanban",
    ]);
    let mut sw_default = App::from_config(ResolvedConfig::load(&cli_default).unwrap());
    for _ in 0..36 {
        sw_default.advance(50);
    }
    let mut def_snap = CollabSnapshot::capture(&sw_default.sim, sw_default.focused);
    let def_atlas = AtlasSnapshot::capture(sw_default.atlas.as_ref().unwrap(), &sw_default.sim);
    let def_atlas_summary = def_atlas.triage_summary();
    def_snap.atlas = Some(def_atlas);
    let def_local_summary = def_snap.triage_summary();
    assert_eq!(def_atlas_summary, def_local_summary);
    assert_eq!(def_local_summary.action, 1);
    assert_eq!(def_local_summary.running, 0);

    sw.focused = blocked_idx;
    key(&mut sw, KeyCode::Char(';'));
    assert_eq!(sw.focused, root_idx);
    assert!(sw.paused);
    assert_eq!(sw.atlas.as_ref().unwrap().elapsed_ms, sw_clock);
}

#[test]
fn inbox_status_filters_work_via_ctrl_f_and_clickable_pills() {
    let mut a = app(&["--scene", "rush", "--cue", "replay"]);
    type_in(&mut a, "!");
    let (total, action_n, review_n, active_n) = {
        let list = a.inbox.as_ref().unwrap();
        assert_eq!(list.mode, InboxFilter::All);
        (
            list.results(),
            list.action_count,
            list.review_count,
            list.active_count,
        )
    };
    assert!(action_n > 0);
    assert!(total > action_n + review_n + active_n);

    // Wide modal displays triage pills and downstream blast radius in preview.
    let svg = a.render_svg_snapshot(120, 36);
    assert!(svg.contains(&format!("All {total}")));
    assert!(svg.contains(&format!("Action {action_n}")));
    assert!(svg.contains(&format!("Review {review_n}")));
    assert!(svg.contains(&format!("Working {active_n}")));

    // Clicking the Action pill filters strictly to action priorities.
    let (x, y) = (0..120)
        .flat_map(|x| (0..36).map(move |y| (x, y)))
        .find(|&(x, y)| {
            a.hit_map.hit_test_action(x, y) == Some(AppAction::InboxFilter(InboxFilter::Action))
        })
        .unwrap();
    click(&mut a, x, y);
    let list = a.inbox.as_ref().unwrap();
    assert_eq!(list.mode, InboxFilter::Action);
    assert_eq!(list.results(), action_n);
    for i in 0..list.results() {
        assert!(InboxFilter::Action.includes(list.entry(i).unwrap().priority));
    }

    // Ctrl+F cycles Review -> Active -> All.
    a.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    assert_eq!(a.inbox.as_ref().unwrap().mode, InboxFilter::Review);
    assert_eq!(a.inbox.as_ref().unwrap().results(), review_n);
    a.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    assert_eq!(a.inbox.as_ref().unwrap().mode, InboxFilter::Active);
    assert_eq!(a.inbox.as_ref().unwrap().results(), active_n);
    a.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    assert_eq!(a.inbox.as_ref().unwrap().mode, InboxFilter::All);
    assert_eq!(a.inbox.as_ref().unwrap().results(), total);

    // Ensure active count, blast radius, and scope render in the wide modal.
    let mut sw = app(&["--scene", "software"]);
    for _ in 0..36 {
        sw.advance(50);
    }
    type_in(&mut sw, "!");
    assert!(sw.inbox.as_ref().unwrap().active_count > 0);
    let preview_svg = sw.render_svg_snapshot(120, 36);
    assert!(preview_svg.contains("Unblocks "));
    // Scope column is rendered at wide modal width (>= 94 cols).
    let first = sw.inbox.as_ref().unwrap().entry(0).unwrap();
    assert!(!first.scope.is_empty());
    assert!(preview_svg.contains(&first.scope));
}

#[test]
fn board_sorts_root_actions_ahead_of_passively_blocked_cards() {
    let mut a = app(&["--mission", "order-service", "--board", "kanban"]);
    for _ in 0..10 {
        a.advance(50);
    }
    let active_slots: Vec<usize> = {
        let snap = CollabSnapshot::capture(&a.sim, 0);
        snap.nodes
            .iter()
            .filter(|n| n.lane == FlowLane::InProgress)
            .map(|n| n.index)
            .collect()
    };
    assert!(active_slots.len() >= 2, "expected >=2 in-progress workers");
    let low_slot_passive = active_slots[0];
    let high_slot_root = active_slots[active_slots.len() - 1];
    a.sim.workers[low_slot_passive].alert = Some(TaskAlert::Blocked("upstream"));
    a.sim.workers[high_slot_root].alert = Some(TaskAlert::Failed("check failed"));

    let snap = CollabSnapshot::capture(&a.sim, 0);
    assert!(!snap.is_action_root(low_slot_passive));
    assert!(snap.is_action_root(high_slot_root));
    let board = Board::filtered(&snap, BoardFilter::Attention);
    let lane = &board.lanes[1];
    let root_pos = lane.iter().position(|&i| i == high_slot_root).unwrap();
    let passive_pos = lane.iter().position(|&i| i == low_slot_passive).unwrap();
    assert!(
        root_pos < passive_pos,
        "expected root failure (slot {high_slot_root}) ahead of passively blocked card (slot {low_slot_passive})"
    );
}
