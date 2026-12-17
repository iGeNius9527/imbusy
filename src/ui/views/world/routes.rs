//! The two groups of handoffs keep the same reading order while work moves.
use super::*;
use crate::sim::atlas::Delivery;

pub(crate) fn route_status(
    l: crate::content::Language,
    d: Delivery,
    atlas: &AtlasSnapshot<'_>,
    t: &ThemePalette,
) -> (String, Color) {
    use DeliveryState::*;
    match d.state {
        Waiting => (l.pick("Waiting", "待发送").into(), t.fg_muted),
        InTransit(ms) => (
            format!("{} {}%", l.pick("Sending", "发送中"), ms * 100 / TRANSIT_MS),
            t.accent_primary,
        ),
        Repairing(job) => (
            if job.verifying() {
                l.pick("Checking", "复核中")
            } else {
                l.pick("Fixing", "修正中")
            }
            .into(),
            t.warn,
        ),
        Received if !d.accepted(atlas.orders) => (l.pick("Check", "待核对").into(), t.warn),
        Received => (l.pick("Received", "已收到").into(), t.ok),
        Integrated => (l.pick("Done", "已完成").into(), t.ok),
    }
}

impl Tree<'_> {
    pub(super) fn routes(
        &self,
        frame: &mut Frame,
        area: Rect,
        t: &ThemePalette,
        hits: &mut UiHitMap,
        tips: &[Tip],
    ) {
        let count = self.world.paths.len();
        if area.width < 76 || area.height < 18 {
            return;
        }
        let a = self.atlas;
        let l = self.lang;
        let base = tips
            .iter()
            .map(|tip| tip.label.bottom())
            .max()
            .unwrap_or(area.y);
        let cols = if count < 2 { 1 } else { 2 };
        let rows = count.div_ceil(cols as usize) as u16;
        let wide = area.width >= 116;
        let column_w = if cols == 1 {
            (area.width - 6).min(70)
        } else {
            (area.width / 2 - 5).min(69)
        };
        let y = area.bottom() - rows.max(1) - if area.height >= 25 { 4 } else { 2 };
        if y < base {
            return;
        }
        let paper = color(self.inks.paper);
        let pad = |s: &str, w: usize| {
            let shown = crate::ui::truncate_to_width(s, w);
            let gap = w.saturating_sub(display_width(&shown));
            format!("{shown}{}", " ".repeat(gap))
        };
        if count == 0 {
            if area.height >= 23 && a.projects.len() > 1 {
                let r = row(area, y - area.y);
                let hint = l.pick(
                    "Each team can finish without waiting for the others",
                    "三个团队独立完成各自的准备工作，无需等待其他团队",
                );
                let ink = color(self.inks.gold);
                frame.render_widget(
                    Line::styled(format!("  {hint}  "), bold(ink).bg(paper)).centered(),
                    r,
                );
            }
            return;
        }
        for (i, p) in self.world.paths.iter().enumerate() {
            let d = p.delivery;
            let left = i < rows as usize;
            let x = if cols == 1 {
                area.x + (area.width - column_w) / 2
            } else if left {
                area.x + 1
            } else {
                area.right() - column_w - 1
            };
            let r = Rect::new(x, y + i as u16 % rows, column_w, 1);
            let show_both = wide || cols == 1;
            let near = [d.from, d.to].contains(&a.active);
            let item = if !(wide || cols == 1)
                && d.file == "track.csv"
                && l == crate::content::Language::En
            {
                "Tracking"
            } else {
                l.file(d.file)
            };
            let name = |i: usize| l.project(a.projects[i].mission);
            let hue = |i: usize| color(self.inks.tracks[i]);
            let tint = |i: usize| if near { bold(hue(i)) } else { fg(hue(i)) };
            let mut line = Line::default();
            let marker = if Some(i) == self.world.spotlight {
                "▸ "
            } else {
                "  "
            };
            line.push_span(Span::styled(marker, bold(t.fg_bright)));
            if show_both {
                line.push_span(Span::styled(pad(name(d.from), 9), tint(d.from)));
            } else {
                line.push_span(Span::styled(pad(item, 11), tint(d.from)));
            }
            line.push_span(Span::styled(" → ", fg(t.fg_muted)));
            line.push_span(Span::styled(pad(name(d.to), 9), tint(d.to)));
            if show_both {
                line.push_span(Span::styled(
                    format!("  {item}"),
                    if near { bold(t.fg_bright) } else { fg(t.fg) },
                ));
            }
            if i % rows as usize == 0 && y > base + 1 && area.height >= 24 {
                let head = Rect::new(x, y - 1, column_w, 1);
                let source = l.pick("From", "来自");
                let dest = l.pick("To", "交给");
                let file = l.pick("Handoff", "交接内容");
                let text = if show_both {
                    format!("  {}   {}  {file}", pad(source, 9), pad(dest, 9))
                } else {
                    format!("  {}   {dest}", pad(file, 11))
                };
                band(frame, head, paper);
                two_ends(
                    frame,
                    head,
                    Line::styled(text, bold(t.fg_muted)),
                    Line::styled(l.pick("Status ", "状态 "), fg(t.fg_muted)),
                );
            }
            band(frame, r, paper);
            let (status, ink) = route_status(self.lang, d, self.atlas, t);
            two_ends(
                frame,
                r,
                line,
                Line::styled(format!("{status} "), bold(ink)),
            );
            hits.register(
                r,
                AppAction::FocusProject(if d.to == a.active { d.from } else { d.to }),
            );
            hits.register(
                Rect::new(x + 2, r.y, if show_both { 9 } else { 11 }, 1),
                AppAction::FocusProject(d.from),
            );
            hits.register(
                Rect::new(x + if show_both { 14 } else { 16 }, r.y, 9, 1),
                AppAction::FocusProject(d.to),
            );
        }
    }

    pub(super) fn crossing(
        &self,
        frame: &mut Frame,
        r: Rect,
        t: &ThemePalette,
        hits: &mut UiHitMap,
        _: bool,
    ) {
        let l = self.lang;
        let a = self.atlas;
        band(frame, r, t.composer_bg);
        let Some(i) = self.world.spotlight else {
            let p = &a.projects[a.active];
            let label = l.pick("Independent", "独立项目");
            write(
                frame,
                r,
                Line::from(vec![
                    Span::styled(format!(" {label} "), badge(t, t.accent_secondary)),
                    Span::styled(format!("  {}", l.goal(p.mission)), fg(t.fg_bright)),
                ]),
            );
            return;
        };
        let d = self.world.paths[i].delivery;
        let (status, tint) = route_status(self.lang, d, self.atlas, t);
        let mut line = Line::default();
        let pairs = a.endpoints(d);
        let names = pairs.map(|(idx, worker)| {
            let m = a.projects[idx].mission;
            format!("{} · {}", l.project(m), l.actor(m, worker))
        });
        let full = names.iter().map(|s| display_width(s)).sum::<usize>()
            + display_width(l.file(d.file))
            + display_width(&status)
            + 13
            <= r.width as usize;
        line.push_span("  ");
        for (j, (project, worker)) in pairs.into_iter().enumerate() {
            if j == 1 {
                line.push_span(Span::styled(
                    format!("  →  {}  →  ", l.file(d.file)),
                    bold(t.fg_bright),
                ));
            }
            let label = if full {
                names[j].clone()
            } else {
                l.project(a.projects[project].mission).to_owned()
            };
            let x = r.x + line.width() as u16;
            let w = display_width(&label) as u16;
            line.push_span(Span::styled(label, bold(color(self.inks.tracks[project]))));
            if x + w <= r.right() {
                hits.register(
                    Rect::new(x, r.y, w, 1),
                    AppAction::FocusAssignment { project, worker },
                );
            }
        }
        two_ends(
            frame,
            r,
            line,
            Line::styled(format!(" {status}  "), bold(tint)),
        );
    }
}
