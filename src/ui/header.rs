//! 2-row Startup Command Deck, Interactive Switcher Pills & Sacred Timeline Milestone Rail.
//!
//! Consumes [`UiFrameContext`] & [`CollabSnapshot`] directly (zero [`crate::app::App`] coupling)
//! and registers mouse-clickable switcher pills into [`UiHitMap`].

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{
    action::{AppAction, SwitcherTab, UiHitMap},
    ui::context::UiFrameContext,
    util::{display_width, truncate_to_width},
};

/// Renders the 2-row Startup Command Deck & Sacred Timeline Milestone Rail at the top of the viewport.
pub fn render_header(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hit_map: &mut UiHitMap,
) {
    if area.height == 0 || area.width < 16 {
        return;
    }

    let theme = ctx.theme;
    let snap = ctx.snapshot;
    let mission = snap.mission;
    let hdr_bg = theme.header_bg;

    let base_bg = Style::default().bg(hdr_bg).fg(theme.fg);
    let muted = Style::default().bg(hdr_bg).fg(theme.fg_muted);
    let dim = Style::default().bg(hdr_bg).fg(theme.fg_dim);
    let ok = Style::default()
        .bg(hdr_bg)
        .fg(theme.ok)
        .add_modifier(Modifier::BOLD);

    let stopped = snap
        .nodes
        .iter()
        .filter(|n| matches!(n.alert, Some(crate::sim::TaskAlert::Failed(_))))
        .count();
    let response = snap
        .atlas
        .as_ref()
        .and_then(|a| a.projects[a.active].repair);
    let active_cnt = snap.atlas.as_ref().map_or_else(
        || snap.active_count.saturating_sub(stopped),
        |a| a.projects[a.active].running,
    );
    let blocked = snap.blocked_count();
    let wait_cnt = snap.waiting_count + snap.sprinting_count;

    // Right-hand interactive switcher pills (hidden in `--stealth` mode!)
    let show_right_pills = !ctx.stealth && area.width >= 126;
    let view_pill_txt = format!(" ❖ {} ▾ ", ctx.collab_view.short_label());
    let polarity_icon = if theme.is_light { "☀" } else { "☾" };
    let short_theme_name = truncate_to_width(theme.name, 14);
    let theme_pill_txt = format!(" {polarity_icon} {short_theme_name} ▾ ");
    let right_pills_w = if show_right_pills {
        (display_width(&view_pill_txt) + display_width(&theme_pill_txt) + 2) as u16
    } else {
        0
    };
    let left_avail_w = area.width.saturating_sub(right_pills_w);

    let company_badge = if left_avail_w >= 90 {
        format!(
            " imbusy · DEMO  /  {} ",
            mission.company.to_ascii_uppercase()
        )
    } else {
        format!(" DEMO · {} ", mission.company.to_ascii_uppercase())
    };
    let repo_badge = format!(" {} ", mission.repo_name);
    let mission_click_w = (display_width(&company_badge) + display_width(&repo_badge)) as u16;

    let mut branch_badge = if left_avail_w >= 122 {
        format!(" ⎇ {} ", truncate_to_width(&mission.branch, 22))
    } else {
        String::new()
    };
    let mut sprint_badge = if left_avail_w >= 76 {
        format!("│ sprint-{} ", snap.sprint_number)
    } else {
        String::new()
    };
    let run_badge = format!("{active_cnt} RUN ");
    let wait_badge = if blocked > 0 {
        format!("· {blocked} BLOCKED ")
    } else {
        format!("· {wait_cnt} WAIT ")
    };
    let incident = snap.incident();
    let ci_ok_badge = match (response, incident) {
        (Some(r), _) => format!("{} {}% ", r.job.label(), r.job.percent()),
        (_, Some((_, alert))) => format!("CI {} ", alert.label()),
        _ => format!("CI ✓ {} ", snap.tests_passed),
    };
    let mut ci_diff_badge = if left_avail_w >= 100 && response.is_none() {
        format!("+{}/-{} ", snap.total_added, snap.total_removed)
    } else {
        String::new()
    };
    let agents_txt = if left_avail_w < 60 {
        String::new()
    } else {
        format!("{} agents ", ctx.workers.len())
    };

    let mut fixed_cols = display_width(&company_badge)
        + display_width(&repo_badge)
        + display_width(&branch_badge)
        + display_width(&sprint_badge)
        + 2
        + display_width(&run_badge)
        + display_width(&wait_badge)
        + 2
        + display_width(&agents_txt);
    if left_avail_w >= 86 {
        fixed_cols += 2 + display_width(&ci_ok_badge) + display_width(&ci_diff_badge);
    }

    // Give the live status and roster priority over optional git metadata.
    // Long branch names or late sprint counters can otherwise clip the last badge.
    for badge in [&mut ci_diff_badge, &mut branch_badge, &mut sprint_badge] {
        if fixed_cols <= left_avail_w as usize {
            break;
        }
        fixed_cols -= display_width(badge);
        badge.clear();
    }

    let mut row1_spans = vec![
        Span::styled(
            company_badge,
            Style::default()
                .fg(theme.pill_fg_on(theme.accent_primary))
                .bg(theme.accent_primary)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            repo_badge,
            Style::default()
                .fg(theme.fg_bright)
                .bg(theme.composer_bg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            branch_badge,
            Style::default().bg(hdr_bg).fg(theme.accent_secondary),
        ),
        Span::styled(sprint_badge, dim),
    ];

    if !ctx.stealth && mission_click_w <= left_avail_w {
        hit_map.register(
            Rect::new(area.x, area.y, mission_click_w, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::Missions)),
        );
    }

    let spare_for_goal = (left_avail_w as usize).saturating_sub(fixed_cols + 4);
    if spare_for_goal >= 10 {
        row1_spans.push(Span::styled(
            format!(
                "· {} ",
                truncate_to_width(&mission.sprint_goal, spare_for_goal.min(38))
            ),
            base_bg,
        ));
    }

    row1_spans.push(Span::styled("│ ", dim));
    row1_spans.push(Span::styled(
        run_badge,
        Style::default()
            .bg(hdr_bg)
            .fg(theme.key_gate_fg())
            .add_modifier(Modifier::BOLD),
    ));
    row1_spans.push(Span::styled(wait_badge, muted));

    if left_avail_w >= 86 {
        row1_spans.push(Span::styled("│ ", dim));
        let ci_style = if response.is_some() {
            ok.fg(theme.warn)
        } else {
            incident.map_or(ok, |(_, a)| ok.fg(crate::ui::alert_color(a, theme)))
        };
        row1_spans.push(Span::styled(ci_ok_badge, ci_style));
        row1_spans.push(Span::styled(
            ci_diff_badge,
            Style::default().bg(hdr_bg).fg(theme.syn_type),
        ));
    }

    row1_spans.push(Span::styled("│ ", dim));
    let agents_x_offset: u16 = row1_spans
        .iter()
        .map(|s| display_width(s.content.as_ref()) as u16)
        .sum();
    let agents_w = display_width(&agents_txt) as u16;
    row1_spans.push(Span::styled(
        agents_txt,
        Style::default()
            .bg(hdr_bg)
            .fg(theme.fg_bright)
            .add_modifier(Modifier::BOLD),
    ));

    if !ctx.stealth && agents_w > 0 && agents_x_offset + agents_w <= left_avail_w {
        hit_map.register(
            Rect::new(area.x + agents_x_offset, area.y, agents_w, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::LayoutAndSwarm)),
        );
    }

    let used_after_agents: usize = row1_spans
        .iter()
        .map(|s| display_width(s.content.as_ref()))
        .sum();
    if used_after_agents + 11 <= left_avail_w as usize {
        row1_spans.push(Span::styled(format!("· {}", snap.clock_hms), muted));
    }

    let left_row1_rect = Rect::new(area.x, area.y, left_avail_w, 1);
    frame.render_widget(
        Paragraph::new(Line::from(row1_spans)).style(base_bg),
        left_row1_rect,
    );

    if show_right_pills {
        let rx = area.x + left_avail_w;
        let vw = display_width(&view_pill_txt) as u16;
        let tw = display_width(&theme_pill_txt) as u16;

        let pill_spans = vec![
            Span::styled(
                view_pill_txt,
                Style::default()
                    .fg(theme.accent_primary)
                    .bg(theme.composer_bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ", base_bg),
            Span::styled(
                theme_pill_txt,
                Style::default()
                    .fg(if theme.is_light {
                        theme.key_gate_fg()
                    } else {
                        theme.accent_secondary
                    })
                    .bg(theme.composer_bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ", base_bg),
        ];

        hit_map.register(
            Rect::new(rx, area.y, vw, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::CollabViews)),
        );
        hit_map.register(
            Rect::new(rx + vw + 1, area.y, tw, 1),
            AppAction::OpenSwitcher(Some(SwitcherTab::Themes)),
        );

        frame.render_widget(
            Paragraph::new(Line::from(pill_spans)).style(base_bg),
            Rect::new(rx, area.y, right_pills_w, 1),
        );
    }

    if area.height < 2 {
        return;
    }

    if let Some(job) = response {
        let line = Line::from(vec![
            Span::styled(
                format!(" {} ", job.job.label()),
                base_bg.bg(theme.warn).fg(theme.pill_fg_on(theme.warn)),
            ),
            Span::styled(
                format!("  {}  {}  ", job.handle, job.delivery.file),
                base_bg,
            ),
            Span::styled(job.job.task(), ok.fg(theme.fg_bright)),
            Span::styled(format!("   {}%", job.job.percent()), ok.fg(theme.warn)),
        ]);
        frame.render_widget(line, Rect::new(area.x, area.y + 1, area.width, 1));
        return;
    }
    // On failure, replace the milestone rail with the cause and affected work.
    if let Some((node, alert)) = incident {
        let color = crate::ui::alert_color(alert, theme);
        let mut line = Line::from(vec![
            Span::styled(
                format!(" {} ", alert.label()),
                Style::default()
                    .bg(color)
                    .fg(theme.pill_fg_on(color))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {} ", node.task.short),
                base_bg.fg(theme.fg_bright).add_modifier(Modifier::BOLD),
            ),
        ]);
        if blocked > 0 {
            line.push_span(Span::styled(
                format!("· {blocked} BLOCKED  "),
                base_bg.fg(theme.warn).add_modifier(Modifier::BOLD),
            ));
        }
        if ctx.paused {
            line.push_span(Span::styled("[PAUSED] ", base_bg.fg(theme.warn)));
        }
        line.push_span(Span::styled(alert.detail(), base_bg));
        for (i, dep) in snap
            .nodes
            .iter()
            .filter(|n| matches!(n.alert, Some(crate::sim::TaskAlert::Blocked(_))))
            .enumerate()
        {
            let text = format!("{}{}", if i == 0 { "  →  " } else { " · " }, dep.task.short);
            if line.width() + display_width(&text) > usize::from(area.width) {
                break;
            }
            line.push_span(Span::styled(text, muted));
        }
        frame.render_widget(
            Paragraph::new(line).style(base_bg),
            Rect::new(area.x, area.y + 1, area.width, 1),
        );
        return;
    }
    if snap.waiting_for_partner {
        let line = Line::from(vec![
            Span::styled(
                " HOLD ",
                base_bg.bg(theme.warn).fg(theme.pill_fg_on(theme.warn)),
            ),
            Span::styled(format!("  {}  ", snap.headline), base_bg),
            Span::styled("a  Time Atlas", muted),
        ]);
        frame.render_widget(line, Rect::new(area.x, area.y + 1, area.width, 1));
        return;
    }
    let ms_count = mission.milestones.len().max(1);
    let done_ms = ((snap.commits_landed as usize) / 3) % (ms_count + 1);
    let per_ms_budget = ((area.width as usize).saturating_sub(36) / ms_count).clamp(10, 28);

    let emerald_col = if theme.is_light {
        Color::Rgb(16, 134, 88)
    } else {
        Color::Rgb(52, 219, 156)
    };
    let gold_col = theme.key_gate_fg();
    let weave_col = if theme.is_light {
        Color::Rgb(14, 118, 74)
    } else {
        Color::Rgb(166, 244, 182)
    };

    let emerald_rail = Style::default()
        .bg(hdr_bg)
        .fg(emerald_col)
        .add_modifier(Modifier::BOLD);
    let gold_node = Style::default()
        .bg(hdr_bg)
        .fg(gold_col)
        .add_modifier(Modifier::BOLD);

    let mut row2_spans = vec![Span::styled(
        " ❖ TIMELINE ",
        Style::default()
            .bg(hdr_bg)
            .fg(gold_col)
            .add_modifier(Modifier::BOLD),
    )];

    for (idx, ms) in mission.milestones.iter().enumerate() {
        let rail_style = if idx <= done_ms { emerald_rail } else { dim };
        row2_spans.push(Span::styled(if idx == 0 { "═" } else { "══" }, rail_style));

        let short_ms = truncate_to_width(ms, per_ms_budget);
        if idx < done_ms {
            row2_spans.push(Span::styled("✦ ", emerald_rail));
            row2_spans.push(Span::styled(
                format!("{short_ms} "),
                Style::default().bg(hdr_bg).fg(theme.ok),
            ));
        } else if idx == done_ms {
            row2_spans.push(Span::styled("◉ ", gold_node));
            row2_spans.push(Span::styled(
                format!("{short_ms} "),
                Style::default()
                    .bg(hdr_bg)
                    .fg(theme.fg_bright)
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            row2_spans.push(Span::styled(format!("◌ {short_ms} "), dim));
        }
    }

    row2_spans.push(Span::styled("══▶ ", emerald_rail));
    row2_spans.push(Span::styled(
        format!("merge #{}", snap.commits_landed),
        Style::default()
            .bg(hdr_bg)
            .fg(weave_col)
            .add_modifier(Modifier::BOLD),
    ));

    if ctx.paused {
        row2_spans.push(Span::styled(
            "  [PAUSED]",
            Style::default()
                .bg(hdr_bg)
                .fg(theme.warn)
                .add_modifier(Modifier::BOLD),
        ));
    } else if ctx.zoomed {
        row2_spans.push(Span::styled(
            "  [ZOOMED · z/Esc]",
            Style::default()
                .bg(hdr_bg)
                .fg(theme.accent_secondary)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let row2_rect = Rect::new(area.x, area.y + 1, area.width, 1);
    frame.render_widget(
        Paragraph::new(Line::from(row2_spans)).style(base_bg),
        row2_rect,
    );
}
