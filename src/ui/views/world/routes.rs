//! Each file keeps a fixed place underneath its branches. A route can
//! be followed in either direction without opening an agent terminal.
use super::*;

impl Tree<'_> {
    pub(super) fn routes(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: &ThemePalette,
        hits: &mut UiHitMap,
        tips: &[Tip; PROJECT_COUNT],
    ) {
        let count = self.world.paths.len();
        if count == 0 || area.width < 76 || area.height < 18 {
            return;
        }
        let split = if count == 3 { 2 } else { count / 2 };
        let rows = count.max(2).div_ceil(2) as u16;
        let y = tips[0].label.bottom().max(tips[3].label.bottom());
        let named = area.width >= 126;
        let titles = named && area.height >= 25;
        let start = (y + 1 + u16::from(titles) + u16::from(area.height >= 36))
            .min(area.bottom() - 2 - rows);
        let width = if named {
            (area.width / 2 - 7).min(67)
        } else {
            (u32::from(area.width) * 35 / 100).min(39) as u16
        };
        let compact = width < 33;
        if titles {
            for col in [area.x + 2, area.right() - width - 2] {
                let rect = Rect::new(col, start - 1, width, 1);
                frame.render_widget(ratatui::widgets::Clear, rect);
                band(frame, rect, color(self.inks.paper));
                two_ends(
                    frame,
                    rect,
                    Line::styled(
                        format!("  {:<12}   {:<12}  FILE", "FROM", "TO"),
                        fg(theme.fg_muted),
                    ),
                    Line::styled("STATUS", fg(theme.fg_muted)),
                );
            }
        }
        for (i, path) in self.world.paths.iter().enumerate() {
            let col = if i < split {
                area.x + 2
            } else {
                area.right() - width - 2
            };
            let row = start + if i < split { i } else { i - split } as u16;
            let r = Rect::new(col, row, width, 1);
            let d = path.delivery;
            let reverse = self.atlas.active == d.to;
            let near = self.atlas.active == d.from || reverse;
            let selected = self.world.spotlight == Some(i);
            let ink = |index| color(self.inks.tracks[index]);
            let (status, tint) = match d.state {
                DeliveryState::Waiting if compact => ("WAIT".to_owned(), theme.fg_muted),
                DeliveryState::Waiting
                    if self.world.branches[d.from].incoming > 0 && !self.atlas.shipped[d.from] =>
                {
                    ("AFTER MERGE".to_owned(), theme.fg_muted)
                }
                DeliveryState::InTransit(ms) if compact => {
                    (format!("{}%", ms * 100 / TRANSIT_MS), theme.accent_primary)
                }
                DeliveryState::Repairing(job) if compact => (job.label().to_owned(), theme.warn),
                DeliveryState::Received if compact && d.accepted(self.atlas.orders) => {
                    ("READY".to_owned(), theme.ok)
                }
                _ => handoffs::delivery_label(d, self.atlas, theme, false),
            };
            frame.render_widget(ratatui::widgets::Clear, r);
            let bg = if selected {
                crate::ui::loom::mix_rgb(self.inks.paper, self.inks.tracks[d.from], 0.1)
            } else {
                self.inks.paper
            };
            band(frame, r, color(bg));
            let arrow = if path.cross_org {
                color(self.inks.gold)
            } else {
                theme.fg_muted
            };
            let spacing = if compact { "" } else { " " };
            let end = |slot: usize| {
                if named {
                    format!("{:<12}", self.atlas.projects[slot].mission.id)
                } else {
                    (slot + 1).to_string()
                }
            };
            let marker = if selected { "▸" } else { " " };
            let left = Line::from(vec![
                Span::styled(format!("{marker}{spacing}"), bold(arrow)),
                Span::styled(
                    end(d.from),
                    if near {
                        bold(ink(d.from))
                    } else {
                        fg(ink(d.from))
                    },
                ),
                Span::styled(if compact { "›" } else { " → " }, bold(arrow)),
                Span::styled(
                    end(d.to),
                    if near { bold(ink(d.to)) } else { fg(ink(d.to)) },
                ),
                Span::styled(
                    format!(" {spacing}{}", d.file),
                    if near {
                        bold(theme.fg_bright)
                    } else {
                        fg(theme.fg_muted)
                    },
                ),
            ]);
            two_ends(
                frame,
                r,
                left,
                Line::styled(status, if near { bold(tint) } else { fg(tint) }),
            );
            hits.register(
                r,
                AppAction::FocusProject(if reverse { d.from } else { d.to }),
            );
            let len = if named { 12 } else { 1 };
            hits.register(
                Rect::new(col + if compact { 1 } else { 2 }, row, len, 1),
                AppAction::FocusProject(d.from),
            );
            hits.register(
                Rect::new(
                    col + if compact {
                        3
                    } else if named {
                        17
                    } else {
                        6
                    },
                    row,
                    len,
                    1,
                ),
                AppAction::FocusProject(d.to),
            );
        }
    }

    /// Anchor status changes to the branch. A relay can start sending
    /// within a single tick of the final receipt, so keep both visible.
    pub(super) fn event(
        &self,
        frame: &mut Frame,
        area: Rect,
        theme: &ThemePalette,
        hits: &mut UiHitMap,
        tips: &[Tip; PROJECT_COUNT],
    ) {
        if area.width < 76 || area.height < 18 {
            return;
        }
        let atlas = self.atlas;
        let active = atlas.active;
        let branch = self.world.branches[active];
        let output = self.world.paths.iter().any(|p| {
            p.delivery.from == active
                && p.delivery.attempt == 1
                && matches!(p.delivery.state, DeliveryState::InTransit(_))
        });
        let joined = branch.incoming > 1
            && branch.incoming == branch.accepted
            && self
                .world
                .paths
                .iter()
                .any(|p| p.delivery.to == active && p.arrival_ms.is_some_and(|age| age < 1600));
        let fork = branch.outgoing > 1 && output;
        let fork_label = || format!("FORK {}/{}", branch.sent, branch.outgoing);
        let branch_ink = color(self.inks.tracks[active]);
        // Unrelated repairs still have the alert bar and the file row.
        let repair = atlas
            .recovery
            .filter(|r| r.slot == active || !(joined || fork));
        let (slot, text, ink) = if atlas.completed_at.is_some() {
            (
                atlas.scene.finale.unwrap_or(active),
                "6/6 SHIPPED".into(),
                theme.ok,
            )
        } else if let Some(r) = repair {
            let label = if r.job.verifying() {
                "VERIFY".to_owned()
            } else if r.job.incident.kind == crate::content::atlas::Recovery::Rollback {
                format!("{} REVOKED", self.world.branches[r.delivery.to].incoming)
            } else {
                r.job.label().to_owned()
            };
            (r.slot, label, theme.warn)
        } else if joined {
            (active, format!("JOINED {0}/{0}", branch.incoming), theme.ok)
        } else if fork {
            (active, fork_label(), branch_ink)
        } else if let Some(p) = self.world.spotlight.map(|i| self.world.paths[i])
            && matches!(p.delivery.state, DeliveryState::InTransit(_))
        {
            let d = p.delivery;
            (
                d.to,
                format!("{} → {}", d.from + 1, d.to + 1),
                color(self.inks.gold),
            )
        } else {
            return;
        };
        let tip = tips[slot];
        let gap = (area.height / 7).clamp(4, 9);
        let y = tip.y + u16::from(slot % 3 == 2);
        let mut mark = |text: String, ink, row| {
            let label = format!(" {text} ");
            let width = display_width(&label) as u16;
            let x = if slot < 3 {
                tip.x + gap
            } else {
                tip.x - gap - width
            };
            let r = Rect::new(x, row, width, 1);
            write(frame, r, Line::styled(label, badge(theme, ink)));
            hits.register(r, AppAction::FocusProject(slot));
        };
        mark(text, ink, y);
        if joined && fork && repair.is_none() && atlas.completed_at.is_none() {
            mark(fork_label(), branch_ink, y + 1);
        }
    }
}
