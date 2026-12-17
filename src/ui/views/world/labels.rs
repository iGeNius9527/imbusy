//! Stable project captions, clickable roots and one focused report line.
use super::*;
use crate::{collab::atlas::WorkerState, ui::loom::mix_rgb};

impl Tree<'_> {
    pub(super) fn root_x(&self, area: Rect, order: usize) -> u16 {
        area.x + ((2 * order + 1) * area.width as usize / (2 * self.atlas.orgs)) as u16
    }

    fn relation(&self, i: usize, budget: usize) -> String {
        let b = self.world.branches[i];
        let mut inputs = String::new();
        let mut outputs = String::new();
        for d in &self.atlas.links {
            if d.from == i {
                outputs.push_str(&format!(" {}", d.to + 1));
            }
            if d.to == i {
                inputs.push_str(&format!(" {}", d.from + 1));
            }
        }
        let full = match (b.incoming, b.outgoing) {
            (0, 0) => "SOLO".into(),
            (0, 1) => format!("SEND →{outputs}"),
            (0, _) => format!("FORK →{outputs}"),
            (1, 0) => format!("FROM{inputs}"),
            (1, 1) => format!("RELAY{inputs} →{outputs}"),
            (_, 0) => format!("JOIN {}/{} ←{inputs}", b.accepted, b.incoming),
            (_, 1) => format!("JOIN {}/{} →{outputs}", b.accepted, b.incoming),
            _ => format!("JOIN {}/{} ↗{outputs}", b.accepted, b.incoming),
        };
        if display_width(&full) <= budget {
            return full;
        }
        match (b.incoming, b.outgoing) {
            (2.., _) => format!("JOIN {}/{}", b.accepted, b.incoming),
            (_, 2..) => format!("FORK {}/{}", b.sent, b.outgoing),
            (1, 1) => format!("{} →{outputs}", inputs.trim()),
            _ => full,
        }
    }

    pub(super) fn compact(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: &ThemePalette,
        hits: &mut UiHitMap,
    ) {
        let start = (self.atlas.active + 1).saturating_sub(area.height as usize);
        for (i, p) in self
            .atlas
            .projects
            .iter()
            .enumerate()
            .skip(start)
            .take(area.height as usize)
        {
            let r = row(area, (i - start) as u16);
            let ink = color(self.inks.tracks[i]);
            let active = self.atlas.active == i;
            let mut text = Line::from(vec![
                Span::styled(
                    format!(" {} ", i + 1),
                    if active { badge(theme, ink) } else { bold(ink) },
                ),
                Span::styled(format!(" {:<11}", p.mission.id), bold(theme.fg_bright)),
            ]);
            if r.width >= 42 && text.width() + 25 <= r.width as usize {
                text.push_span(Span::styled(
                    format!(" {:<10}", p.mission.company),
                    fg(theme.fg_muted),
                ));
            }
            if r.width >= 34 {
                let budget = (r.width as usize).saturating_sub(text.width() + 6);
                text.push_span(Span::styled(
                    format!(" {}", self.relation(i, budget)),
                    fg(ink),
                ));
            }
            two_ends(
                frame,
                r,
                text,
                Line::styled(format!("{}%", pct(p)), bold(ink)),
            );
            hits.register(r, AppAction::FocusProject(i));
        }
    }

    pub(super) fn labels(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: &ThemePalette,
        hits: &mut UiHitMap,
        tips: &[Tip; PROJECT_COUNT],
    ) {
        for (i, &tip) in tips.iter().enumerate() {
            let p = &self.atlas.projects[i];
            let selected = self.atlas.active == i;
            let r = tip.label;
            let ink = self.inks.tracks[i];
            let accent = color(ink);
            let base = color(mix_rgb(
                self.inks.paper,
                ink,
                if selected { 0.11 } else { 0. },
            ));
            frame.render_widget(ratatui::widgets::Clear, r);
            band(frame, r, base);
            let number = if selected {
                badge(theme, accent)
            } else {
                bold(accent)
            };
            let name = Line::from(vec![
                Span::styled(
                    if r.width < 20 {
                        (i + 1).to_string()
                    } else {
                        format!(" {} ", i + 1)
                    },
                    number,
                ),
                Span::styled(
                    format!(" {}", p.mission.id),
                    bold(if selected { accent } else { theme.fg_bright }),
                ),
            ]);
            two_ends(
                frame,
                row(r, 0),
                name,
                Line::styled(format!("{}%", pct(p)), bold(accent)),
            );
            let (status, tint) = state(p, theme);
            let org = if r.height == 2 {
                self.relation(
                    i,
                    (r.width as usize).saturating_sub(display_width(status) + 1),
                )
            } else {
                p.mission.company.clone()
            };
            two_ends(
                frame,
                row(r, 1),
                Line::styled(org, fg(theme.fg_muted)),
                Line::styled(status, bold(tint)),
            );
            if r.height >= 3 {
                write(
                    frame,
                    row(r, 2),
                    Line::styled(self.relation(i, r.width.into()), bold(accent)),
                );
            }
            if r.height == 5 {
                let (what, who) = if let Some(r) = p.repair {
                    (r.delivery.file.to_owned(), r.handle.to_string())
                } else if let Some(job) = p.review {
                    let [from, to] = job.handoff().map(|id| id.map_or("CI", |j| p.handle(j)));
                    (format!("{from} →"), to.to_owned())
                } else if let Some(link) = p.waiting_for {
                    ("Await".to_string(), link.file.to_owned())
                } else if p.progress >= 1. {
                    (format!("v{} → main", p.release), "✓".to_string())
                } else {
                    (p.task.short.to_string(), format!("{} live", p.running))
                };
                two_ends(
                    frame,
                    row(r, 3),
                    Line::styled(what, fg(theme.fg)),
                    Line::styled(
                        who,
                        fg(if p.waiting_for.is_some() {
                            tint
                        } else {
                            theme.fg
                        }),
                    ),
                );
            }
            if r.height >= 4 && p.blocked > 0 {
                two_ends(
                    frame,
                    row(r, r.height - 1),
                    Line::styled(format!("{} BLOCKED", p.blocked), bold(theme.warn)),
                    Line::styled(format!("{}/{}", p.completed, p.total), fg(theme.fg_muted)),
                );
            } else if r.height >= 4 {
                let extra = if r.width >= 23 { " tasks" } else { "" };
                let n = r.width as usize - 8 - extra.len();
                let lit = (p.progress * n as f32).round() as usize;
                let meter = Line::from(vec![
                    Span::styled("━".repeat(lit), bold(accent)),
                    Span::styled("─".repeat(n - lit), fg(theme.border_muted)),
                ]);
                two_ends(
                    frame,
                    row(r, r.height - 1),
                    meter,
                    Line::styled(
                        format!("{}/{}{extra}", p.completed, p.total),
                        fg(theme.fg_muted),
                    ),
                );
            }
            hits.register(r, AppAction::FocusProject(i));
            hits.register(
                Rect::new(tip.x - 3, tip.y - 1, 7, 3),
                AppAction::FocusProject(i),
            );
        }

        for (order, root) in self.roots().enumerate() {
            let active = self.world.branches[self.atlas.active].root == root;
            let ink = color(self.inks.tracks[root]);
            let name = self.atlas.projects[root].mission.company.to_uppercase();
            let slots: Vec<_> = (0..PROJECT_COUNT)
                .filter(|&i| self.world.branches[i].root == root)
                .collect();
            let target = slots
                .iter()
                .copied()
                .find(|&i| active && i > self.atlas.active)
                .unwrap_or(root);
            let w = area.width / self.atlas.orgs as u16;
            let mut label = format!(" {name} ");
            if display_width(&label) + 1 + 2 * slots.len() <= w as usize {
                label.push('·');
                for &slot in &slots {
                    label.push_str(&format!(" {}", slot + 1));
                }
            }
            let len = (display_width(&label) as u16).min(w);
            let x = self.root_x(area, order).saturating_sub(len / 2);
            let r = Rect::new(x, area.bottom() - 1, len, 1);
            let style = if active {
                badge(theme, ink)
            } else {
                bold(ink).bg(color(self.inks.paper))
            };
            write(frame, r, Line::styled(label, style));
            hits.register(r, AppAction::FocusProject(target));
        }
    }

    pub(super) fn crossing(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: &ThemePalette,
        hits: &mut UiHitMap,
        extended: bool,
    ) {
        let atlas = self.atlas;
        let gold = color(self.inks.gold);
        band(frame, area, theme.panel_bg);
        if !extended && atlas.completed_at.is_some() {
            let text = Line::from(vec![
                Span::styled(" RELEASED ", badge(theme, theme.ok)),
                Span::styled(format!("  {} ", atlas.scene.outcome), bold(theme.fg_bright)),
            ]);
            write(frame, area, text);
            return;
        }
        let Some(path) = self.world.spotlight.map(|i| self.world.paths[i]) else {
            let p = &atlas.projects[atlas.active];
            let text = Line::from(vec![
                Span::styled(
                    " SOLO ",
                    badge(theme, color(self.inks.tracks[atlas.active])),
                ),
                Span::styled(
                    format!(
                        "  {}  ·  Independent release  ·  {}",
                        p.mission.id, p.mission.sprint_goal
                    ),
                    fg(theme.fg_bright),
                ),
            ]);
            write(frame, area, text);
            return;
        };
        let d = path.delivery;
        let to = &atlas.projects[d.to];
        let from = &atlas.projects[d.from];
        let source = self.world.branches[d.from];
        let dest = self.world.branches[d.to];
        let (state, ink) = handoffs::delivery_label(d, atlas, theme, area.width < 70);
        let role = if d.repair().is_some() {
            "REPAIR"
        } else if dest.incoming > 1 && (d.to == atlas.active || source.outgoing < 2) {
            "JOIN"
        } else if source.outgoing > 1 {
            "FORK"
        } else if source.incoming > 0 {
            "RELAY"
        } else {
            "LINK"
        };
        let mut line = Line::from(Span::styled(
            format!(" {role} "),
            badge(
                theme,
                if d.repair().is_some() {
                    theme.warn
                } else {
                    gold
                },
            ),
        ));
        let version = match d.revision {
            Some(v) if d.state != DeliveryState::Waiting && area.width >= 74 => format!(" v{v}"),
            _ => String::new(),
        };
        // Fall back to the same branch numbers used on the tree. Keep both
        // ends visible together, including when the repair label grows.
        let file = format!("{}{version}", d.file);
        let space = if area.width >= 74 { " " } else { "" };
        let arrow = format!("{space} → {space}");
        let room = (area.width as usize).saturating_sub(
            line.width()
                + display_width(&file)
                + display_width(&state)
                + 2 * display_width(&arrow)
                + 5,
        );
        let names = display_width(&from.mission.id) + display_width(&to.mission.id);
        let companies = display_width(&from.mission.company) + display_width(&to.mission.company);
        let [sender, receiver] = atlas.endpoints(d);
        let handles = [from.handle(sender.1), to.handle(receiver.1)];
        let actors = display_width(handles[0]) + display_width(handles[1]) + 2;
        let show_actors = area.width >= 108 && names + actors <= room;
        let endpoint = |p: &ProjectSummary<'_>, slot: usize| {
            if area.width >= 126 && names + companies + 2 + actors <= room {
                format!("{}/{}", p.mission.company, p.mission.id)
            } else if names <= room {
                p.mission.id.clone()
            } else {
                (slot + 1).to_string()
            }
        };
        line.push_span(Span::styled(
            format!(" {}", endpoint(from, d.from)),
            bold(color(self.inks.tracks[d.from])),
        ));
        let sender_x = area.x + line.width() as u16 + 1;
        if show_actors {
            line.push_span(Span::styled(format!(" {}", handles[0]), fg(theme.fg)));
        }
        line.push_span(Span::styled(arrow.clone(), bold(gold)));
        line.push_span(Span::styled(file, bold(theme.fg_bright)));
        line.push_span(Span::styled(arrow, bold(gold)));
        line.push_span(Span::styled(
            endpoint(to, d.to),
            bold(color(self.inks.tracks[d.to])),
        ));
        let receiver_x = area.x + line.width() as u16 + 1;
        if show_actors {
            line.push_span(Span::styled(format!(" {}", handles[1]), fg(theme.fg)));
        }
        let mut right = Line::default();
        if area.width >= 94 {
            let hint = if let Some(job) = d.repair() {
                if job.verifying() {
                    "Verifying".to_owned()
                } else {
                    format!("Next · {}", job.review())
                }
            } else if dest.incoming > 1 {
                format!(
                    "{} · {}/{} inputs received",
                    to.mission.id, dest.accepted, dest.incoming
                )
            } else if path.cross_org {
                "Cross-org".into()
            } else {
                "In-house".into()
            };
            if line.width() + display_width(&hint) + display_width(&state) + 6
                <= area.width as usize
            {
                right.push_span(Span::styled(format!("{hint}   "), fg(theme.fg_muted)));
            }
        }
        right.push_span(Span::styled(format!("{state}  "), bold(ink)));
        two_ends(frame, area, line, right);
        hits.register(
            area,
            AppAction::FocusProject(if atlas.active == d.from { d.to } else { d.from }),
        );
        if show_actors {
            for (x, (project, worker), handle) in [
                (sender_x, sender, handles[0]),
                (receiver_x, receiver, handles[1]),
            ] {
                hits.register(
                    Rect::new(x, area.y, display_width(handle) as u16, 1),
                    AppAction::FocusAssignment { project, worker },
                );
            }
        }
    }

    pub(super) fn worker(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &UiFrameContext<'_>,
        hits: &mut UiHitMap,
    ) {
        let theme = ctx.theme;
        let p = &self.atlas.projects[self.atlas.active];
        let worker = &ctx.workers[ctx.focused];
        let accent = color(self.inks.tracks[self.atlas.active]);
        let mode = if ctx.following { "FOLLOW" } else { "PIN" };
        let mut text = Line::from(Span::styled(format!(" {}  ", p.mission.id), bold(accent)));
        if area.width >= 78 {
            text.push_span(Span::styled(format!("{mode}  "), fg(theme.fg_muted)));
        }
        text.push_span(Span::styled(
            format!("#{:02} {}  ", ctx.focused + 1, worker.role.handle),
            bold(theme.fg_bright),
        ));
        if area.width >= 136 {
            text.push_span(Span::styled(
                format!("{}  ", ctx.snapshot.nodes[ctx.focused].ticket_key),
                fg(theme.fg_muted),
            ));
        }
        let (status, task, ink) = if let Some(job) = p.repair.filter(|r| r.worker == ctx.focused) {
            (job.job.label().into(), job.job.task(), theme.warn)
        } else if let Some(job) = p.review.filter(|j| j.owner() == ctx.focused) {
            (
                job.stage.label().into(),
                if job.stage == crate::sim::ReviewStage::Changes {
                    "Attach evidence for recheck"
                } else if job.reviewer.is_none() {
                    "Run automated acceptance"
                } else {
                    "Check release evidence"
                },
                theme.accent_secondary,
            )
        } else if let Some(d) = p.waiting_for.filter(|_| ctx.focused == p.receiver) {
            ("AWAIT".into(), d.file, theme.warn)
        } else if let Some(alert) = worker.alert {
            (
                alert.label().into(),
                alert.detail(),
                crate::ui::alert_color(alert, theme),
            )
        } else {
            let label = match p.workers[ctx.focused] {
                WorkerState::Done => "DONE".into(),
                WorkerState::Queued => "WAIT".into(),
                _ => format!("{} {}%", worker.phase.badge(), worker.task_progress_pct()),
            };
            (
                label,
                if area.width >= 115 {
                    worker.task.title
                } else {
                    worker.task.short
                },
                theme.fg,
            )
        };
        text.push_span(Span::styled(format!("{status}  "), bold(ink)));
        text.push_span(Span::styled(task, fg(theme.fg)));
        let mut right = Line::default();
        hits.register(area, AppAction::ToggleZoom);
        if area.width as usize >= 86 + p.total {
            right.push_span(Span::styled(
                format!("{}/{} done  ", p.completed, p.total),
                fg(theme.fg_muted),
            ));
            for i in 0..p.total {
                let (symbol, tint) = match p.workers[i] {
                    WorkerState::Done => ("◆", theme.ok),
                    WorkerState::Running => ("●", accent),
                    WorkerState::Queued => ("·", theme.fg_muted),
                    WorkerState::Attention => ("!", theme.warn),
                };
                right.push_span(Span::styled(
                    symbol,
                    if i == ctx.focused {
                        badge(theme, accent)
                    } else {
                        fg(tint)
                    },
                ));
                hits.register(
                    Rect::new(area.right() - 1 - (p.total - i) as u16, area.y, 1, 1),
                    AppAction::FocusPane(i),
                );
            }
            right.push_span(" ");
        }
        two_ends(frame, area, text, right);
    }
}
