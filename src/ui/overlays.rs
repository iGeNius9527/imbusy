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
    render_help_for_board(frame, area, theme, hit_map, "");
}

pub(super) fn render_help_for_board(
    frame: &mut Frame,
    area: Rect,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
    board: &str,
) {
    let world = board == "world";
    let kanban = board == "kanban";
    let modal_w = 94u16.min(area.width.saturating_sub(4));
    let modal_h = 27u16.min(area.height.saturating_sub(2));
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
            " imbusy  /  DEMO CONTROLS ",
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

    let show_reports = inner.width >= 70;
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(if show_reports { 54 } else { 100 }),
            Constraint::Min(0),
        ])
        .split(inner);

    let key = Style::default()
        .fg(theme.accent_primary)
        .add_modifier(Modifier::BOLD);
    let txt = Style::default().fg(theme.fg);
    let sec = Style::default()
        .fg(theme.accent_secondary)
        .add_modifier(Modifier::BOLD);

    let mut controls = vec![Line::styled(
        if world {
            " WORLD TREE  ·  1–6 projects"
        } else {
            " VIEWS AND CONTROLS"
        },
        sec,
    )];
    for (keys, label) in [
        ("u / y / w", "World / tree / kanban"),
        ("! / F", "Find tickets and files"),
        (
            "< / >",
            if world {
                "Sender / receiver"
            } else {
                "Previous / next owner"
            },
        ),
        (
            "← →",
            if world {
                "Change project"
            } else if kanban {
                "Change column"
            } else {
                "Move focus"
            },
        ),
        (
            "↑ ↓ / Tab",
            if world {
                "Pin an agent"
            } else if kanban {
                "In column / next slot"
            } else {
                "Select an agent"
            },
        ),
        (
            "End",
            if world || kanban || board == "stories" {
                "Follow the active task"
            } else {
                "Return to live events"
            },
        ),
        ("e / n / N", "Scenes / next / prev"),
        ("x", "Start or stop showcase"),
        (", / .", "Fork or join / next cue"),
        ("o", "Start or stop the tour"),
        ("Enter / z", "Open or close report"),
        ("Space", "Pause or play"),
        ("s / Esc", "Switcher / back"),
        ("? / q", "Help / quit"),
        ("b / B", "Cycle views"),
        ("g", "Graph"),
        ("i / f", "Issues / workflow"),
        ("p / P", "Cycle task reports"),
        ("m / M", "Cycle missions"),
        ("d / t", "Light or dark / theme"),
        ("l / v", "Change tiling"),
        ("r / + / -", "Reroll / add / remove"),
        ("[ / ]", "Slower / faster"),
        ("c", "Hide shortcuts"),
    ] {
        if (inner.height < 25 && matches!(keys, "g" | "i / f"))
            || (inner.height < 23 && matches!(keys, "l / v" | "b / B" | "m / M"))
        {
            continue;
        }
        controls.push(Line::from(vec![
            Span::styled(format!(" {keys:<11}"), key),
            Span::styled(label, txt),
        ]));
    }
    frame.render_widget(Paragraph::new(controls), cols[0]);
    if !show_reports {
        return;
    }

    if world {
        let mut guide = vec![Line::styled(" READING THE TREE", sec)];
        for (symbol, label) in [
            ("Roots", "One per company"),
            ("Branches", "One per project"),
            ("Orbits", "One dot per agent"),
            ("1 → 4", "File from 1 to 4"),
            ("SOLO", "Independent release"),
            ("FORK", "One sender, many teams"),
            ("JOIN 2/3", "Two of three inputs in"),
            ("RELAY", "Sends after merge"),
            ("HOLD", "Waiting for a file"),
            ("REVIEW", "Acceptance check"),
            ("CHANGES", "Return to author"),
        ] {
            guide.push(Line::from(vec![
                Span::styled(format!(" {symbol:<10}"), key),
                Span::styled(label, txt),
            ]));
        }
        guide.push(Line::default());
        guide.push(Line::styled(" TASK REPORTS  ·  READ ONLY", sec));
        for pair in ALL_PERSONAS.chunks(2) {
            let mut line = Line::default();
            for p in pair {
                line.push_span(Span::styled(
                    format!(" {:<15}", p.id),
                    Style::default().fg(theme.adapt_accent(p.accent)),
                ));
            }
            guide.push(line);
        }
        if cols[1].height >= 23 {
            guide.push(Line::default());
            guide.push(Line::styled(" Click a file to find its partner.", txt));
            guide.push(Line::styled(" Click a root to cycle its projects.", txt));
        }
        frame.render_widget(Paragraph::new(guide), cols[1]);
        return;
    }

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
            Span::styled(
                if cols[1].width >= 39 {
                    format!("({})", p.id)
                } else {
                    String::new()
                },
                Style::default().fg(theme.fg_dim),
            ),
        ]));
    }
    if cols[1].height >= 21 {
        personas.extend([
            Line::default(),
            Line::styled(" HOLD  Waiting for a partner", sec),
            Line::styled(" Spark  File in transit", txt),
        ]);
    }
    frame.render_widget(Paragraph::new(personas), cols[1]);
}

pub(crate) fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}
