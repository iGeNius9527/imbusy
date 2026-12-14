use imbusy::{
    collab::CollabSnapshot,
    content::builtin_missions,
    sim::{Simulation, StoryBeatKind},
};

/// The "Book of Time" chronicle must narrate the causal story: a sprint opens, chapters are sealed
/// by their Key Gatekeepers (waking downstream timelines), failed verifications surface as Nexus
/// Events, and every full wave is woven into the Sacred Mainline.
#[test]
fn story_beats_narrate_chapters_nexus_events_and_mainline_weaves() {
    let mut sim = Simulation::new(Some(42), 10, builtin_missions(), 0, Vec::new());

    // Frame 0 already reads like a story: it begins, and chapter I is sealed.
    let kinds: Vec<StoryBeatKind> = sim.bus.beats.iter().map(|b| b.kind).collect();
    assert_eq!(kinds.first(), Some(&StoryBeatKind::StoryBegins));
    assert!(kinds.contains(&StoryBeatKind::ChapterSealed));

    let mut saw_weave = false;
    let mut saw_nexus = false;
    let mut saw_heat = false;
    for _ in 0..(180_000 / 50) {
        sim.tick(50);
        saw_weave |= sim
            .bus
            .beats
            .iter()
            .any(|b| b.kind == StoryBeatKind::MainlineWeave);
        saw_nexus |= sim
            .bus
            .beats
            .iter()
            .any(|b| b.kind == StoryBeatKind::NexusEvent && !b.detail.is_empty());
        let snap = CollabSnapshot::capture(&sim, 0);
        saw_heat |= snap.nodes.iter().any(|n| n.nexus_heat > 0.0);
        assert!(snap.beats.len() <= imbusy::sim::bus::MAX_STORY_BEATS);
        for n in &snap.nodes {
            assert!((0.0..=1.0).contains(&n.nexus_heat));
            assert!((0.0..=1.0).contains(&n.pulse));
        }
        if saw_weave && saw_nexus && saw_heat {
            break;
        }
    }
    assert!(saw_weave, "a full sprint wave must be woven into main");
    assert!(
        saw_nexus,
        "failed verifications must be chronicled as Nexus Events"
    );
    assert!(
        saw_heat,
        "Nexus Events must flare the agent's timeline in the snapshot"
    );
}
