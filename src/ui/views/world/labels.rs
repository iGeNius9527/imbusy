//! Stable, clickable captions. Every name resolves to the person or team
//! in the simulation, even if the spotlight moves during a transfer.
use super::*;
use crate::{
    collab::{atlas::WorkerState, work::ProjectPhase},
    ui::loom::mix_rgb,
};

impl Tree<'_> {
    pub(super) fn root_x(&self, area: Rect, order: usize) -> u16 {
        area.x + ((2 * order + 1) * area.width as usize / (2 * self.atlas.orgs)) as u16
    }

    pub(super) fn phase(&self, p: &ProjectSummary<'_>, t: &ThemePalette) -> (&'static str, Color) {
        use ProjectPhase::*;
        let stage = p.phase();
        (
            self.lang.phase(stage),
            match stage {
                Working => t.accent_primary,
                Fix => t.warn,
                Review => t.accent_secondary,
                Waiting => t.fg_muted,
                Shipped => t.ok,
            },
        )
    }

    pub(super) fn compact(
        &self,
        frame: &mut Frame,
        area: Rect,
        t: &ThemePalette,
        hits: &mut UiHitMap,
    ) {
        let a = self.atlas;
        let first = a
            .active
            .saturating_sub(area.height as usize / 2)
            .min(a.projects.len().saturating_sub(area.height as usize));
        for (index, p) in a
            .projects
            .iter()
            .enumerate()
            .skip(first)
            .take(area.height as usize)
        {
            let r = row(area, (index - first) as u16);
            let ink = color(self.inks.tracks[index]);
            let title = format!(" {} ", self.lang.project(p.mission));
            let mut line = Line::styled(
                title,
                if index == a.active {
                    badge(t, ink)
                } else {
                    bold(ink)
                },
            );
            let (phase, tint) = self.phase(p, t);
            let right = Line::styled(format!("{phase} {:>3}% ", pct(p)), bold(tint));
            if r.width as usize > line.width() + right.width() + 8 {
                line.push_span(Span::styled(
                    format!("  {}", self.activity(index)),
                    fg(t.fg),
                ));
            }
            two_ends(frame, r, line, right);
            hits.register(r, AppAction::FocusProject(index));
        }
    }

    pub(super) fn activity(&self, i: usize) -> String {
        let l = self.lang;
        let a = self.atlas;
        let p = &a.projects[i];
        if let Some(r) = p.repair {
            return format!("{}  {}", l.actor(p.mission, r.worker), l.repair(r.job));
        }
        if let Some(check) = p.review {
            return format!(
                "{}  {}",
                l.actor(p.mission, check.owner()),
                l.review(check.stage)
            );
        }
        if let Some(d) = p.waiting_for {
            return format!("{} {}", l.pick("Need", "等待"), l.file(d.file));
        }
        if p.progress >= 1. {
            return l.pick("Work complete", "工作已完成").to_owned();
        }
        format!(
            "{}  {}",
            l.actor(p.mission, p.lead),
            l.task(p.mission, p.lead)
        )
    }

    pub(super) fn relation(&self, i: usize) -> String {
        let l = self.lang;
        let a = self.atlas;
        let p = &a.projects[i];
        let b = self.world.branches[i];
        if let Some(d) = p.waiting_for {
            return format!("← {}", l.project(a.projects[d.from].mission));
        }
        if b.independent() {
            return l.pick("Independent", "独立推进").into();
        }
        if b.incoming > 1 && b.accepted < b.incoming {
            return format!(
                "{} {}/{}",
                l.pick("Received", "已收到"),
                b.accepted,
                b.incoming
            );
        }
        let partners = a
            .links
            .iter()
            .filter(|d| d.from == i)
            .map(|d| l.project(a.projects[d.to].mission))
            .collect::<Vec<_>>();
        if partners.is_empty() {
            format!(
                "{} {}/{}",
                l.pick("Received", "已收到"),
                b.accepted,
                b.incoming
            )
        } else {
            format!("→ {}", partners.join(" + "))
        }
    }

    pub(super) fn labels(
        &self,
        frame: &mut Frame,
        area: Rect,
        t: &ThemePalette,
        hits: &mut UiHitMap,
        tips: &[Tip],
    ) {
        let l = self.lang;
        let a = self.atlas;
        for (i, &tip) in tips.iter().enumerate() {
            let p = &a.projects[i];
            let selected = i == a.active;
            let r = tip.label;
            let hue = self.inks.tracks[i];
            let accent = color(hue);
            let stage = p.phase();
            let (spine, spine_style) = if stage == ProjectPhase::Fix {
                ("▎", bold(t.warn))
            } else if selected {
                ("▎", bold(accent))
            } else {
                ("▏", fg(accent))
            };
            frame.render_widget(ratatui::widgets::Clear, r);
            let bg = color(mix_rgb(
                self.inks.paper,
                hue,
                if selected { 0.16 } else { 0.035 },
            ));
            band(frame, r, bg);
            let name = format!(
                "{}{} ",
                if selected { "▸ " } else { "  " },
                l.project(p.mission)
            );
            let title = Line::styled(
                name,
                if selected {
                    badge(t, accent)
                } else {
                    bold(accent)
                },
            );
            let count = Line::styled(format!("{}% ", pct(p)), bold(accent));
            two_ends(frame, row(r, 0), title, count);
            let (status, ink) = self.phase(p, t);
            let company = l.company(&p.mission.company);
            let right_text = format!("{status} ");
            let mut second_spans = vec![
                Span::styled(spine, spine_style),
                Span::styled(company.to_owned(), fg(t.fg_muted)),
            ];
            if r.width >= 25 && p.total > 0 {
                let flagged = p.alert.is_some() || p.repair.is_some();
                let extra = if flagged {
                    " !".to_owned()
                } else {
                    format!(" · {}/{}", p.completed, p.total)
                };
                if display_width(spine)
                    + display_width(company)
                    + display_width(&extra)
                    + 2
                    + display_width(&right_text)
                    <= r.width as usize
                {
                    second_spans.push(Span::styled(
                        extra,
                        if flagged {
                            bold(t.warn)
                        } else {
                            fg(t.fg_muted)
                        },
                    ));
                }
            }
            two_ends(
                frame,
                row(r, 1),
                Line::from(second_spans),
                Line::styled(right_text, bold(ink)),
            );
            if r.height >= 3 {
                let mut what = self.activity(i);
                let mut next = self.relation(i);
                if display_width(&next) + 1 > r.width as usize
                    && self.world.branches[i].outgoing > 1
                {
                    next = format!(
                        "→ {} {}",
                        self.world.branches[i].outgoing,
                        l.pick("teams", "个团队")
                    );
                }
                if display_width(&what) + 1 > r.width as usize {
                    what = if let Some(repair) = p.repair {
                        l.repair(repair.job).to_owned()
                    } else if let Some(d) = p.waiting_for {
                        l.file(d.file).to_owned()
                    } else {
                        l.task(p.mission, p.lead).to_owned()
                    };
                }
                write(
                    frame,
                    row(r, 2),
                    Line::from(vec![
                        Span::styled(spine, spine_style),
                        Span::styled(what, fg(t.fg_bright)),
                    ]),
                );
                if r.height >= 4 {
                    write(
                        frame,
                        row(r, 3),
                        Line::from(vec![
                            Span::styled(spine, spine_style),
                            Span::styled(next, fg(accent)),
                        ]),
                    );
                }
            }
            if r.height >= 5 {
                let size = (r.width - 2) as usize;
                let done = ((p.progress * size as f32).round() as usize).min(size);
                let bar_ink = match stage {
                    ProjectPhase::Fix => t.warn,
                    ProjectPhase::Shipped => t.ok,
                    _ => accent,
                };
                let mut bar = vec![
                    Span::styled(spine, spine_style),
                    Span::styled("━".repeat(done), bold(bar_ink)),
                ];
                if done > 0 && done < size {
                    bar.push(Span::styled("╸", bold(bar_ink)));
                    bar.push(Span::styled(
                        "─".repeat(size - done - 1),
                        fg(t.border_muted),
                    ));
                } else {
                    bar.push(Span::styled(
                        "─".repeat(size.saturating_sub(done)),
                        fg(t.border_muted),
                    ));
                }
                write(frame, row(r, 4), Line::from(bar));
            }
            let action = AppAction::FocusProject(i);
            hits.register(r, action);
            hits.register(Rect::new(tip.x.saturating_sub(2), tip.y - 1, 5, 3), action);
        }
        for (order, root) in self.roots().enumerate() {
            let center = self.root_x(area, order);
            let group = self
                .world
                .branches
                .iter()
                .enumerate()
                .filter_map(|(i, b)| (b.root == root).then_some(i))
                .collect::<Vec<_>>();
            let target = group
                .iter()
                .copied()
                .find(|&i| i > a.active)
                .unwrap_or(root);
            let width = area.width / a.orgs as u16;
            let org = l.company(&a.projects[root].mission.company);
            let text = if group.len() > 1 && width >= 22 {
                format!(
                    " {org}  ·  {} {} ",
                    group.len(),
                    l.pick("projects", "个项目")
                )
            } else {
                format!(" {org} ")
            };
            let size = (display_width(&text) as u16).min(width);
            let r = Rect::new(center - size / 2, area.bottom() - 1, size, 1);
            let ink = color(self.inks.tracks[root]);
            band(frame, r, color(self.inks.paper));
            write(
                frame,
                r,
                Line::styled(
                    text,
                    if group.contains(&a.active) {
                        badge(t, ink)
                    } else {
                        bold(ink)
                    },
                ),
            );
            hits.register(r, AppAction::FocusProject(target));
        }
    }

    pub(super) fn worker(
        &self,
        frame: &mut Frame,
        r: Rect,
        ctx: &UiFrameContext<'_>,
        hits: &mut UiHitMap,
    ) {
        let a = self.atlas;
        let t = ctx.theme;
        let l = self.lang;
        let p = &a.projects[a.active];
        let s = ctx.snapshot;
        let n = &s.nodes[ctx.focused];
        let duty = s.assignment(n);
        let hue = color(self.inks.tracks[a.active]);
        band(frame, r, t.panel_bg);
        hits.register(r, AppAction::ToggleZoom);
        let label = if ctx.following {
            l.pick("Following", "跟随")
        } else {
            l.pick("Pinned", "已锁定")
        };
        let mut left = Line::from(vec![
            Span::styled(format!(" {label} "), badge(t, hue)),
            Span::styled(format!("  {}  ", l.project(p.mission)), bold(hue)),
            Span::styled(
                format!("{}  ", l.actor(p.mission, n.index)),
                bold(t.fg_bright),
            ),
            Span::styled(
                format!("{}  ", l.assignment(p.mission, n.index, duty)),
                fg(t.fg),
            ),
        ]);
        let status = l.status(duty, n);
        let tint = crate::ui::team::ink(t, duty, n);
        let mut amount = String::new();
        if matches!(
            duty.lane(n),
            crate::collab::FlowLane::InProgress | crate::collab::FlowLane::VerifyingHandoff
        ) {
            amount = format!("  {}%", duty.percent(n));
        }
        left.push_span(Span::styled(format!("{status}{amount}"), bold(tint)));
        let mut right = Line::default();
        let summary = format!("  {} {}  ", p.running, l.pick("working", "人工作中"));
        let group = p.staff.len();
        if left.width() + display_width(&summary) + group + 4 <= r.width as usize {
            right.push_span(Span::styled(summary, fg(t.fg_muted)));
            let x = r.right() - group as u16 - 1;
            for (i, &state) in p.workers.iter().take(group).enumerate() {
                let (symbol, ink) = match state {
                    WorkerState::Attention => ("!", t.warn),
                    WorkerState::Running => ("●", hue),
                    WorkerState::Queued => ("·", t.fg_muted),
                    WorkerState::Done => ("✓", t.ok),
                };
                right.push_span(Span::styled(
                    symbol,
                    if i == ctx.focused {
                        badge(t, hue)
                    } else {
                        bold(ink)
                    },
                ));
                hits.register(Rect::new(x + i as u16, r.y, 1, 1), AppAction::FocusPane(i));
            }
            right.push_span(" ");
        }
        two_ends(frame, r, left, right);
    }
}
