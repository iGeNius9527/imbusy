use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders},
};

use crate::{
    collab::{CollabSnapshot, CollabStageLayout, CollabView},
    theme::ThemePalette,
    ui::{
        loom::render_panoramic_dag_canvas,
        views::{render_causal_chronicle, render_causal_gate_matrix},
    },
};

/// **Experiment 2 — Widescreen Causal DAG Observatory (`observatory`)**:
/// Renders the full left-to-right topological multi-agent dependency graph (`G1 -> G2 -> G3 -> G4/G5 -> MAIN`)
/// and live Causal Gate Topology ledger above the tiled task reports.
pub struct ObservatoryView;

impl CollabView for ObservatoryView {
    fn id(&self) -> &'static str {
        "observatory"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["panorama", "dag", "yggdrasil"]
    }

    fn quick_toggle_key(&self) -> Option<char> {
        Some('g')
    }

    fn short_label(&self) -> &'static str {
        "observatory"
    }

    fn topology_tag(&self) -> &'static str {
        "Top Deck"
    }

    fn title(&self) -> &'static str {
        "Yggdrasil Causal DAG Observatory"
    }

    fn description(&self) -> &'static str {
        "Widescreen topological dependency constellation & causal ledger above live terminals"
    }

    fn stage_layout(&self, stage_rect: Rect, _agent_count: usize) -> CollabStageLayout {
        if stage_rect.height >= 16 {
            let height = (stage_rect.height * 46 / 100).clamp(10, 24);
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
        _agent_pane_rects: &[Rect],
        theme: &ThemePalette,
    ) {
        render_observatory_panel(frame, collab_rect, snapshot, theme);
    }
}

pub fn render_observatory_panel(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.width < 30 || area.height < 7 {
        return;
    }

    let show_side_chronicle = area.width >= 116 && area.height >= 12;
    let (loom_outer, side_outer) = if show_side_chronicle {
        let split = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(64), Constraint::Length(46)])
            .split(area);
        (split[0], Some(split[1]))
    } else {
        (area, None)
    };

    let (border_col, side_bdr, deck_bg, side_bg, title_tag) = if theme.is_light {
        let bdr = if snap.pulse_flare > 0.4 {
            Color::Rgb(16, 146, 96)
        } else {
            Color::Rgb(176, 134, 62)
        };
        (
            bdr,
            Color::Rgb(186, 158, 102),
            Color::Rgb(238, 235, 227),
            Color::Rgb(243, 240, 232),
            " ❖ YGGDRASIL OBSERVATORY // PLOTTER ",
        )
    } else {
        let bdr = if snap.pulse_flare > 0.4 {
            Color::Rgb(72, 238, 168)
        } else {
            Color::Rgb(176, 132, 50)
        };
        (
            bdr,
            Color::Rgb(118, 94, 46),
            Color::Rgb(8, 13, 19),
            Color::Rgb(9, 14, 21),
            " ❖ YGGDRASIL OBSERVATORY // CRT ",
        )
    };

    let (left, right) = super::board_title(
        title_tag,
        " ★ gate  ◷ queued  ↯ transfer ".to_owned(),
        loom_outer.width,
        snap,
        theme,
    );
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(border_col))
        .style(Style::default().bg(deck_bg).fg(theme.fg))
        .title_top(left)
        .title_top(right);

    let loom_inner = block.inner(loom_outer);
    frame.render_widget(block, loom_outer);
    render_panoramic_dag_canvas(frame, loom_inner, snap, theme);

    if let Some(side_rect) = side_outer {
        let side_block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Double)
            .border_style(Style::default().fg(side_bdr))
            .style(Style::default().bg(side_bg).fg(theme.fg))
            .title_top(Line::from(vec![Span::styled(
                " ◈ CAUSAL GATE TOPOLOGY ",
                Style::default()
                    .fg(theme.key_gate_fg())
                    .add_modifier(Modifier::BOLD),
            )]));
        let side_inner = side_block.inner(side_rect);
        frame.render_widget(side_block, side_rect);

        if side_inner.height >= 10 {
            let v = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(6), Constraint::Min(4)])
                .split(side_inner);
            render_causal_gate_matrix(frame, v[0], snap, theme);
            render_causal_chronicle(frame, v[1], snap, theme);
        } else {
            render_causal_chronicle(frame, side_inner, snap, theme);
        }
    }
}
