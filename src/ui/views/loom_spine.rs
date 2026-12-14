use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::{
    collab::{CollabSnapshot, CollabStageLayout, CollabView},
    theme::ThemePalette,
    ui::{
        loom::render_vertical_loom_canvas,
        truncate_to_width,
        views::{
            observatory::render_observatory_panel, render_causal_chronicle,
            render_causal_gate_matrix,
        },
    },
};

/// **Experiment 1 — Book of Timelines (`book`)**:
/// Splits task panes into Left & Right pages bridged down the center by a vertical
/// High-PPI Vector-CRT (Dark) / Technical Plotter (Light) Chrono-Loom Spine.
pub struct BookSpineView;

impl CollabView for BookSpineView {
    fn id(&self) -> &'static str {
        "book"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["auto", "spine", "loom", "book-spine"]
    }

    fn short_label(&self) -> &'static str {
        "book-spine"
    }

    fn topology_tag(&self) -> &'static str {
        "Center Spine"
    }

    fn title(&self) -> &'static str {
        "Chrono-Loom Book Spine"
    }

    fn description(&self) -> &'static str {
        "Dual-page agent terminals bridged by a vertical High-PPI Vector Chrono-Loom Spine"
    }

    fn stage_layout(&self, stage_rect: Rect, agent_count: usize) -> CollabStageLayout {
        if stage_rect.width >= 112 && agent_count >= 2 {
            let width = if stage_rect.width >= 170 {
                42
            } else if stage_rect.width >= 140 {
                38
            } else {
                34
            };
            CollabStageLayout::CenterSpine { width }
        } else if stage_rect.width >= 64 && stage_rect.height >= 20 {
            let height = (stage_rect.height * 36 / 100).clamp(8, 14);
            CollabStageLayout::TopDeck { height }
        } else {
            CollabStageLayout::AgentsOnly
        }
    }

    fn render(
        &self,
        frame: &mut Frame,
        collab_rect: Rect,
        snapshot: &CollabSnapshot<'_>,
        agent_pane_rects: &[Rect],
        theme: &ThemePalette,
    ) {
        // When narrow-screen fallback selected `TopDeck` (`collab_rect.width >= 64 && collab_rect.height <= 15`),
        // render the horizontal panoramic canopy; otherwise render the vertical center spine.
        if collab_rect.width > collab_rect.height * 3 {
            render_observatory_panel(frame, collab_rect, snapshot, theme);
        } else {
            render_vertical_spine_panel(frame, collab_rect, snapshot, agent_pane_rects, theme);
        }
    }
}

pub fn render_vertical_spine_panel(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    pane_rects: &[Rect],
    theme: &ThemePalette,
) {
    if area.width < 22 || area.height < 10 {
        return;
    }

    let (spine_border, spine_bg, rule_col, title_tag) = if theme.is_light {
        let bdr = if snap.pulse_flare > 0.4 {
            Color::Rgb(16, 146, 96)
        } else {
            Color::Rgb(176, 134, 62)
        };
        let tag = if area.width >= 46 {
            " ❖ CHRONO-LOOM // PLOT "
        } else if area.width >= 34 {
            " ❖ CHRONO-LOOM·PLOT "
        } else {
            " ❖ CHRONO-LOOM "
        };
        (
            bdr,
            Color::Rgb(239, 236, 228),
            Color::Rgb(182, 152, 96),
            tag,
        )
    } else {
        let bdr = if snap.pulse_flare > 0.4 {
            Color::Rgb(72, 238, 168)
        } else {
            Color::Rgb(158, 118, 46)
        };
        let tag = if area.width >= 44 {
            " ❖ CHRONO-LOOM // CRT "
        } else if area.width >= 34 {
            " ❖ CHRONO-LOOM·CRT "
        } else {
            " ❖ CHRONO-LOOM "
        };
        (bdr, Color::Rgb(8, 13, 19), Color::Rgb(126, 94, 38), tag)
    };

    let wait_total = snap.waiting_count + snap.sprinting_count;
    let right_badge = if area.width >= 42 {
        format!("╡ {} RUN · {} WAIT ╞", snap.active_count, wait_total)
    } else if area.width >= 34 {
        format!("╡ {}R · {}W ╞", snap.active_count, wait_total)
    } else {
        format!("╡{}/{}╞", snap.active_count, wait_total)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(spine_border))
        .style(Style::default().bg(spine_bg).fg(theme.fg))
        .title_top(Line::from(vec![Span::styled(
            title_tag,
            Style::default()
                .fg(theme.key_gate_fg())
                .add_modifier(Modifier::BOLD),
        )]))
        .title_top(
            Line::from(vec![Span::styled(
                right_badge,
                Style::default()
                    .fg(theme.sync_fg())
                    .add_modifier(Modifier::BOLD),
            )])
            .right_aligned(),
        );

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 8 || inner.width < 18 {
        return;
    }

    let matrix_h = 6u16.min(inner.height / 3);
    let chronicle_h = if inner.height >= 28 {
        13u16
    } else if inner.height >= 20 {
        8u16
    } else {
        4u16
    };

    let zones = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(matrix_h),
            Constraint::Min(6),
            Constraint::Length(chronicle_h),
        ])
        .split(inner);

    render_causal_gate_matrix(frame, zones[0], snap, theme);

    if zones[1].height >= 4 {
        let divider_rect = Rect::new(zones[1].x, zones[1].y, zones[1].width, 1);
        let canvas_rect = Rect::new(
            zones[1].x,
            zones[1].y + 1,
            zones[1].width,
            zones[1].height - 1,
        );

        let div_line = Line::from(vec![
            Span::styled(" ══ ", Style::default().fg(rule_col)),
            Span::styled(
                truncate_to_width(&snap.headline, (zones[1].width as usize).saturating_sub(5)),
                Style::default()
                    .fg(theme.key_gate_fg())
                    .add_modifier(Modifier::BOLD),
            ),
        ]);
        frame.render_widget(Paragraph::new(div_line), divider_rect);
        render_vertical_loom_canvas(frame, canvas_rect, snap, pane_rects, theme);
    }

    render_causal_chronicle(frame, zones[2], snap, theme);
}
