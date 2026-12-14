use ratatui::layout::Rect;

/// Asymmetric Binary Space Partitioning (`bspwm` / `tmux` organic Bento splits).
///
/// Recursively splits the viewport along the visually longer axis (accounting for
/// ~1:2.15 terminal character cell aspect ratio) with slight deterministic jitter
/// so the workspace looks like an organically arranged developer multi-pane session.
pub fn compute_bsp(area: Rect, count: usize, seed: u64) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(count);
    split_node(area, count, seed, 0, &mut out);
    out
}

fn split_node(area: Rect, count: usize, seed: u64, depth: u32, out: &mut Vec<Rect>) {
    if count <= 1 || (area.width <= 3 && area.height <= 2) {
        for _ in 0..count.max(1) {
            out.push(area);
        }
        return;
    }

    // Mix node-specific deterministic hash so sibling branches get distinct organic ratios.
    let h = mix64(seed ^ ((depth as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ (count as u64));

    // Occasionally choose an asymmetric leaf count split (e.g. 2/5 vs 3/5) when >= 5 panes
    // to create a focal pane without starving smaller panes.
    let left_count = if count >= 5 && (h & 0b11) == 0 {
        (count * 2 / 5).max(1)
    } else {
        count / 2
    };
    let right_count = count - left_count;

    // Terminal character cells are ~2.15x taller than wide.
    let visual_w = f32::from(area.width);
    let visual_h = f32::from(area.height) * 2.15;

    // Decide whether to split horizontally (Left | Right) or vertically (Top / Bottom).
    let split_horizontal = if area.width < 28 && area.height >= 8 {
        false
    } else if area.height < 8 && area.width >= 28 {
        true
    } else {
        visual_w >= visual_h
    };

    // Base proportional ratio with mild +/- 5% organic variation.
    let base_ratio = (left_count as f32) / (count as f32);
    let jitter_raw = (((h >> 16) % 101) as f32 / 100.0) - 0.5; // -0.5 .. +0.5
    let jitter = if count <= 4 {
        jitter_raw * 0.12
    } else {
        jitter_raw * 0.07
    };
    let ratio = (base_ratio + jitter).clamp(0.22, 0.78);

    if split_horizontal && area.width >= 2 {
        let mut left_w =
            ((f32::from(area.width) * ratio).round() as u16).clamp(1, area.width.saturating_sub(1));
        // Ensure neither branch gets narrower than minimum viable cells per leaf when room exists.
        let min_left = (left_count as u16).min(area.width / 2).max(1);
        let min_right = (right_count as u16).min(area.width / 2).max(1);
        if left_w < min_left {
            left_w = min_left;
        } else if area.width - left_w < min_right {
            left_w = area.width - min_right;
        }

        let left_rect = Rect::new(area.x, area.y, left_w, area.height);
        let right_rect = Rect::new(area.x + left_w, area.y, area.width - left_w, area.height);

        split_node(left_rect, left_count, h.rotate_left(13), depth + 1, out);
        split_node(right_rect, right_count, h.rotate_right(17), depth + 1, out);
    } else if area.height >= 2 {
        let mut top_h = ((f32::from(area.height) * ratio).round() as u16)
            .clamp(1, area.height.saturating_sub(1));
        let min_top = (left_count as u16).min(area.height / 2).max(1);
        let min_bot = (right_count as u16).min(area.height / 2).max(1);
        if top_h < min_top {
            top_h = min_top;
        } else if area.height - top_h < min_bot {
            top_h = area.height - min_bot;
        }

        let top_rect = Rect::new(area.x, area.y, area.width, top_h);
        let bot_rect = Rect::new(area.x, area.y + top_h, area.width, area.height - top_h);

        split_node(top_rect, left_count, h.rotate_left(13), depth + 1, out);
        split_node(bot_rect, right_count, h.rotate_right(17), depth + 1, out);
    } else {
        for _ in 0..count {
            out.push(area);
        }
    }
}

#[inline]
fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
