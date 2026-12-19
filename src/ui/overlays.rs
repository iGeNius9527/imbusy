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
        false,
    );
}

pub(super) fn render_help_for_board(
    frame: &mut Frame,
    area: Rect,
    theme: &ThemePalette,
    hit_map: &mut UiHitMap,
    board: &str,
    l: crate::content::Language,
    local: bool,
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
    // Keep the demo disclosure visible even when a short terminal has
    // insufficient rows for the entire shortcut list.
    let disclosure = if local {
        l.pick(
            " Simulated counts · Custom task names are visible ",
            " 数量为模拟值，手动填写的名称会直接显示 ",
        )
    } else if rect.width >= 72 {
        l.pick(
            " All work is simulated locally. No live agents, orders or payments. ",
            " 本地离线模拟。所有人员、任务、订单和付款记录均为虚构。 ",
        )
    } else {
        l.pick(" Local simulation ", " 本地离线模拟 ")
    };
    let block = Block::default()
        .title_bottom(Line::styled(disclosure, Style::default().fg(theme.fg_muted)).centered())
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
        "" if local => l.pick(
            "Frozen batch · Click a point to check its calculation",
            "回看本批次的读数，点击折线上的时间点查看计算依据",
        ),
        "world" => l.pick(
            "Explore   ·   Select a project on the left to see its tasks on the right",
            "探索   ·   左侧世界树选项目，右侧故事树看该项目的任务与交接",
        ),
        "kanban" => l.pick(
            "Kanban   ·   Follow a card from the queue to completion",
            "看板   ·   从左往右看任务进度，选中卡片查看负责人和前后步骤",
        ),
        "stories" => l.pick(
            "Explore   ·   Story Tree   ·   Read upward from the first task",
            "探索   ·   故事树从下往上读，星标表示关键任务",
        ),
        _ => l.pick(
            "Task details   ·   These reports are simulated",
            "任务详情   ·   这里的工作记录均为模拟内容",
        ),
    };
    let mut lines = vec![Line::styled(format!("  {subtitle}"), sec)];
    for (keys, text) in [
        (
            "L",
            l.pick(
                "My work  ·  pick a job, use a table or edit tasks",
                "我的工作  ·  选岗位、识别表格或更改任务名",
            ),
        ),
        (
            "e / n / N",
            l.pick(
                "Choose a demo  /  next  /  previous",
                "选择示例  /  下一个  /  上一个",
            ),
        ),
        (
            "w / u / b",
            l.pick(
                "Kanban  /  Explore  /  switch modes on the same task",
                "看板  /  探索  /  保留当前任务切换模式",
            ),
        ),
        (
            "U / y / u",
            l.pick(
                "World Tree  /  Story Tree  /  show both",
                "放大世界树  /  放大故事树  /  同时显示两棵树",
            ),
        ),
        (
            "f",
            l.pick(
                "Kanban filters   ·   All, Open, Needs attention, Review",
                "看板筛选   ·   全部、未完成、需处理、待核对",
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
            if local && board.is_empty() {
                l.pick("Read the previous or next sample", "回看前一秒或后一秒")
            } else if world {
                l.pick("Select a project", "切换项目")
            } else if kanban {
                l.pick("Change columns", "切换看板列")
            } else {
                l.pick("Move selection", "移动选择")
            },
        ),
        (
            if local { "Home / End" } else { "PgUp / PgDn" },
            if local {
                l.pick(
                    "First or latest reading in the report",
                    "在读数页跳到最早或最新的记录",
                )
            } else if world || kanban {
                l.pick(
                    "Switch projects  /  scroll in a report",
                    "切换项目  /  在详情里翻阅日志",
                )
            } else {
                l.pick("Scroll the report", "翻阅日志")
            },
        ),
        (
            "< / >",
            if world {
                l.pick("Trace a handoff or adjacent task", "追踪项目交接或前后任务")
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
            "End / Space",
            l.pick(
                "Follow the current task  /  pause or play",
                "恢复跟随当前任务  /  暂停或继续",
            ),
        ),
        (
            "I",
            l.pick("Switch language  ·  中文", "切换语言  ·  English"),
        ),
        (
            if local { "L → o/h/T" } else { "x / o" },
            if local {
                l.pick(
                    "Table or folder  /  paste headings  /  show checklist text",
                    "表格或文件夹  /  粘贴表头  /  显示清单原文",
                )
            } else {
                l.pick(
                    "Play all demos  /  tour this demo's projects",
                    "轮播全部示例  /  巡览本示例的各个项目",
                )
            },
        ),
        (
            "; / . / ,",
            l.pick(
                "Next issue  /  next event  /  split or join",
                "下一待办  /  下一事件  /  分工或汇合",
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
    frame.render_widget(Paragraph::new(lines), inner);
}

pub(crate) fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}
