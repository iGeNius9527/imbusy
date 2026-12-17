use imbusy::{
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
        .position(|m| m.id == scene.projects[0].id)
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
                        duplicate = true;
                    }
                    "track.csv" => {
                        assert_eq!(rows.records + 1, batch.packed);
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
    for d in atlas.links.iter().filter(|d| d.to == 5) {
        assert_eq!(batch.manifest(*d).unwrap().records, batch.packed);
    }
    for _ in 0..90 {
        atlas.tick(&mut sim, 50);
    }
    assert_eq!(atlas.orders, Some(OrderBatch::generate(42, 2)));
}
