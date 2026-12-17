//! Count each project once, even when it has many active workers or exports.
//! A rejected file never contributes to the customer-facing totals.
use super::*;
use crate::{
    collab::work::{CheckoutProgress, ProjectPhase},
    sim::atlas::ORDER_COUNT,
};

impl Tree<'_> {
    pub(super) fn overview(
        &self,
        frame: &mut Frame,
        area: Rect,
        ctx: &UiFrameContext<'_>,
        hits: &mut UiHitMap,
    ) {
        use ProjectPhase::*;
        let t = ctx.theme;
        let w = area.width;
        let compact = w < 100;
        let a = self.atlas;
        let mut left = Line::default();
        let mut right = Line::default();
        band(frame, area, t.panel_bg);
        if w >= 113 {
            left.push_span(Span::styled("  PROJECTS   ", bold(t.fg_bright)));
        } else {
            left.push_span(" ");
        }
        for (stage, label, ink) in [
            (Working, "building", t.accent_primary),
            (Review, "review", t.accent_secondary),
            (Fix, "fixing", t.warn),
            (Waiting, "waiting", t.fg),
            (Shipped, "merged", t.ok),
        ] {
            let count = a.count(stage);
            let gap = if compact { "  " } else { "   " };
            let x = area.x + left.width() as u16;
            let text = format!("{count} {label}");
            if let Some(slot) = (1..=PROJECT_COUNT)
                .map(|i| (a.active + i) % PROJECT_COUNT)
                .find(|&i| a.projects[i].phase() == stage)
            {
                hits.register(
                    Rect::new(x, area.y, text.len() as u16, 1),
                    AppAction::FocusProject(slot),
                );
            }
            left.push_span(Span::styled(
                text,
                if count > 0 { bold(ink) } else { fg(t.fg_muted) },
            ));
            left.push_span(gap);
        }
        if w >= 94 {
            let n = a.moving();
            left.push_span(Span::styled("│  ", fg(t.border_muted)));
            left.push_span(Span::styled(
                format!("{n} in flight"),
                if n > 0 {
                    bold(t.accent_primary)
                } else {
                    fg(t.fg_muted)
                },
            ));
            if w >= 143 {
                let done = a.links.iter().filter(|d| d.accepted(a.orders)).count();
                left.push_span(Span::styled(
                    format!("   {done}/{} accepted", a.links.len()),
                    fg(t.fg_muted),
                ));
            }
        }
        if !ctx.stealth {
            if w >= 111 {
                right.push_span(Span::styled("< >", bold(t.accent_primary)));
                right.push_span(Span::styled(" trace   ", fg(t.fg)));
            }
            right.push_span(Span::styled(" ! inbox ", badge(t, t.accent_primary)));
            hits.register(
                Rect::new(area.right() - 9, area.y, 9, 1),
                AppAction::OpenInbox,
            );
            if w >= 111 {
                let x = area.right() - right.width() as u16;
                hits.register(
                    Rect::new(x, area.y, 1, 1),
                    AppAction::TraceHandoff { upstream: true },
                );
                hits.register(
                    Rect::new(x + 2, area.y, 7, 1),
                    AppAction::TraceHandoff { upstream: false },
                );
            }
        }
        two_ends(frame, area, left, right);
    }

    pub(super) fn checkout(
        &self,
        frame: &mut Frame,
        area: Rect,
        t: &ThemePalette,
        batch: CheckoutProgress,
    ) {
        let long = area.width >= 114;
        let count = |n: u16| {
            if long && n >= 1_000 {
                format!("{},{:03}", n / 1_000, n % 1_000)
            } else {
                n.to_string()
            }
        };
        let mut line = Line::styled(
            format!("  {} orders", count(ORDER_COUNT)),
            bold(color(self.inks.gold)),
        );
        for (n, short, full, join) in [
            (batch.reserved, "stock", "reserved", "→"),
            (batch.authorized, "auth", "authorized", "&"),
            (batch.packed, "packed", "packed", "→"),
            (batch.tracked, "IDs", "tracked", "→"),
            (batch.notified, "sent", "notified", "→"),
        ] {
            let label = if long { full } else { short };
            let gap = if long { "  " } else { " " };
            line.push_span(Span::styled(format!("{gap}{join}{gap}"), fg(t.fg_muted)));
            let value = n.map_or_else(|| "—".to_owned(), count);
            line.push_span(Span::styled(
                value,
                if n.is_some() {
                    bold(t.ok)
                } else {
                    fg(t.fg_muted)
                },
            ));
            line.push_span(Span::styled(
                format!(" {label}"),
                fg(if n.is_some() { t.fg_bright } else { t.fg_muted }),
            ));
        }
        if let Some(n) = batch.packed {
            let remainder = format!("{} held back  ", ORDER_COUNT - n);
            if line.width() + remainder.len() + 2 <= area.width as usize {
                two_ends(frame, area, line, Line::styled(remainder, fg(t.fg)));
                return;
            }
        }
        write(frame, area, line);
    }
}
