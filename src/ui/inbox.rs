//! Frozen cross-team work index. A filter matches all words in any order.
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear},
};

use crate::{
    action::{AppAction, UiHitMap},
    agents::chrome::fit,
    collab::inbox::{Inbox, InboxFilter, Priority},
    content::Language,
    theme::ThemePalette,
    ui::team::tag,
    util::{display_width, truncate_to_width},
};

pub(super) fn draw(
    frame: &mut Frame,
    area: Rect,
    theme: &ThemePalette,
    list: &Inbox,
    hits: &mut UiHitMap,
) {
    let l = list.lang;
    let w = area
        .width
        .saturating_sub(if area.width < 64 { 0 } else { 4 })
        .min(112);
    let h = area
        .height
        .saturating_sub(if area.height < 18 { 0 } else { 2 })
        .min(29);
    let rect = Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    );
    let base = Style::default().bg(theme.modal_bg).fg(theme.fg);
    let strong = |ink| base.fg(ink).add_modifier(Modifier::BOLD);
    let accent = theme.accent_primary;
    let muted = base.fg(theme.fg_muted);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .style(base)
        .border_style(base.fg(theme.border_focus))
        .title(Line::styled(
            if w >= 54 {
                l.pick(
                    " DEMO  /  Find work    ·    paused ",
                    " DEMO  /  查找任务    ·    暂停中 ",
                )
            } else {
                l.pick(" DEMO  /  Find ", " DEMO  /  查找 ")
            },
            strong(accent),
        ))
        .title(if w >= 42 {
            Line::styled(l.pick(" Esc close ", " Esc 关闭 "), muted).right_aligned()
        } else {
            Line::default()
        });
    let body = block.inner(rect);
    frame.render_widget(Clear, rect);
    frame.render_widget(block, rect);
    hits.register(
        Rect::new(rect.right().saturating_sub(12), rect.y, 11, 1),
        AppAction::EscapeOrCancel,
    );
    let row = |offset| Rect::new(body.x, body.y + offset, body.width, 1);
    let cols = body.width as usize;
    let count = format!(
        " {}/{} ",
        usize::from(list.results() > 0) + list.cursor,
        list.results()
    );
    let budget = cols.saturating_sub(display_width(&count) + 5);
    let query = if list.query.is_empty() {
        truncate_to_width(
            l.pick(
                "Search by project, owner, task or status",
                "输入项目、负责人、任务或状态",
            ),
            budget,
        )
    } else {
        let mut visible = list.query.as_str();
        while display_width(visible) > budget {
            let Some(c) = visible.chars().next() else {
                break;
            };
            visible = &visible[c.len_utf8()..];
        }
        visible.to_owned()
    };
    let text = Line::from(vec![
        Span::styled(" / ", strong(accent)),
        Span::styled(
            query,
            if list.query.is_empty() {
                muted
            } else {
                strong(theme.fg_bright)
            },
        ),
        Span::styled("▏", strong(accent)),
    ]);
    frame.render_widget(text, row(0));
    frame.render_widget(Line::styled(count, muted).right_aligned(), row(0));

    let compact = body.height < 9;
    let start = if compact { 1 } else { 3 };
    let tail = if compact { 0 } else { 4 };
    if !compact {
        let bar = row(1);
        let mut x = bar.x;
        for mode in InboxFilter::ALL {
            let label = match mode {
                InboxFilter::All => l.pick("All", "全部"),
                InboxFilter::Action => l.pick("Action", "待处理"),
                InboxFilter::Review => l.pick("Review", "待核对"),
                InboxFilter::Active => l.pick("Working", "进行中"),
            };
            let n = list.count(mode);
            let pill = format!(" {label} {n} ");
            let pill_w = display_width(&pill) as u16;
            if x >= bar.right() || x.saturating_add(pill_w) > bar.right() {
                break;
            }
            let color = match mode {
                InboxFilter::All => accent,
                InboxFilter::Action if n > 0 => theme.warn,
                InboxFilter::Review if n > 0 => theme.accent_secondary,
                InboxFilter::Active if n > 0 => accent,
                _ => theme.fg_muted,
            };
            let style = if list.mode == mode {
                tag(theme, color)
            } else if n > 0 && mode != InboxFilter::All {
                strong(color)
            } else {
                muted
            };
            let pill_rect = Rect::new(x, bar.y, pill_w, 1);
            frame.render_widget(Line::styled(pill, style), pill_rect);
            hits.register(pill_rect, AppAction::InboxFilter(mode));
            x = x.saturating_add(pill_w + 1);
        }
        let remain = bar.right().saturating_sub(x) as usize;
        let hint = if remain >= 36 {
            l.pick(
                "↑↓ move · Enter view · Ctrl+F filter",
                "↑↓ 选择 · Enter 查看 · Ctrl+F 筛选",
            )
        } else if remain >= 22 {
            l.pick("↑↓ move · Enter view", "↑↓ 选择 · Enter 查看")
        } else if remain >= 8 {
            "Ctrl+F"
        } else {
            ""
        };
        if !hint.is_empty() {
            frame.render_widget(
                Line::styled(hint, muted),
                Rect::new(x, bar.y, bar.right().saturating_sub(x), 1),
            );
        }
        frame.render_widget(
            Line::styled("─".repeat(cols), base.fg(theme.border_muted)),
            row(2),
        );
    }
    let cap = body.height.saturating_sub(start + tail) as usize;
    let offset = list
        .cursor
        .saturating_sub(cap / 2)
        .min(list.results().saturating_sub(cap));
    if list.results() == 0 {
        frame.render_widget(
            Line::styled(
                l.pick(
                    " No matches   ·   Ctrl+U clears the filter",
                    " 没有匹配的任务   ·   Ctrl+U 清空搜索",
                ),
                muted,
            ),
            row(start),
        );
    }
    for i in offset..(offset + cap).min(list.results()) {
        let e = list.entry(i).unwrap();
        let r = row(start + (i - offset) as u16);
        let active = i == list.cursor;
        let bg = if active {
            theme.header_bg
        } else {
            theme.modal_bg
        };
        let ink = match e.priority {
            Priority::Repair | Priority::Failed => theme.err,
            Priority::Changes | Priority::Blocked => theme.warn,
            Priority::Review => theme.accent_secondary,
            Priority::Active => accent,
            Priority::Done => theme.ok,
            _ => theme.fg_muted,
        };
        frame.render_widget(Block::default().style(base.bg(bg)), r);
        let cell = |s: &str, width: usize| {
            format!(
                "{s}{}",
                " ".repeat(width.saturating_sub(display_width(s)).max(1))
            )
        };
        let mut line = Line::from(vec![
            Span::styled(if active { "▸ " } else { "  " }, strong(accent).bg(bg)),
            Span::styled(cell(e.status, 11), strong(ink).bg(bg)),
        ]);
        if cols >= 40 {
            line.push_span(Span::styled(
                cell(&e.title, 15),
                strong(if active { accent } else { theme.fg_bright }).bg(bg),
            ));
        }
        if cols >= 65 {
            line.push_span(Span::styled(cell(l.company(&e.company), 12), muted.bg(bg)));
        }
        line.push_span(Span::styled(
            cell(e.person, 8),
            base.fg(theme.fg_bright).bg(bg),
        ));
        if cols >= 94 {
            let scope = if e.scope.is_empty() {
                e.key.as_str()
            } else {
                e.scope.as_str()
            };
            let trimmed = truncate_to_width(scope, 19);
            line.push_span(Span::styled(cell(&trimmed, 20), muted.bg(bg)));
        }
        let remaining = cols.saturating_sub(line.width() + 1);
        let subject = if remaining >= 52 && e.priority <= Priority::Review {
            &e.detail
        } else {
            &e.task
        };
        line.push_span(Span::styled(
            truncate_to_width(subject, remaining),
            base.bg(bg),
        ));
        frame.render_widget(fit(line, cols), r);
        hits.register(r, AppAction::InboxSelect(i));
    }
    if !compact && let Some(e) = list.entry(list.cursor) {
        let y = body.height - tail;
        frame.render_widget(
            Line::styled("─".repeat(cols), base.fg(theme.border_muted)),
            row(y),
        );
        let files_line = if e.blast_radius > 0 {
            let impact = match l {
                Language::En => format!("Unblocks {}", e.blast_radius),
                Language::Zh => format!("解锁 {} 项", e.blast_radius),
            };
            Line::from(vec![
                Span::styled(format!(" {impact}"), strong(theme.warn)),
                Span::styled(format!("  ·  {}", e.files), muted),
            ])
        } else {
            Line::styled(format!(" {}", e.files), muted)
        };
        for (i, line) in [
            Line::styled(
                format!(
                    " {} / {}    {}   {}",
                    l.company(&e.company),
                    e.title,
                    e.person,
                    e.task
                ),
                strong(accent),
            ),
            Line::styled(format!(" {}", e.detail), base.fg(theme.fg_bright)),
            files_line,
        ]
        .into_iter()
        .enumerate()
        {
            frame.render_widget(fit(line, cols), row(y + 1 + i as u16));
        }
    }
}
