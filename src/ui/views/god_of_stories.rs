//! Sprint dependency tree (`stories`). Each branch represents a task.
//! The trunk follows the critical path from the first stage to main.
//! The left index and right event log share a single collaboration snapshot.

use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::{
    action::{AppAction, UiHitMap},
    collab::{CollabNode, CollabSnapshot, CollabStageLayout, CollabView, NodeLifecycle},
    sim::{StoryBeatKind, TaskAlert},
    theme::ThemePalette,
    ui::loom::{
        StrokeInk, VectorCrtCanvas, eval_cubic_bezier, hash2, mix_rgb, put_str_styled,
        stage_rgb_themed, stage_vector_palette,
    },
    util::{display_width, truncate_to_width},
};

type Rgb = (u8, u8, u8);
type Curve = [(f32, f32); 4];

const ROMAN: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];
const TAU: f32 = std::f32::consts::TAU;
pub(crate) const MAX_TILED_TASKS: usize = 8;

/// The default task dependency view.
pub struct GodOfStoriesView;

impl CollabView for GodOfStoriesView {
    fn id(&self) -> &'static str {
        "stories"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &[
            "loki",
            "tree",
            "god-of-stories",
            "throne",
            "timeline-tree",
            "tva",
        ]
    }

    fn quick_toggle_key(&self) -> Option<char> {
        Some('y')
    }

    fn short_label(&self) -> &'static str {
        "task tree"
    }

    fn topology_tag(&self) -> &'static str {
        "Top Deck"
    }

    fn title(&self) -> &'static str {
        "Sprint dependency tree"
    }

    fn description(&self) -> &'static str {
        "Follow task dependencies from the first handoff to the merge into main"
    }

    fn stage_layout(&self, stage_rect: Rect, agent_count: usize) -> CollabStageLayout {
        let height = (u32::from(stage_rect.height) * 54 / 100).clamp(14, 30) as u16;
        // Budget for a title, a few lines of work and a footer per report.
        // With a large team the leaves and the focused task are enough.
        let columns = usize::from(stage_rect.width / 28);
        let rows = usize::from(stage_rect.height.saturating_sub(height) / 7);
        if agent_count > MAX_TILED_TASKS || (agent_count > 2 && agent_count > columns * rows) {
            CollabStageLayout::TaskTree
        } else if stage_rect.height >= 18 && stage_rect.width >= 60 {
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
        render_god_of_stories(frame, collab_rect, snapshot, theme);
    }
}

// ───────────────────────────────────────────────────────────────────────────────────────────────
// Palette
// ───────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
struct StoryInk {
    is_light: bool,
    alive: Rgb,
    alive_crest: Rgb,
    alive_dim: Rgb,
    alive_glow: Rgb,
    gold: Rgb,
    gold_crest: Rgb,
    gold_dim: Rgb,
    gold_glow: Rgb,
    ash: Rgb,
    ash_dim: Rgb,
    revive: Rgb,
    revive_crest: Rgb,
    revive_glow: Rgb,
    nexus: Rgb,
    nexus_crest: Rgb,
    nexus_glow: Rgb,
    deck_bg: Color,
    panel_bg: Color,
    badge_bg: Color,
    rule: Color,
    text: Color,
    dim: Color,
    faint: Color,
}

impl StoryInk {
    fn new(theme: &ThemePalette) -> Self {
        if theme.is_light {
            Self {
                is_light: true,
                alive: (14, 138, 84),
                alive_crest: (4, 84, 48),
                alive_dim: (96, 170, 132),
                alive_glow: (200, 236, 214),
                gold: (190, 104, 8),
                gold_crest: (128, 52, 2),
                gold_dim: (204, 158, 92),
                gold_glow: (246, 218, 160),
                ash: (150, 146, 138),
                ash_dim: (184, 179, 170),
                revive: (8, 134, 124),
                revive_crest: (2, 84, 78),
                revive_glow: (188, 236, 228),
                nexus: (200, 42, 30),
                nexus_crest: (130, 16, 8),
                nexus_glow: (248, 204, 194),
                deck_bg: Color::Rgb(238, 235, 226),
                panel_bg: Color::Rgb(244, 241, 233),
                badge_bg: Color::Rgb(228, 223, 210),
                rule: Color::Rgb(196, 170, 120),
                text: Color::Rgb(52, 48, 40),
                dim: Color::Rgb(120, 112, 98),
                faint: Color::Rgb(168, 160, 146),
            }
        } else {
            Self {
                is_light: false,
                alive: (66, 232, 142),
                alive_crest: (214, 255, 228),
                alive_dim: (30, 132, 86),
                alive_glow: (10, 64, 40),
                gold: (255, 186, 64),
                gold_crest: (255, 244, 206),
                gold_dim: (150, 104, 36),
                gold_glow: (110, 64, 8),
                ash: (96, 104, 112),
                ash_dim: (58, 64, 72),
                revive: (124, 255, 214),
                revive_crest: (236, 255, 248),
                revive_glow: (14, 96, 80),
                nexus: (255, 88, 72),
                nexus_crest: (255, 214, 196),
                nexus_glow: (120, 18, 12),
                deck_bg: Color::Rgb(6, 9, 15),
                panel_bg: Color::Rgb(9, 12, 19),
                badge_bg: Color::Rgb(14, 22, 24),
                rule: Color::Rgb(92, 74, 38),
                text: Color::Rgb(206, 212, 222),
                dim: Color::Rgb(120, 128, 142),
                faint: Color::Rgb(70, 78, 92),
            }
        }
    }

    #[inline]
    fn c(rgb: Rgb) -> Color {
        Color::Rgb(rgb.0, rgb.1, rgb.2)
    }

    fn stage(&self, node: &CollabNode<'_>) -> Rgb {
        stage_rgb_themed(node.stage, self.is_light)
    }
}

// ───────────────────────────────────────────────────────────────────────────────────────────────
// Tree geometry
// ───────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TierState {
    Sealed,
    Active,
    Awakening,
    Withering,
}

struct Tier {
    row: u16,
    y: f32,
    state: TierState,
    /// Key Gatekeeper reach (`0 .. 0.85`) or mean progress for the final chapter.
    key_reach: f32,
    mean_progress: f32,
    /// Mean incoming handoff transfer reach while `Awakening`.
    wake: f32,
    members: Vec<usize>,
    name: String,
    gates: String,
}

struct Leaf {
    node: usize,
    tier: usize,
    /// Index of this leaf within its chapter side (`0` = lowest / widest arm) and side total.
    k: usize,
    m: usize,
    side: i32,
    row: u16,
    col: u16,
    show_label: bool,
    label: Vec<(String, Style)>,
    label_w: u16,
}

struct TreeGeom {
    cols: u16,
    rows: u16,
    c0: u16,
    cx: f32,
    throne_y: f32,
    crown_y: f32,
    tiers: Vec<Tier>,
    leaves: Vec<Leaf>,
    /// Fill (`0..=1`) of trunk segments `[Throne→I, I→II, …, last→Crown]`.
    seg_fill: Vec<f32>,
}

fn stage_short(snap: &CollabSnapshot<'_>, node: &CollabNode<'_>) -> &'static str {
    let s = node.stage.studio_short_name(snap.mission.kind);
    s.split('/').next().unwrap_or(s)
}

fn build_tiers(snap: &CollabSnapshot<'_>, rows: u16) -> Vec<Tier> {
    let depth_n = snap.num_depths.max(1);
    let mut tiers: Vec<Tier> = (0..depth_n)
        .map(|_| Tier {
            row: 0,
            y: 0.0,
            state: TierState::Withering,
            key_reach: 0.0,
            mean_progress: 0.0,
            wake: 0.0,
            members: Vec::new(),
            name: String::new(),
            gates: String::new(),
        })
        .collect();

    for (i, n) in snap.nodes.iter().enumerate() {
        tiers[n.topological_depth.min(depth_n - 1)].members.push(i);
    }

    for tier in &mut tiers {
        tier.members.sort_by_key(|&i| {
            let n = &snap.nodes[i];
            (!n.is_wave_gatekeeper, n.gate_label, n.slot_id)
        });

        let (mut done, mut work, mut recv) = (0usize, 0usize, 0usize);
        let (mut prog_sum, mut wake_sum) = (0.0_f32, 0.0_f32);
        let mut key: Option<f32> = None;
        for &i in &tier.members {
            match snap.nodes[i].lifecycle {
                NodeLifecycle::Completed { .. } => {
                    done += 1;
                    prog_sum += 1.0;
                }
                NodeLifecycle::Working {
                    reach, is_key_gate, ..
                } => {
                    work += 1;
                    prog_sum += reach;
                    if is_key_gate || snap.nodes[i].is_wave_gatekeeper {
                        key = Some(key.map_or(reach, |k: f32| k.max(reach)));
                    }
                }
                NodeLifecycle::Receiving { transfer_reach, .. } => {
                    recv += 1;
                    wake_sum += transfer_reach;
                }
                NodeLifecycle::Blocked { .. } => {}
            }
        }
        let len = tier.members.len().max(1) as f32;
        tier.mean_progress = prog_sum / len;
        tier.key_reach = key.unwrap_or(tier.mean_progress);
        tier.wake = if recv > 0 {
            wake_sum / recv as f32
        } else {
            0.0
        };
        tier.state = if tier.members.is_empty() {
            TierState::Withering
        } else if done == tier.members.len() {
            TierState::Sealed
        } else if work > 0 || (done > 0 && recv == 0) {
            TierState::Active
        } else if recv > 0 {
            TierState::Awakening
        } else {
            TierState::Withering
        };

        let mut names: Vec<&str> = Vec::new();
        let mut gates: Vec<&str> = Vec::new();
        for &i in &tier.members {
            let n = &snap.nodes[i];
            let s = stage_short(snap, n);
            if !names.contains(&s) {
                names.push(s);
            }
            if !gates.contains(&n.gate_label) {
                gates.push(n.gate_label);
            }
        }
        tier.name = names.join("·");
        tier.gates = gates.join("+");
    }

    // Vertical placement: chapter I near the Throne (bottom), the last chapter near the Crown.
    let row_top: u16 = 3.min(rows / 4).max(2);
    let row_bot: u16 = rows.saturating_sub(5).max(row_top + 1);
    let span = f32::from(row_bot - row_top);
    for (t, tier) in tiers.iter_mut().enumerate() {
        let r = if depth_n <= 1 {
            f32::from(row_top + row_bot) * 0.5
        } else {
            f32::from(row_bot) - span * (t as f32) / ((depth_n - 1) as f32)
        };
        tier.row = r.round() as u16;
        tier.y = f32::from(tier.row) * 4.0 + 2.0;
    }
    tiers
}

/// The chapter currently holding the story's spotlight: an awakening chapter first (the most
/// dramatic beat), otherwise the causal frontier (highest chapter still being woven).
fn focus_tier(tiers: &[Tier]) -> Option<usize> {
    tiers
        .iter()
        .position(|t| t.state == TierState::Awakening)
        .or_else(|| tiers.iter().rposition(|t| t.state == TierState::Active))
}

fn compute_seg_fill(snap: &CollabSnapshot<'_>, tiers: &[Tier]) -> Vec<f32> {
    let d = tiers.len();
    let mut fill = vec![0.0_f32; d + 1];
    fill[0] = 1.0;
    for k in 1..=d {
        let src = &tiers[k - 1];
        fill[k] = if snap.converging_to_main {
            1.0
        } else if k < d {
            match tiers[k].state {
                TierState::Awakening => (tiers[k].wake / 0.55).clamp(0.0, 1.0),
                TierState::Active | TierState::Sealed => 1.0,
                TierState::Withering => match src.state {
                    TierState::Active => src.key_reach.clamp(0.0, 0.97),
                    TierState::Sealed => 1.0,
                    _ => 0.0,
                },
            }
        } else {
            match src.state {
                TierState::Sealed => 1.0,
                TierState::Active => src.mean_progress.clamp(0.0, 0.97),
                _ => 0.0,
            }
        };
    }
    fill
}

fn leaf_label(
    node: &CollabNode<'_>,
    ink: &StoryInk,
    theme: &ThemePalette,
    budget: usize,
    numbered: bool,
) -> Vec<(String, Style)> {
    let (name_c, suffix) = if let Some(alert) = node.alert {
        (
            crate::ui::alert_color(alert, theme),
            if numbered && matches!(alert, TaskAlert::Blocked(_)) && !node.is_focused {
                String::new()
            } else {
                format!(" {}", alert.label())
            },
        )
    } else {
        match node.lifecycle {
            NodeLifecycle::Completed { .. } => (StoryInk::c(ink.alive_dim), String::new()),
            NodeLifecycle::Working {
                reach, is_key_gate, ..
            } => {
                let pct = (reach / 0.85 * 96.0).clamp(1.0, 99.0) as u32;
                (
                    StoryInk::c(if is_key_gate {
                        ink.gold
                    } else {
                        ink.stage(node)
                    }),
                    format!(" {pct}%"),
                )
            }
            NodeLifecycle::Receiving { .. } => (StoryInk::c(ink.revive), " waking".to_owned()),
            NodeLifecycle::Blocked { .. } => (StoryInk::c(ink.ash), String::new()),
        }
    };
    let mut name_style = Style::default().fg(name_c);
    if node.is_focused
        || node.alert.is_some()
        || matches!(node.lifecycle, NodeLifecycle::Working { .. })
    {
        name_style = name_style.add_modifier(Modifier::BOLD);
    }
    if node.is_focused {
        if numbered {
            let accent = theme.adapt_accent(node.accent);
            name_style = name_style.bg(accent).fg(theme.pill_fg_on(accent));
        } else {
            name_style = name_style.add_modifier(Modifier::UNDERLINED);
        }
    }
    let mut parts = Vec::new();
    let mut left = budget;
    if numbered && budget >= 8 {
        let color = theme.adapt_accent(node.accent);
        let style = if node.is_focused {
            Style::default()
                .bg(color)
                .fg(theme.pill_fg_on(color))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.fg_muted)
        };
        parts.push((format!("{:02} ", node.slot_id), style));
        left -= 3;
    } else if budget
        > display_width(node.task.short) + display_width(&suffix) + display_width(node.glyph)
    {
        parts.push((
            format!("{} ", node.glyph),
            Style::default().fg(theme.adapt_accent(node.accent)),
        ));
        left -= display_width(node.glyph) + 1;
    }
    let suffix = if display_width(&suffix) + 4 <= left {
        suffix
    } else {
        String::new()
    };
    let name = truncate_to_width(node.task.short, left.saturating_sub(display_width(&suffix)));
    parts.push((name, name_style));
    parts.push((suffix, Style::default().fg(name_c)));
    parts
}

fn build_geometry(
    snap: &CollabSnapshot<'_>,
    cols: u16,
    rows: u16,
    ink: &StoryInk,
    theme: &ThemePalette,
    numbered: bool,
) -> TreeGeom {
    let tiers = build_tiers(snap, rows);
    let depth_n = tiers.len().max(1);
    let seg_fill = compute_seg_fill(snap, &tiers);
    let c0 = cols / 2;
    let cx = f32::from(c0) * 2.0 + 1.0;

    // 1. Side assignment + desired rows: every chapter's leaves fan *upward* from its knot.
    let mut per_side: [Vec<(i32, usize, usize, usize)>; 2] = [Vec::new(), Vec::new()];
    let mut side_totals: Vec<[usize; 2]> = vec![[0, 0]; tiers.len()];
    for (t, tier) in tiers.iter().enumerate() {
        for j in 0..tier.members.len() {
            side_totals[t][(j + t) % 2] += 1;
        }
    }
    for (t, tier) in tiers.iter().enumerate() {
        let mut k_side = [0usize; 2];
        for (j, &ni) in tier.members.iter().enumerate() {
            let side_ix = (j + t) % 2; // 0 => right, 1 => left
            let k = k_side[side_ix];
            k_side[side_ix] += 1;
            per_side[side_ix].push((i32::from(tier.row) - 1 - k as i32, t, k, ni));
        }
    }

    // 2. Labels first (width drives branch reach).
    let mut labels: Vec<Vec<(String, Style)>> = Vec::with_capacity(snap.nodes.len());
    let mut label_w_max = 0u16;
    for n in &snap.nodes {
        let budget = usize::from(c0.saturating_sub(9)).min(25);
        let l = leaf_label(n, ink, theme, budget, numbered);
        let w: usize = l.iter().map(|(s, _)| display_width(s)).sum();
        label_w_max = label_w_max.max(w as u16);
        labels.push(l);
    }
    let label_w_max = label_w_max.min(26);
    let reach_max = (i32::from(c0) - i32::from(label_w_max) - 4).clamp(6, 40);

    // 3. Collision-free row resolution per side.
    let min_row: i32 = 1;
    let max_row: i32 = i32::from(rows) - 2;
    let mut leaves = Vec::with_capacity(snap.nodes.len());
    for (side_ix, items) in per_side.iter_mut().enumerate() {
        items.sort_by_key(|&(desired, t, k, _)| (desired, t, k));
        let n = items.len();
        let mut rows_res: Vec<i32> = Vec::with_capacity(n);
        let mut prev = min_row - 1;
        for &(desired, ..) in items.iter() {
            let r = desired.max(prev + 1);
            rows_res.push(r);
            prev = r;
        }
        if let Some(last) = rows_res.last_mut()
            && *last > max_row
        {
            *last = max_row;
        }
        for i in (0..n.saturating_sub(1)).rev() {
            rows_res[i] = rows_res[i].min(rows_res[i + 1] - 1);
        }
        let side: i32 = if side_ix == 0 { 1 } else { -1 };
        let mut used_prev: Option<i32> = None;
        for (i, &(_, t, k, ni)) in items.iter().enumerate() {
            let r = rows_res[i].clamp(min_row, max_row);
            let show_label = used_prev != Some(r);
            used_prev = Some(r);
            // Round canopy silhouette: middle chapters spread widest; nested arcs per chapter.
            let canopy = (std::f32::consts::PI * (t as f32 + 1.0) / (depth_n as f32 + 1.0)).sin();
            let reach_tier = (reach_max as f32 * (0.70 + 0.30 * canopy)) as i32;
            let reach = (reach_tier - k as i32 * 4).max(6);
            let col = (i32::from(c0) + side * reach).clamp(1, i32::from(cols) - 2) as u16;
            let label = labels[ni].clone();
            let label_w: usize = label.iter().map(|(s, _)| display_width(s)).sum();
            leaves.push(Leaf {
                node: ni,
                tier: t,
                k,
                m: side_totals[t][side_ix],
                side,
                row: r as u16,
                col,
                show_label,
                label,
                label_w: label_w as u16,
            });
        }
    }

    TreeGeom {
        cols,
        rows,
        c0,
        cx,
        throne_y: f32::from(rows.saturating_sub(2)) * 4.0 + 1.0,
        crown_y: 9.0,
        tiers,
        leaves,
        seg_fill,
    }
}

fn branch_curve(g: &TreeGeom, leaf: &Leaf) -> [(f32, f32); 4] {
    // Branches fork out of the trunk just below their chapter knot, rise, then level out into
    // the agent's leaf like the arms of a cosmic candelabra.
    // Arms of one chapter nest without crossing: the lowest (widest) arm runs out level and
    // rises late, higher arms climb early near the trunk and then level out.
    let o = (g.cx, g.tiers[leaf.tier].y + 4.0);
    let l = (
        f32::from(leaf.col) * 2.0 + 1.0,
        f32::from(leaf.row) * 4.0 + 2.0,
    );
    let dx = l.0 - o.0;
    let rise = o.1 - l.1;
    let early = if leaf.m <= 1 {
        0.35
    } else {
        leaf.k as f32 / (leaf.m - 1) as f32
    };
    let p1 = (
        o.0 + dx * (0.42 - 0.36 * early),
        o.1 - rise * (0.10 + 0.80 * early),
    );
    let p2 = (o.0 + dx * (0.78 - 0.48 * early), l.1);
    [o, p1, p2, l]
}

// ───────────────────────────────────────────────────────────────────────────────────────────────
// Entry point
// ───────────────────────────────────────────────────────────────────────────────────────────────

pub fn render_god_of_stories(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
) {
    draw_tree(frame, area, snap, theme, None);
}

pub(crate) fn render_focused(
    frame: &mut Frame,
    area: Rect,
    ctx: &crate::ui::context::UiFrameContext<'_>,
    hits: &mut UiHitMap,
) {
    let theme = ctx.theme;
    let node = &ctx.snapshot.nodes[ctx.focused];
    let worker = &ctx.workers[ctx.focused];
    if area.width < 40 || area.height < 11 {
        crate::ui::pane::render_agent_pane(frame, area, worker, ctx.snapshot.mission, true, theme);
        hits.register(area, AppAction::ToggleZoom);
        return;
    }
    let tree = Rect::new(area.x, area.y, area.width, area.height - 1);
    draw_tree(frame, tree, ctx.snapshot, theme, Some(hits));
    let r = Rect::new(area.x, tree.bottom(), area.width, 1);
    let (label, ink) = crate::ui::pane::state(worker, theme);
    let base = Style::default().bg(theme.panel_bg).fg(theme.fg);
    let mut line = Line::from(vec![
        Span::styled(
            format!(" {:02}/{} ", node.slot_id, ctx.workers.len()),
            base.bg(ink)
                .fg(theme.pill_fg_on(ink))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {}  ", node.handle),
            base.fg(theme.fg_bright).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("{label}  "), base.fg(ink)),
    ]);
    let hint = if ctx.stealth {
        ""
    } else if r.width >= 78 {
        "  ↑↓ agent   Enter report "
    } else {
        " Enter "
    };
    let w = usize::from(r.width).saturating_sub(display_width(hint));
    let task = node.task.fitting(w.saturating_sub(line.width()));
    line.push_span(Span::styled(task, base));
    if display_width(node.short_file) + line.width() + 5 <= w {
        line.push_span(Span::styled(
            format!("  ·  {}", node.short_file),
            base.fg(theme.fg_muted),
        ));
    }
    frame.render_widget(Block::default().style(base), r);
    frame.render_widget(crate::agents::chrome::fit(line, w), r);
    frame.render_widget(
        Line::styled(hint, base.fg(theme.accent_primary)).right_aligned(),
        r,
    );
    hits.register(r, AppAction::ToggleZoom);
}

fn draw_tree(
    frame: &mut Frame,
    area: Rect,
    snap: &CollabSnapshot<'_>,
    theme: &ThemePalette,
    hits: Option<&mut UiHitMap>,
) {
    if area.width < 40 || area.height < 10 {
        return;
    }
    let ink = StoryInk::new(theme);
    let flare = snap.pulse_flare;

    let border_rgb = if snap.converging_to_main || flare > 0.55 {
        mix_rgb(ink.gold_dim, ink.alive, flare.max(0.6))
    } else {
        ink.gold_dim
    };
    let tiers_preview = build_tiers(snap, 20);
    let active_ch = focus_tier(&tiers_preview).unwrap_or(tiers_preview.len().saturating_sub(1));
    let roman = |i: usize| ROMAN.get(i).copied().unwrap_or("∞");

    let title_left = Line::from(vec![
        Span::styled(
            " ⟡ DEPENDENCY TREE ",
            Style::default()
                .fg(StoryInk::c(ink.gold))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "· task handoffs ",
            Style::default().fg(StoryInk::c(ink.alive_dim)),
        ),
    ]);
    let chapter_txt = if snap.converging_to_main {
        "MERGING → MAIN".to_string()
    } else {
        format!(
            "STAGE {} of {}",
            roman(active_ch),
            roman(tiers_preview.len().saturating_sub(1))
        )
    };
    let title_right = Line::from(vec![
        Span::styled(
            format!(" SPRINT {} ", snap.sprint_number),
            Style::default().fg(ink.dim),
        ),
        Span::styled("· ", Style::default().fg(ink.faint)),
        Span::styled(
            chapter_txt,
            Style::default()
                .fg(StoryInk::c(ink.gold))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(" · ◷ {} ", snap.clock_hms),
            Style::default().fg(ink.dim),
        ),
    ])
    .right_aligned();

    let legend = Line::from(vec![
        Span::styled(" ━ ", Style::default().fg(StoryInk::c(ink.alive))),
        Span::styled("done  ", Style::default().fg(ink.dim)),
        Span::styled("★ ", Style::default().fg(StoryInk::c(ink.gold))),
        Span::styled("critical  ", Style::default().fg(ink.dim)),
        Span::styled("● ", Style::default().fg(ink.text)),
        Span::styled("active  ", Style::default().fg(ink.dim)),
        Span::styled("↯ ", Style::default().fg(StoryInk::c(ink.revive))),
        Span::styled("handoff  ", Style::default().fg(ink.dim)),
        Span::styled("┄ ", Style::default().fg(StoryInk::c(ink.ash))),
        Span::styled("waiting  ", Style::default().fg(ink.dim)),
        Span::styled("⚠ ", Style::default().fg(StoryInk::c(ink.nexus))),
        Span::styled("check failed ", Style::default().fg(ink.dim)),
    ]);
    let coherence = 98.6 + (snap.anim_time * 0.37).sin().abs() * 1.3;
    let legend_right = Line::from(vec![
        Span::styled(
            format!(" coherence {coherence:.1}% "),
            Style::default().fg(StoryInk::c(ink.alive_dim)),
        ),
        Span::styled("· ", Style::default().fg(ink.faint)),
        Span::styled(
            format!("next merge #{} ", snap.next_weave_id),
            Style::default().fg(StoryInk::c(ink.gold)),
        ),
    ])
    .right_aligned();

    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(StoryInk::c(border_rgb)))
        .style(Style::default().bg(ink.deck_bg).fg(ink.text))
        .title_top(title_left);
    if area.width >= 84 {
        block = block.title_top(title_right);
    }
    if area.height >= 12 {
        block = block.title_bottom(legend);
        if area.width >= 132 {
            block = block.title_bottom(legend_right);
        }
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.width < 30 || inner.height < 8 {
        return;
    }

    // Column split: [Book of Time] │ [Tree canvas] │ [The Story So Far]
    let show_story = inner.width >= 124;
    let show_book = inner.width >= 84;
    let book_w: u16 = if show_book { 24 } else { 0 };
    let story_w: u16 = if !show_story {
        0
    } else if inner.width >= 168 {
        46
    } else {
        40
    };
    let canvas_w = inner.width - book_w - story_w;
    let book_rect = Rect::new(inner.x, inner.y, book_w, inner.height);
    let canvas_rect = Rect::new(inner.x + book_w, inner.y, canvas_w, inner.height);
    let story_rect = Rect::new(inner.x + book_w + canvas_w, inner.y, story_w, inner.height);

    let geom = build_geometry(
        snap,
        canvas_rect.width,
        canvas_rect.height,
        &ink,
        theme,
        hits.is_some(),
    );
    paint_tree(frame.buffer_mut(), canvas_rect, snap, &geom, &ink, theme);
    if let Some(hits) = hits {
        for leaf in &geom.leaves {
            if !leaf.show_label {
                continue;
            }
            let start = if leaf.side < 0 {
                leaf.col.saturating_sub(leaf.label_w + 1)
            } else {
                leaf.col
            };
            let r = Rect::new(
                canvas_rect.x + start,
                canvas_rect.y + leaf.row,
                leaf.label_w + 2,
                1,
            );
            hits.register(r.intersection(canvas_rect), AppAction::FocusPane(leaf.node));
        }
    }

    if show_book {
        render_book_of_time(frame, book_rect, snap, &geom, &ink, theme);
    }
    if show_story {
        render_story_so_far(frame, story_rect, snap, &geom, &ink, theme);
    }
}

// ───────────────────────────────────────────────────────────────────────────────────────────────
// Canvas painting
// ───────────────────────────────────────────────────────────────────────────────────────────────

fn paint_tree(
    buf: &mut Buffer,
    rect: Rect,
    snap: &CollabSnapshot<'_>,
    g: &TreeGeom,
    ink: &StoryInk,
    theme: &ThemePalette,
) {
    let t = snap.anim_time;
    let flare = snap.pulse_flare;
    let mut cv = VectorCrtCanvas::new_void(usize::from(g.cols), usize::from(g.rows), theme, t);

    // Aurora behind the trunk.
    let mid_row = (g.throne_y + g.crown_y) * 0.125;
    cv.add_glass_glow(
        f32::from(g.c0) + 0.5,
        mid_row,
        (f32::from(g.cols) * 0.16).max(6.0),
        ink.alive_glow,
        0.16 + flare * 0.10,
    );

    paint_ghost_threads(&mut cv, g, ink, t);
    paint_throne(&mut cv, g, ink, t, flare);
    let lit_tip = paint_trunk(&mut cv, g, ink, t);
    for leaf in &g.leaves {
        paint_branch(
            &mut cv,
            g,
            leaf,
            &snap.nodes[leaf.node],
            ink,
            t,
            snap.converging_to_main,
        );
    }
    paint_crown(&mut cv, g, ink, t, flare, snap.converging_to_main);
    paint_shockwave(&mut cv, g, ink, flare, snap.converging_to_main);
    let _ = lit_tip;

    cv.flush_to_buffer(rect, buf);
    overlay_text(buf, rect, snap, g, ink);
}

/// Background strokes are decorative and carry no task state.
fn paint_ghost_threads(cv: &mut VectorCrtCanvas, g: &TreeGeom, ink: &StoryInk, t: f32) {
    let ghost = if ink.is_light {
        (220, 213, 198)
    } else {
        (14, 34, 32)
    };
    let ghost_hi = if ink.is_light {
        (190, 210, 194)
    } else {
        (30, 84, 64)
    };
    let w = f32::from(g.cols) * 2.0;
    let h = f32::from(g.rows) * 4.0;
    let n = 14u32;
    for j in 0..n {
        let side = if j % 2 == 0 { 1.0 } else { -1.0 };
        let k = (j / 2) as f32 / (n / 2) as f32; // 0..1
        let sway = (t * 0.25 + j as f32 * 1.7).sin() * 3.0;
        let o = (g.cx + side * 2.0, g.throne_y - 2.0);
        let end = (
            g.cx + side * (w * 0.5 - 1.0),
            (h * (0.06 + 0.70 * k) + sway).clamp(2.0, h - 6.0),
        );
        let p1 = (
            g.cx + side * (6.0 + 10.0 * k),
            g.throne_y - h * (0.30 + 0.25 * (1.0 - k)),
        );
        let p2 = (g.cx + side * w * (0.18 + 0.10 * k), end.1 + sway);
        let pulse_at = (t * 0.18 + j as f32 * 0.37).fract();
        cv.stroke_bezier(o, p1, p2, end, 0.0, 1.0, |s| {
            if s.idx % 3 != 0 {
                return None;
            }
            let near = (s.t - pulse_at).abs() < 0.035;
            Some(StrokeInk::new(if near { ghost_hi } else { ghost }, 0.5, 0))
        });
    }
}

fn paint_throne(cv: &mut VectorCrtCanvas, g: &TreeGeom, ink: &StoryInk, t: f32, flare: f32) {
    let base_y = g.throne_y + 2.0;
    let cx = g.cx;
    cv.add_glass_glow(
        cx * 0.5,
        base_y * 0.25 - 0.4,
        4.5,
        ink.gold_glow,
        0.30 + flare * 0.35,
    );
    // Dais
    let mut x = cx - 18.0;
    while x <= cx + 18.0 {
        let d = ((x - cx) / 18.0).abs();
        let rgb = mix_rgb(ink.gold, ink.gold_dim, d);
        cv.plot_subpixel(x.round() as i32, (base_y + 1.0) as i32, rgb, 1.0, 3);
        x += 1.0;
    }
    // Inner solid arch + outer rotating dashed halo
    for (radius, dashed) in [(6.5_f32, false), (10.5, true), (14.0, true)] {
        let samples = (radius * 7.0) as usize;
        for i in 0..=samples {
            let th = std::f32::consts::PI * (i as f32) / (samples as f32);
            if dashed {
                let seg = ((th * 9.0 + t * if radius > 12.0 { -1.3 } else { 1.7 }) / 1.0) as i32;
                if seg.rem_euclid(2) == 0 {
                    continue;
                }
            }
            let sx = cx + radius * th.cos();
            let sy = base_y - radius * th.sin() / 1.02;
            let rgb = if dashed {
                mix_rgb(ink.gold_dim, ink.gold, 0.4 + 0.6 * flare)
            } else {
                ink.gold
            };
            cv.plot_subpixel(sx.round() as i32, sy.round() as i32, rgb, 1.0, 3);
        }
    }
}

/// Paints the braided trunk; returns the subpixel `y` of the living growth tip.
fn paint_trunk(cv: &mut VectorCrtCanvas, g: &TreeGeom, ink: &StoryInk, t: f32) -> f32 {
    let mut ys = Vec::with_capacity(g.tiers.len() + 2);
    ys.push(g.throne_y - 4.0);
    ys.extend(g.tiers.iter().map(|tier| tier.y));
    ys.push(g.crown_y + 2.0);

    let mut lit_tip = ys[ys.len() - 1];
    let mut partial_from: Option<f32> = None;
    for (k, &f) in g.seg_fill.iter().enumerate() {
        if k + 1 >= ys.len() {
            break;
        }
        let (ya, yb) = (ys[k], ys[k + 1]);
        if f < 0.999 {
            lit_tip = ya + (yb - ya) * f.clamp(0.0, 1.0);
            partial_from = Some(ya);
            break;
        }
    }

    let y_bot = ys[0];
    let y_top = ys[ys.len() - 1];
    let mut y = y_bot;
    let mut i = 0usize;
    while y >= y_top {
        let alive = y >= lit_tip;
        let gold_zone = partial_from.is_some_and(|pf| alive && y <= pf);
        for k in 0..3 {
            let ph = y * 0.21 + t * 1.6 + (k as f32) * (TAU / 3.0);
            let amp = if alive { 3.0 } else { 1.4 };
            let x = g.cx + amp * ph.sin();
            let depth = ph.cos(); // >0 => strand in front of the braid
            if alive {
                let sap = ((y_bot - y) * 0.33 - t * 9.0 + k as f32).sin();
                let (base, crest) = if gold_zone {
                    (ink.gold, ink.gold_crest)
                } else {
                    (ink.alive, ink.alive_crest)
                };
                let shade = mix_rgb(ink.alive_dim, base, 0.55 + 0.45 * depth.max(0.0));
                let rgb = if sap > 0.93 { crest } else { shade };
                cv.plot_subpixel(x.round() as i32, y.round() as i32, rgb, 1.0, 3);
            } else if i.is_multiple_of(3) {
                let h = hash2(i as u32, k as u32 + 7);
                let rgb = if h & 3 == 0 { ink.ash } else { ink.ash_dim };
                cv.plot_subpixel(x.round() as i32, y.round() as i32, rgb, 0.8, 1);
            }
        }
        if alive && i.is_multiple_of(2) {
            // luminous heartwood core between the braided strands
            let core = if gold_zone { ink.gold } else { ink.alive_dim };
            cv.plot_subpixel(g.cx.round() as i32, y.round() as i32, core, 0.5, 2);
        }
        if alive && i.is_multiple_of(10) {
            cv.add_glass_glow(
                g.cx * 0.5,
                y * 0.25,
                2.2,
                if gold_zone {
                    ink.gold_glow
                } else {
                    ink.alive_glow
                },
                0.13,
            );
        }
        y -= 0.5;
        i += 1;
    }

    if partial_from.is_some() {
        let pulse = 0.5 + 0.5 * (t * 6.0).sin();
        cv.add_glass_glow(
            g.cx * 0.5,
            lit_tip * 0.25,
            2.6,
            ink.gold_glow,
            0.35 + 0.2 * pulse,
        );
        for dx in -1..=1 {
            cv.plot_subpixel(
                g.cx as i32 + dx,
                lit_tip.round() as i32,
                ink.gold_crest,
                2.4,
                5,
            );
        }
    }
    lit_tip
}

/// Luminous energy beam along `[from, to]` of a branch curve: 2-subpixel thick core, travelling
/// crest bands (`dir > 0` flows outward from the trunk, `dir < 0` flows home), bloom halo and an
/// optional white-hot needle tip.
#[allow(clippy::too_many_arguments)]
fn paint_beam(
    cv: &mut VectorCrtCanvas,
    curve: [(f32, f32); 4],
    from: f32,
    to: f32,
    base: Rgb,
    crest: Rgb,
    glow: Rgb,
    glow_strength: f32,
    t: f32,
    dir: f32,
    tip: bool,
    prio: u8,
) {
    let [p0, p1, p2, p3] = curve;
    if to <= from {
        return;
    }
    for thick in [0.0_f32, 1.0] {
        cv.stroke_bezier(p0, p1, p2, p3, from, to, |s| {
            let u = if dir >= 0.0 { s.arc } else { s.total - s.arc };
            let band = (u * 0.26 - t * 8.0).sin();
            let neck = if tip {
                ((s.t - (to - 0.10)) / 0.10).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut rgb = if band > 0.86 {
                crest
            } else {
                mix_rgb(base, crest, 0.12 + 0.18 * (band * 0.5 + 0.5))
            };
            rgb = mix_rgb(rgb, crest, neck);
            if thick > 0.0 {
                rgb = mix_rgb(base, (0, 0, 0), 0.25);
            }
            Some(StrokeInk::new(rgb, if thick > 0.0 { 0.6 } else { 1.3 }, prio).offset(0.0, thick))
        });
    }
    // Bloom halo along the lit section.
    let mut tt = from;
    while tt <= to {
        let (x, y) = eval_cubic_bezier(p0, p1, p2, p3, tt);
        cv.add_glass_glow(x * 0.5, y * 0.25, 1.5, glow, glow_strength);
        tt += 0.09;
    }
    if tip {
        let (x, y) = eval_cubic_bezier(p0, p1, p2, p3, to);
        cv.add_glass_glow(x * 0.5, y * 0.25, 2.2, glow, glow_strength * 2.8);
        let hot = mix_rgb(crest, (255, 255, 255), 0.6);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0)] {
            cv.plot_subpixel(
                x.round() as i32 + dx,
                y.round() as i32 + dy,
                hot,
                2.6,
                prio + 1,
            );
        }
    }
}

fn paint_runway(cv: &mut VectorCrtCanvas, curve: [(f32, f32); 4], from: f32, rgb: Rgb) {
    let [p0, p1, p2, p3] = curve;
    let mut next = 0.0_f32;
    cv.stroke_bezier(p0, p1, p2, p3, from, 1.0, |s| {
        if s.arc < next {
            return None;
        }
        next = s.arc + 3.4;
        Some(StrokeInk::new(rgb, 0.8, 1))
    });
}

fn paint_branch(
    cv: &mut VectorCrtCanvas,
    g: &TreeGeom,
    leaf: &Leaf,
    node: &CollabNode<'_>,
    ink: &StoryInk,
    t: f32,
    converging: bool,
) {
    let mut curve = branch_curve(g, leaf);
    let seed = node.slot_id as u32;
    if matches!(node.lifecycle, NodeLifecycle::Blocked { .. }) {
        // A withering timeline sags under its own weight until its chapter revives it.
        curve[1].1 += 3.0;
        curve[2].1 += 5.0 + (t * 0.8 + seed as f32).sin() * 0.8;
    }
    let [p0, p1, p2, p3] = curve;
    let lx = p3.0 * 0.5;
    let ly = p3.1 * 0.25;

    match node.lifecycle {
        NodeLifecycle::Completed { .. } => {
            let pulse = node.pulse;
            let mut base = mix_rgb(ink.alive_dim, ink.alive, 0.70 + 0.30 * pulse);
            let mut crest = ink.alive_crest;
            if converging {
                // Golden hour: every sealed thread is being woven into the Sacred Mainline.
                base = mix_rgb(base, ink.gold, 0.6);
                crest = ink.gold_crest;
            }
            paint_beam(
                cv,
                curve,
                0.0,
                1.0,
                base,
                crest,
                ink.alive_glow,
                0.07 + 0.10 * pulse,
                t + seed as f32 * 0.3,
                -1.0,
                false,
                2,
            );
            cv.add_glass_glow(lx, ly, 1.8, ink.alive_glow, 0.20 + pulse * 0.45);
        }
        NodeLifecycle::Working {
            reach, is_key_gate, ..
        } => {
            let (base, crest, glow) = if is_key_gate {
                (ink.gold, ink.gold_crest, ink.gold_glow)
            } else {
                let pal = stage_vector_palette(node.stage, ink.is_light);
                (pal.band1, pal.crest, pal.glass_glow)
            };
            let reach = (reach / 0.85).clamp(0.05, 0.97);
            paint_runway(cv, curve, reach, mix_rgb(base, ink.ash_dim, 0.55));
            paint_beam(
                cv,
                curve,
                0.0,
                reach,
                base,
                crest,
                glow,
                if is_key_gate { 0.11 } else { 0.07 },
                t,
                1.0,
                true,
                3,
            );
            if is_key_gate {
                let breathe = 0.5 + 0.5 * (t * 3.2).sin();
                cv.add_glass_glow(lx, ly, 2.6, ink.gold_glow, 0.20 + 0.18 * breathe);
            } else {
                cv.add_glass_glow(lx, ly, 1.4, glow, 0.14);
            }
        }
        NodeLifecycle::Receiving { transfer_reach, .. } => {
            let local = ((transfer_reach - 0.55) / 0.45).clamp(0.0, 1.0);
            paint_withered(cv, curve, local, ink, t, seed);
            paint_beam(
                cv,
                curve,
                0.0,
                local.max(0.02),
                ink.revive,
                ink.revive_crest,
                ink.revive_glow,
                0.16,
                t,
                1.0,
                true,
                4,
            );
        }
        NodeLifecycle::Blocked { .. } => {
            paint_withered(cv, curve, 0.0, ink, t, seed);
        }
    }

    if node.nexus_heat > 0.02 {
        let heat = node.nexus_heat;
        let flick = ((t * 24.0).sin() * 0.5 + 0.5) * heat;
        cv.stroke_bezier(p0, p1, p2, p3, 0.0, 1.0, |s| {
            if (s.arc * 0.45 - t * 22.0).sin() < 0.15 {
                return None;
            }
            let h = hash2(s.idx as u32, (t * 30.0) as u32 ^ seed);
            let jit = ((h & 7) as f32 - 3.5) * 0.35 * heat;
            let rgb = if h & 0x30 == 0 {
                ink.nexus_crest
            } else {
                ink.nexus
            };
            Some(StrokeInk::new(rgb, 1.6, 5).offset(0.0, jit))
        });
        for k in 0..8u32 {
            let h = hash2(k, (t * 14.0) as u32 ^ (seed << 3));
            let ang = (h & 0xFF) as f32 / 255.0 * TAU;
            let rad = 2.0 + ((h >> 8) & 7) as f32 * 0.7 * heat;
            cv.plot_subpixel(
                (p3.0 + rad * ang.cos()).round() as i32,
                (p3.1 + rad * ang.sin()).round() as i32,
                if k % 3 == 0 {
                    ink.nexus_crest
                } else {
                    ink.nexus
                },
                1.8,
                5,
            );
        }
        cv.add_glass_glow(lx, ly, 2.6, ink.nexus_glow, 0.25 + 0.35 * flick);
    }

    if node.is_focused {
        cv.add_glass_glow(lx, ly, 3.0, ink.gold_glow, 0.12);
    }
}

fn paint_withered(
    cv: &mut VectorCrtCanvas,
    curve: Curve,
    from_t: f32,
    ink: &StoryInk,
    t: f32,
    seed: u32,
) {
    let [p0, p1, p2, p3] = curve;
    let flicker = (t * 1.3 + seed as f32).sin() * 0.5 + 0.5;
    cv.stroke_bezier(p0, p1, p2, p3, from_t, 1.0, |s| {
        if s.idx % 2 != 0 {
            return None;
        }
        let h = hash2(s.idx as u32, seed.wrapping_mul(31));
        // Withering: the thread is fraying — sporadic gaps & sub-pixel jitter.
        if h.is_multiple_of(7) {
            return None;
        }
        let jit = ((h >> 4) & 3) as f32 * 0.4 * flicker - 0.6 * flicker;
        let rgb = if (h >> 7) & 3 == 0 {
            ink.ash_dim
        } else {
            ink.ash
        };
        Some(StrokeInk::new(rgb, 0.8, 1).offset(0.0, jit))
    });
    // Ash motes drifting upward off the dying thread.
    for k in 0..4u32 {
        let tk = ((k as f32) * 0.27 + (seed as f32) * 0.13).fract();
        if tk < from_t {
            continue;
        }
        let (bx, by) = eval_cubic_bezier(p0, p1, p2, p3, tk);
        let life = (t * 0.22 + k as f32 * 0.31 + seed as f32 * 0.07).fract();
        let rise = life * 9.0;
        let sway = (t * 1.7 + k as f32).sin() * 1.2;
        let rgb = mix_rgb(ink.ash, ink.ash_dim, life);
        cv.plot_subpixel(
            (bx + sway).round() as i32,
            (by - rise).round() as i32,
            rgb,
            0.7,
            1,
        );
    }
}

fn paint_crown(
    cv: &mut VectorCrtCanvas,
    g: &TreeGeom,
    ink: &StoryInk,
    t: f32,
    flare: f32,
    converging: bool,
) {
    let lit = converging || g.seg_fill.last().copied().unwrap_or(0.0) >= 0.999;
    let (cx, cy) = (g.cx, g.crown_y);
    let rays = 18usize;
    let len = if lit {
        6.0 + 9.0 * flare.max(0.35)
    } else {
        3.2
    };
    for k in 0..rays {
        let ang = (k as f32 / rays as f32) * TAU + t * 0.35;
        // the trunk arrives from below: leave a gap straight down, bloom everywhere else
        if ang.sin() > 0.80 {
            continue;
        }
        let ray_len = len * if k % 2 == 0 { 1.0 } else { 0.62 };
        let mut r = 2.2;
        while r <= ray_len {
            let fade = 1.0 - (r / ray_len.max(0.1));
            let rgb = if lit {
                mix_rgb(ink.gold_dim, ink.gold_crest, fade)
            } else {
                mix_rgb(ink.ash_dim, ink.gold_dim, fade * 0.6)
            };
            cv.plot_subpixel(
                (cx + r * ang.cos()).round() as i32,
                (cy + r * ang.sin() / 1.02).round() as i32,
                rgb,
                1.0,
                2,
            );
            r += 0.8;
        }
    }
    cv.add_glass_glow(
        cx * 0.5,
        cy * 0.25,
        if lit { 5.0 } else { 2.2 },
        ink.gold_glow,
        if lit { 0.30 + flare * 0.35 } else { 0.10 },
    );
}

fn paint_shockwave(
    cv: &mut VectorCrtCanvas,
    g: &TreeGeom,
    ink: &StoryInk,
    flare: f32,
    converging: bool,
) {
    if flare < 0.05 {
        return;
    }
    // Emanates from the most recently sealed chapter knot (or the Crown while weaving into main).
    let origin_y = if converging {
        g.crown_y
    } else {
        g.tiers
            .iter()
            .rev()
            .find(|tr| tr.state == TierState::Sealed)
            .map_or(g.throne_y, |tr| tr.y)
    };
    let radius = 4.0 + (1.0 - flare) * 34.0;
    let rgb = if converging { ink.gold } else { ink.alive };
    let rgb = mix_rgb(ink.alive_dim, rgb, flare);
    let samples = (radius * 5.0) as usize;
    for i in 0..samples {
        if i % 2 == 1 {
            continue;
        }
        let th = (i as f32 / samples as f32) * TAU;
        cv.plot_subpixel(
            (g.cx + radius * 1.6 * th.cos()).round() as i32,
            (origin_y + radius * 0.55 * th.sin()).round() as i32,
            rgb,
            0.9,
            1,
        );
    }
}

fn overlay_text(
    buf: &mut Buffer,
    rect: Rect,
    snap: &CollabSnapshot<'_>,
    g: &TreeGeom,
    ink: &StoryInk,
) {
    let bx = rect.x;
    let by = rect.y;

    // Chapter knots on the trunk.
    for (ti, tier) in g.tiers.iter().enumerate() {
        let roman = ROMAN.get(ti).copied().unwrap_or("∞");
        let txt = format!(" {roman} ");
        let w = display_width(&txt) as u16;
        let x = bx + g.c0.saturating_sub(w / 2);
        let style = match tier.state {
            TierState::Sealed => Style::default()
                .fg(StoryInk::c(ink.alive))
                .bg(ink.badge_bg)
                .add_modifier(Modifier::BOLD),
            TierState::Active => Style::default()
                .fg(if ink.is_light {
                    Color::Rgb(255, 250, 236)
                } else {
                    Color::Rgb(26, 16, 2)
                })
                .bg(StoryInk::c(ink.gold))
                .add_modifier(Modifier::BOLD),
            TierState::Awakening => Style::default()
                .fg(StoryInk::c(ink.revive))
                .bg(ink.badge_bg)
                .add_modifier(Modifier::BOLD),
            TierState::Withering => Style::default().fg(StoryInk::c(ink.ash)).bg(ink.badge_bg),
        };
        put_str_styled(buf, x, by + tier.row, rect, &txt, style);
    }

    // Leaves: node glyph + label.
    for leaf in &g.leaves {
        let node = &snap.nodes[leaf.node];
        let nexus = node.nexus_heat > 0.02;
        let (glyph, rgb) = if nexus || matches!(node.alert, Some(TaskAlert::Failed(_))) {
            ("✖", ink.nexus)
        } else if matches!(node.alert, Some(TaskAlert::Blocked(_))) {
            ("!", ink.gold)
        } else if matches!(node.alert, Some(TaskAlert::Retrying(_))) {
            ("↻", ink.revive)
        } else {
            match node.lifecycle {
                NodeLifecycle::Completed { .. } => ("●", ink.alive),
                NodeLifecycle::Working { is_key_gate, .. } => {
                    if is_key_gate {
                        ("★", ink.gold)
                    } else {
                        ("◉", ink.stage(node))
                    }
                }
                NodeLifecycle::Receiving { .. } => ("◎", ink.revive),
                NodeLifecycle::Blocked { .. } => ("○", ink.ash),
            }
        };
        put_str_styled(
            buf,
            bx + leaf.col,
            by + leaf.row,
            rect,
            glyph,
            Style::default()
                .fg(StoryInk::c(rgb))
                .add_modifier(Modifier::BOLD),
        );
        if !leaf.show_label {
            continue;
        }
        let start = if leaf.side > 0 {
            i32::from(leaf.col) + 2
        } else {
            i32::from(leaf.col) - 1 - i32::from(leaf.label_w)
        };
        let mut x = (start.max(0) as u16).min(g.cols.saturating_sub(1));
        for (s, st) in &leaf.label {
            put_str_styled(buf, bx + x, by + leaf.row, rect, s, *st);
            x = x.saturating_add(display_width(s) as u16);
        }
    }

    // Crown label (row 0) — the milestone the story converges into.
    let ms = &snap.mission.milestones;
    let crown_lit = snap.converging_to_main || g.seg_fill.last().copied().unwrap_or(0.0) >= 0.999;
    if !ms.is_empty() {
        let done = ((snap.commits_landed as usize) / 3) % (ms.len() + 1);
        let target = &ms[done.min(ms.len() - 1)];
        let budget = usize::from(g.cols).saturating_sub(10).min(56);
        let label = format!(
            " ✦ MAIN · {} ✦ ",
            truncate_to_width(target, budget.saturating_sub(14))
        );
        let w = display_width(&label) as u16;
        let x = bx + g.c0.saturating_sub(w / 2);
        let st = if crown_lit {
            Style::default()
                .fg(if ink.is_light {
                    Color::Rgb(255, 250, 236)
                } else {
                    Color::Rgb(26, 16, 2)
                })
                .bg(StoryInk::c(ink.gold))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(StoryInk::c(ink.gold))
                .add_modifier(Modifier::BOLD)
        };
        put_str_styled(buf, x, by, rect, &label, st);
    }

    // Throne label (bottom row).
    let throne = if g.cols >= 60 {
        " ◆ START · orchestrator ◆ "
    } else {
        " ◆ START ◆ "
    };
    let w = display_width(throne) as u16;
    put_str_styled(
        buf,
        bx + g.c0.saturating_sub(w / 2),
        by + g.rows.saturating_sub(1),
        rect,
        throne,
        Style::default()
            .fg(StoryInk::c(ink.gold))
            .bg(ink.badge_bg)
            .add_modifier(Modifier::BOLD),
    );
}

// ───────────────────────────────────────────────────────────────────────────────────────────────
// Side pages
// ───────────────────────────────────────────────────────────────────────────────────────────────

fn bar(frac: f32, width: usize) -> (String, String) {
    let filled = ((frac.clamp(0.0, 1.0) * width as f32).round() as usize).min(width);
    ("▰".repeat(filled), "▱".repeat(width - filled))
}

fn render_book_of_time(
    frame: &mut Frame,
    rect: Rect,
    snap: &CollabSnapshot<'_>,
    g: &TreeGeom,
    ink: &StoryInk,
    theme: &ThemePalette,
) {
    let block = Block::default()
        .borders(Borders::RIGHT)
        .border_type(BorderType::Plain)
        .border_style(Style::default().fg(ink.rule))
        .style(Style::default().bg(ink.panel_bg).fg(ink.text));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    if inner.width < 10 || inner.height < 4 {
        return;
    }
    let w = usize::from(inner.width);
    let buf = frame.buffer_mut();

    put_str_styled(
        buf,
        inner.x,
        inner.y,
        inner,
        " ◈ STAGE INDEX",
        Style::default()
            .fg(StoryInk::c(ink.gold))
            .add_modifier(Modifier::BOLD),
    );
    put_str_styled(
        buf,
        inner.x,
        inner.y + 1,
        inner,
        &format!(" {}", "─".repeat(w.saturating_sub(2))),
        Style::default().fg(ink.faint),
    );

    let tier_rows: Vec<u16> = g.tiers.iter().map(|t| t.row).collect();
    for (ti, tier) in g.tiers.iter().enumerate() {
        let row = tier.row;
        if row < 2 || row >= inner.height {
            continue;
        }
        let roman = ROMAN.get(ti).copied().unwrap_or("∞");
        let (glyph, gc, right) = match tier.state {
            TierState::Sealed => ("✓", StoryInk::c(ink.alive), "done".to_string()),
            TierState::Active => {
                let p = if ti + 1 == g.tiers.len() {
                    tier.mean_progress
                } else {
                    tier.key_reach / 0.85
                };
                (
                    "★",
                    StoryInk::c(ink.gold),
                    format!("{:>2}%", (p * 96.0).clamp(1.0, 99.0) as u32),
                )
            }
            TierState::Awakening => ("↯", StoryInk::c(ink.revive), "handoff".to_string()),
            TierState::Withering => ("◷", StoryInk::c(ink.ash), "queued".to_string()),
        };
        let (glyph, gc, right) = if let Some(alert) = tier
            .members
            .iter()
            .filter_map(|&i| snap.nodes[i].alert)
            .next()
        {
            match alert {
                TaskAlert::Failed(_) => ("✖", StoryInk::c(ink.nexus), "FAILED".to_string()),
                TaskAlert::Retrying(_) => ("↻", StoryInk::c(ink.revive), "RETRY".to_string()),
                TaskAlert::Blocked(_) => ("!", StoryInk::c(ink.gold), "BLOCKED".to_string()),
            }
        } else {
            (glyph, gc, right)
        };
        let name_budget = w.saturating_sub(6 + display_width(&right) + 1).max(3);
        let name = truncate_to_width(&tier.name, name_budget);
        let pad = w.saturating_sub(5 + display_width(&name) + display_width(&right) + 1);
        let emphasis = matches!(tier.state, TierState::Active | TierState::Awakening);
        let name_style = Style::default()
            .fg(if emphasis {
                ink.text
            } else if tier.state == TierState::Withering {
                ink.dim
            } else {
                StoryInk::c(ink.alive_dim)
            })
            .add_modifier(if emphasis {
                Modifier::BOLD
            } else {
                Modifier::empty()
            });
        let line = Line::from(vec![
            Span::styled(
                format!("{roman:>4} "),
                Style::default().fg(gc).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("{glyph} "), Style::default().fg(gc)),
            Span::styled(name, name_style),
            Span::raw(" ".repeat(pad.saturating_sub(1))),
            Span::styled(
                right,
                Style::default().fg(gc).add_modifier(if emphasis {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(line),
            Rect::new(inner.x, inner.y + row, inner.width, 1),
        );

        // Second line: progress rune-bar (active) or member glyph roll.
        let r2 = row + 1;
        if r2 < inner.height && !tier_rows.contains(&r2) && r2 + 1 < inner.height {
            let mut spans = vec![Span::raw("      ")];
            if tier.state == TierState::Active {
                let p = if ti + 1 == g.tiers.len() {
                    tier.mean_progress
                } else {
                    tier.key_reach / 0.85
                };
                let (a, b) = bar(p, 6);
                spans.push(Span::styled(a, Style::default().fg(StoryInk::c(ink.gold))));
                spans.push(Span::styled(
                    format!("{b} "),
                    Style::default().fg(StoryInk::c(ink.gold_dim)),
                ));
            } else {
                spans.push(Span::styled(
                    format!("{} ", tier.gates),
                    Style::default().fg(ink.faint),
                ));
            }
            for &ni in &tier.members {
                let n = &snap.nodes[ni];
                let c = if matches!(n.lifecycle, NodeLifecycle::Blocked { .. }) {
                    StoryInk::c(ink.ash)
                } else {
                    theme.adapt_accent(n.accent)
                };
                spans.push(Span::styled(n.glyph.to_string(), Style::default().fg(c)));
            }
            let line = Line::from(spans);
            frame.render_widget(
                Paragraph::new(line),
                Rect::new(inner.x, inner.y + r2, inner.width, 1),
            );
        }
    }

    // Throne footer aligned with the canvas Throne.
    let last = inner.height.saturating_sub(1);
    if !tier_rows.contains(&last) {
        let alive = snap.done_count + snap.active_count + snap.sprinting_count;
        let line = Line::from(vec![
            Span::styled(" ◆ ", Style::default().fg(StoryInk::c(ink.gold))),
            Span::styled(
                format!("{alive}/{} threads alive", snap.nodes.len()),
                Style::default().fg(ink.dim),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(line),
            Rect::new(inner.x, inner.y + last, inner.width, 1),
        );
    }
}

fn actor_task(snap: &CollabSnapshot<'_>, beat: &crate::sim::StoryBeat) -> &'static str {
    snap.nodes
        .get(beat.actor_slot.saturating_sub(1))
        .map_or(beat.actor_handle, |n| n.task.short)
}

fn render_story_so_far(
    frame: &mut Frame,
    rect: Rect,
    snap: &CollabSnapshot<'_>,
    g: &TreeGeom,
    ink: &StoryInk,
    theme: &ThemePalette,
) {
    let block = Block::default()
        .borders(Borders::LEFT)
        .border_type(BorderType::Plain)
        .border_style(Style::default().fg(ink.rule))
        .style(Style::default().bg(ink.panel_bg).fg(ink.text));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    if inner.width < 16 || inner.height < 4 {
        return;
    }
    let w = usize::from(inner.width);
    let max_rows = usize::from(inner.height);
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(max_rows);
    let gold = Style::default().fg(StoryInk::c(ink.gold));
    let gold_b = gold.add_modifier(Modifier::BOLD);

    lines.push(Line::from(vec![Span::styled(" ◈ ACTIVITY LOG", gold_b)]));

    // ── NOW focus block ──
    let roman = |i: usize| ROMAN.get(i).copied().unwrap_or("∞");
    let withering = snap
        .nodes
        .iter()
        .filter(|n| matches!(n.lifecycle, NodeLifecycle::Blocked { .. }))
        .count();
    let frontier = focus_tier(&g.tiers);

    if let Some((node, alert)) = snap.incident() {
        let color = crate::ui::alert_color(alert, theme);
        let badge = Style::default().fg(color).add_modifier(Modifier::BOLD);
        lines.push(Line::styled(
            truncate_to_width(&format!(" {} · {}", alert.label(), node.task.short), w),
            badge,
        ));
        lines.push(Line::styled(
            truncate_to_width(&format!("   {}", alert.detail()), w),
            Style::default().fg(ink.text),
        ));
        let affected: Vec<_> = snap
            .nodes
            .iter()
            .filter(|n| matches!(n.alert, Some(TaskAlert::Blocked(_))))
            .collect();
        if !affected.is_empty() {
            lines.push(Line::styled(
                format!(
                    "   {} {} blocked",
                    affected.len(),
                    if affected.len() == 1 { "task" } else { "tasks" }
                ),
                gold_b,
            ));
            for child in affected.iter().take(3) {
                lines.push(Line::styled(
                    truncate_to_width(
                        &format!("   ↳ {}", child.task.fitting(w.saturating_sub(5))),
                        w,
                    ),
                    Style::default().fg(ink.dim),
                ));
            }
        }
    } else if snap.converging_to_main {
        lines.push(Line::from(vec![
            Span::styled(" ✦ WEAVING ", gold_b),
            Span::styled("all stages → main", Style::default().fg(ink.text)),
        ]));
        lines.push(Line::from(vec![Span::styled(
            format!("   merge #{} · all tasks complete", snap.next_weave_id),
            Style::default().fg(StoryInk::c(ink.alive)),
        )]));
        let (a, _) = bar(1.0, 14);
        lines.push(Line::from(vec![
            Span::raw("   "),
            Span::styled(a, gold),
            Span::styled(" 100%", gold_b),
        ]));
    } else if let Some(fi) = frontier {
        let tier = &g.tiers[fi];
        if tier.state == TierState::Active {
            lines.push(Line::from(vec![
                Span::styled(
                    " ▶ NOW ",
                    Style::default()
                        .fg(if ink.is_light {
                            Color::Rgb(255, 250, 236)
                        } else {
                            Color::Rgb(26, 16, 2)
                        })
                        .bg(StoryInk::c(ink.gold))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(" Stage {} · {}", roman(fi), tier.name),
                    Style::default().fg(ink.text).add_modifier(Modifier::BOLD),
                ),
            ]));
            let key = tier
                .members
                .iter()
                .map(|&i| &snap.nodes[i])
                .find(|n| matches!(n.lifecycle, NodeLifecycle::Working { .. }));
            if let Some(n) = key {
                let star = if n.is_key_gate() { "★" } else { "●" };
                lines.push(Line::from(vec![
                    Span::styled(format!("   {star} "), gold_b),
                    Span::styled(
                        format!("{} ", n.glyph),
                        Style::default().fg(theme.adapt_accent(n.accent)),
                    ),
                    Span::styled(
                        truncate_to_width(n.task.fitting(w.saturating_sub(8)), w.saturating_sub(8)),
                        Style::default().fg(ink.text).add_modifier(Modifier::BOLD),
                    ),
                ]));
            }
            let p = if fi + 1 == g.tiers.len() {
                tier.mean_progress
            } else {
                tier.key_reach / 0.85
            };
            let (a, b) = bar(p, 12);
            lines.push(Line::from(vec![
                Span::raw("   "),
                Span::styled(a, gold),
                Span::styled(b, Style::default().fg(StoryInk::c(ink.gold_dim))),
                Span::styled(
                    format!(" {:>2}%", (p * 96.0).clamp(1.0, 99.0) as u32),
                    gold_b,
                ),
                Span::styled(
                    if withering > 0 {
                        format!("  ◷ {withering} withering")
                    } else {
                        "  → main".to_string()
                    },
                    Style::default().fg(StoryInk::c(ink.ash)),
                ),
            ]));
        } else {
            let (from_gate, artifact) = tier
                .members
                .iter()
                .find_map(|&i| match &snap.nodes[i].lifecycle {
                    NodeLifecycle::Receiving {
                        from_gate,
                        artifact,
                        ..
                    } => Some((*from_gate, (*artifact).to_string())),
                    _ => None,
                })
                .unwrap_or(("G?", String::new()));
            lines.push(Line::from(vec![
                Span::styled(
                    " ↯ HANDOFF ",
                    Style::default()
                        .fg(StoryInk::c(ink.revive))
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("Stage {} · {}", roman(fi), tier.name),
                    Style::default().fg(ink.text).add_modifier(Modifier::BOLD),
                ),
            ]));
            lines.push(Line::from(vec![Span::styled(
                truncate_to_width(
                    &format!("   ← {from_gate} delivered {artifact}"),
                    w.saturating_sub(1),
                ),
                Style::default().fg(ink.dim),
            )]));
            lines.push(Line::from(vec![Span::styled(
                format!("   {} tasks receiving work…", tier.members.len()),
                Style::default().fg(StoryInk::c(ink.revive)),
            )]));
        }
    }
    lines.push(Line::from(vec![Span::styled(
        format!(" {}", "┄".repeat(w.saturating_sub(2))),
        Style::default().fg(ink.faint),
    )]));

    // ── Narrative beats (newest first) ──
    let gate_to_chapter = |gate: &str| -> String {
        snap.nodes
            .iter()
            .find(|n| n.gate_label == gate)
            .map(|n| roman(n.topological_depth).to_string())
            .unwrap_or_else(|| gate.to_string())
    };
    for (bi, beat) in snap.beats.iter().rev().enumerate() {
        if lines.len() >= max_rows {
            break;
        }
        let fresh = bi == 0;
        let (icon, icon_c, head) = match beat.kind {
            StoryBeatKind::StoryBegins => {
                ("◈", ink.gold, format!("SPRINT {} · started", beat.count))
            }
            StoryBeatKind::ChapterSealed => (
                "✓",
                ink.alive,
                format!(
                    "Stage {} done · {} {}",
                    gate_to_chapter(beat.gate_label),
                    beat.actor_glyph,
                    actor_task(snap, beat)
                ),
            ),
            StoryBeatKind::NexusEvent => (
                "⚠",
                ink.nexus,
                format!("FAILED · {}", actor_task(snap, beat)),
            ),
            StoryBeatKind::CheckRetry => (
                "↻",
                ink.revive,
                format!("RETRY · {}", actor_task(snap, beat)),
            ),
            StoryBeatKind::CheckPassed => (
                "✓",
                ink.alive,
                format!("PASSED · {}", actor_task(snap, beat)),
            ),
            StoryBeatKind::Review(stage) => (
                "◆",
                ink.gold,
                format!("{} v{} · {}", stage.label(), beat.count, beat.actor_handle),
            ),
            StoryBeatKind::MainlineWeave => (
                "✦",
                ink.gold,
                format!("MERGE #{} → main +{}✓", beat.actor_slot, beat.count),
            ),
        };
        let detail = match beat.kind {
            StoryBeatKind::ChapterSealed => {
                format!("{} → releases {} tasks", beat.detail, beat.count)
            }
            _ => beat.detail.clone(),
        };
        let head_style = Style::default()
            .fg(if fresh { ink.text } else { ink.dim })
            .add_modifier(if fresh {
                Modifier::BOLD
            } else {
                Modifier::empty()
            });
        lines.push(Line::from(vec![
            Span::styled(
                format!(" {} ", beat.clock_hms),
                Style::default().fg(ink.faint),
            ),
            Span::styled(
                format!("{icon} "),
                Style::default()
                    .fg(StoryInk::c(icon_c))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(truncate_to_width(&head, w.saturating_sub(12)), head_style),
        ]));
        if lines.len() >= max_rows {
            break;
        }
        let detail_c = if beat.kind == StoryBeatKind::NexusEvent {
            mix_rgb(ink.nexus, ink.ash, 0.35)
        } else {
            mix_rgb(ink.ash, ink.ash_dim, 0.2)
        };
        lines.push(Line::from(vec![
            Span::styled("          └ ", Style::default().fg(ink.faint)),
            Span::styled(
                truncate_to_width(&detail, w.saturating_sub(13)),
                Style::default().fg(StoryInk::c(detail_c)),
            ),
        ]));
    }
    lines.truncate(max_rows);
    frame.render_widget(Paragraph::new(lines), inner);
}
