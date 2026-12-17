use clap::Parser;
use imbusy::{
    app::App,
    cli::CliArgs,
    collab::{
        atlas::{AtlasSnapshot, WorkerState},
        world::WorldTree,
    },
    config::ResolvedConfig,
    content::atlas::{Cue, SCENES},
    sim::atlas::DeliveryState,
};

fn config(args: &[&str]) -> Result<ResolvedConfig, String> {
    ResolvedConfig::load(&CliArgs::parse_from(
        ["imbusy", "--seed", "42"]
            .into_iter()
            .chain(args.iter().copied()),
    ))
}

fn snapshot(a: &App) -> AtlasSnapshot<'_> {
    AtlasSnapshot::capture(a.atlas.as_ref().unwrap(), &a.sim)
}

#[test]
fn common_roots_do_not_invent_links() {
    let a = App::from_config(config(&["--scene", "parallel", "-n", "24"]).unwrap());
    let atlas = snapshot(&a);
    let world = WorldTree::project(&atlas);
    assert_eq!(
        world.branches.iter().map(|b| b.root).collect::<Vec<_>>(),
        [0, 0, 0]
    );
    assert!(world.branches.iter().all(|b| b.independent()));
    assert_eq!(world.spotlight, None);
    assert!(world.paths.is_empty());
    assert_eq!(atlas.agents, 72);
    for p in atlas.projects {
        assert_eq!(
            p.workers[..p.total]
                .iter()
                .filter(|&&s| s == WorkerState::Done)
                .count(),
            p.completed
        );
    }
}

#[test]
fn bookmarks_follow_the_actual_first_fork_and_completed_input_set() {
    assert!(
        config(&["--scene", "parallel", "--cue", "join"])
            .unwrap_err()
            .contains("unavailable")
    );
    assert_eq!(
        snapshot(&App::from_config(config(&["--cue", "join"]).unwrap()))
            .scene
            .id,
        "rush"
    );
    for scene in &SCENES {
        for n in ["1", "8", "24"] {
            for (cue, name) in [(Cue::Fork, "fork"), (Cue::Join, "join")] {
                if !cue.available_in(scene) {
                    continue;
                }
                let a = App::from_config(
                    config(&["--scene", scene.id, "--cue", name, "-n", n]).unwrap(),
                );
                let atlas = snapshot(&a);
                let tree = WorldTree::project(&atlas);
                let b = tree.branches[atlas.active];
                let path = tree.paths[tree.spotlight.unwrap()];
                if cue == Cue::Fork {
                    assert!(b.outgoing > 1 && b.sent > 0);
                    assert_eq!(path.delivery.from, atlas.active);
                    assert_eq!(path.delivery.state, DeliveryState::InTransit(0));
                } else {
                    assert!(b.incoming > 1 && b.accepted == b.incoming);
                    assert_eq!(path.delivery.to, atlas.active);
                    assert_eq!(path.arrival_ms, Some(0));
                    assert_eq!(path.delivery.state, DeliveryState::Received);
                }
            }
        }
    }
}

#[test]
fn invalid_receipts_stay_out_of_the_join_until_verified() {
    for (cue, file) in [("replay", "auth.ndj"), ("rebuild", "track.csv")] {
        let mut a = App::from_config(config(&["--cue", cue, "-n", "8"]).unwrap());
        let atlas = snapshot(&a);
        let tree = WorldTree::project(&atlas);
        let r = atlas.recovery.unwrap();
        assert_eq!(
            atlas.projects[r.slot].workers[r.worker],
            WorkerState::Attention
        );
        let path = tree.paths[tree.spotlight.unwrap()];
        assert_eq!(path.delivery.file, file);
        assert!(path.arrival_ms.is_none());
        let dest = r.delivery.to;
        assert_eq!(tree.branches[dest].accepted, 1);
        let job = r.job;
        let travel = if job.resend() {
            imbusy::sim::atlas::TRANSIT_MS
        } else {
            0
        };
        for _ in 0..(job.duration_ms + travel) / 50 {
            assert_eq!(WorldTree::project(&snapshot(&a)).branches[dest].accepted, 1);
            a.advance(50);
        }
        let tree = WorldTree::project(&snapshot(&a));
        assert_eq!(tree.branches[dest].accepted, 2);
        let path = tree.paths.iter().find(|p| p.delivery.file == file).unwrap();
        assert_eq!(path.arrival_ms, Some(0));
        assert_eq!(path.delivery.revision, r.delivery.revision);
    }
}

#[test]
fn fan_out_keeps_internal_and_partner_handoffs_distinct() {
    let a = App::from_config(config(&["--scene", "rush", "--cue", "fork", "-n", "16"]).unwrap());
    let tree = WorldTree::project(&snapshot(&a));
    let internal = tree.paths.iter().filter(|p| !p.cross_org).count();
    assert_eq!(internal, 1);
    assert_eq!(
        tree.branches.iter().map(|b| b.root).collect::<Vec<_>>(),
        [0, 0, 2, 3, 4, 0]
    );
    assert_eq!(tree.branches[0].outgoing, 2);
    assert_eq!(
        (tree.branches[3].incoming, tree.branches[3].outgoing),
        (2, 2)
    );
}
