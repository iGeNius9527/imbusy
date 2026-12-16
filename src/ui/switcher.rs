//! Interactive In-App Studio Switcher Modal (`s` / `/` / `Ctrl+P` or clicking Header/Footer pills).
//!
//! Supports full keyboard navigation (`↑`/`↓`/`j`/`k`, `Tab`/`←`/`→`/`1..6`, `Enter`, `Space`, `d`, `Esc`)
//! AND full mouse interaction (click any category tab or option row, scroll wheel to browse),
//! with zero-latency live background preview!

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

use crate::{
    action::{AppAction, SwitcherTab, UiHitMap},
    agents::ALL_PERSONAS,
    content::{
        MissionKind,
        atlas::{SCENES, Scene},
    },
    layout::BUILTIN_LAYOUTS,
    theme::{ALL_THEMES, ThemePalette},
    ui::{
        context::{SwitcherModalView, UiFrameContext},
        overlays::centered_rect,
        views::{BUILTIN_COLLAB_VIEWS, jira_matrix::modality_badge_color},
    },
    util::{display_width, truncate_to_width},
};

pub fn render_switcher_modal(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    sw: &SwitcherModalView<'_>,
    hit_map: &mut UiHitMap,
) {
    let theme = ctx.theme;
    let modal_w = 94u16.min(area.width.saturating_sub(2));
    let modal_h = 24u16.min(area.height.saturating_sub(2));
    if modal_w < 36 || modal_h < 10 {
        return;
    }

    let rect = centered_rect(area, modal_w, modal_h);
    frame.render_widget(Clear, rect);

    let polarity_label = if theme.is_light {
        "☀ Light"
    } else {
        "☾ Dark"
    };

    let close_badge = " [Esc ✕] ";
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_focus))
        .style(Style::default().bg(theme.modal_bg).fg(theme.fg))
        .title_top(Line::from(vec![
            Span::styled(
                " ❖ IMBUSY STUDIO SWITCHER ",
                Style::default()
                    .fg(theme.accent_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("· Live Preview ({polarity_label}) "),
                Style::default().fg(theme.ok),
            ),
        ]))
        .title_top(
            Line::from(vec![Span::styled(
                close_badge,
                Style::default()
                    .fg(theme.fg_muted)
                    .add_modifier(Modifier::BOLD),
            )])
            .right_aligned(),
        );

    // Register clickable top-right `[Esc ✕]` button
    let close_w = close_badge.chars().count() as u16;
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

    if inner.height < 6 || inner.width < 28 {
        return;
    }

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Row 0: Clickable Category Tabs
            Constraint::Length(2), // Row 1..2: Context Subtitle + Divider Rule
            Constraint::Min(3),    // Row 3..N-1: Scrollable Option List
            Constraint::Length(1), // Bottom Row: Controls Legend
        ])
        .split(inner);

    render_tab_bar(frame, sections[0], sw.active_tab, theme, hit_map);
    render_subtitle_and_rule(frame, sections[1], ctx, sw, theme);
    render_tab_items(frame, sections[2], ctx, sw, theme, hit_map);
    render_switcher_footer(frame, sections[3], theme, hit_map);
}

fn render_tab_bar(
    frame: &mut Frame,
    area: Rect,
    active_tab: SwitcherTab,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
) {
    let mut spans = Vec::with_capacity(12);
    let mut cursor_x = area.x + 1;
    spans.push(Span::raw(" "));

    for (idx, tab) in SwitcherTab::ALL.into_iter().enumerate() {
        if idx > 0 {
            spans.push(Span::raw(" "));
            cursor_x = cursor_x.saturating_add(1);
        }
        let label = if area.width >= 84 {
            format!(" {} ", tab.badge())
        } else if area.width < 60 {
            format!(" {} ", idx + 1)
        } else {
            let short = match tab {
                SwitcherTab::CollabViews => "1:UI",
                SwitcherTab::Themes => "2:Theme",
                SwitcherTab::Missions => "3:Epic",
                SwitcherTab::AgentPersonas => "4:Log",
                SwitcherTab::LayoutAndSwarm => "5:Swarm",
                SwitcherTab::Scenes => "6:Scenes",
            };
            format!(" {short} ")
        };
        let pill_w = display_width(&label) as u16;
        let is_active = tab == active_tab;
        let style = if is_active {
            Style::default()
                .fg(theme.pill_fg_on(theme.accent_primary))
                .bg(theme.accent_primary)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.fg_muted).bg(theme.composer_bg)
        };

        if cursor_x + pill_w <= area.x + area.width {
            hit_map.register(
                Rect::new(cursor_x, area.y, pill_w, 1),
                AppAction::SwitcherSelectTab(tab),
            );
        }
        cursor_x = cursor_x.saturating_add(pill_w);
        spans.push(Span::styled(label, style));
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(theme.modal_bg)),
        area,
    );
}

fn render_subtitle_and_rule(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    sw: &SwitcherModalView<'_>,
    theme: &ThemePalette,
) {
    if area.height == 0 {
        return;
    }
    let w = area.width as usize;
    let subtitle = if sw.active_tab == SwitcherTab::AgentPersonas {
        format!(
            " Pane #{:02} ({}) · select a report or press [a] to shuffle all {} panes",
            sw.focused_slot_id,
            sw.focused_role_handle,
            ctx.workers.len()
        )
    } else {
        format!(" {}", sw.active_tab.subtitle())
    };

    let mut lines = vec![Line::from(vec![Span::styled(
        truncate_to_width(&subtitle, w),
        Style::default().fg(theme.fg_muted),
    )])];

    if area.height >= 2 {
        lines.push(Line::from(vec![Span::styled(
            format!(" {}", "─".repeat(w.saturating_sub(2))),
            Style::default().fg(theme.border_muted),
        )]));
    }

    frame.render_widget(
        Paragraph::new(lines).style(Style::default().bg(theme.modal_bg)),
        area,
    );
}

fn render_tab_items(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    sw: &SwitcherModalView<'_>,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
) {
    if area.height == 0 || area.width < 20 {
        return;
    }

    let rows_built: Vec<Line<'static>> = match sw.active_tab {
        SwitcherTab::Scenes => return render_scenes(frame, area, ctx, sw, theme, hit_map),
        SwitcherTab::CollabViews => build_collab_view_rows(area.width as usize, sw, theme),
        SwitcherTab::Themes => build_theme_rows(area.width as usize, sw, theme),
        SwitcherTab::Missions => build_mission_rows(area.width as usize, ctx, sw, theme),
        SwitcherTab::AgentPersonas => build_persona_rows(area.width as usize, sw, theme),
        SwitcherTab::LayoutAndSwarm => build_layout_swarm_rows(area.width as usize, ctx, sw, theme),
    };

    let total = rows_built.len();
    if total == 0 {
        return;
    }

    let max_vis = area.height as usize;
    let cursor = sw.cursor.min(total - 1);
    let scroll_start = if total <= max_vis {
        0
    } else {
        cursor
            .saturating_sub(max_vis / 2)
            .min(total.saturating_sub(max_vis))
    };
    let scroll_end = (scroll_start + max_vis).min(total);

    let visible_lines: Vec<Line<'static>> = rows_built
        .into_iter()
        .skip(scroll_start)
        .take(scroll_end - scroll_start)
        .collect();

    for (vis_offset, item_idx) in (scroll_start..scroll_end).enumerate() {
        let row_y = area.y + vis_offset as u16;
        hit_map.register(
            Rect::new(area.x, row_y, area.width, 1),
            AppAction::SwitcherClickRow(item_idx),
        );
    }

    frame.render_widget(
        Paragraph::new(visible_lines).style(Style::default().bg(theme.modal_bg)),
        area,
    );
}

fn render_scenes(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    sw: &SwitcherModalView<'_>,
    theme: &ThemePalette,
    hits: &mut UiHitMap,
) {
    let w = area.width as usize;
    let stride = (area.height as usize / SCENES.len()).clamp(1, 3);
    let start = (sw.cursor + 1).saturating_sub(area.height as usize);
    let current =
        Scene::locate(&ctx.missions[sw.committed_mission_idx].id).map_or(0, |(s, _)| s.index());
    for (i, scene) in SCENES.iter().enumerate().skip(start) {
        let y = area.y + ((i - start) * stride) as u16;
        if y >= area.bottom() {
            break;
        }
        let rect = Rect::new(area.x, y, area.width, stride as u16);
        let selected = i == sw.cursor;
        let bg = selection_row_bg(selected, theme);
        let normal = Style::default().fg(theme.fg).bg(bg);
        let bright = normal.fg(theme.fg_bright).add_modifier(Modifier::BOLD);
        let accent = bright.fg(theme.accent_primary);
        let mut name = Line::from(vec![
            Span::styled(if selected { " ▸ " } else { "   " }, accent),
            Span::styled(
                if current == i { "● " } else { "○ " },
                normal.fg(if current == i { theme.ok } else { theme.fg_dim }),
            ),
            Span::styled(format!("{:<10}", scene.id), accent),
            Span::styled(format!("{:<19}", scene.title), bright),
        ]);
        if w >= 60 {
            name.push_span(Span::styled(
                format!("  {} routes   ", scene.routes.len()),
                normal.fg(theme.fg_muted),
            ));
            let risks = scene
                .routes
                .iter()
                .filter_map(|r| r.incident.map(|a| a.kind.label()))
                .collect::<Vec<_>>();
            let mode = if risks.is_empty() {
                "PARALLEL".to_owned()
            } else {
                risks.join("  /  ")
            };
            name.push_span(Span::styled(
                truncate_to_width(&mode, w.saturating_sub(name.width())),
                normal.fg(theme.accent_secondary),
            ));
        }
        let mut lines = vec![name];
        if stride >= 2 {
            lines.push(Line::styled(
                truncate_to_width(&format!("     {}", scene.objective), w),
                normal,
            ));
        }
        if stride >= 3 {
            let files = scene
                .routes
                .iter()
                .filter_map(|r| r.incident.map(|a| a.failure))
                .collect::<Vec<_>>();
            let summary = if files.is_empty() {
                "Independent rail line  ·  Tide and star exports".to_owned()
            } else {
                files.join("  ·  ")
            };
            lines.push(Line::styled(
                truncate_to_width(&format!("     {summary}"), w),
                normal.fg(theme.fg_muted),
            ));
        }
        frame.render_widget(Paragraph::new(lines).style(normal), rect);
        hits.register(rect, AppAction::SwitcherClickRow(i));
    }
}

fn selection_row_bg(is_selected: bool, theme: &ThemePalette) -> Color {
    if is_selected {
        if theme.is_light {
            Color::Rgb(228, 234, 246)
        } else {
            theme.composer_bg
        }
    } else {
        theme.modal_bg
    }
}

fn pad_spans_to_width(spans: &mut Vec<Span<'static>>, target_w: usize, row_bg: Color) {
    let used: usize = spans
        .iter()
        .map(|s| display_width(s.content.as_ref()))
        .sum();
    if used < target_w {
        spans.push(Span::styled(
            " ".repeat(target_w - used),
            Style::default().bg(row_bg),
        ));
    }
}

fn build_collab_view_rows(
    w: usize,
    sw: &SwitcherModalView<'_>,
    theme: &ThemePalette,
) -> Vec<Line<'static>> {
    BUILTIN_COLLAB_VIEWS
        .iter()
        .enumerate()
        .map(|(idx, view)| {
            let is_sel = idx == sw.cursor;
            let is_committed = idx == sw.committed_view_idx;
            let row_bg = selection_row_bg(is_sel, theme);

            let pointer = if is_sel { " ▸ " } else { "   " };
            let dot = if is_committed { "● " } else { "○ " };
            let key_hint = match view.quick_toggle_key() {
                Some(ch) => format!("[{ch}] "),
                None if idx == 0 => "[b] ".to_string(),
                None => "    ".to_string(),
            };
            let persp = format!("[{:^10}] ", view.perspective().badge());
            let title_str = format!("{:<33} ", truncate_to_width(view.title(), 33));
            let prefix_cols = 3 + 2 + 13 + 34 + 4;
            let desc_budget = w.saturating_sub(prefix_cols + 1);

            let mut spans = vec![
                Span::styled(
                    pointer,
                    Style::default()
                        .fg(theme.accent_primary)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    dot,
                    Style::default()
                        .fg(if is_committed { theme.ok } else { theme.fg_dim })
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    persp,
                    Style::default()
                        .fg(theme.accent_secondary)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    title_str,
                    Style::default()
                        .fg(if is_sel { theme.fg_bright } else { theme.fg })
                        .bg(row_bg)
                        .add_modifier(if is_sel || is_committed {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                ),
                Span::styled(
                    key_hint,
                    Style::default()
                        .fg(theme.key_gate_fg())
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
            ];
            if desc_budget >= 8 {
                spans.push(Span::styled(
                    truncate_to_width(view.description(), desc_budget),
                    Style::default().fg(theme.fg_muted).bg(row_bg),
                ));
            }
            pad_spans_to_width(&mut spans, w, row_bg);
            Line::from(spans)
        })
        .collect()
}

fn build_theme_rows(
    w: usize,
    sw: &SwitcherModalView<'_>,
    theme: &ThemePalette,
) -> Vec<Line<'static>> {
    ALL_THEMES
        .iter()
        .enumerate()
        .map(|(idx, pal)| {
            let is_sel = idx == sw.cursor;
            let is_committed = idx == sw.committed_theme_idx;
            let row_bg = selection_row_bg(is_sel, theme);

            let pointer = if is_sel { " ▸ " } else { "   " };
            let dot = if is_committed { "● " } else { "○ " };
            let (pol_txt, pol_col) = if pal.is_light {
                ("☀ Light ", theme.key_gate_fg())
            } else {
                ("☾ Dark  ", theme.accent_secondary)
            };
            let name_col = format!("{:<20} ", truncate_to_width(pal.name, 20));
            let slug_col = format!("--theme {:<13} ", pal.slug);

            let mut spans = vec![
                Span::styled(
                    pointer,
                    Style::default()
                        .fg(theme.accent_primary)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    dot,
                    Style::default()
                        .fg(if is_committed { theme.ok } else { theme.fg_dim })
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    pol_txt,
                    Style::default()
                        .fg(pol_col)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    name_col,
                    Style::default()
                        .fg(if is_sel { theme.fg_bright } else { theme.fg })
                        .bg(row_bg)
                        .add_modifier(if is_sel || is_committed {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                ),
                Span::styled(slug_col, Style::default().fg(theme.fg_muted).bg(row_bg)),
                // Live 5-chip RGB palette swatch preview (`bg`, `accent1`, `accent2`, `ok`, `warn`)
                Span::styled("▐", Style::default().fg(pal.border_muted).bg(row_bg)),
                Span::styled("  ", Style::default().bg(pal.bg)),
                Span::styled("██", Style::default().fg(pal.accent_primary).bg(row_bg)),
                Span::styled("██", Style::default().fg(pal.accent_secondary).bg(row_bg)),
                Span::styled("██", Style::default().fg(pal.ok).bg(row_bg)),
                Span::styled("██", Style::default().fg(pal.warn).bg(row_bg)),
                Span::styled("▌ ", Style::default().fg(pal.border_muted).bg(row_bg)),
            ];
            pad_spans_to_width(&mut spans, w, row_bg);
            Line::from(spans)
        })
        .collect()
}

fn build_mission_rows(
    w: usize,
    ctx: &UiFrameContext<'_>,
    sw: &SwitcherModalView<'_>,
    theme: &ThemePalette,
) -> Vec<Line<'static>> {
    ctx.missions
        .iter()
        .enumerate()
        .map(|(idx, m)| {
            let is_sel = idx == sw.cursor;
            let is_committed = idx == sw.committed_mission_idx;
            let row_bg = selection_row_bg(is_sel, theme);

            let pointer = if is_sel { " ▸ " } else { "   " };
            let dot = if is_committed { "● " } else { "○ " };
            let (kind_tag, kind_col) = match Scene::locate(&m.id) {
                Some((s, _)) => (format!("[{:<11}] ", s.id), theme.accent_primary),
                None if m.kind == MissionKind::Engineering => {
                    ("[Code Sprint] ".into(), theme.accent_secondary)
                }
                None => ("[Multi-Modal] ".into(), theme.key_gate_fg()),
            };
            let repo_label = format!(
                "{:<27} ",
                truncate_to_width(
                    &format!(
                        "{} // {}",
                        m.company,
                        if m.project().is_some() {
                            &m.id
                        } else {
                            &m.repo_name
                        }
                    ),
                    27
                )
            );
            let goal_budget = w.saturating_sub(3 + 2 + 14 + 28 + 1);

            let mut spans = vec![
                Span::styled(
                    pointer,
                    Style::default()
                        .fg(theme.accent_primary)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    dot,
                    Style::default()
                        .fg(if is_committed { theme.ok } else { theme.fg_dim })
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    kind_tag,
                    Style::default()
                        .fg(kind_col)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    repo_label,
                    Style::default()
                        .fg(if is_sel { theme.fg_bright } else { theme.fg })
                        .bg(row_bg)
                        .add_modifier(if is_sel || is_committed {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                ),
            ];
            if goal_budget >= 8 {
                spans.push(Span::styled(
                    truncate_to_width(&m.sprint_goal, goal_budget),
                    Style::default().fg(theme.fg_muted).bg(row_bg),
                ));
            }
            pad_spans_to_width(&mut spans, w, row_bg);
            Line::from(spans)
        })
        .collect()
}

fn build_persona_rows(
    w: usize,
    sw: &SwitcherModalView<'_>,
    theme: &ThemePalette,
) -> Vec<Line<'static>> {
    ALL_PERSONAS
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            let is_sel = idx == sw.cursor;
            let is_committed = idx == sw.committed_persona_idx;
            let row_bg = selection_row_bg(is_sel, theme);
            let p_acc = theme.adapt_accent(p.accent);
            let mod_col = modality_badge_color(p.modality, theme);

            let pointer = if is_sel { " ▸ " } else { "   " };
            let dot = if is_committed { "● " } else { "○ " };
            let mod_tag = format!("[{:<4}] ", p.modality.badge());
            let glyph_pad = if display_width(p.glyph) >= 2 {
                format!("{} ", p.glyph)
            } else {
                format!("{}  ", p.glyph)
            };
            let name_col = format!("{:<15} ", p.display_name);
            let id_col = format!("[{:<12}] ", truncate_to_width(p.id, 12));
            let description = p.description;
            let description_budget = w.saturating_sub(3 + 2 + 7 + 3 + 16 + 15 + 1);

            let mut spans = vec![
                Span::styled(
                    pointer,
                    Style::default()
                        .fg(theme.accent_primary)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    dot,
                    Style::default()
                        .fg(if is_committed { theme.ok } else { theme.fg_dim })
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    mod_tag,
                    Style::default()
                        .fg(mod_col)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    glyph_pad,
                    Style::default()
                        .fg(p_acc)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    name_col,
                    Style::default()
                        .fg(p_acc)
                        .bg(row_bg)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(id_col, Style::default().fg(theme.fg_muted).bg(row_bg)),
            ];
            if description_budget >= 8 {
                spans.push(Span::styled(
                    truncate_to_width(description, description_budget),
                    Style::default().fg(theme.fg).bg(row_bg),
                ));
            }
            pad_spans_to_width(&mut spans, w, row_bg);
            Line::from(spans)
        })
        .collect()
}

fn build_layout_swarm_rows(
    w: usize,
    ctx: &UiFrameContext<'_>,
    sw: &SwitcherModalView<'_>,
    theme: &ThemePalette,
) -> Vec<Line<'static>> {
    let mut rows = Vec::with_capacity(BUILTIN_LAYOUTS.len() + 7);

    for (idx, lay) in BUILTIN_LAYOUTS.iter().enumerate() {
        let is_sel = idx == sw.cursor;
        let is_committed = idx == sw.committed_layout_idx;
        let row_bg = selection_row_bg(is_sel, theme);
        let pointer = if is_sel { " ▸ " } else { "   " };
        let dot = if is_committed { "● " } else { "○ " };
        let title_col = format!("{:<22} ", lay.title());
        let desc_budget = w.saturating_sub(3 + 9 + 2 + 23 + 1);

        let mut spans = vec![
            Span::styled(
                pointer,
                Style::default()
                    .fg(theme.accent_primary)
                    .bg(row_bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "[Tiling] ",
                Style::default().fg(theme.accent_secondary).bg(row_bg),
            ),
            Span::styled(
                dot,
                Style::default()
                    .fg(if is_committed { theme.ok } else { theme.fg_dim })
                    .bg(row_bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                title_col,
                Style::default()
                    .fg(if is_sel { theme.fg_bright } else { theme.fg })
                    .bg(row_bg)
                    .add_modifier(Modifier::BOLD),
            ),
        ];
        if desc_budget >= 8 {
            spans.push(Span::styled(
                truncate_to_width(lay.description(), desc_budget),
                Style::default().fg(theme.fg_muted).bg(row_bg),
            ));
        }
        pad_spans_to_width(&mut spans, w, row_bg);
        rows.push(Line::from(spans));
    }

    let base = BUILTIN_LAYOUTS.len();
    let n_ag = ctx.workers.len();
    let stealth_state = if ctx.stealth { "ON" } else { "OFF" };
    let quick_actions: [(&str, String, String); 7] = [
        (
            "[Swarm ] ",
            format!("✦ Re-roll Random Team & Topology (now {n_ag} agents)"),
            "Fresh 2..=20 count, roles & splits".into(),
        ),
        (
            "[Preset] ",
            format!(
                "{} Focused Squad — 4 Agents",
                if n_ag == 4 { "●" } else { "○" }
            ),
            "Clean 4-pane architecture & core sprint".into(),
        ),
        (
            "[Preset] ",
            format!(
                "{} Core Startup Team — 8 Agents",
                if n_ag == 8 { "●" } else { "○" }
            ),
            "Balanced 5-wave causal DAG across 8 panes".into(),
        ),
        (
            "[Preset] ",
            format!(
                "{} Engineering War-Room — 14 Agents",
                if n_ag == 14 { "●" } else { "○" }
            ),
            "High-energy multi-team parallel sprint".into(),
        ),
        (
            "[Preset] ",
            format!(
                "{} Max Wall-to-Wall Swarm — 20 Agents",
                if n_ag == 20 { "●" } else { "○" }
            ),
            "Maximum 20-terminal startup theater".into(),
        ),
        (
            "[Speed ] ",
            format!("↯ Cycle Stream Speed (now {:.2}x)", ctx.speed),
            "Steps 0.50x → 1.00x → 1.75x → 3.00x".into(),
        ),
        (
            "[Mode  ] ",
            format!("◈ Hide workspace shortcuts (now {stealth_state})"),
            "Hides hotkey hints for realistic desk display".into(),
        ),
    ];

    for (offset, (tag, title, desc)) in quick_actions.into_iter().enumerate() {
        let idx = base + offset;
        let is_sel = idx == sw.cursor;
        let row_bg = selection_row_bg(is_sel, theme);
        let pointer = if is_sel { " ▸ " } else { "   " };
        let title_col = format!("{:<38} ", truncate_to_width(&title, 38));
        let desc_budget = w.saturating_sub(3 + 9 + 39 + 1);

        let mut spans = vec![
            Span::styled(
                pointer,
                Style::default()
                    .fg(theme.accent_primary)
                    .bg(row_bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(tag, Style::default().fg(theme.key_gate_fg()).bg(row_bg)),
            Span::styled(
                title_col,
                Style::default()
                    .fg(if is_sel { theme.fg_bright } else { theme.fg })
                    .bg(row_bg)
                    .add_modifier(if is_sel {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ),
        ];
        if desc_budget >= 8 {
            spans.push(Span::styled(
                truncate_to_width(&desc, desc_budget),
                Style::default().fg(theme.fg_muted).bg(row_bg),
            ));
        }
        pad_spans_to_width(&mut spans, w, row_bg);
        rows.push(Line::from(spans));
    }

    rows
}

fn render_switcher_footer(
    frame: &mut Frame,
    area: Rect,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
) {
    if area.height == 0 {
        return;
    }
    let bg = theme.footer_bg;
    let key_s = Style::default()
        .fg(theme.accent_primary)
        .bg(bg)
        .add_modifier(Modifier::BOLD);
    let txt_s = Style::default().fg(theme.fg_muted).bg(bg);

    let polarity_pill = " [d] ☀/☾ Toggle ";
    let apply_pill = " [Enter] Apply ";

    let spans = if area.width >= 78 {
        vec![
            Span::styled(" ↑↓/jk", key_s),
            Span::styled(":Preview ", txt_s),
            Span::styled("Tab/←→/1-6", key_s),
            Span::styled(":Tab ", txt_s),
            Span::styled("Space", key_s),
            Span::styled(":Apply+Stay ", txt_s),
            Span::styled(
                polarity_pill,
                Style::default()
                    .fg(theme.key_gate_fg())
                    .bg(theme.composer_bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled(
                apply_pill,
                Style::default()
                    .fg(theme.pill_fg_on(theme.ok))
                    .bg(theme.ok)
                    .add_modifier(Modifier::BOLD),
            ),
        ]
    } else {
        vec![
            Span::styled(" ↑↓", key_s),
            Span::styled(":Prev ", txt_s),
            Span::styled("Tab", key_s),
            Span::styled(":Cat ", txt_s),
            Span::styled("Enter", key_s),
            Span::styled(":Apply ", txt_s),
            Span::styled("Esc", key_s),
            Span::styled(":Cancel", txt_s),
        ]
    };

    if area.width >= 78 {
        // Register clickable `[d] ☀/☾ Toggle` and `[Enter] Apply` buttons on the switcher footer!
        let mut x_cursor = area.x;
        for sp in &spans {
            let sw = display_width(sp.content.as_ref()) as u16;
            if sp.content.as_ref() == polarity_pill {
                hit_map.register(
                    Rect::new(x_cursor, area.y, sw, 1),
                    AppAction::ToggleThemePolarity,
                );
            } else if sp.content.as_ref() == apply_pill {
                hit_map.register(
                    Rect::new(x_cursor, area.y, sw, 1),
                    AppAction::SwitcherCommit { close: true },
                );
            }
            x_cursor = x_cursor.saturating_add(sw);
        }
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(bg)),
        area,
    );
}
