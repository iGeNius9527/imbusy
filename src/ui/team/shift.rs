//! One balance for both views. The report freezes the clock so a reader
//! can select an earlier second and reproduce either plotted value.
use super::*;
use crate::{
    content::Language,
    local::{Ledger, Plan, Sample},
    ui::truncate_to_width,
};

pub(crate) fn strip(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
) -> u16 {
    let s = ctx.snapshot;
    if let Some(dev) = s.mission.development() {
        return software_strip(frame, area, ctx, hits, dev);
    }
    let (Some(plan), Some(book)) = (&s.mission.local, s.atlas.as_ref().and_then(|a| a.ledger))
    else {
        return 0;
    };
    if area.height < 9 {
        return 0;
    }
    let t = ctx.theme;
    let l = s.lang;
    let p = book.latest();
    let rows = if area.height >= 15 { 2 } else { 1 };
    let band = Rect {
        height: rows,
        ..area
    };
    let unit = plan.unit(l);
    fill(frame, band, t.composer_bg);
    hits.register(band, AppAction::ToggleZoom);
    balance(frame, row(area, 0), t, l, unit, p, !ctx.stealth);
    if rows == 1 {
        return rows;
    }
    let mut bar = Bar::new(row(area, 1), hits);
    if area.width >= 100 {
        let batch = if l == Language::Zh {
            format!("  第 {} 批    ", book.batch)
        } else {
            format!("  Batch {}    ", book.batch)
        };
        bar.text(batch, strong(t.fg_bright));
    }
    let caption = format!("  {} {}   ", l.pick("Logged", "已登记"), p.logged);
    bar.text(caption, strong(t.accent_primary));
    if area.width >= 49 {
        let scale = l.pick("  1s per bar  ", "  每格 1 秒  ");
        let half = if area.width >= 68 { 2 } else { 1 };
        let check = format!("    {} {}   ", l.pick("Checked", "已核对"), p.checked);
        let room = bar.left().saturating_sub(
            display_width(scale) + if half == 2 { display_width(&check) } else { 0 },
        );
        let n = (room / half).min(48);
        for verified in [false, true].into_iter().take(half) {
            if verified {
                bar.text(&check, strong(t.ok));
            }
            let h = book.history();
            let first = h.len().saturating_sub(n);
            let chart: String = h
                .iter()
                .skip(first)
                .map(|v| {
                    let value = if verified { v.checked } else { v.logged };
                    ['·', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█']
                        [(8 * value).div_ceil(p.total) as usize]
                })
                .collect();
            bar.text("·".repeat(n.saturating_sub(h.len())), fg(t.border_muted));
            bar.text(chart, fg(if verified { t.ok } else { t.accent_primary }));
        }
        bar.text(scale, fg(t.fg_muted));
    } else {
        bar.text(l.pick("Enter details", "Enter 详情"), fg(t.fg));
    }
    bar.paint(frame);
    rows
}

/// Only fixed dictionary entries and counters from the simulator can
/// appear here. Keep the provenance label visible in both main modes.
fn software_strip(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    dev: crate::local::Software,
) -> u16 {
    if area.height < 8 || area.width < 35 {
        return 0;
    }
    let s = ctx.snapshot;
    let t = ctx.theme;
    let l = s.lang;
    let source = s
        .mission
        .local
        .as_ref()
        .and_then(|p| p.detection.as_ref())
        .filter(|d| d.origin == crate::local::Origin::Git);
    let r = row(area, 0);
    fill(frame, r, t.composer_bg);
    let mut bar = Bar::new(r, hits);
    let badge = if source.is_some() {
        l.pick(" Git · Masked ", " Git · 已脱敏 ")
    } else {
        l.pick(" Software ", " 软件开发 ")
    };
    bar.link(badge, tag(t, t.accent_secondary), AppAction::OpenLocal);
    let category = dev.intent.label(l);
    let label_with_stack = if dev.stack == crate::local::Stack::General {
        category.to_owned()
    } else {
        format!("{} · {category}", dev.stack.label())
    };
    let context = source
        .filter(|d| d.software == Some(dev))
        .map_or_else(|| label_with_stack.clone(), |d| d.clues(l));
    let (patch, file) = s.mission.work_sample(ctx.workers[ctx.focused].role);
    let title = l.pick("Sample patch", "模拟补丁");
    let totals = format!("  +{} −{}  ", patch.added, patch.removed);
    let summary = format!("   {title}  {file}{totals}");
    let short = format!("  {}  {file}  ", l.pick("Sample", "模拟文件"));
    let minimum = category;
    let space = bar.left().saturating_sub(2);
    let right = if ctx.zoomed {
        if !ctx.stealth && area.width >= 70 {
            l.pick("   L  Customize  ", "   L  调整模拟内容  ")
        } else {
            ""
        }
    } else if display_width(&summary) + display_width(&label_with_stack) <= space {
        summary.as_str()
    } else if display_width(&short) + display_width(minimum) <= space {
        short.as_str()
    } else {
        l.pick(" Simulated ", " 模拟 ")
    };
    let available = space.saturating_sub(display_width(right));
    let label = [context.as_str(), label_with_stack.as_str(), minimum]
        .into_iter()
        .find(|label| display_width(label) <= available)
        .unwrap_or(minimum);
    bar.text(
        format!("  {}", truncate_to_width(label, available)),
        strong(t.fg_bright),
    );
    bar.text(
        " ".repeat(bar.left().saturating_sub(display_width(right))),
        fg(t.fg),
    );
    let action = if ctx.zoomed {
        AppAction::OpenLocal
    } else {
        AppAction::ToggleZoom
    };
    bar.link(right, strong(t.accent_primary), action);
    bar.paint(frame);
    1
}

fn balance(
    frame: &mut Frame,
    r: Rect,
    t: &ThemePalette,
    l: Language,
    unit: &str,
    p: Sample,
    hint: bool,
) {
    let wide = r.width >= 68;
    let qty = format!(" {} {} ", p.total, unit);
    let mut line = Line::from(Span::styled(qty, tag(t, t.accent_secondary)));
    let parts = [
        (
            l.pick("Checked", "已核对"),
            l.pick("OK", "已核"),
            p.checked,
            t.ok,
        ),
        (
            l.pick("Pending", "待复核"),
            l.pick("Wait", "待核"),
            p.pending(),
            t.warn,
        ),
        (
            l.pick("Unstarted", "未开始"),
            l.pick("Left", "未动"),
            p.untouched(),
            t.fg_muted,
        ),
    ];
    let short = parts
        .iter()
        .map(|(name, _, v, _)| display_width(name) + 3 + v.to_string().len())
        .sum::<usize>()
        + line.width()
        > r.width as usize;
    for (name, brief, value, color) in parts {
        let gap = if short {
            " "
        } else if r.width >= 122 {
            "     "
        } else {
            "  "
        };
        line.push_span(Span::styled(
            format!("{gap}{} ", if short { brief } else { name }),
            fg(t.fg),
        ));
        line.push_span(Span::styled(value.to_string(), strong(color)));
    }
    let button = if wide && hint {
        l.pick("  Enter details  ", "  Enter 读数  ")
    } else {
        ""
    };
    let free = (r.width as usize).saturating_sub(line.width() + display_width(button));
    if free >= 15 {
        let width = (free - 5).min(58);
        let checked = (width * p.checked as usize) / p.total as usize;
        let logged = (width * p.logged as usize) / p.total as usize;
        line.push_span(Span::raw("   "));
        for (len, c) in [
            (checked, t.ok),
            (logged - checked, t.warn),
            (width - logged, t.border_muted),
        ] {
            line.push_span(Span::styled("━".repeat(len), strong(c)));
        }
    }
    if line.width() + display_width(button) <= r.width as usize {
        line.push_span(Span::raw(
            " ".repeat(r.width as usize - line.width() - display_width(button)),
        ));
        line.push_span(Span::styled(button, strong(t.accent_primary)));
    }
    frame.render_widget(fit(line, r.width as usize), r);
}

pub(crate) fn report(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    plan: &Plan,
    book: &Ledger,
) {
    let s = ctx.snapshot;
    let l = s.lang;
    let t = ctx.theme;
    let p = plan.profile;
    let unit = plan.unit(l);
    let at = ctx.sample.min(book.history().len() - 1);
    let point = book.history()[at];
    let h = area.height;
    let w = area.width as usize;
    let title = row(area, 0);
    fill(frame, title, t.header_bg);
    let mut head = Bar::new(title, hits);
    head.text(l.pick(" DEMO ", " 模拟 "), tag(t, t.warn));
    head.text(
        format!(
            "  {}  ",
            truncate_to_width(
                plan.title(l),
                w.saturating_sub(if w >= 62 { 49 } else { 20 }).max(6)
            )
        ),
        strong(t.fg_bright),
    );
    if w >= 62 {
        head.text(
            if l == Language::Zh {
                format!("第 {} 批   ", book.batch)
            } else {
                format!("Batch {}   ", book.batch)
            },
            fg(t.fg),
        );
        head.text(
            l.pick("Frozen sample", "回看读数"),
            strong(t.accent_secondary),
        );
    }
    let stamp = format!(
        "  {:02}:{:02}.{:02}  ",
        point.second / 60,
        point.second % 60,
        point.centisecond
    );
    head.text(
        " ".repeat(head.left().saturating_sub(stamp.len())),
        fg(t.fg),
    );
    head.text(stamp, tag(t, t.accent_primary));
    head.paint(frame);
    let r = row(area, 1);
    fill(frame, r, t.composer_bg);
    balance(frame, r, t, l, unit, point, false);
    let footer = row(area, h - 1);
    fill(frame, footer, t.footer_bg);
    let mut keys = Bar::new(footer, hits);
    keys.link(
        l.pick(" Esc back ", " Esc 返回 "),
        tag(t, t.accent_primary),
        AppAction::ToggleZoom,
    );
    keys.link(
        l.pick("   ←→ time", "   ←→ 回看"),
        strong(t.fg_bright),
        AppAction::InspectSample(at.saturating_sub(1)),
    );
    keys.link(
        l.pick("   ↑↓ task", "   ↑↓ 任务"),
        strong(t.fg_bright),
        AppAction::CycleFocus { reverse: false },
    );
    if w >= 60 {
        keys.link(
            l.pick("   Home first", "   Home 最早"),
            fg(t.fg),
            AppAction::InspectSample(0),
        );
        keys.link(
            l.pick("   End latest", "   End 最新"),
            fg(t.fg),
            AppAction::InspectSample(usize::MAX),
        );
    }
    if w >= 74 {
        keys.link(
            l.pick("   I 中文", "   I EN"),
            fg(t.fg),
            AppAction::ToggleLanguage,
        );
    }
    keys.paint(frame);

    let equation = if l == Language::Zh {
        format!(
            "  {} {} = {} 已核对 + {} 待复核 + {} 未开始",
            point.total,
            unit,
            point.checked,
            point.pending(),
            point.untouched()
        )
    } else {
        format!(
            "  {} {} = {} checked + {} pending + {} unstarted",
            point.total,
            unit,
            point.checked,
            point.pending(),
            point.untouched()
        )
    };
    frame.render_widget(
        fit(Line::styled(equation, strong(t.fg_bright)), w),
        row(area, 2),
    );
    let y = if h >= 14 && w >= 46 {
        let chart_height = (h.saturating_sub(14) / 2).clamp(2, 10);
        let chart = Rect::new(area.x, area.y + 3, area.width, chart_height * 2 + 1);
        draw_series(frame, chart, ctx, hits, book, at);
        3 + chart.height
    } else {
        let logged = format!(
            "  {} {} + {} = {} {}",
            l.pick("Logged", "已登记"),
            point.checked,
            point.pending(),
            point.logged,
            unit
        );
        frame.render_widget(
            fit(Line::styled(logged, strong(t.accent_primary)), w),
            row(area, 3),
        );
        4
    };
    let space = (h - 1).saturating_sub(y);
    let notes = if space >= 8 {
        (space - 6).clamp(3, 5)
    } else if space >= 4 {
        1
    } else {
        0
    };
    let task_height = (space - notes).min(7);
    if task_height > 0 {
        let task = Rect::new(area.x, area.y + y, area.width, task_height);
        super::focus(frame, task, ctx, hits);
    }
    if notes == 0 {
        return;
    }
    let mut pos = y + task_height;
    let mut note = |key: &str, body: &str, c: Color| {
        if pos >= h - 1 {
            return;
        }
        let r = row(area, pos);
        let line = Line::from(vec![
            Span::styled(format!("  {key}    "), strong(c)),
            Span::styled(body.to_string(), fg(t.fg)),
        ]);
        frame.render_widget(fit(line, w), r);
        pos += 1;
    };
    if notes >= 3 {
        note(
            l.pick("Calculation", "如何计算"),
            l.pick(
                "Batch size × peak task progress, rounded down. Retries count once.",
                "本批总量 × 该任务达到过的最高进度，向下取整，重试不重复计数。",
            ),
            t.ok,
        );
    }
    if notes >= 3 {
        let origin = if let Some(d) = &plan.detection {
            format!("{}   ·   {}", d.origin.name(l), d.clues(l))
        } else if !plan.checklist.is_empty() {
            l.pick("Your list supplies task names", "任务名称取自自选清单")
                .to_owned()
        } else {
            p.name(l).to_owned()
        };
        note(l.pick("Source", "工作来源"), &origin, t.accent_secondary);
    }
    note(
        l.pick("Simulation", "模拟说明"),
        l.pick(
            "Simulated quantities only. No figures from the input file.",
            "数量均为模拟数据，不使用原表中的数字。",
        ),
        t.accent_primary,
    );
    if notes >= 4 && s.incident().is_some() {
        note(l.pick("Fix", "处理方式"), p.fix(l), t.warn);
    }
    if notes >= 4 {
        note(l.pick("Evidence", "核对凭证"), p.proof(l), t.ok);
    }
}

fn draw_series(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    book: &Ledger,
    at: usize,
) {
    use ratatui::{
        symbols::Marker,
        widgets::canvas::{Canvas, Line as Stroke, Points},
    };
    let s = ctx.snapshot;
    let l = s.lang;
    let t = ctx.theme;
    let h = area.height / 2;
    let label = if area.width >= 80 { 26 } else { 19 };
    let width = area.width - label - 2;
    let data = book.history();
    let span = (width as usize).min(data.len());
    let start = (at.saturating_sub(span / 2)).min(data.len() - span);
    let last = start + span - 1;
    let point = data[at];
    let owners = book.owners;
    let to_col =
        |i: usize| ((i - start) * usize::from(width - 1) / span.saturating_sub(1).max(1)) as u16;
    for (i, (title, hue, qty, pct)) in [
        (
            l.pick("Logged", "已登记"),
            t.accent_primary,
            point.logged,
            point.log_pct,
        ),
        (
            l.pick("Checked", "已核对"),
            t.ok,
            point.checked,
            point.check_pct,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let box_r = Rect::new(area.x, area.y + h * i as u16, area.width, h);
        let bg = if i == 0 { t.panel_bg } else { t.composer_bg };
        fill(frame, box_r, bg);
        let owner = owners[i];
        let name = if label >= 24 {
            format!("  {title}   {qty}")
        } else {
            format!(" {title} {qty}")
        };
        let lines = [
            (name, strong(hue)),
            (format!("  {} × {}%", point.total, pct), fg(t.fg_bright)),
            (format!("  {}", l.actor(s.mission, owner)), strong(t.fg)),
            (format!("  {}", l.task(s.mission, owner)), fg(t.fg_muted)),
        ];
        let origin = Rect {
            width: label - 1,
            ..box_r
        };
        for (y, (text, style)) in lines.into_iter().take(h as usize).enumerate() {
            frame.render_widget(
                fit(Line::styled(text, style), label as usize - 1),
                row(origin, y as u16),
            );
        }
        hits.register(origin, AppAction::FocusPane(owner));
        let plot = Rect::new(box_r.x + label, box_r.y, width, h);
        let xy = |j: usize| {
            let q = data[j];
            (
                f64::from(to_col(j)),
                f64::from(if i == 0 { q.logged } else { q.checked }),
            )
        };
        let ymax = f64::from(point.total);
        let xmax = f64::from(width - 1);
        let graph = Canvas::default()
            .background_color(bg)
            .marker(Marker::Braille)
            .x_bounds([0., xmax])
            .y_bounds([0., ymax])
            .paint(|c| {
                for v in [0., ymax / 2., ymax] {
                    c.draw(&Stroke {
                        x1: 0.,
                        x2: xmax,
                        y1: v,
                        y2: v,
                        color: t.border_muted,
                    });
                }
                c.layer();
                for j in start..last {
                    let (x1, y1) = xy(j);
                    let (x2, y2) = xy(j + 1);
                    c.draw(&Stroke {
                        x1,
                        y1,
                        x2,
                        y2,
                        color: hue,
                    });
                }
                c.draw(&Points {
                    coords: &[xy(at)],
                    color: hue,
                });
            });
        frame.render_widget(graph, plot);
        // Use the same integer grid for input and rendering, including a
        // single sample, a long batch and the rightmost edge.
        let mut j = start;
        for x in 0..width {
            while j < last
                && x >= to_col(j).midpoint(to_col(j + 1)) + (to_col(j + 1) - to_col(j)) % 2
            {
                j += 1;
            }
            let target = Rect::new(plot.x + x, plot.y, 1, h);
            hits.register(target, AppAction::InspectSample(j));
        }
        let x = plot.x + to_col(at);
        for y in plot.y..plot.bottom() {
            let cell = &mut frame.buffer_mut()[(x, y)];
            cell.set_bg(t.header_bg).set_fg(hue);
            if cell.symbol() == " " {
                cell.set_symbol("┊");
            }
        }
        let top = (qty * u32::from(h - 1) + point.total / 2) / point.total;
        frame.buffer_mut()[(x, plot.bottom() - 1 - top as u16)]
            .set_symbol("●")
            .set_style(strong(hue));
    }
    let axis = row(area, area.height - 1);
    let clock = |j: usize| format!("{:02}:{:02}", data[j].second / 60, data[j].second % 60);
    frame.render_widget(
        Line::styled(
            l.pick("  Batch time · 1s", "  批次用时 · 每秒"),
            fg(t.fg_muted),
        ),
        axis,
    );
    let mut mark = |col: u16, text: String, c| {
        frame.render_widget(
            Line::styled(text, strong(c)),
            Rect::new(axis.x + label + col, axis.y, width - col, 1),
        )
    };
    if to_col(at) >= 9 {
        mark(0, clock(start), t.fg_muted);
    }
    if width - to_col(at) >= 10 && last > at {
        mark(width - 5, clock(last), t.fg_muted);
    }
    mark(
        to_col(at).saturating_sub(2).min(width - 5),
        clock(at),
        t.fg_bright,
    );
}
