//! The left tree changes the project. The right tree uses the exact same
//! selected worker as the Kanban board. Neither panel has its own clock.
use super::*;
use crate::ui::views::{collab_view_by_quick_key, god_of_stories};
use ratatui::widgets::{BorderType, Borders};

impl Tree<'_> {
    pub(super) fn linked(
        &self,
        frame: &mut Frame,
        stage: Rect,
        ctx: &UiFrameContext<'_>,
        hits: &mut UiHitMap,
    ) {
        if stage.is_empty() {
            return;
        }
        let t = ctx.theme;
        let l = self.lang;
        let a = self.atlas;
        let (world, story) = if stage.width >= 66 {
            let width = if stage.width >= 108 {
                // Both canopies fit. Leave room for full task labels on the right.
                let cap = if a.projects.len() == 1 { 68 } else { 118 };
                ((stage.width as f32 * 0.55) as u16)
                    .clamp(56, cap)
                    .min(stage.width - 52)
            } else {
                ((stage.width as f32 * 0.37) as u16)
                    .max(26)
                    .min(stage.width - 40)
            };
            (
                Rect::new(stage.x, stage.y, width, stage.height),
                Rect::new(stage.x + width, stage.y, stage.width - width, stage.height),
            )
        } else {
            let height = if stage.height >= 18 {
                (a.projects.len() as u16 + 2).min(stage.height - 10)
            } else {
                1
            };
            (
                Rect::new(stage.x, stage.y, stage.width, height),
                Rect::new(
                    stage.x,
                    stage.y + height,
                    stage.width,
                    stage.height - height,
                ),
            )
        };
        let p = &a.projects[a.active];
        let active = color(self.inks.tracks[a.active]);
        let left = Line::from(vec![
            Span::styled(
                format!(" ◆ {} ", l.board("world")),
                bold(color(self.inks.gold)),
            ),
            Span::styled(
                if world.width >= 52 && a.projects.len() == 1 {
                    l.pick(" · team progress ", " · 团队进展")
                } else if world.width >= 52 {
                    l.pick(" · projects & partners ", " · 项目与合作方 ")
                } else {
                    ""
                },
                fg(t.fg_muted),
            ),
        ]);
        if world.height >= 3 {
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(fg(t.border_muted))
                .style(fg(t.fg).bg(color(self.inks.paper)))
                .title_top(left)
                .title_bottom(
                    Line::styled(format!(" {} → ", l.project(p.mission)), bold(active))
                        .right_aligned(),
                );
            let body = block.inner(world);
            frame.render_widget(block, world);
            if body.width >= 54 && body.height >= 13 {
                self.draw(frame, body, t, hits);
                if a.projects.len() == 1 && body.height >= 19 {
                    self.solo(frame, body, ctx, hits);
                }
            } else if body.height as usize >= a.projects.len() {
                self.organization(frame, body, ctx, hits);
            } else {
                self.compact(frame, body, t, hits);
            }
        } else {
            two_ends(
                frame,
                world,
                left,
                Line::styled(format!("{} → ", l.project(p.mission)), bold(active)),
            );
        }
        hits.register(row(world, 0), AppAction::ToggleWorldFocus);
        if story.height >= 10 && story.width >= 40 {
            god_of_stories::render_story(frame, story, ctx.snapshot, t, Some(hits), true);
        } else if !story.is_empty() {
            self.task_path(frame, story, ctx, hits);
        }
    }

    /// A single project still has one root. Use its otherwise empty partner
    /// space for progress and the review record, without inventing senders.
    fn solo(&self, frame: &mut Frame, r: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
        let s = ctx.snapshot;
        let l = self.lang;
        let t = ctx.theme;
        let w = (r.width / 2 - 5).min(29);
        let x = r.right() - w - 1;
        let mut y = r.y + 2;
        let mut emit = |y: u16, line: Line<'static>, action: Option<AppAction>| {
            if y >= r.bottom() - 1 {
                return;
            }
            let rect = Rect::new(x, y, w, 1);
            band(frame, rect, color(self.inks.paper));
            write(frame, rect, line);
            if let Some(action) = action {
                hits.register(rect, action);
            }
        };
        let triage = s.triage_summary();
        let active_part = format!("● {} {}", triage.running, l.pick("active", "进行中"));
        let check_part = format!("! {} {}", triage.action, l.pick("check", "待处理"));
        let lead = if display_width(&active_part) + display_width(&check_part) + 4 <= w as usize {
            " "
        } else {
            ""
        };
        let sep =
            if display_width(lead) + display_width(&active_part) + display_width(&check_part) + 3
                <= w as usize
            {
                " · "
            } else {
                "·"
            };
        let pulse = Line::from(vec![
            Span::styled(format!("{lead}{active_part}"), fg(t.accent_primary)),
            Span::styled(sep, fg(t.fg_muted)),
            Span::styled(
                check_part,
                if triage.action > 0 {
                    bold(t.warn)
                } else {
                    fg(t.fg_muted)
                },
            ),
        ]);
        emit(
            y,
            pulse,
            (triage.action > 0).then_some(AppAction::NextAttention),
        );
        y += 1;
        if r.height >= 23 {
            y += 1;
        }
        emit(
            y,
            Line::styled(
                l.pick(" ● Team progress", " ● 团队进展"),
                bold(t.accent_primary),
            ),
            None,
        );
        y += 1;
        for lead in s.nodes.iter().filter(|n| n.is_wave_gatekeeper) {
            let members = || s.nodes.iter().filter(|n| n.stage == lead.stage);
            let done = members()
                .filter(|n| n.lane == crate::collab::FlowLane::MergedDone)
                .count();
            let total = members().count();
            let label = format!("   {} ", l.stage(s.mission, lead.stage));
            let color = if done == total { t.ok } else { t.fg };
            let pad = " ".repeat((w as usize).saturating_sub(display_width(&label) + 7));
            emit(
                y,
                Line::styled(format!("{label}{pad}{done}/{total}"), fg(color)),
                Some(AppAction::FocusPane(lead.index)),
            );
            y += 1;
        }
        y += if r.height >= 22 { 2 } else { 1 };
        emit(
            y,
            Line::styled(
                l.pick(" ● Activity", " ● 最近动态"),
                bold(t.accent_secondary),
            ),
            None,
        );
        for b in s.beats.iter().rev().take(6) {
            y += 1;
            let (line, target) = crate::ui::team::activity(s, b, t);
            emit(y, line, target);
        }
        y += if r.height >= 24 { 3 } else { 2 };
        if y + 4 < r.bottom() {
            emit(
                y,
                Line::styled(l.pick(" ● How to check", " ● 验证方法"), bold(t.warn)),
                None,
            );
            for part in crate::ui::team::wrap(l.proof(s.mission), w as usize - 3) {
                y += 1;
                emit(y, Line::styled(format!("  {part}"), fg(t.fg)), None);
            }
        }
    }

    /// Compact terminals use company roots and indented project branches.
    /// A project appears exactly once, even if it supplies several partners.
    fn organization(
        &self,
        frame: &mut Frame,
        body: Rect,
        ctx: &UiFrameContext<'_>,
        hits: &mut UiHitMap,
    ) {
        let a = self.atlas;
        let t = ctx.theme;
        let l = self.lang;
        let height = body.height as usize;
        let count = a.projects.len();
        let roots = height >= a.orgs + count;
        let used = if roots { a.orgs } else { 0 };
        let per = ((height - used) / count).clamp(1, 3);
        let remaining = height.saturating_sub(used + count * per);
        let mut y = 0;
        for root in self.roots() {
            let branches = self
                .world
                .branches
                .iter()
                .enumerate()
                .filter(|(_, b)| b.root == root)
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            if roots {
                let r = row(body, y);
                let m = a.projects[root].mission;
                let org = l.company(&m.company);
                let ink = color(self.inks.tracks[root]);
                frame.render_widget(
                    fit(
                        Line::styled(format!(" ◆ {org}"), bold(ink)),
                        body.width as usize,
                    ),
                    r,
                );
                hits.register(r, AppAction::FocusProject(root));
                y += 1;
            }
            for (order, &i) in branches.iter().enumerate() {
                let p = &a.projects[i];
                let active = i == a.active;
                let selected = color(self.inks.tracks[i]);
                let (state, ink) = self.phase(p, t);
                let branch = if !roots {
                    "  "
                } else if order + 1 == branches.len() {
                    " ╰─"
                } else {
                    " ├─"
                };
                let mut title = Line::from(vec![
                    Span::styled(branch, fg(selected)),
                    Span::styled(
                        format!(" {} ", l.project(p.mission)),
                        if active {
                            badge(t, selected)
                        } else {
                            bold(selected)
                        },
                    ),
                ]);
                let percent = Line::styled(format!("{}% ", pct(p)), bold(selected));
                if title.width() + display_width(state) + percent.width() + 2 <= body.width as usize
                {
                    title.push_span(Span::styled(format!(" {state}"), fg(ink)));
                }
                two_ends(frame, row(body, y), title, percent);
                for n in 1..per {
                    let text = if n == 1 {
                        let label = self.activity(i);
                        if display_width(&label) + 5 <= body.width as usize {
                            label
                        } else {
                            self.relation(i)
                        }
                    } else {
                        self.relation(i)
                    };
                    write(
                        frame,
                        row(body, y + n as u16),
                        Line::styled(
                            format!("    {text}"),
                            fg(if n == 1 { t.fg } else { selected }),
                        ),
                    );
                }
                hits.register(
                    Rect::new(body.x, body.y + y, body.width, per as u16),
                    AppAction::FocusProject(i),
                );
                y += per as u16;
            }
        }
        if remaining < 3 {
            return;
        }
        y += 1;
        let s = ctx.snapshot;
        let m = s.mission;
        if a.links.is_empty() {
            write(
                frame,
                row(body, y),
                Line::styled(
                    format!("  {}", l.pick("Project goal", "项目目标")),
                    bold(t.accent_primary),
                ),
            );
            y += 1;
            for part in crate::ui::team::wrap(l.goal(m), body.width as usize - 4) {
                if y >= body.height {
                    return;
                }
                write(
                    frame,
                    row(body, y),
                    Line::styled(format!("  {part}"), fg(t.fg)),
                );
                y += 1;
            }
            if y + 3 < body.height {
                y += 1;
                write(
                    frame,
                    row(body, y),
                    Line::styled(
                        format!("  {}", l.pick("Stages", "工作阶段")),
                        bold(t.accent_primary),
                    ),
                );
                y += 1;
                for gate in s.nodes.iter().filter(|n| n.is_wave_gatekeeper) {
                    if y >= body.height {
                        break;
                    }
                    let target = row(body, y);
                    let line = Line::styled(
                        format!("  {} · {}", l.stage(m, gate.stage), l.actor(m, gate.index)),
                        fg(t.fg),
                    );
                    let state = Line::styled(
                        format!("{} ", l.status(s.assignment(gate), gate)),
                        fg(crate::ui::team::ink(t, s.assignment(gate), gate)),
                    );
                    two_ends(frame, target, line, state);
                    hits.register(target, AppAction::FocusPane(gate.index));
                    y += 1;
                }
            }
        } else {
            write(
                frame,
                row(body, y),
                Line::styled(
                    format!("  {}", l.pick("Handoffs", "交接内容")),
                    bold(t.accent_primary),
                ),
            );
            y += 1;
            // When space is tight keep the selected project's partners first.
            let mut links = a.links.iter().collect::<Vec<_>>();
            if links.len() > usize::from(body.height - y) {
                links.sort_by_key(|d| ![d.from, d.to].contains(&a.active));
            }
            for d in links {
                if y >= body.height {
                    break;
                }
                let r = row(body, y);
                let (status, tint) = route_status(l, *d, a, t);
                let target = l.project(a.projects[d.to].mission);
                let label = format!("  {} → {target}", l.file(d.file));
                let right =
                    if display_width(&label) + display_width(&status) + 2 <= r.width as usize {
                        format!("{status} ")
                    } else {
                        String::new()
                    };
                two_ends(
                    frame,
                    r,
                    Line::styled(label, fg(t.fg)),
                    Line::styled(right, bold(tint)),
                );
                hits.register(
                    r,
                    AppAction::FocusProject(if d.to == a.active { d.from } else { d.to }),
                );
                y += 1;
            }
        }
    }

    fn task_path(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &UiFrameContext<'_>,
        hits: &mut UiHitMap,
    ) {
        let s = ctx.snapshot;
        let t = ctx.theme;
        let l = self.lang;
        let title = l.board("stories");
        write(
            frame,
            row(area, 0),
            Line::styled(
                format!(" ◆ {title} · {}", l.project(s.mission)),
                bold(t.accent_primary),
            ),
        );
        hits.register(
            row(area, 0),
            AppAction::QuickToggleCollabView(collab_view_by_quick_key('y').unwrap()),
        );
        let prev = s.neighbor(ctx.focused, true).filter(|_| area.height >= 4);
        let path = prev
            .into_iter()
            .chain([ctx.focused])
            .chain(s.children(ctx.focused).map(|n| n.index));
        for (y, id) in (1..area.height).zip(path) {
            let n = &s.nodes[id];
            let a = s.assignment(n);
            let r = row(area, y);
            let label = format!(
                " {} {}  {}",
                if n.is_focused { "▸" } else { "╰" },
                l.actor(s.mission, id),
                l.assignment(s.mission, id, a)
            );
            write(
                frame,
                r,
                Line::styled(
                    label,
                    if n.is_focused {
                        badge(t, t.accent_primary)
                    } else {
                        fg(t.fg)
                    },
                ),
            );
            hits.register(r, AppAction::FocusPane(id));
        }
    }
}
