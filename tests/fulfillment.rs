use imbusy::{
    collab::{atlas::AtlasSnapshot, work::ProjectPhase},
    content::{atlas::Scene, builtin_missions},
    sim::{
        Simulation,
        atlas::{Atlas, DeliveryState, ORDER_COUNT, OrderBatch},
    },
};

#[test]
fn inventory_and_authorization_must_match_on_the_same_orders() {
    let seed = 42;
    let b = OrderBatch::generate(seed, 1);
    assert_eq!(b, OrderBatch::generate(seed, 1));
    assert_ne!(b, OrderBatch::generate(seed, 2));
    assert_ne!(b, OrderBatch::generate(seed + 1, 1));
    assert!(b.packed < b.authorized.min(b.reserved));
    for seed in 0..100 {
        let b = OrderBatch::generate(seed, 1);
        let stock_only = b.reserved - b.packed;
        let pay_only = b.authorized - b.packed;
        assert!(b.packed > 0 && b.packed + stock_only + pay_only <= ORDER_COUNT);
    }
}

#[test]
fn the_two_bad_manifests_are_corrected_before_fulfillment() {
    let scene = Scene::find("rush").unwrap();
    let missions = builtin_missions();
    let index = missions
        .iter()
        .position(|m| m.id == scene.projects[0])
        .unwrap();
    let mut sim = Simulation::new(Some(42), 24, missions, index, vec![]);
    let mut atlas = Atlas::new(&sim);
    let batch = atlas.orders.unwrap();
    let mut duplicate = false;
    let mut missing = false;
    for step in 0..1800 {
        if step % 23 == 0 {
            atlas.focus(&mut sim, (step / 23) % 6);
        }
        atlas.tick(&mut sim, 50);
        assert_eq!(atlas.orders, Some(batch));
        let view = AtlasSnapshot::capture(&atlas, &sim);
        let counts = view.checkout().unwrap();
        assert_eq!(counts.notified.is_some(), atlas.completed_at.is_some());
        if let Some(n) = counts.packed {
            assert_eq!(counts.reserved, Some(batch.reserved));
            assert_eq!(counts.authorized, Some(batch.authorized));
            assert_eq!(n, batch.packed);
        }
        for p in &view.projects {
            if p.phase() == ProjectPhase::Waiting || p.review.is_some() {
                assert_eq!(p.total, p.completed);
                assert!(p.progress < 0.99, "missing units must remain visible");
            }
        }
        assert_eq!(
            [
                ProjectPhase::Fix,
                ProjectPhase::Review,
                ProjectPhase::Waiting,
                ProjectPhase::Working,
                ProjectPhase::Shipped
            ]
            .iter()
            .map(|&p| view.count(p))
            .sum::<usize>(),
            6
        );
        for d in &atlas.links {
            if d.state == DeliveryState::Waiting {
                assert_eq!(batch.manifest(*d), None);
                continue;
            }
            let rows = batch.manifest(*d).unwrap();
            if d.repair().is_some() {
                assert!(!atlas.shipped[d.to]);
                assert!(atlas.teams(&sim)[d.to].pending_review().is_none());
                match d.file {
                    "auth.ndj" => {
                        assert_eq!(rows.records, batch.authorized + 1);
                        assert_eq!(counts.authorized, None);
                        assert_eq!(counts.packed, None);
                        duplicate = true;
                    }
                    "track.csv" => {
                        assert_eq!(rows.records + 1, batch.packed);
                        assert_eq!(counts.tracked, None);
                        missing = true;
                    }
                    _ => panic!("unexpected repair"),
                }
            }
            if d.state == DeliveryState::Integrated {
                assert!(rows.matches());
            }
        }
        if atlas.completed_at.is_some() {
            break;
        }
    }
    assert!(duplicate && missing && atlas.shipped.iter().all(|&s| s));
    let end = AtlasSnapshot::capture(&atlas, &sim).checkout().unwrap();
    assert_eq!(end.notified, Some(batch.packed));
    assert_eq!(end.notified, end.tracked);
    for d in atlas.links.iter().filter(|d| d.to == 5) {
        assert_eq!(batch.manifest(*d).unwrap().records, batch.packed);
    }
    for _ in 0..90 {
        atlas.tick(&mut sim, 50);
    }
    assert_eq!(atlas.orders, Some(OrderBatch::generate(42, 2)));
}

#[test]
fn repeat_playback_balances_clean_shipments_and_repairs_across_seeds() {
    use std::collections::HashSet;
    let missions = builtin_missions();
    let start = missions.iter().position(|m| m.id == "order-hub").unwrap();
    let mut sequences = HashSet::new();
    for seed in [0, 1, 19, 42, 713] {
        let mut sim = Simulation::new(Some(seed), 8, missions.clone(), start, vec![]);
        let mut a = Atlas::new(&sim);
        let mut schedule = Vec::new();
        let mut found = [false; 2];
        let mut last_ready = 0;
        for step in 0..6400 {
            if step % 29 == 0 {
                a.focus(&mut sim, (step / 29) % 6);
            }
            a.tick(&mut sim, 125);
            if let Some(d) = a.recovery() {
                match d.file {
                    "auth.ndj" => found[0] = true,
                    "track.csv" => found[1] = true,
                    other => panic!("{other}"),
                }
                assert!(a.teams(&sim)[d.to].pending_review().is_none());
            }
            if a.completed_at.is_some() && a.round != last_ready {
                let cohort = OrderBatch::generate(seed, a.round);
                assert_eq!(a.orders, Some(cohort));
                let status = AtlasSnapshot::capture(&a, &sim).checkout().unwrap();
                assert_eq!(status.notified, Some(cohort.packed));
                for d in &a.links {
                    assert!(d.accepted(a.orders));
                    let original = cohort
                        .manifest(imbusy::sim::atlas::Delivery { attempt: 1, ..*d })
                        .unwrap();
                    assert_eq!(d.attempt, if original.matches() { 1 } else { 2 });
                }
                schedule.push(found);
                found = [false; 2];
                last_ready = a.round;
                if last_ready == 8 {
                    break;
                }
            }
        }
        assert_eq!(schedule.len(), 8);
        assert_eq!(schedule[0], [true, true]);
        for block in schedule.chunks(4) {
            assert_eq!(block.iter().collect::<HashSet<_>>().len(), 4);
        }
        sequences.insert(schedule);
    }
    assert!(sequences.len() > 1);
}
