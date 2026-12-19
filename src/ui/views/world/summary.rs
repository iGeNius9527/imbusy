//! A failed receipt cannot contribute to any of the shop totals.
use super::*;
use crate::collab::work::{CheckoutProgress, ProjectPhase};

impl Tree<'_> {
    pub(super) fn overview(
        &self,
        frame: &mut Frame,
        r: Rect,
        ctx: &UiFrameContext<'_>,
        hits: &mut UiHitMap,
    ) {
        let a = self.atlas;
        let l = self.lang;
        let t = ctx.theme;
        band(frame, r, t.panel_bg);
        let mut line = Line::raw("  ");
        let mut right = Line::default();
        if !ctx.stealth {
            let find_label = l.pick(" ! Find work ", " ! 查找任务 ");
            let find_len = display_width(find_label) as u16;
            let (fix_count, review_count) = a.actionable_projects();
            if fix_count + review_count > 0 && r.width >= 118 {
                let next_label = l.pick(" ; Next ", " ; 待办 ");
                let next_len = display_width(next_label) as u16;
                let next_tint = if fix_count > 0 {
                    t.warn
                } else {
                    t.accent_secondary
                };
                right.push_span(Span::styled(next_label, badge(t, next_tint)));
                right.push_span(" ");
                let next_x = r.right().saturating_sub(find_len + 1 + next_len);
                hits.register(
                    Rect::new(next_x, r.y, next_len, 1),
                    AppAction::NextAttention,
                );
            }
            right.push_span(Span::styled(find_label, badge(t, t.accent_primary)));
            hits.register(
                Rect::new(r.right() - find_len, r.y, find_len, 1),
                AppAction::OpenInbox,
            );
        }
        use ProjectPhase::*;
        for (state, glyph, tint) in [
            (Working, "● ", t.accent_primary),
            (Review, "◇ ", t.accent_secondary),
            (Fix, "! ", t.warn),
            (Waiting, "◷ ", t.fg),
            (Shipped, "✓ ", t.ok),
        ] {
            let count = a.count(state);
            if count == 0 && (r.width < 95 || a.projects.len() < 4) {
                continue;
            }
            let x = line.width() as u16;
            let prefix = if r.width >= 96 { glyph } else { "" };
            let label = format!("{prefix}{} {count}", l.phase(state));
            let gap = if r.width >= 110 { "    " } else { "  " };
            if line.width() + display_width(&label) + right.width() + 1 > r.width as usize {
                break;
            }
            if let Some(i) = (1..=a.projects.len())
                .map(|n| (a.active + n) % a.projects.len())
                .find(|&i| a.projects[i].phase() == state)
            {
                hits.register(
                    Rect::new(r.x + x, r.y, display_width(&label) as u16, 1),
                    AppAction::FocusProject(i),
                );
            }
            line.push_span(Span::styled(
                label,
                if count > 0 {
                    bold(tint)
                } else {
                    fg(t.fg_muted)
                },
            ));
            line.push_span(gap);
        }
        let seen = a.links.iter().filter(|d| d.accepted(a.orders)).count();
        let next = if a.links.is_empty() {
            l.pick("Independent teams", "各团队独立推进").to_owned()
        } else {
            format!(
                "│   {} {seen}/{}   {} {}",
                l.pick("Received", "已接收"),
                a.links.len(),
                l.pick("Sending", "传送中"),
                a.moving()
            )
        };
        if line.width() + right.width() + display_width(&next) + 2 <= r.width as usize
            && a.projects.len() > 1
        {
            line.push_span(Span::styled(next, fg(t.fg_muted)));
        }
        two_ends(frame, r, line, right);
    }

    pub(super) fn checkout(
        &self,
        frame: &mut Frame,
        r: Rect,
        t: &ThemePalette,
        b: CheckoutProgress,
        hits: &mut UiHitMap,
    ) {
        use crate::sim::atlas::ORDER_COUNT;
        let l = self.lang;
        let mut line = Line::styled(
            format!(
                "  {} {}   ",
                count_text(ORDER_COUNT),
                l.pick("orders", "笔订单")
            ),
            bold(color(self.inks.gold)),
        );
        let mut right = Line::default();
        if let Some(sent) = b.notified {
            right = Line::styled(
                format!("{} {}  ", ORDER_COUNT - sent, l.pick("on hold", "笔暂缓")),
                bold(t.warn),
            );
        }
        // Counts belong to the team that produced the result. Keep their
        // links live while a pending count is still shown as an ellipsis.
        let mut link = |id: &str, start: usize, width: usize| {
            if let Some(i) = self.atlas.projects.iter().position(|p| p.mission.id == id) {
                hits.register(
                    Rect::new(r.x + start as u16, r.y, width as u16, 1),
                    AppAction::FocusProject(i),
                );
            }
        };
        link("order-hub", 0, line.width());
        for (id, title, value) in [
            ("stock-hold", l.pick("Stock", "备货"), b.reserved),
            ("pay-guard", l.pick("Paid", "付款"), b.authorized),
            ("pick-wave", l.pick("Packed", "打包"), b.packed),
            ("label-desk", l.pick("Picked up", "揽件"), b.tracked),
            ("ship-notice", l.pick("Notified", "已通知"), b.notified),
        ] {
            let count = value.map_or_else(|| "…".to_owned(), count_text);
            let text = format!("{title} {count}");
            if line.width() + right.width() + display_width(&text) + 1 > r.width as usize {
                continue;
            }
            link(id, line.width(), display_width(&text));
            line.push_span(Span::styled(
                text,
                if value.is_some() {
                    bold(t.ok)
                } else {
                    fg(t.fg_muted)
                },
            ));
            line.push_span(if r.width > 120 { "    " } else { "  " });
        }
        two_ends(frame, r, line, right);
    }
}

fn count_text(n: u16) -> String {
    if n >= 1000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        n.to_string()
    }
}
