use ratatui::layout::Rect;

use super::grid::compute_grid;

/// Lead-Architect Spotlight + Swarm Grid layout.
///
/// Gives Pane #0 (typically the Tech Lead / Staff Architect or promoted agent)
/// a spacious master viewport on the left (or top on narrow terminals), while
/// tiling the remaining `count - 1` collaborating agents across the swarm deck.
pub fn compute_spotlight(area: Rect, count: usize) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    if count == 1 {
        return vec![area];
    }

    let mut out = Vec::with_capacity(count);

    // On normal/wide terminals split horizontally; on narrow portrait terminals split vertically.
    if area.width >= 72 || area.width >= area.height * 2 {
        let lead_pct: u32 = match count {
            2 => 54,
            3..=6 => 42,
            7..=12 => 36,
            _ => 32,
        };
        let lead_w = ((u32::from(area.width) * lead_pct / 100) as u16)
            .clamp(1, area.width.saturating_sub(1));

        let lead_rect = Rect::new(area.x, area.y, lead_w, area.height);
        let swarm_rect = Rect::new(area.x + lead_w, area.y, area.width - lead_w, area.height);

        out.push(lead_rect);
        out.extend(compute_grid(swarm_rect, count - 1));
    } else {
        let lead_h =
            ((u32::from(area.height) * 40 / 100) as u16).clamp(1, area.height.saturating_sub(1));
        let lead_rect = Rect::new(area.x, area.y, area.width, lead_h);
        let swarm_rect = Rect::new(area.x, area.y + lead_h, area.width, area.height - lead_h);

        out.push(lead_rect);
        out.extend(compute_grid(swarm_rect, count - 1));
    }

    out
}
