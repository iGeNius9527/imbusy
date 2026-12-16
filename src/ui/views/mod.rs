//! Pluggable Multi-Agent Collaboration UI Views Registry & Shared Sub-Widgets.
//!
//! Every view in [`BUILTIN_COLLAB_VIEWS`] implements [`crate::collab::CollabView`] against
//! [`crate::collab::CollabSnapshot`], making it effortless to swap or add new collaboration UIs!

pub mod atlas;
pub use atlas::world;
pub mod dock_ledger;
pub mod god_of_stories;
pub mod jira_matrix;
pub mod kanban_flow;
pub mod loom_spine;
pub mod minimal_swarm;
pub mod observatory;
pub mod workflow_pipeline;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{
    action::{AppAction, SwitchToast, UiHitMap},
    collab::{CollabSnapshot, CollabView},
    sim::GateStatus,
    theme::ThemePalette,
    ui::loom::stage_color_themed,
    util::{display_width, truncate_to_width},
};

pub static GOD_OF_STORIES_VIEW: god_of_stories::GodOfStoriesView = god_of_stories::GodOfStoriesView;
pub static BOOK_SPINE_VIEW: loom_spine::BookSpineView = loom_spine::BookSpineView;
pub static OBSERVATORY_VIEW: observatory::ObservatoryView = observatory::ObservatoryView;
pub static KANBAN_FLOW_VIEW: kanban_flow::KanbanFlowView = kanban_flow::KanbanFlowView;
pub static JIRA_MATRIX_VIEW: jira_matrix::JiraMatrixView = jira_matrix::JiraMatrixView;
pub static WORKFLOW_PIPELINE_VIEW: workflow_pipeline::WorkflowPipelineView =
    workflow_pipeline::WorkflowPipelineView;
pub static RIGHT_DOCK_VIEW: dock_ledger::RightDockView = dock_ledger::RightDockView;
pub static MINIMAL_SWARM_VIEW: minimal_swarm::MinimalSwarmView = minimal_swarm::MinimalSwarmView;
pub static ATLAS_VIEW: atlas::AtlasView = atlas::AtlasView;
pub static WORLD_VIEW: world::WorldTreeView = world::WorldTreeView;

/// Built-in views. Keep their indices stable for the switcher and shortcut handles.
/// - **Portfolio**: `atlas` (default), `world`
/// - **Story-Tree Perspective**: `stories`, `book`, `observatory`, `dock`
/// - **Task Perspective**: `kanban`, `issues`
/// - **Workflow / Dataflow Perspective**: `workflow`
/// - **Pure Swarm Viewport**: `minimal`
pub static BUILTIN_COLLAB_VIEWS: &[&'static dyn CollabView] = &[
    &GOD_OF_STORIES_VIEW,
    &BOOK_SPINE_VIEW,
    &OBSERVATORY_VIEW,
    &KANBAN_FLOW_VIEW,
    &JIRA_MATRIX_VIEW,
    &WORKFLOW_PIPELINE_VIEW,
    &RIGHT_DOCK_VIEW,
    &MINIMAL_SWARM_VIEW,
    &ATLAS_VIEW,
    &WORLD_VIEW,
];

#[inline]
pub fn collab_view_at(idx: usize) -> &'static dyn CollabView {
    BUILTIN_COLLAB_VIEWS[idx % BUILTIN_COLLAB_VIEWS.len()]
}

/// Resolves a collaboration view slug, short label, or alias (case-insensitive) to its registry index.
pub fn find_collab_view_index(query: &str) -> Option<usize> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    BUILTIN_COLLAB_VIEWS.iter().position(|v| {
        v.id().eq_ignore_ascii_case(&q)
            || v.short_label().eq_ignore_ascii_case(&q)
            || v.aliases().iter().any(|a| a.eq_ignore_ascii_case(&q))
            || v.title().to_ascii_lowercase() == q
    })
}

/// Finds a collaboration view declaring `ch` (case-insensitive) as its `quick_toggle_key()`.
pub fn collab_view_by_quick_key(ch: char) -> Option<usize> {
    let target = ch.to_ascii_lowercase();
    BUILTIN_COLLAB_VIEWS
        .iter()
        .position(|v| v.quick_toggle_key().map(|k| k.to_ascii_lowercase()) == Some(target))
}

/// Keep the task and failure visible before optional view-specific statistics.
fn board_title(
    name: &'static str,
    summary: String,
    width: u16,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) -> (Line<'static>, Line<'static>) {
    let budget = usize::from(width.saturating_sub(2));
    let accent = snap.incident().map_or(theme.sync_fg(), |(_, alert)| {
        crate::ui::alert_color(alert, theme)
    });
    let mut left = Line::from(vec![
        Span::styled(
            name,
            Style::default()
                .fg(theme.key_gate_fg())
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("· {} ", snap.headline), Style::default().fg(accent)),
    ]);
    let right = if left.width() + display_width(&summary) < budget {
        Line::styled(summary, Style::default().fg(theme.fg_muted)).right_aligned()
    } else {
        Line::default()
    };
    if left.width() > budget {
        left = crate::agents::chrome::fit(left, budget);
    }
    (left, right)
}

/// Shared Light/Dark adaptive 5-Gate Causal Dependency Matrix (`G1..G5`) consumed by Loom/DAG/Dock views.
pub fn render_causal_gate_matrix(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.height == 0 || area.width < 18 {
        return;
    }

    let mut lines = Vec::with_capacity(area.height as usize);
    let name_w = usize::from(area.width.saturating_sub(12)).min(17);
    lines.push(Line::styled(
        format!("   {:<name_w$}STATUS", "TASK"),
        Style::default()
            .fg(theme.fg_muted)
            .add_modifier(Modifier::BOLD),
    ));
    for gate in &snap.gates {
        if lines.len() >= area.height as usize {
            break;
        }
        let Some(node) = gate
            .lead_slot
            .and_then(|s| snap.nodes.get(s.saturating_sub(1)))
        else {
            continue;
        };
        let (mark, color, status) = if let Some(alert) = node.alert {
            (
                alert.symbol(),
                crate::ui::alert_color(alert, theme),
                alert.label().to_owned(),
            )
        } else {
            match gate.status {
                GateStatus::Absent => continue,
                GateStatus::LockedDone => ("✓", theme.ok, "Done".to_owned()),
                GateStatus::TailFinishing => ("●", theme.ok, "Finishing".to_owned()),
                GateStatus::ActiveGate => (
                    "★",
                    theme.key_gate_fg(),
                    format!("Active {}%", gate.progress_pct),
                ),
                GateStatus::UnlockingInFlight => ("↯", theme.sync_fg(), "Receiving".to_owned()),
                GateStatus::BlockedOn(_) => ("◷", theme.wait_fg(), "Queued".to_owned()),
            }
        };
        let name = truncate_to_width(node.task.short, name_w - 1);
        let accent = Style::default().fg(color).add_modifier(Modifier::BOLD);
        lines.push(Line::from(vec![
            Span::styled(format!(" {mark} "), accent),
            Span::styled(format!("{name:<name_w$}"), Style::default().fg(theme.fg)),
            Span::styled(status, accent),
        ]));
    }
    frame.render_widget(Paragraph::new(lines), area);
}

/// Shared Light/Dark adaptive `1 -> Many` Trigger & Mainline Convergence Chronicle.
pub fn render_causal_chronicle(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.height < 2 || area.width < 16 {
        return;
    }

    let w = area.width as usize;
    let max_rows = area.height as usize;
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(max_rows);
    let rule_col = if theme.is_light {
        Color::Rgb(176, 146, 86)
    } else {
        Color::Rgb(126, 94, 38)
    };

    lines.push(Line::from(vec![
        Span::styled(" ══ ", Style::default().fg(rule_col)),
        Span::styled(
            "◈ CAUSAL TRIGGER LOG",
            Style::default()
                .fg(theme.key_gate_fg())
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    for pkt in snap.in_flight.iter().filter(|p| p.progress >= 0.0).take(3) {
        if lines.len() >= max_rows {
            break;
        }
        let s_col = stage_color_themed(pkt.stage, theme);
        let track_len = 5usize;
        let pos = ((pkt.progress * (track_len as f32)).floor() as usize).min(track_len - 1);
        let mut track = String::with_capacity(track_len * 3);
        for i in 0..track_len {
            track.push(if i == pos { '✦' } else { '─' });
        }

        lines.push(Line::from(vec![
            Span::styled(
                " ↯ ",
                Style::default().fg(s_col).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "#{:02}{}",
                    pkt.from_slot,
                    truncate_to_width(pkt.from_handle, 6)
                ),
                Style::default()
                    .fg(theme.fg_bright)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {track}▶ "), Style::default().fg(s_col)),
            Span::styled(
                format!(
                    "wake #{:02}{} ",
                    pkt.to_slot,
                    truncate_to_width(pkt.to_handle, 6)
                ),
                Style::default().fg(theme.ok).add_modifier(Modifier::BOLD),
            ),
        ]));
    }

    for trig in snap.triggers.iter().rev().take(2) {
        if lines.len() >= max_rows {
            break;
        }
        let s_col = stage_color_themed(trig.stage, theme);
        lines.push(Line::from(vec![
            Span::styled(
                " ★ ",
                Style::default()
                    .fg(theme.key_gate_fg())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("[{} → WOKE {}] ", trig.gate_label, trig.targets.len()),
                Style::default().fg(s_col).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                snap.nodes
                    .get(trig.from_slot.saturating_sub(1))
                    .map_or(trig.from_handle, |n| n.task.short),
                Style::default().fg(theme.fg_bright),
            ),
        ]));

        if lines.len() < max_rows {
            let woken: Vec<String> = trig
                .targets
                .iter()
                .take(3)
                .map(|(slot, _, h)| {
                    snap.nodes
                        .get(slot.saturating_sub(1))
                        .map_or(*h, |n| n.task.short)
                        .to_owned()
                })
                .collect();
            let more = if trig.targets.len() > 3 {
                format!(" +{}", trig.targets.len() - 3)
            } else {
                String::new()
            };
            let summary = format!("▶ {}{more} ({})", woken.join(", "), trig.artifact);
            lines.push(Line::from(vec![
                Span::styled("   └─ ", Style::default().fg(theme.fg_dim)),
                Span::styled(
                    truncate_to_width(&summary, w.saturating_sub(7)),
                    Style::default().fg(theme.ok),
                ),
            ]));
        }
    }

    for bundle in snap.bundles.iter().rev().take(1) {
        if lines.len() >= max_rows {
            break;
        }
        lines.push(Line::from(vec![
            Span::styled(
                " ◈ ",
                Style::default()
                    .fg(theme.key_gate_fg())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("[{}] ", bundle.commit_hash),
                Style::default()
                    .fg(theme.sync_fg())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("wave #{} → main +{}✓", bundle.weave_id, bundle.tests_delta),
                Style::default().fg(theme.fg_bright),
            ),
        ]));

        for (n_i, node) in bundle.nodes.iter().take(3).enumerate() {
            if lines.len() >= max_rows {
                break;
            }
            let branch_glyph = if n_i + 1 == bundle.nodes.len().min(3) {
                "   └─ "
            } else {
                "   ├─ "
            };
            let g_pad = if unicode_width::UnicodeWidthStr::width(node.glyph) >= 2 {
                ""
            } else {
                " "
            };
            let act_budget = w.saturating_sub(22).max(6);
            lines.push(Line::from(vec![
                Span::styled(branch_glyph, Style::default().fg(theme.fg_dim)),
                Span::styled(
                    format!(
                        "{} {}{} {:<7} ",
                        node.gate_label,
                        node.glyph,
                        g_pad,
                        truncate_to_width(node.handle, 7)
                    ),
                    Style::default().fg(stage_color_themed(node.stage, theme)),
                ),
                Span::styled(
                    truncate_to_width(&node.action, act_budget),
                    Style::default().fg(theme.fg_muted),
                ),
            ]));
        }
    }

    frame.render_widget(Paragraph::new(lines), area);
}

/// Shared 1-row bottom ribbon pairing live Key-Gate causal status (or transient switch confirmation)
/// with mouse-clickable & keyboard-driven controls.
#[allow(clippy::too_many_arguments)]
pub fn render_footer_ribbon(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    active_view_label: &str,
    stealth: bool,
    toast: Option<&SwitchToast>,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
) {
    if area.height == 0 || area.width < 12 {
        return;
    }

    let bg = theme.footer_bg;
    let base = Style::default().bg(bg).fg(theme.fg_muted);
    let dim = Style::default().bg(bg).fg(theme.fg_dim);
    let key_s = Style::default()
        .bg(bg)
        .fg(theme.accent_primary)
        .add_modifier(Modifier::BOLD);

    let mut left_spans = Vec::new();
    if let Some(t) = toast {
        let pill_bg = theme.accent_primary;
        left_spans.push(Span::styled(
            format!(" ◈ {} ", t.category),
            Style::default()
                .fg(theme.pill_fg_on(pill_bg))
                .bg(pill_bg)
                .add_modifier(Modifier::BOLD),
        ));
        left_spans.push(Span::styled(
            format!(
                " ▸ {} ",
                truncate_to_width(&t.value, (area.width as usize / 2).max(20))
            ),
            Style::default()
                .bg(bg)
                .fg(theme.fg_bright)
                .add_modifier(Modifier::BOLD),
        ));
    } else if let Some(pkt) = snap.in_flight.front() {
        let sync_bg = theme.key_gate_pill_bg(true);
        left_spans.push(Span::styled(
            format!(" ↯ {} FAN-OUT ", pkt.gate_label),
            Style::default()
                .fg(theme.pill_fg_on(sync_bg))
                .bg(sync_bg)
                .add_modifier(Modifier::BOLD),
        ));
        left_spans.push(Span::styled(
            format!(" #{:02} {}", pkt.from_slot, pkt.from_handle),
            Style::default()
                .bg(bg)
                .fg(theme.fg_bright)
                .add_modifier(Modifier::BOLD),
        ));
        left_spans.push(Span::styled(
            format!(" ══✦══▶ waking {} downstream ", snap.in_flight.len()),
            Style::default().bg(bg).fg(theme.key_gate_fg()),
        ));
    } else {
        let k_bg = theme.key_gate_pill_bg(false);
        left_spans.push(Span::styled(
            " ★ DAG ",
            Style::default()
                .fg(theme.pill_fg_on(k_bg))
                .bg(k_bg)
                .add_modifier(Modifier::BOLD),
        ));
        left_spans.push(Span::styled(
            format!(
                " {} ",
                truncate_to_width(&snap.headline, (area.width as usize / 2).max(24))
            ),
            Style::default()
                .bg(bg)
                .fg(theme.fg_bright)
                .add_modifier(Modifier::BOLD),
        ));
    }

    if stealth {
        let right_line = Line::from(vec![
            Span::styled("imbusy  /  ", dim),
            Span::styled("local demo ", Style::default().bg(bg).fg(theme.ok)),
            Span::styled(
                format!(
                    "│ {active_view_label} │ {} simulated commits ",
                    snap.commits_landed
                ),
                dim,
            ),
        ]);
        let right_w = (right_line.width() as u16).min(area.width / 2 + 18);
        let left_w = area.width.saturating_sub(right_w);
        if left_w > 0 {
            frame.render_widget(
                Paragraph::new(Line::from(left_spans)).style(base),
                Rect::new(area.x, area.y, left_w, 1),
            );
        }
        if right_w > 0 {
            frame.render_widget(
                Paragraph::new(right_line.right_aligned()).style(base),
                Rect::new(area.x + left_w, area.y, right_w, 1),
            );
        }
        return;
    }

    let qk = |c: char| AppAction::QuickToggleCollabView(collab_view_by_quick_key(c).unwrap_or(0));
    let wide_chips = [
        ("s", ":switch ", AppAction::OpenSwitcher(None)),
        ("b", ":view ", AppAction::CycleCollabView { reverse: false }),
        ("a", ":atlas ", qk('a')),
        ("u", ":world ", qk('u')),
        ("y", ":tree ", qk('y')),
        ("g", ":dag ", qk('g')),
        ("w", ":kanban ", qk('w')),
        ("i", ":issues ", qk('i')),
        ("f", ":flow ", qk('f')),
        ("d", ":☀/☾ ", AppAction::ToggleThemePolarity),
        ("t", ":theme ", AppAction::CycleTheme { reverse: false }),
        (
            "p",
            ":report ",
            AppAction::CycleFocusedPersona { reverse: false },
        ),
        ("l", ":tile ", AppAction::CycleLayout { reverse: false }),
        ("m", ":epic ", AppAction::CycleMission { reverse: false }),
        ("r", ":reroll ", AppAction::RerollAgents),
        ("+", "/", AppAction::AddAgent),
        ("-", ":ag ", AppAction::RemoveAgent),
        ("z", ":zoom ", AppAction::ToggleZoom),
        ("?", ":help ", AppAction::ToggleHelp),
    ];
    let narrow_chips = [
        ("s", ":switch ", AppAction::OpenSwitcher(None)),
        ("b", ":ui ", AppAction::CycleCollabView { reverse: false }),
        ("a", ":atlas ", qk('a')),
        ("u", ":world ", qk('u')),
        ("y", ":tree ", qk('y')),
        ("i", ":issues ", qk('i')),
        ("d", ":☀/☾ ", AppAction::ToggleThemePolarity),
        ("?", ":help ", AppAction::ToggleHelp),
    ];
    let chips: &[(&str, &str, AppAction)] = if area.width >= 160 {
        &wide_chips
    } else {
        &narrow_chips
    };

    let mut right_spans = Vec::with_capacity(chips.len() * 2);
    let mut chip_widths = Vec::with_capacity(chips.len());
    let mut total_chip_cols: u16 = 0;

    for &(k, desc, act) in chips {
        let cw = (display_width(k) + display_width(desc)) as u16;
        chip_widths.push((cw, act));
        total_chip_cols = total_chip_cols.saturating_add(cw);
        right_spans.push(Span::styled(k, key_s));
        right_spans.push(Span::styled(desc, base));
    }

    let right_w = total_chip_cols.min(area.width);
    let left_w = area.width.saturating_sub(right_w);

    if left_w > 0 {
        frame.render_widget(
            Paragraph::new(Line::from(left_spans)).style(base),
            Rect::new(area.x, area.y, left_w, 1),
        );
    }

    if right_w > 0 {
        // Register exact clickable hit-regions for every footer shortcut chip!
        let start_x = area.x + area.width.saturating_sub(total_chip_cols);
        let mut cx = start_x;
        for (cw, act) in chip_widths {
            if cx >= area.x && cx + cw <= area.x + area.width {
                hit_map.register(Rect::new(cx, area.y, cw, 1), act);
            }
            cx = cx.saturating_add(cw);
        }

        frame.render_widget(
            Paragraph::new(Line::from(right_spans).right_aligned()).style(base),
            Rect::new(area.x + left_w, area.y, right_w, 1),
        );
    }
}
