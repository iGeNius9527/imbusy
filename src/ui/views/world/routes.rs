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
        if count == 0 || area.width < 76 || area.height < 19 {
            return;
        }
        let split = if count == 3 { 2 } else { count / 2 };
        let rows = count.max(2).div_ceil(2) as u16;
        let y = tips[0].label.bottom().max(tips[3].label.bottom());
        let start = (y + 1 + u16::from(area.height >= 34)).min(area.bottom() - 2 - rows);
        let width = (u32::from(area.width) * 34 / 100).min(38) as u16;
        let compact = width < 33;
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
                DeliveryState::Received if compact => ("READY".to_owned(), theme.ok),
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
            let marker = if selected { "▸" } else { " " };
            let left = Line::from(vec![
                Span::styled(format!("{marker}{spacing}"), bold(arrow)),
                Span::styled((d.from + 1).to_string(), bold(ink(d.from))),
                Span::styled(format!("{spacing}→{spacing}"), bold(arrow)),
                Span::styled((d.to + 1).to_string(), bold(ink(d.to))),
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
            hits.register(
                Rect::new(col + if compact { 1 } else { 2 }, row, 1, 1),
                AppAction::FocusProject(d.from),
            );
            hits.register(
                Rect::new(col + if compact { 3 } else { 6 }, row, 1, 1),
                AppAction::FocusProject(d.to),
            );
        }
    }
}
