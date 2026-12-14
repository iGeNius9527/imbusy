use imbusy::layout::{LayoutMode, NavDirection, navigate_spatial};
use ratatui::layout::Rect;

#[test]
fn tiling_engines_cover_viewport_with_zero_overlap_for_2_to_20_agents() {
    let viewports = [
        Rect::new(0, 0, 80, 22),
        Rect::new(0, 2, 120, 36),
        Rect::new(0, 2, 168, 46),
        Rect::new(0, 2, 240, 68),
        Rect::new(4, 3, 64, 38), // portrait split
    ];
    let modes = [LayoutMode::Bento, LayoutMode::Grid, LayoutMode::Spotlight];

    for area in viewports {
        for mode in modes {
            for count in 2..=20 {
                let rects = mode.compute(area, count, 0xCAFE_1234_5678_9ABC + count as u64);
                assert_eq!(
                    rects.len(),
                    count,
                    "mode={mode:?} area={area:?} count={count}"
                );

                // Verify exact cell-by-cell partition: every cell in `area` covered once, zero overlaps
                let w = usize::from(area.width);
                let h = usize::from(area.height);
                let mut coverage = vec![0u8; w * h];

                for (idx, r) in rects.iter().enumerate() {
                    assert!(
                        r.width >= 1 && r.height >= 1,
                        "zero-sized pane #{idx}: {r:?}"
                    );
                    assert!(
                        r.x >= area.x
                            && r.y >= area.y
                            && r.x + r.width <= area.x + area.width
                            && r.y + r.height <= area.y + area.height,
                        "pane #{idx} {r:?} out of bounds of {area:?}"
                    );

                    for py in r.y..(r.y + r.height) {
                        for px in r.x..(r.x + r.width) {
                            let cell_idx = usize::from(py - area.y) * w + usize::from(px - area.x);
                            coverage[cell_idx] += 1;
                        }
                    }
                }

                for (cell_i, &hits) in coverage.iter().enumerate() {
                    assert_eq!(
                        hits, 1,
                        "cell {cell_i} had {hits} hits for mode={mode:?} area={area:?} count={count}"
                    );
                }

                // Verify spatial neighbor navigation stays valid for every pane & direction
                for cur in 0..count {
                    for dir in [
                        NavDirection::Left,
                        NavDirection::Right,
                        NavDirection::Up,
                        NavDirection::Down,
                    ] {
                        let next = navigate_spatial(&rects, cur, dir);
                        assert!(next < count);
                    }
                }
            }
        }
    }
}
