//! Vertical Chrono-Loom Spine Canvas (`BookSpineView` & `RightDockView`).

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
};

use crate::{
    collab::{CollabSnapshot, NodeLifecycle},
    content::PipelineStage,
    theme::ThemePalette,
    util::truncate_to_width,
};

use super::vector_canvas::{
    VectorCrtCanvas, eval_cubic_bezier, key_gate_beam_palette, put_str_styled, stage_color_themed,
    stage_vector_palette, stem_only,
};

fn port_to_hub_ctrls(
    is_left: bool,
    sy: f32,
    sub_w: f32,
    center_sx: f32,
    core_sy: f32,
) -> ((f32, f32), (f32, f32)) {
    let c1 = (if is_left { sub_w * 0.34 } else { sub_w * 0.66 }, sy);
    let c2 = (center_sx, sy * 0.28 + core_sy * 0.72);
    (c1, c2)
}

#[inline]
fn hub_to_port_ctrls(
    is_left: bool,
    sy: f32,
    sub_w: f32,
    center_sx: f32,
    core_sy: f32,
) -> ((f32, f32), (f32, f32)) {
    let c1 = (center_sx, core_sy * 0.72 + sy * 0.28);
    let c2 = (if is_left { sub_w * 0.34 } else { sub_w * 0.66 }, sy);
    (c1, c2)
}

/// Renders the Vertical **High-PPI Vector-CRT / Plotter Chrono-Loom Canvas** driven purely by [`CollabSnapshot`].
pub fn render_vertical_loom_canvas(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    pane_rects: &[Rect],
    theme: &ThemePalette,
) {
    if area.width < 14 || area.height < 6 {
        return;
    }

    let cols = usize::from(area.width);
    let rows = usize::from(area.height);
    let phase = snap.anim_phase;
    let flare = snap.pulse_flare;
    let is_light = theme.is_light;
    let key_pal = key_gate_beam_palette(is_light);
    let mut canvas = VectorCrtCanvas::new(cols, rows, theme, phase);

    let sub_w = canvas.sub_w as f32;
    let sub_h = canvas.sub_h as f32;
    let center_sx = sub_w * 0.5;
    let core_y_norm = 0.52_f32;
    let core_sy = sub_h * core_y_norm;
    let top_sy = 6.0_f32;

    canvas.draw_vector_loom_reticle(center_sx, core_sy, flare, phase);

    let n_agents = snap.nodes.len();
    let mut used_left_rows = vec![false; rows];
    let mut used_right_rows = vec![false; rows];
    let mut ports: Vec<(bool, u16, f32, f32)> = Vec::with_capacity(n_agents);

    for idx in 0..n_agents {
        let (is_left, raw_row) = resolve_agent_port_row(idx, n_agents, area, pane_rects);
        let mut r = (raw_row as usize).clamp(2, rows.saturating_sub(2));
        let used = if is_left {
            &mut used_left_rows
        } else {
            &mut used_right_rows
        };
        if used[r] {
            for delta in [1isize, -1, 2, -2, 3, -3] {
                let cand =
                    (r as isize + delta).clamp(2, (rows.saturating_sub(2)) as isize) as usize;
                if !used[cand] {
                    r = cand;
                    break;
                }
            }
        }
        used[r] = true;

        let sx = if is_left {
            10.5
        } else {
            (sub_w - 11.5).max(11.5)
        };
        let sy = (r as f32 + 0.5) * 4.0;
        ports.push((is_left, r as u16, sx, sy));
    }

    let mut port_drawn = vec![false; n_agents];
    let mut trunk_drawn = false;
    let mut sprint_labels: Vec<(u16, u16, String, Color)> = Vec::new();

    // 1. Dormant Runways & Locked Completed Hairlines
    let active_gk_past_hub = snap.nodes.iter().any(|n| {
        matches!(
            n.lifecycle,
            NodeLifecycle::Working {
                is_key_gate: true,
                reach,
                ..
            } if reach > 0.50
        )
    });

    for (idx, &(is_left, _, sx, sy)) in ports.iter().enumerate() {
        match &snap.nodes[idx].lifecycle {
            NodeLifecycle::Completed { .. } => {
                let is_sprinting_from = snap.in_flight.iter().any(|p| p.from_idx == idx);
                if !is_sprinting_from {
                    port_drawn[idx] = true;
                    let (c1, c2) = port_to_hub_ctrls(is_left, sy, sub_w, center_sx, core_sy);
                    canvas.draw_hairline_locked_wire((sx, sy), c1, c2, (center_sx, core_sy), phase);
                }
            }
            NodeLifecycle::Blocked { .. }
                if !(active_gk_past_hub && snap.direct_frontier_dependents.contains(&idx)) =>
            {
                port_drawn[idx] = true;
                let (tc1, tc2) = hub_to_port_ctrls(is_left, sy, sub_w, center_sx, core_sy);
                canvas.draw_micro_dotted_track(
                    (center_sx, core_sy),
                    tc1,
                    tc2,
                    (sx, sy),
                    0.0,
                    false,
                );
            }
            _ => {}
        }
    }

    // 2. Active Co-Workers (`Port -> LOOM` progressive stage hairlines)
    for (idx, &(is_left, _, sx, sy)) in ports.iter().enumerate() {
        if port_drawn[idx] {
            continue;
        }
        let node = &snap.nodes[idx];
        if let NodeLifecycle::Working {
            is_key_gate: false,
            reach,
            is_finishing_sprint,
            ..
        } = node.lifecycle
        {
            port_drawn[idx] = true;
            let (c1, c2) = port_to_hub_ctrls(is_left, sy, sub_w, center_sx, core_sy);
            canvas.draw_hairline_progressive_wire(
                (sx, sy),
                c1,
                c2,
                (center_sx, core_sy),
                reach,
                is_finishing_sprint,
                phase,
                stage_vector_palette(node.stage, is_light),
            );
        }
    }

    // 3. Active Key Gatekeeper Two-Segment Progressive Vector Filament (`Port -> LOOM -> Dependents / MAIN`)
    for (idx, &(is_left, _, sx, sy)) in ports.iter().enumerate() {
        if port_drawn[idx] {
            continue;
        }
        let NodeLifecycle::Working {
            is_key_gate: true,
            reach: u,
            is_finishing_sprint: sprinting,
            ..
        } = snap.nodes[idx].lifecycle
        else {
            continue;
        };
        port_drawn[idx] = true;

        let (c1, c2) = port_to_hub_ctrls(is_left, sy, sub_w, center_sx, core_sy);
        if u <= 0.50 {
            let reach1 = (u / 0.50).clamp(0.0, 1.0);
            canvas.draw_hairline_progressive_wire(
                (sx, sy),
                c1,
                c2,
                (center_sx, core_sy),
                reach1,
                sprinting,
                phase,
                key_pal,
            );
        } else {
            canvas.draw_hairline_energized_wire(
                (sx, sy),
                c1,
                c2,
                (center_sx, core_sy),
                phase,
                key_pal,
            );
            let reach2 = ((u - 0.50) / 0.50).clamp(0.0, 1.0);
            if !snap.direct_frontier_dependents.is_empty() {
                for &t_idx in &snap.direct_frontier_dependents {
                    if port_drawn[t_idx] {
                        continue;
                    }
                    port_drawn[t_idx] = true;
                    let (t_left, _, tx, ty) = ports[t_idx];
                    let (tc1, tc2) = hub_to_port_ctrls(t_left, ty, sub_w, center_sx, core_sy);
                    canvas.draw_hairline_progressive_wire(
                        (center_sx, core_sy),
                        tc1,
                        tc2,
                        (tx, ty),
                        reach2,
                        sprinting,
                        phase,
                        key_pal,
                    );
                }
            } else if !trunk_drawn {
                trunk_drawn = true;
                let mid_y1 = core_sy * 0.66 + top_sy * 0.34;
                let mid_y2 = core_sy * 0.34 + top_sy * 0.66;
                canvas.draw_hairline_progressive_wire(
                    (center_sx, core_sy),
                    (center_sx, mid_y1),
                    (center_sx, mid_y2),
                    (center_sx, top_sy),
                    reach2,
                    sprinting,
                    phase,
                    key_pal,
                );
            }
        }
    }

    // 4. Post-Completion Rapid Catch-Up Sprints (`snap.in_flight`)
    for pkt in snap.in_flight {
        if pkt.from_idx >= n_agents || pkt.to_idx >= n_agents {
            continue;
        }
        let (from_left, _, sx0, sy0) = ports[pkt.from_idx];
        let (to_left, _, sx3, sy3) = ports[pkt.to_idx];
        let (fc1, fc2) = port_to_hub_ctrls(from_left, sy0, sub_w, center_sx, core_sy);
        let (tc1, tc2) = hub_to_port_ctrls(to_left, sy3, sub_w, center_sx, core_sy);
        let pal = stage_vector_palette(pkt.stage, is_light);
        let prog = pkt.progress.clamp(0.0, 1.0);

        port_drawn[pkt.to_idx] = true;

        let (hx, hy) = if prog <= 0.50 {
            let local_t = (prog / 0.50).clamp(0.0, 1.0);
            let tip = if !port_drawn[pkt.from_idx] {
                port_drawn[pkt.from_idx] = true;
                canvas.draw_hairline_progressive_wire(
                    (sx0, sy0),
                    fc1,
                    fc2,
                    (center_sx, core_sy),
                    local_t,
                    true,
                    phase,
                    pal,
                )
            } else {
                eval_cubic_bezier((sx0, sy0), fc1, fc2, (center_sx, core_sy), local_t)
            };
            canvas.draw_micro_dotted_track((center_sx, core_sy), tc1, tc2, (sx3, sy3), 0.0, true);
            tip
        } else {
            if !port_drawn[pkt.from_idx] {
                port_drawn[pkt.from_idx] = true;
                canvas.draw_hairline_energized_wire(
                    (sx0, sy0),
                    fc1,
                    fc2,
                    (center_sx, core_sy),
                    phase,
                    pal,
                );
            }
            let local_t = ((prog - 0.50) / 0.50).clamp(0.0, 1.0);
            canvas.draw_hairline_progressive_wire(
                (center_sx, core_sy),
                tc1,
                tc2,
                (sx3, sy3),
                local_t,
                true,
                phase,
                pal,
            )
        };

        let head_col = ((hx / 2.0).round() as u16).min(area.width.saturating_sub(1));
        let head_row = ((hy / 4.0).round() as u16).min(area.height.saturating_sub(1));
        sprint_labels.push((
            head_col,
            head_row,
            pkt.artifact.clone(),
            stage_color_themed(pkt.stage, theme),
        ));
    }

    for (idx, &(is_left, _, sx, sy)) in ports.iter().enumerate() {
        if !port_drawn[idx] {
            let (tc1, tc2) = hub_to_port_ctrls(is_left, sy, sub_w, center_sx, core_sy);
            canvas.draw_micro_dotted_track((center_sx, core_sy), tc1, tc2, (sx, sy), 0.0, false);
        }
    }

    // 5. Central Mainline Spine (`LOOM -> ▲ MAIN`)
    if !trunk_drawn {
        let mid_y1 = core_sy * 0.66 + top_sy * 0.34;
        let mid_y2 = core_sy * 0.34 + top_sy * 0.66;
        if snap.converging_to_main {
            canvas.draw_hairline_energized_wire(
                (center_sx, core_sy),
                (center_sx, mid_y1),
                (center_sx, mid_y2),
                (center_sx, top_sy),
                phase,
                stage_vector_palette(PipelineStage::CoreEngine, is_light),
            );
        } else {
            canvas.draw_micro_dotted_track(
                (center_sx, core_sy),
                (center_sx, mid_y1),
                (center_sx, mid_y2),
                (center_sx, top_sy),
                0.0,
                false,
            );
        }
    }

    canvas.flush_to_buffer(area, frame.buffer_mut());

    // 6. Overlay Landmarks & Port Pins (Adaptive to Dark CRT & Light Plotter!)
    let buf = frame.buffer_mut();

    if area.height >= 8 && area.width >= 18 {
        let main_tag = "⟦▲ MAIN⟧";
        let mw = unicode_width::UnicodeWidthStr::width(main_tag) as u16;
        let mx = area.x + area.width.saturating_sub(mw) / 2;
        let (mfg, mbg) = if is_light {
            (Color::Rgb(12, 114, 68), Color::Rgb(212, 240, 224))
        } else {
            (Color::Rgb(118, 248, 178), Color::Rgb(10, 28, 22))
        };
        put_str_styled(
            buf,
            mx,
            area.y,
            area,
            main_tag,
            Style::default()
                .fg(mfg)
                .bg(mbg)
                .add_modifier(Modifier::BOLD),
        );
    }

    for (idx, &(is_left, r, _, _)) in ports.iter().enumerate() {
        let node = &snap.nodes[idx];
        let p_acc = theme.adapt_accent(node.accent);
        let (state_mark, fg_col, bg_col, bold) = if let Some(alert) = node.alert {
            let color = crate::ui::alert_color(alert, theme);
            (alert.symbol(), theme.pill_fg_on(color), color, true)
        } else if is_light {
            match &node.lifecycle {
                NodeLifecycle::Working {
                    is_key_gate: true, ..
                } => ("★", Color::Rgb(22, 14, 4), Color::Rgb(236, 166, 36), true),
                NodeLifecycle::Working {
                    is_key_gate: false, ..
                } => ("●", p_acc, Color::Rgb(248, 246, 240), true),
                NodeLifecycle::Receiving { .. } => (
                    "↯",
                    Color::Rgb(10, 122, 78),
                    Color::Rgb(212, 242, 226),
                    true,
                ),
                NodeLifecycle::Completed { .. } => (
                    "✓",
                    Color::Rgb(18, 124, 74),
                    Color::Rgb(224, 238, 228),
                    false,
                ),
                NodeLifecycle::Blocked { .. } => (
                    "◷",
                    Color::Rgb(106, 112, 124),
                    Color::Rgb(232, 228, 219),
                    false,
                ),
            }
        } else {
            match &node.lifecycle {
                NodeLifecycle::Working {
                    is_key_gate: true, ..
                } => ("★", Color::Rgb(255, 208, 74), Color::Rgb(36, 26, 8), true),
                NodeLifecycle::Working {
                    is_key_gate: false, ..
                } => ("●", p_acc, Color::Rgb(12, 22, 30), true),
                NodeLifecycle::Receiving { .. } => {
                    ("↯", Color::Rgb(86, 246, 188), Color::Rgb(10, 30, 24), true)
                }
                NodeLifecycle::Completed { .. } => {
                    ("✓", Color::Rgb(58, 212, 142), Color::Rgb(9, 22, 17), false)
                }
                NodeLifecycle::Blocked { .. } => (
                    "◷",
                    Color::Rgb(118, 130, 152),
                    Color::Rgb(10, 15, 22),
                    false,
                ),
            }
        };

        let mut st = Style::default().fg(fg_col).bg(bg_col);
        if bold {
            st = st.add_modifier(Modifier::BOLD);
        }
        let y = area.y + r;
        if is_left {
            let tag = format!("╟{state_mark}{:02}{}", node.slot_id, node.glyph);
            put_str_styled(buf, area.x, y, area, &tag, st);
        } else {
            let tag = format!("{}{:02}{state_mark}╢", node.glyph, node.slot_id);
            let tw = unicode_width::UnicodeWidthStr::width(tag.as_str()) as u16;
            put_str_styled(
                buf,
                (area.x + area.width).saturating_sub(tw),
                y,
                area,
                &tag,
                st,
            );
        }
    }

    let core_row = area.y + ((rows as f32 * core_y_norm).round() as u16).min(area.height - 1);
    let emblem = if area.width >= 26 {
        "⟦ ❖ LOOM ⟧"
    } else {
        "⟦❖⟧"
    };
    let ew = unicode_width::UnicodeWidthStr::width(emblem) as u16;
    let ex = area.x + area.width.saturating_sub(ew) / 2;
    let (core_fg, core_bg) = if is_light {
        if flare > 0.45 {
            (Color::Rgb(16, 12, 4), Color::Rgb(246, 186, 58))
        } else {
            (Color::Rgb(24, 16, 4), Color::Rgb(236, 168, 42))
        }
    } else if flare > 0.45 {
        (Color::Rgb(255, 244, 186), Color::Rgb(46, 34, 10))
    } else {
        (Color::Rgb(255, 198, 66), Color::Rgb(26, 20, 8))
    };
    put_str_styled(
        buf,
        ex,
        core_row,
        area,
        emblem,
        Style::default()
            .fg(core_fg)
            .bg(core_bg)
            .add_modifier(Modifier::BOLD),
    );

    let tag_chip_bg = if is_light {
        Color::Rgb(248, 245, 238)
    } else {
        Color::Rgb(8, 15, 21)
    };
    let mut placed_sprint_tags: Vec<(u16, u16, u16, String)> = Vec::new();
    for (hx, hy, artifact, accent) in sprint_labels {
        if placed_sprint_tags.len() >= 2 || area.width < 28 {
            break;
        }
        let stem = stem_only(&artifact).to_string();
        let raw_gy = area.y + hy;
        if placed_sprint_tags
            .iter()
            .any(|(r, _, _, s)| s == &stem && r.abs_diff(raw_gy) <= 2)
        {
            continue;
        }
        let short = format!("[{}]", truncate_to_width(&stem, 10));
        let sw = short.len() as u16;
        let gx = area.x + hx;
        let lx = if gx + 2 + sw < area.x + area.width - 5 {
            gx + 2
        } else {
            gx.saturating_sub(sw + 1).max(area.x + 5)
        };
        let min_y = area.y + 1;
        let max_y = (area.y + area.height).saturating_sub(2).max(min_y);
        let mut chosen_gy = None;
        for dy in [0i16, -1, 1, -2, 2] {
            let cand = (raw_gy as i16 + dy).clamp(min_y as i16, max_y as i16) as u16;
            if cand == core_row {
                continue;
            }
            let clash = placed_sprint_tags
                .iter()
                .any(|&(r, a, b, _)| r == cand && lx < b && (lx + sw) > a);
            if !clash {
                chosen_gy = Some(cand);
                break;
            }
        }
        if let Some(gy) = chosen_gy {
            placed_sprint_tags.push((gy, lx, lx + sw + 1, stem));
            put_str_styled(
                buf,
                lx,
                gy,
                area,
                &short,
                Style::default()
                    .fg(accent)
                    .bg(tag_chip_bg)
                    .add_modifier(Modifier::BOLD),
            );
        }
    }
}

fn resolve_agent_port_row(
    idx: usize,
    total: usize,
    loom_area: Rect,
    pane_rects: &[Rect],
) -> (bool, u16) {
    let h = loom_area.height.max(3);
    if let Some(r) = pane_rects.get(idx)
        && r.width > 0
        && r.height > 0
    {
        let pane_cx = r.x + r.width / 2;
        let loom_cx = loom_area.x + loom_area.width / 2;
        let is_left = pane_cx <= loom_cx;
        let pane_cy = r.y + r.height / 2;
        let rel_y = pane_cy
            .saturating_sub(loom_area.y)
            .clamp(2, h.saturating_sub(2));
        return (is_left, rel_y);
    }

    let mid = (total / 2).max(1);
    let is_left = idx < mid;
    let (local_i, side_count) = if is_left {
        (idx, mid)
    } else {
        (idx - mid, (total - mid).max(1))
    };
    let row = 2
        + (((local_i as u32 * 2 + 1) * u32::from(h.saturating_sub(3))) / (side_count as u32 * 2))
            as u16;
    (is_left, row.clamp(2, h.saturating_sub(2)))
}
