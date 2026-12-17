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
    let a = App::from_config(config(&["--mission", "night-rail", "-n", "24"]).unwrap());
    let atlas = snapshot(&a);
    let world = WorldTree::project(&atlas);
    assert_eq!(
        world.branches.iter().map(|b| b.root).collect::<Vec<_>>(),
        [0, 0, 0, 3, 3, 5]
    );
    assert!(world.branches[1].independent());
    assert_eq!(world.spotlight, None);
    assert_eq!(world.branches[0].outgoing, 2);
    assert!(world.paths.iter().all(|p| p.cross_org));
    assert_eq!(atlas.agents, 144);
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
        config(&["--scene", "meridian", "--cue", "join"])
            .unwrap_err()
            .contains("unavailable")
    );
    assert_eq!(
        snapshot(&App::from_config(config(&["--cue", "join"]).unwrap()))
            .scene
            .id,
        "eclipse"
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
fn a_rollback_revokes_both_arrivals_and_highlights_the_problem_file() {
    let mut a = App::from_config(config(&["--cue", "rollback", "-n", "8"]).unwrap());
    let atlas = snapshot(&a);
    let tree = WorldTree::project(&atlas);
    let r = atlas.recovery.unwrap();
    assert_eq!(
        atlas.projects[r.slot].workers[r.worker],
        WorkerState::Attention
    );
    assert_eq!(
        tree.paths[tree.spotlight.unwrap()].delivery.file,
        "trial.rpt"
    );
    let receiver = r.delivery.to;
    assert_eq!(tree.branches[receiver].accepted, 0);
    for path in tree.paths.iter().filter(|p| p.delivery.to == receiver) {
        assert!(path.arrival_ms.is_none() && path.delivery.repair().is_some());
    }
    for _ in 0..204 {
        a.advance(50);
    }
    let tree = WorldTree::project(&snapshot(&a));
    assert_eq!(tree.branches[receiver].accepted, 2);
    assert_eq!(
        tree.paths
            .iter()
            .filter(|p| p.arrival_ms == Some(0))
            .count(),
        2
    );
}

#[test]
fn fan_out_keeps_internal_and_partner_handoffs_distinct() {
    let a =
        App::from_config(config(&["--scene", "festival", "--cue", "fork", "-n", "16"]).unwrap());
    let tree = WorldTree::project(&snapshot(&a));
    let internal = tree.paths.iter().filter(|p| !p.cross_org).count();
    assert_eq!(internal, 2);
    assert_eq!(tree.branches[0].outgoing, 3);
    assert_eq!(
        (tree.branches[4].incoming, tree.branches[4].outgoing),
        (3, 1)
    );
}
