//! A localized walkthrough of the selected simulated change. Only the
//! fixed sample and events already produced by the worker appear here.
use super::*;
use crate::{
    local::{Intent, Profile, Software},
    sim::TaskAlert,
    ui::truncate_to_width,
};

pub(crate) fn report(
    frame: &mut Frame,
    area: Rect,
    ctx: &UiFrameContext<'_>,
    hits: &mut UiHitMap,
    dev: Software,
) {
    let s = ctx.snapshot;
    let l = s.lang;
    let t = ctx.theme;
    let h = area.height;
    let w = area.width;
    let rect = |i, height| Rect::new(area.x, area.y + i, w, height);
    let top = if h >= 14 { 2 } else { 1 };
    header(frame, rect(0, top), ctx, hits);
    let strip = shift::strip(frame, rect(top, h - top), ctx, hits);
    let first = top + strip;
    let handoff = if h >= 24 && w >= 78 {
        6
    } else if h >= 15 {
        3
    } else {
        1
    };
    focus(frame, rect(first, handoff), ctx, hits);
    let first = first + handoff;
    let mut body = rect(first, h - first - 1);
    if w >= 86 && body.height >= 9 {
        let width = (w / 3).clamp(30, 44);
        let side = Rect::new(area.right() - width, body.y, width, body.height);
        body.width -= width + 1;
        team_list(frame, side, ctx, hits);
    }
    patch(frame, body, ctx, dev);
    let keys = row(area, h - 1);
    fill(frame, keys, t.footer_bg);
    let mut bar = Bar::new(keys, hits);
    if !ctx.stealth {
        bar.link(
            l.pick(" Esc Back ", " Esc 返回 "),
            tag(t, t.accent_primary),
            AppAction::ToggleZoom,
        );
        bar.link(
            l.pick("   ↑↓ Task", "   ↑↓ 任务"),
            strong(t.fg_bright),
            AppAction::CycleFocus { reverse: false },
        );
        bar.link(
            if ctx.paused {
                l.pick("   Space Resume", "   Space 继续")
            } else {
                l.pick("   Space Pause", "   Space 暂停")
            },
            fg(t.fg),
            AppAction::TogglePause,
        );
        bar.link(
            l.pick("   I 中文", "   I EN"),
            fg(t.fg),
            AppAction::ToggleLanguage,
        );
    }
    let note = l.pick(" Simulated patch and checks ", " 补丁和测试均为模拟 ");
    if display_width(note) + 1 < bar.left() {
        bar.text(" ".repeat(bar.left() - display_width(note)), fg(t.fg));
        bar.text(note, strong(t.warn));
    }
    bar.paint(frame);
}

fn patch(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, dev: Software) {
    let s = ctx.snapshot;
    let l = s.lang;
    let m = s.mission;
    let t = ctx.theme;
    let n = &s.nodes[ctx.focused];
    let worker = &ctx.workers[ctx.focused];
    let (patch, path) = m.work_sample(worker.role);
    let recent = worker.chrome_telemetry(m).recent;
    let w = area.width as usize;
    let h = area.height;
    let result = match n.alert {
        Some(TaskAlert::Failed(_)) => (l.pick("Failed", "未通过"), t.err),
        Some(TaskAlert::Retrying(_)) => (l.pick("Retrying", "重试中"), t.warn),
        _ => match (recent.latest_command, recent.latest_result) {
            (Some(_), Some(true)) => (l.pick("Passed", "已通过"), t.ok),
            (Some(_), Some(false)) => (l.pick("Failed", "未通过"), t.err),
            (Some(_), None) => (l.pick("Checking", "检查中"), t.accent_secondary),
            _ => (l.pick("Pending", "待测试"), t.fg_muted),
        },
    };
    fill(frame, area, t.panel_bg);
    let put = |frame: &mut Frame, y: u16, line: Line<'static>| {
        if y < h {
            frame.render_widget(fit(line, w), row(area, y));
        }
    };
    let title = if patch.added + patch.removed == 0 {
        l.pick(" Sample file ", " 文件示例 ")
    } else {
        l.pick(" Sample diff ", " 模拟改动 ")
    };
    let head = Line::from(vec![
        Span::styled(title, tag(t, t.accent_secondary)),
        Span::styled(format!("  {path}  "), strong(t.fg_bright)),
        Span::styled(format!(" +{} ", patch.added), strong(t.ok)),
        Span::styled(format!("−{}", patch.removed), strong(t.err)),
    ]);
    put(frame, 0, head);
    let mut y = 1;
    if h >= 13 {
        let summary = if ctx.snapshot.review.is_some() || n.alert.is_some() || area.width < 58 {
            l.explanation(m, n.index)
        } else {
            l.goal(m)
        };
        for text in wrap(summary, w.saturating_sub(4)).into_iter().take(2) {
            put(frame, y, Line::styled(format!("  {text}"), fg(t.fg_bright)));
            y += 1;
        }
        y += 1;
    }
    let check_height = if h >= 12 {
        4
    } else if h >= 6 {
        2
    } else {
        1
    };
    let check_y = h.saturating_sub(check_height);
    for (i, text) in patch.lines.iter().enumerate() {
        if y >= check_y {
            break;
        }
        let color = match text.as_bytes().first() {
            Some(b'+') => t.ok,
            Some(b'-') => t.err,
            _ => t.fg_bright,
        };
        put(
            frame,
            y,
            Line::from(vec![
                Span::styled(format!(" {:>2}  ", i + 1), fg(t.fg_muted)),
                Span::styled(*text, fg(color)),
            ]),
        );
        y += 1;
    }
    if y + 5 < check_y && w >= 49 {
        let sample = l.pick(" Test fixture ", " 测试样例 ");
        let first = l.pick("Import a lamp and a mug", "首次导入台灯、水杯两条记录");
        let second = match dev.intent {
            Intent::Feature => l.pick(
                "Retry and check both skip reasons",
                "重试后，查看两行的跳过原因",
            ),
            Intent::Release => l.pick("Roll back and compare both rows", "回滚版本，核对两条记录"),
            Intent::Refactor => l.pick(
                "Import the same items in a batch",
                "通过批量入口再次导入同一文件",
            ),
            Intent::Docs => l.pick("Follow the guide to resume the upload", "按照指南恢复上传"),
            _ => l.pick("Upload the same file again", "再次导入相同文件"),
        };
        let start = y + 1;
        put(
            frame,
            start,
            Line::from(vec![
                Span::styled(sample, tag(t, t.header_bg)),
                Span::styled(format!("  {first}"), fg(t.fg_bright)),
            ]),
        );
        put(
            frame,
            start + 1,
            Line::styled(format!("  ↳ {second}"), fg(t.fg)),
        );
    }
    if y + 1 < check_y {
        let trace = Line::from(vec![
            Span::styled(
                format!("  {} {}   ", l.pick("Reads", "读取"), recent.reads),
                fg(t.fg_muted),
            ),
            Span::styled(
                format!("{} {}   ", l.pick("Edits", "编辑"), recent.edits),
                fg(t.fg_muted),
            ),
            Span::styled(
                format!("{} {}", l.pick("Check runs", "模拟测试"), recent.commands),
                fg(t.fg_muted),
            ),
        ]);
        put(frame, check_y - 2, trace);
    }
    let check = Line::from(vec![
        Span::styled(
            l.pick(" Mock test ", " 模拟测试 "),
            tag(t, t.accent_primary),
        ),
        Span::styled(format!("  {}  ", result.0), strong(result.1)),
        Span::styled(dev.test(), fg(t.fg_bright)),
    ]);
    put(frame, check_y, check);
    let msg = match n.alert {
        Some(TaskAlert::Failed(_) | TaskAlert::Retrying(_)) => Profile::Software.fix(l),
        Some(TaskAlert::Blocked(_)) => l.pick(
            "Waiting for the upstream task to pass",
            "等待上游任务通过测试后再继续",
        ),
        _ if matches!(s.assignment(n), Assignment::Check(_)) => l.proof(m),
        _ if recent.latest_result == Some(true) => l.pick(
            "The second import added no duplicates",
            "再次导入后没有产生重复记录",
        ),
        _ => l.proof(m),
    };
    for (i, text) in wrap(msg, w.saturating_sub(4))
        .into_iter()
        .take(2)
        .enumerate()
    {
        put(
            frame,
            check_y + 1 + i as u16,
            Line::styled(format!("  {text}"), fg(t.fg)),
        );
    }
}

fn team_list(frame: &mut Frame, area: Rect, ctx: &UiFrameContext<'_>, hits: &mut UiHitMap) {
    let s = ctx.snapshot;
    let l = s.lang;
    let t = ctx.theme;
    let size = s.nodes.len();
    fill(frame, area, t.panel_bg);
    let mut bar = Bar::new(row(area, 0), hits);
    bar.text(l.pick(" Team ", " 同组任务 "), tag(t, t.accent_primary));
    bar.text(
        format!("  {}/{} {}", s.done_count, size, l.pick("done", "已完成")),
        strong(t.fg_bright),
    );
    bar.paint(frame);
    let n = (area.height as usize - 1).min(size);
    let start = ctx.focused.saturating_sub(n / 2).min(size - n);
    for (i, node) in s.nodes.iter().enumerate().skip(start).take(n) {
        let a = s.assignment(node);
        let color = ink(t, a, node);
        let r = row(area, 1 + (i - start) as u16);
        let pick = i == ctx.focused;
        if pick {
            fill(frame, r, t.composer_bg);
        }
        hits.register(r, AppAction::FocusPane(i));
        let mut bar = Bar::new(r, hits);
        bar.text(if pick { "▸ " } else { "  " }, strong(t.accent_primary));
        bar.text(
            format!("{}  ", l.actor(s.mission, i)),
            strong(if pick { t.accent_primary } else { t.fg_bright }),
        );
        let status = format!(" {} ", l.status(a, node));
        let left = bar.left().saturating_sub(display_width(&status));
        bar.text(
            truncate_to_width(l.assignment(s.mission, i, a), left),
            fg(t.fg),
        );
        bar.text(
            " ".repeat(bar.left().saturating_sub(display_width(&status))),
            fg(t.fg),
        );
        bar.text(status, strong(color));
        bar.paint(frame);
    }
    let y = n as u16 + 2;
    if y + 1 >= area.height {
        return;
    }
    frame.render_widget(
        Line::styled(
            l.pick(" Recent events ", " 最近动态 "),
            tag(t, t.accent_secondary),
        ),
        row(area, y),
    );
    for (i, beat) in s
        .beats
        .iter()
        .rev()
        .take((area.height - y - 1) as usize)
        .enumerate()
    {
        let (line, action) = activity(s, beat, t);
        let r = row(area, y + 1 + i as u16);
        if let Some(action) = action {
            hits.register(r, action);
        }
        frame.render_widget(fit(line, area.width as usize), r);
    }
}
