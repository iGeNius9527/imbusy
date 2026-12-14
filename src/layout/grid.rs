use ratatui::layout::Rect;

/// Balanced ragged-grid tiler that partitions `area` into `count` panes
/// with zero empty holes (every row spans 100% of `area.width`).
pub fn compute_grid(area: Rect, count: usize) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    if count == 1 {
        return vec![area];
    }

    // Choose row count that yields balanced terminal pane proportions (~3.0 width:height cell ratio).
    let mut best_rows = 1usize;
    let mut best_score = f32::MAX;

    for rows in 1..=count {
        let max_cols = count.div_ceil(rows);
        let pane_w = f32::from(area.width) / (max_cols as f32);
        let pane_h = f32::from(area.height) / (rows as f32);

        if pane_h < 3.0 && rows > 1 {
            continue;
        }

        let target_ratio = 3.2_f32; // ~35 cols by 11 rows looks crisp for code terminals
        let actual_ratio = (pane_w / pane_h.max(1.0)).max(0.1);
        let ratio_cost = (actual_ratio / target_ratio).ln().abs();

        // Slight penalty when rows have uneven column counts so 4x3 beats 5+5+2 when close.
        let remainder = count % rows;
        let ragged_penalty = if remainder == 0 { 0.0 } else { 0.12 };

        // Penalty if panes become too narrow for agent header + code.
        let narrow_penalty = if pane_w < 26.0 {
            (26.0 - pane_w) * 0.08
        } else {
            0.0
        };

        let score = ratio_cost + ragged_penalty + narrow_penalty;
        if score < best_score {
            best_score = score;
            best_rows = rows;
        }
    }

    let rows = best_rows.max(1);
    let base_cols = count / rows;
    let extra = count % rows;

    let mut out = Vec::with_capacity(count);
    let mut y_cursor = area.y;

    for r in 0..rows {
        let remaining_rows = (rows - r) as u16;
        let remaining_h = (area.y + area.height).saturating_sub(y_cursor);
        let row_h = if r + 1 == rows || remaining_rows == 0 {
            remaining_h
        } else {
            remaining_h / remaining_rows
        };

        // Top rows get +1 column when `count` isn't divisible by `rows`.
        let cols_in_row = base_cols + usize::from(r < extra);
        let mut x_cursor = area.x;

        for c in 0..cols_in_row {
            let remaining_cols = (cols_in_row - c) as u16;
            let remaining_w = (area.x + area.width).saturating_sub(x_cursor);
            let col_w = if c + 1 == cols_in_row || remaining_cols == 0 {
                remaining_w
            } else {
                remaining_w / remaining_cols
            };

            out.push(Rect::new(x_cursor, y_cursor, col_w, row_h));
            x_cursor = x_cursor.saturating_add(col_w);
        }

        y_cursor = y_cursor.saturating_add(row_h);
    }

    out
}
