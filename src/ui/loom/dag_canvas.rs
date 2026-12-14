//! Widescreen Topological Vector-CRT / Blueprint DAG Canvas (`ObservatoryView`).

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
};

use crate::{
    collab::{CollabNode, CollabSnapshot, EdgeFlowState, NodeLifecycle},
    content::PipelineStage,
    theme::ThemePalette,
    util::truncate_to_width,
};

use super::vector_canvas::{
    VectorCrtCanvas, key_gate_beam_palette, put_str_styled, stage_color_themed,
    stage_vector_palette, stem_only,
};

/// Renders the Widescreen **High-PPI Vector-CRT / Blueprint Causal DAG Observatory** driven purely by [`CollabSnapshot`].
pub fn render_panoramic_dag_canvas(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.width < 24 || area.height < 5 {
        return;
    }

    let cols = usize::from(area.width);
    let rows = usize::from(area.height);
    let phase = snap.anim_phase;
    let is_light = theme.is_light;
    let key_pal = key_gate_beam_palette(is_light);
    let mut canvas = VectorCrtCanvas::new(cols, rows, theme, phase);

    let sub_w = canvas.sub_w as f32;

    // 1. Group nodes by pre-computed `node.topological_depth` from `CollabSnapshot`!
    let n_cols = snap.num_depths.max(1);
    let mut depth_cols: Vec<Vec<usize>> = vec![Vec::new(); n_cols];
    for node in &snap.nodes {
        let d = node.topological_depth.min(n_cols - 1);
        depth_cols[d].push(node.index);
    }

    let compact_labels = area.width < 104;
    let est_label_w: u16 = if compact_labels { 11 } else { 19 };

    let field_x0 = 2u16;
    let field_x1 = (cols as f32 * 0.73).round() as u16;
    let field_span = field_x1.saturating_sub(field_x0).max(12);

    #[derive(Clone, Copy)]
    struct NodeAnchor {
        x: u16,
        y: u16,
        in_pt: (f32, f32),
        out_pt: (f32, f32),
    }

    let mut node_coords: Vec<NodeAnchor> = vec![
        NodeAnchor {
            x: area.x,
            y: area.y,
            in_pt: (0.0, 0.0),
            out_pt: (0.0, 0.0),
        };
        snap.nodes.len()
    ];
    let mut placed_spans: Vec<(u16, u16, u16)> = Vec::with_capacity(snap.nodes.len());

    for (d_col, members) in depth_cols.iter().enumerate() {
        let x_frac = if n_cols <= 1 {
            0.35
        } else {
            (d_col as f32) / ((n_cols - 1) as f32)
        };
        let col_x = area.x + field_x0 + ((f32::from(field_span) * x_frac).round() as u16);
        let m_len = members.len();

        for (m_pos, &agent_idx) in members.iter().enumerate() {
            let y_frac = ((m_pos as f32) + 1.0) / ((m_len as f32) + 1.0);
            let base_ny = area.y
                + ((rows as f32 * (0.10 + y_frac * 0.80)).round() as u16)
                    .clamp(1, area.height.saturating_sub(2));

            let x_start = col_x;
            let tag_w = tag_display_width(&snap.nodes[agent_idx], compact_labels, theme);
            let x_end = x_start + tag_w.max(est_label_w);
            let min_y = area.y + 1;
            let max_y = (area.y + area.height).saturating_sub(2).max(min_y);
            let mut chosen_ny = base_ny;
            for offset in [0i16, 1, -1, 2, -2, 3, -3] {
                let cand = (base_ny as i16 + offset).clamp(min_y as i16, max_y as i16) as u16;
                let clash = placed_spans
                    .iter()
                    .any(|&(r, a, b)| r == cand && x_start < b && x_end > a);
                if !clash {
                    chosen_ny = cand;
                    break;
                }
            }
            placed_spans.push((chosen_ny, x_start, x_start + tag_w + 1));

            let sy = ((chosen_ny - area.y) as f32 + 0.5) * 4.0;
            let in_pt = ((x_start - area.x) as f32 * 2.0 - 0.5, sy);
            let out_pt = (
                ((x_start + tag_w - area.x) as f32 * 2.0 + 0.5).min(sub_w - 2.0),
                sy,
            );
            node_coords[agent_idx] = NodeAnchor {
                x: x_start,
                y: chosen_ny,
                in_pt,
                out_pt,
            };
        }
    }

    let main_col = (area.x + area.width).saturating_sub(10);
    let main_row = area.y + area.height / 2;
    let main_in_pt = (
        (main_col.saturating_sub(area.x)) as f32 * 2.0 - 0.5,
        (main_row.saturating_sub(area.y) as f32 + 0.5) * 4.0,
    );

    // Precompute local wave merge bus coordinates for gatekeepers that have intra-wave co-workers
    let mut gk_bus_origin: Vec<(f32, f32)> = node_coords.iter().map(|a| a.out_pt).collect();
    for edge in &snap.edges {
        if !edge.is_primary_gate_edge
            && let Some(gk_idx) = edge.to_idx
        {
            let gk_out = node_coords[gk_idx].out_pt;
            let min_child_x = snap
                .edges
                .iter()
                .filter(|e| e.is_primary_gate_edge && e.from_idx == gk_idx)
                .filter_map(|e| e.to_idx.map(|ti| node_coords[ti].in_pt.0))
                .fold(gk_out.0 + 20.0, f32::min);
            let bus_x = (gk_out.0 + ((min_child_x - gk_out.0) * 0.22).clamp(4.0, 9.0))
                .min(min_child_x - 4.0)
                .max(gk_out.0 + 2.0);
            gk_bus_origin[gk_idx] = (bus_x, gk_out.1);
        }
    }

    // Draw short Gatekeeper -> local merge bus bridges where co-workers exist
    for (gk_idx, &bus_pt) in gk_bus_origin.iter().enumerate() {
        let gk_out = node_coords[gk_idx].out_pt;
        if (bus_pt.0 - gk_out.0).abs() > 0.5 {
            match &snap.nodes[gk_idx].lifecycle {
                NodeLifecycle::Completed { .. } => {
                    canvas.draw_hairline_locked_wire(gk_out, gk_out, bus_pt, bus_pt, phase);
                }
                NodeLifecycle::Working { .. } => {
                    canvas.draw_hairline_energized_wire(
                        gk_out, gk_out, bus_pt, bus_pt, phase, key_pal,
                    );
                }
                _ => {
                    canvas.draw_micro_dotted_track(gk_out, gk_out, bus_pt, bus_pt, 0.0, false);
                }
            }
        }
    }

    let mut sprint_tags: Vec<(u16, u16, String, PipelineStage)> = Vec::new();

    // 2. Render ALL Normalized `CausalEdge`s from `CollabSnapshot`!
    for edge in &snap.edges {
        let (p0, p1, p2, p3) = if !edge.is_primary_gate_edge {
            let Some(gk_idx) = edge.to_idx else {
                continue;
            };
            let mp0 = node_coords[edge.from_idx].out_pt;
            let bus_pt = gk_bus_origin[gk_idx];
            let c1 = ((mp0.0 + bus_pt.0) * 0.55, mp0.1);
            let c2 = (bus_pt.0, (mp0.1 + bus_pt.1) * 0.5);
            (mp0, c1, c2, bus_pt)
        } else {
            let origin = match edge.to_idx {
                Some(_) => gk_bus_origin[edge.from_idx],
                None => node_coords[edge.from_idx].out_pt,
            };
            let target = match edge.to_idx {
                Some(ti) => node_coords[ti].in_pt,
                None => main_in_pt,
            };
            let dx = (target.0 - origin.0).max(8.0);
            (
                origin,
                (origin.0 + dx * 0.45, origin.1),
                (target.0 - dx * 0.45, target.1),
                target,
            )
        };

        match &edge.flow {
            EdgeFlowState::Locked => {
                canvas.draw_hairline_locked_wire(p0, p1, p2, p3, phase);
            }
            EdgeFlowState::Dormant => {
                canvas.draw_micro_dotted_track(p0, p1, p2, p3, 0.0, false);
            }
            EdgeFlowState::Growing {
                reach,
                is_key_gate,
                is_finishing,
            } => {
                let pal = if *is_key_gate {
                    key_pal
                } else {
                    stage_vector_palette(edge.stage, is_light)
                };
                canvas.draw_hairline_progressive_wire(
                    p0,
                    p1,
                    p2,
                    p3,
                    *reach,
                    *is_finishing,
                    phase,
                    pal,
                );
            }
            EdgeFlowState::Sprinting { reach, artifact } => {
                let (hx, hy) = canvas.draw_hairline_progressive_wire(
                    p0,
                    p1,
                    p2,
                    p3,
                    *reach,
                    true,
                    phase,
                    stage_vector_palette(edge.stage, is_light),
                );
                let hc = ((hx / 2.0).round() as u16).min(area.width.saturating_sub(1));
                let hr = ((hy / 4.0).round() as u16).min(area.height.saturating_sub(1));
                sprint_tags.push((area.x + hc, area.y + hr, artifact.clone(), edge.stage));
            }
        }
    }

    // Subtle localized aura behind active Key-Gate tag
    for node in &snap.nodes {
        if node.is_key_gate() {
            let anchor = node_coords[node.index];
            let tw = tag_display_width(node, compact_labels, theme) as f32;
            canvas.add_glass_glow(
                (anchor.x - area.x) as f32 + tw * 0.5,
                (anchor.y - area.y) as f32 + 0.5,
                tw * 0.48,
                key_pal.glass_glow,
                0.24,
            );
        }
    }

    canvas.flush_to_buffer(area, frame.buffer_mut());

    // 3. Overlay Node Tags & Deduplicated Sprint Readouts
    let buf = frame.buffer_mut();

    for node in &snap.nodes {
        let anchor = node_coords[node.index];
        let (label, st) = format_observatory_tag(node, compact_labels, theme);
        put_str_styled(buf, anchor.x, anchor.y, area, &label, st);
    }

    if area.width >= 80 {
        let (mfg, mbg) = if is_light {
            (Color::Rgb(12, 114, 68), Color::Rgb(212, 240, 224))
        } else {
            (Color::Rgb(126, 250, 184), Color::Rgb(10, 28, 22))
        };
        put_str_styled(
            buf,
            main_col,
            main_row,
            area,
            "⟦✦ MAIN⟧",
            Style::default()
                .fg(mfg)
                .bg(mbg)
                .add_modifier(Modifier::BOLD),
        );
    }

    let tag_chip_bg = if is_light {
        Color::Rgb(248, 245, 238)
    } else {
        Color::Rgb(8, 15, 21)
    };
    let mut placed_sprint_tags: Vec<(u16, u16, u16, String)> = Vec::new();
    for (hx, hy, artifact, stage) in sprint_tags {
        if area.height >= 10 && placed_sprint_tags.len() < 2 {
            let stem = stem_only(&artifact).to_string();
            if placed_sprint_tags
                .iter()
                .any(|(r, _, _, s)| s == &stem && r.abs_diff(hy) <= 2)
            {
                continue;
            }
            let short = format!("[{}]", truncate_to_width(&stem, 10));
            let sw = short.len() as u16;
            let min_ry = area.y + 1;
            let max_ry = (area.y + area.height).saturating_sub(2).max(min_ry);
            let mut free_y = None;
            for dy in [-1i16, 1, 0, -2, 2] {
                let cand = (hy as i16 + dy).clamp(min_ry as i16, max_ry as i16) as u16;
                let clash_node = placed_spans
                    .iter()
                    .any(|&(r, a, b)| r == cand && (hx + 1) < b && (hx + 1 + sw) > a);
                let clash_tag = placed_sprint_tags
                    .iter()
                    .any(|&(r, a, b, _)| r == cand && (hx + 1) < b && (hx + 1 + sw) > a);
                if !clash_node && !clash_tag {
                    free_y = Some(cand);
                    break;
                }
            }
            if let Some(label_y) = free_y {
                placed_sprint_tags.push((label_y, hx + 1, hx + 1 + sw + 1, stem));
                put_str_styled(
                    buf,
                    hx + 1,
                    label_y,
                    area,
                    &short,
                    Style::default()
                        .fg(stage_color_themed(stage, theme))
                        .bg(tag_chip_bg)
                        .add_modifier(Modifier::BOLD),
                );
            }
        }
    }
}

fn format_observatory_tag(
    node: &CollabNode<'_>,
    compact: bool,
    theme: &ThemePalette,
) -> (String, Style) {
    let p_acc = theme.adapt_accent(node.accent);
    let is_light = theme.is_light;
    let name = truncate_to_width(node.task.short, if compact { 8 } else { 16 });
    if let Some(alert) = node.alert {
        let color = crate::ui::alert_color(alert, theme);
        return (
            format!("[{}{name}]", alert.symbol()),
            Style::default()
                .fg(theme.pill_fg_on(color))
                .bg(color)
                .add_modifier(Modifier::BOLD),
        );
    }
    match &node.lifecycle {
        NodeLifecycle::Working {
            is_key_gate: true, ..
        } => {
            let txt = format!("[★{name}]");
            let bg = if is_light {
                Color::Rgb(236, 166, 36)
            } else {
                Color::Rgb(248, 188, 46)
            };
            (
                txt,
                Style::default()
                    .fg(Color::Rgb(18, 13, 4))
                    .bg(bg)
                    .add_modifier(Modifier::BOLD),
            )
        }
        NodeLifecycle::Working {
            is_key_gate: false, ..
        } => {
            let txt = format!("[●{name}]");
            let (fg, bg) = if is_light {
                (p_acc, Color::Rgb(250, 248, 242))
            } else {
                let fg = if node.is_focused {
                    Color::Rgb(255, 248, 206)
                } else {
                    p_acc
                };
                (fg, Color::Rgb(11, 21, 30))
            };
            (
                txt,
                Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD),
            )
        }
        NodeLifecycle::Receiving { .. } => {
            let txt = format!("[↯{name}]");
            let (fg, bg) = if is_light {
                (Color::Rgb(10, 122, 78), Color::Rgb(212, 242, 226))
            } else {
                (Color::Rgb(92, 248, 192), Color::Rgb(10, 30, 24))
            };
            (
                txt,
                Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD),
            )
        }
        NodeLifecycle::Completed { .. } => {
            let txt = format!("[✓{name}]");
            let (fg, bg) = if is_light {
                (Color::Rgb(18, 124, 74), Color::Rgb(224, 238, 228))
            } else {
                (Color::Rgb(58, 214, 144), Color::Rgb(9, 22, 17))
            };
            (txt, Style::default().fg(fg).bg(bg))
        }
        NodeLifecycle::Blocked { .. } => {
            let txt = format!("[◷{name}]");
            let (fg, bg) = if is_light {
                (Color::Rgb(102, 108, 120), Color::Rgb(233, 229, 220))
            } else {
                (Color::Rgb(138, 134, 118), Color::Rgb(10, 14, 20))
            };
            (txt, Style::default().fg(fg).bg(bg))
        }
    }
}

fn tag_display_width(node: &CollabNode<'_>, compact: bool, theme: &ThemePalette) -> u16 {
    let (txt, _) = format_observatory_tag(node, compact, theme);
    unicode_width::UnicodeWidthStr::width(txt.as_str()) as u16
}
