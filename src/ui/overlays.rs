//! Centered Help & Task Report Catalog modal (`?` / `F1`), decoupled from [`crate::app::App`].

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

use crate::{
    action::{AppAction, UiHitMap},
    theme::ThemePalette,
};

/// Renders the centered `?` interactive Help & Task Report Catalog modal.
pub fn render_help_modal(
    frame: &mut Frame,
    area: Rect,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
) {
    render_help_for_board(
        frame,
        area,
        theme,
        hit_map,
        "",
        crate::content::Language::En,
    );
}

pub(super) fn render_help_for_board(
    frame: &mut Frame,
    area: Rect,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
    board: &str,
    l: crate::content::Language,
) {
    let world = board == "world";
    let kanban = board == "kanban";
    let modal_w = 94u16.min(area.width.saturating_sub(4));
    let modal_h = 22u16.min(area.height.saturating_sub(2));
    if modal_w < 32 || modal_h < 10 {
        return;
    }

    let rect = centered_rect(area, modal_w, modal_h);
    frame.render_widget(Clear, rect);

    let close_tag = " [Esc ✕] ";
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_focus))
        .style(Style::default().bg(theme.modal_bg).fg(theme.fg))
        .title_top(Line::from(vec![Span::styled(
            l.pick(" imbusy   ·   Demo controls ", " imbusy   ·   演示操作 "),
            Style::default()
                .fg(theme.accent_primary)
                .add_modifier(Modifier::BOLD),
        )]))
        .title_top(
            Line::from(vec![Span::styled(
                close_tag,
                Style::default()
                    .fg(theme.fg_muted)
                    .add_modifier(Modifier::BOLD),
            )])
            .right_aligned(),
        );

    let close_w = close_tag.chars().count() as u16;
    if rect.width > close_w + 4 {
        hit_map.register(
            Rect::new(
                rect.x + rect.width.saturating_sub(close_w + 2),
                rect.y,
                close_w + 1,
                1,
            ),
            AppAction::EscapeOrCancel,
        );
    }

    let inner = block.inner(rect);
    frame.render_widget(block, rect);

    let key = Style::default()
        .fg(theme.accent_primary)
        .add_modifier(Modifier::BOLD);
    let txt = Style::default().fg(theme.fg);
    let sec = Style::default()
        .fg(theme.accent_secondary)
        .add_modifier(Modifier::BOLD);
    let subtitle = match board {
        "world" => l.pick(
            "World Tree   ·   Follow projects and deliveries",
            "世界树   ·   看各个项目分别在做什么，哪些团队要互相交接",
        ),
        "kanban" => l.pick(
            "Kanban   ·   Follow a card from the queue to completion",
            "看板   ·   从左往右看任务进度，选中卡片查看负责人和前后步骤",
        ),
        "stories" => l.pick(
            "Task Tree   ·   Start at the bottom and read upward",
            "任务树   ·   从下往上看，每个分支代表一项任务，星标表示关键任务",
        ),
        _ => l.pick(
            "Task details   ·   These reports are simulated",
            "任务详情   ·   这里的工作记录均为模拟内容",
        ),
    };
    let mut lines = vec![Line::styled(format!("  {subtitle}"), sec)];
    for (keys, text) in [
        (
            "e",
            l.pick("Choose one of five demos", "选择五种演示中的一种"),
        ),
        (
            "u / y / w",
            l.pick(
                "World Tree  /  Task Tree  /  Kanban",
                "世界树  /  任务树  /  看板",
            ),
        ),
        (
            "↑ ↓ / Tab",
            if kanban {
                l.pick(
                    "Move within a column  /  next card",
                    "在同一列选择卡片  /  下一张卡片",
                )
            } else {
                l.pick("Select an agent or task", "选择负责人或任务")
            },
        ),
        (
            "← →",
            if world {
                l.pick("Select a project", "切换项目")
            } else if kanban {
                l.pick("Change columns", "切换看板列")
            } else {
                l.pick("Move selection", "移动选择")
            },
        ),
        (
            "< / >",
            if world {
                l.pick("Go to sender or recipient", "跳到发送人或接收人")
            } else {
                l.pick("Previous or next owner", "查看上一步或下一步的负责人")
            },
        ),
        (
            "! / F",
            l.pick(
                "Find an owner, task or file across projects",
                "跨项目查找负责人、任务或交接内容",
            ),
        ),
        (
            "Enter / Esc",
            l.pick("Inspect a report  /  return", "打开详情  /  返回"),
        ),
        (
            "End",
            l.pick("Follow the current task again", "恢复跟随当前任务"),
        ),
        ("Space", l.pick("Pause or play", "暂停或继续")),
        (
            "I",
            l.pick("Switch language  ·  中文", "切换语言  ·  English"),
        ),
        (
            "n / N",
            l.pick("Next demo  /  previous demo", "下一个示例  /  上一个示例"),
        ),
        (
            "x / o",
            l.pick(
                "Play all demos  /  tour this demo's projects",
                "轮播全部示例  /  巡览本示例的各个项目",
            ),
        ),
        (
            ". / ,",
            l.pick(
                "Next event  /  next split or join",
                "下一个事件  /  下一处分工或汇合",
            ),
        ),
        ("[ / ]", l.pick("Slow down  /  speed up", "减速  /  加速")),
        (
            "+ / −",
            l.pick(
                "Add or remove an agent on this project",
                "增加或减少当前项目的助手",
            ),
        ),
        (
            "s / t / d",
            l.pick(
                "More settings  /  theme  /  light or dark",
                "更多设置  /  主题  /  浅色或深色",
            ),
        ),
        ("? / q", l.pick("Help  /  quit", "帮助  /  退出")),
    ] {
        lines.push(Line::from(vec![
            Span::styled(format!("  {keys:<15}"), key),
            Span::styled(text, txt),
        ]));
    }
    if inner.height >= 20 {
        lines.push(Line::default());
        lines.push(Line::styled(
            l.pick(
                "  Everything here is simulated locally. No agents, payments or orders are real.",
                "  本地离线模拟。所有人员、任务、订单和付款记录均为虚构。",
            ),
            Style::default().fg(theme.fg_muted),
        ));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

pub(crate) fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}
