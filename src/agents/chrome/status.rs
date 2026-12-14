//! A compact read-only transfer meter. Waiting panes track their upstream
//! dependency and clearly name it so its progress cannot be mistaken for local work.
use super::{AgentChromeTelemetry, Ink, PersonaSpec, Row, Transfer, paint, pair};
use crate::theme::ThemePalette;

impl PersonaSpec {
    pub fn render_status(
        &self,
        tel: &AgentChromeTelemetry<'_>,
        width: u16,
        theme: &ThemePalette,
    ) -> Row {
        let p = Ink::new(self, theme);
        let (name, note, percent, ink) = match tel.transfer {
            Transfer::Queued {
                owner, progress, ..
            } => ("Upstream", owner.to_owned(), progress, p.secondary),
            Transfer::Incoming { owner, .. } => ("Receiving", owner.to_owned(), 0, p.accent),
            Transfer::Running { waiting } => (
                tel.phase_label,
                if waiting > 0 {
                    format!("{waiting} waiting")
                } else {
                    format!("{}s", tel.elapsed_secs)
                },
                tel.progress,
                p.accent,
            ),
            Transfer::Sent { recipients } => {
                ("Delivered", format!("{recipients} released"), 100, p.ok)
            }
        };
        let w = usize::from(width);
        let mut left = Row::from(vec![paint(format!(" {name} "), ink), paint(note, p.text)]);
        let right = Row::from(paint(format!("{percent:>3}% "), ink));
        let cells = w.saturating_sub(left.width() + right.width() + 3).min(24);
        if cells >= 4 {
            let fill = cells * usize::from(percent.min(100)) / 100;
            left.push_span("  ");
            left.push_span(paint("━".repeat(fill), ink));
            left.push_span(paint("·".repeat(cells - fill), p.rule));
        }
        pair(left, right, w).style(super::fg(theme.fg).bg(p.surface))
    }
}
