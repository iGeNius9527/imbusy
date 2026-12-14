//! Centered Help & Task Report Catalog modal (`?` / `F1`), decoupled from [`crate::app::App`].

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

use crate::{
    action::{AppAction, UiHitMap},
    agents::ALL_PERSONAS,
    theme::ThemePalette,
};

/// Renders the centered `?` interactive Help & Task Report Catalog modal.
pub fn render_help_modal(
    frame: &mut Frame,
    area: Rect,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
) {
    let modal_w = 86u16.min(area.width.saturating_sub(4));
    let modal_h = 28u16.min(area.height.saturating_sub(2));
    if modal_w < 32 || modal_h < 10 {
        return;
    }

    let rect = centered_rect(area, modal_w, modal_h);
    frame.render_widget(Clear, rect);

    let close_tag = " [Esc ✕] ";
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_focus))
        .style(Style::default().bg(theme.modal_bg).fg(theme.fg))
        .title_top(Line::from(vec![Span::styled(
            " ◈ CONTROLS & SIMULATED CODING AGENTS ",
            Style::default()
                .fg(theme.accent_primary)
                .add_modifier(Modifier::BOLD),
        )]))
        .title_top(
            Line::from(vec![Span::styled(
                close_tag,
                Style::default()
                    .fg(theme.fg_muted)
                    .add_modifier(Modifier::BOLD),
            )])
            .right_aligned(),
        );

    let close_w = close_tag.chars().count() as u16;
    if rect.width > close_w + 4 {
        hit_map.register(
            Rect::new(
                rect.x + rect.width.saturating_sub(close_w + 2),
                rect.y,
                close_w + 1,
                1,
            ),
            AppAction::EscapeOrCancel,
        );
    }

    let inner = block.inner(rect);
    frame.render_widget(block, rect);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(54), Constraint::Percentage(46)])
        .split(inner);

    let key = Style::default()
        .fg(theme.accent_primary)
        .add_modifier(Modifier::BOLD);
    let txt = Style::default().fg(theme.fg);
    let sec = Style::default()
        .fg(theme.accent_secondary)
        .add_modifier(Modifier::BOLD);

    let controls = vec![
        Line::from(vec![Span::styled(" IN-APP SWITCHING & CONTROLS", sec)]),
        Line::raw(""),
        Line::from(vec![
            Span::styled("  s / /      ", key),
            Span::styled("Open Studio Switcher (live preview!)", txt),
        ]),
        Line::from(vec![
            Span::styled("  d          ", key),
            Span::styled("Instant Light / Dark theme toggle", txt),
        ]),
        Line::from(vec![
            Span::styled("  t / T      ", key),
            Span::styled("Cycle all 8 Light & Dark themes", txt),
        ]),
        Line::from(vec![
            Span::styled("  b / B      ", key),
            Span::styled("Cycle all 8 collaboration views", txt),
        ]),
        Line::from(vec![
            Span::styled("  g / w      ", key),
            Span::styled("Story-Tree DAG / Kanban Sprint Flow", txt),
        ]),
        Line::from(vec![
            Span::styled("  i / f      ", key),
            Span::styled("Issue Matrix / Workflow Pipeline", txt),
        ]),
        Line::from(vec![
            Span::styled("  p / P      ", key),
            Span::styled("Change the focused task report", txt),
        ]),
        Line::from(vec![
            Span::styled("  m / M      ", key),
            Span::styled("Switch Startup Mission Epic", txt),
        ]),
        Line::from(vec![
            Span::styled("  l / v      ", key),
            Span::styled("Cycle Bento / Grid / Spotlight tiling", txt),
        ]),
        Line::from(vec![
            Span::styled("  r / +/-    ", key),
            Span::styled("Re-roll 2..=20 panes or add/close pane", txt),
        ]),
        Line::from(vec![
            Span::styled("  Arrows/Tab ", key),
            Span::styled("Navigate focus (or h/j/k/L, 1-9)", txt),
        ]),
        Line::from(vec![
            Span::styled("  z / Enter  ", key),
            Span::styled("Zoom / unzoom focused terminal", txt),
        ]),
        Line::from(vec![
            Span::styled("  z then c   ", key),
            Span::styled("Focus one simulation", txt),
        ]),
        Line::from(vec![
            Span::styled("  [ / ] / Spc", key),
            Span::styled("Speed (0.25x-4x) / Pause streams", txt),
        ]),
        Line::from(vec![
            Span::styled("  Mouse      ", key),
            Span::styled("Click header/footer pills, panes, wheel", txt),
        ]),
        Line::from(vec![
            Span::styled("  c / q      ", key),
            Span::styled("Stealth Mode / Quit cleanly", txt),
        ]),
    ];
    frame.render_widget(Paragraph::new(controls), cols[0]);

    let mut personas = vec![
        Line::from(vec![Span::styled(" TASK REPORTS  ·  READ ONLY", sec)]),
        Line::raw(""),
    ];
    for p in ALL_PERSONAS {
        let p_acc = theme.adapt_accent(p.accent);
        personas.push(Line::from(vec![
            Span::styled(
                format!("  [{:<4}] ", p.modality.badge()),
                Style::default().fg(theme.fg_muted),
            ),
            Span::styled(
                format!("{:<2} {:<14}", p.glyph, p.display_name),
                Style::default().fg(p_acc).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("({})", p.id), Style::default().fg(theme.fg_dim)),
        ]));
    }
    frame.render_widget(Paragraph::new(personas), cols[1]);
}

pub(crate) fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}
