use clap::Parser;
use imbusy::{
    app::App,
    cli::CliArgs,
    config::ResolvedConfig,
    sim::{AsymptoticProgress, DagNodeState, WIRE_CEILING, worker::TranscriptRow},
};

#[test]
fn asymptotic_progress_never_reaches_100_early_varies_speed_and_snaps_on_finish() {
    let mut prog = AsymptoticProgress::new(1.23);
    let mut prev = prog.value();
    let mut min_delta = f32::MAX;
    let mut max_delta = 0.0_f32;

    // 1. Over the first 12 seconds (240 ticks * 50ms), progress moves strictly forward
    // with noticeable fast/slow organic velocity variation, never reaching 100%.
    for step in 0..240 {
        let phase_factor = if step % 40 < 15 { 0.35 } else { 1.50 };
        let done = prog.tick(50, phase_factor, 0.5);
        assert!(!done);
        let cur = prog.value();
        assert!(
            cur > prev,
            "progress must move strictly forward while below ceiling"
        );
        let d = cur - prev;
        min_delta = min_delta.min(d);
        max_delta = max_delta.max(d);
        prev = cur;
        assert!(
            cur < WIRE_CEILING,
            "wire reach ({cur}) must never touch WIRE_CEILING ({WIRE_CEILING}) before completion"
        );
    }
    assert!(
        max_delta > min_delta * 3.0,
        "expected variable fast/slow velocity (max_delta={max_delta}, min_delta={min_delta})"
    );

    // 2. Even if an agent stalls in Thinking for 24 full hours without finishing,
    // its progressive wire NEVER reaches WIRE_CEILING (`0.85`) or `1.0` prematurely!
    for _ in 0..86_400 {
        let done = prog.tick(1_000, 1.2, 0.95);
        assert!(!done);
        assert!(prog.value() < WIRE_CEILING);
    }

    // 3. Once the task actually finishes (even from 42%), `begin_finish_snap()` rapidly sprints
    // across the remaining road `[0.42 .. 1.0]` within <= 450ms!
    let mut snap_prog = AsymptoticProgress::with_initial_pos(0.5, 0.42);
    snap_prog.begin_finish_snap();
    let mut finished_at_ms = None;
    let mut last_v = snap_prog.value();
    for step in 1..=20 {
        let hit = snap_prog.tick(25, 1.0, 1.0);
        assert!(snap_prog.value() >= last_v);
        last_v = snap_prog.value();
        if hit {
            finished_at_ms = Some(step * 25);
            break;
        }
    }
    let ms = finished_at_ms.expect("finish snap must reach 100%");
    assert!(
        ms <= 450,
        "finish snap took {ms}ms, expected rapid <450ms catch-up"
    );
    assert_eq!(snap_prog.pct_u8(), 100);
}

#[test]
fn downstream_agents_strictly_wait_until_key_gate_completes_and_comet_arrives() {
    // 10 agents gives all 5 stages: G1 (done on frame 0), G2 (active key gate), G3..G5 (waiting!)
    let cli = CliArgs::parse_from(["imbusy", "-n", "10", "--seed", "42"]);
    let cfg = ResolvedConfig::load(&cli).expect("valid config");
    let mut app = App::from_config(cfg);

    // Locate the current frontier's Key Gatekeeper (`G2`) and the `Waiting` agents in the next wave (`G3`)
    let frontier_w = app.sim.dag.frontier_wave_indices()[0];
    let gk_idx = app.sim.dag.waves[frontier_w].gatekeeper_idx;
    assert!(
        app.sim.workers[gk_idx].dag_state.is_key_gate(),
        "frontier gatekeeper must carry is_key_gate=true"
    );

    let next_waves = app.sim.dag.next_downstream_waves();
    assert!(!next_waves.is_empty());
    let waiting_indices: Vec<usize> = next_waves
        .iter()
        .flat_map(|&wi| app.sim.dag.waves[wi].member_indices.clone())
        .collect();
    assert!(
        waiting_indices.len() >= 2,
        "expected multiple downstream agents waiting on key gate"
    );

    // Record initial transcript row counts of all downstream waiting agents
    let initial_row_counts: Vec<usize> = waiting_indices
        .iter()
        .map(|&idx| {
            assert!(
                app.sim.workers[idx].dag_state.is_waiting(),
                "downstream agent #{idx} must start in Waiting state"
            );
            app.sim.workers[idx].rows.len()
        })
        .collect();

    // 1. Step simulation tick-by-tick until `gk_idx` finishes its Key Gate!
    // Verify that on EVERY tick BEFORE `gk_idx` finishes, its wire creeps strictly forward (< WIRE_CEILING)
    // and downstream waiting agents emit ZERO rows!
    let mut gate_unlocked = false;
    let mut last_wire_reach = app.sim.workers[gk_idx].progress_value();
    for _ in 0..400 {
        app.sim.tick(40);
        if app.sim.workers[gk_idx].dag_state.is_done() {
            gate_unlocked = true;
            break;
        }
        let reach = app.sim.workers[gk_idx].progress_value();
        assert!(
            reach >= last_wire_reach && reach < WIRE_CEILING,
            "active key-gate wire must move monotonically forward and stay below WIRE_CEILING"
        );
        last_wire_reach = reach;
        for (i, &w_idx) in waiting_indices.iter().enumerate() {
            assert!(
                app.sim.workers[w_idx].dag_state.is_waiting(),
                "downstream agent #{w_idx} woke up prematurely before key gate finished!"
            );
            assert_eq!(
                app.sim.workers[w_idx].rows.len(),
                initial_row_counts[i],
                "waiting agent #{w_idx} must not emit any transcript rows while blocked!"
            );
        }
    }
    assert!(gate_unlocked, "key gatekeeper should finish within 16s");
    let gk_artifact = match &app.sim.workers[gk_idx].dag_state {
        DagNodeState::GateDone { artifact, .. } => artifact.clone(),
        other => panic!("expected GateDone on gk, got {other:?}"),
    };

    // 2. Immediately upon key-gate completion, ALL `waiting_indices` must enter `Unlocking`
    // while the wire rapidly sprints across the REMAINING stretch `[last_wire_reach .. 1.0]`
    // (picking up seamlessly rather than restarting from 0.0)!
    for (i, &w_idx) in waiting_indices.iter().enumerate() {
        assert!(
            app.sim.workers[w_idx].dag_state.is_unlocking(),
            "agent #{w_idx} should be in Unlocking state during rapid wire completion sprint"
        );
        assert_eq!(
            app.sim.workers[w_idx].rows.len(),
            initial_row_counts[i],
            "unlocking agent #{w_idx} must wait for wire tip arrival before appending rows"
        );
    }
    assert!(
        app.sim.bus.in_flight.len() >= waiting_indices.len(),
        "Chrono-Loom should carry closing sprint packets for every unlocking target"
    );
    assert!(
        app.sim.bus.in_flight[0].progress >= last_wire_reach - 0.05,
        "post-completion wire sprint must continue from current reach ({last_wire_reach}), got {}",
        app.sim.bus.in_flight[0].progress
    );

    // 3. Advance ~2.4s for the staggered fan-out comets to reach 100% arrival at downstream ports!
    for _ in 0..60 {
        app.sim.tick(45);
    }

    // Every target agent must now be `Active` and have logged `GateUnblocked` with `gk_artifact`!
    for &w_idx in &waiting_indices {
        assert!(
            app.sim.workers[w_idx].dag_state.is_active(),
            "agent #{w_idx} should be Active once unlocking comet lands"
        );
        let has_trigger_banner = app.sim.workers[w_idx].rows.iter().any(|r| {
            matches!(
                r,
                TranscriptRow::GateUnblocked { artifact, .. } if artifact == &gk_artifact
            )
        });
        assert!(
            has_trigger_banner,
            "woken agent #{w_idx} transcript must record exact upstream artifact '{gk_artifact}'"
        );
    }

    // 4. Advance through the remaining waves to verify full-wave Mainline Convergence & next-wave restart!
    let bundles_before = app.sim.bus.bundles.len();
    let mut saw_wave_restart = false;
    for _ in 0..1_200 {
        app.sim.tick(50);
        if app.sim.bus.bundles.len() > bundles_before && app.sim.dag.active_wave_idx == 0 {
            saw_wave_restart = true;
            break;
        }
    }
    assert!(
        saw_wave_restart,
        "completing final DAG wave should fuse a Mainline ConvergenceBundle and start next Sprint Wave at G1"
    );
}
