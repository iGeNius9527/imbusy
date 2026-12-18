//! A preview of one local team. Source paths never enter the presentation.
use super::*;
use crate::{
    collab::DisplayMode,
    content::Language,
    local::{Command, Field, Profile, Setup},
    ui::overlays::centered_rect,
};

fn local(cmd: Command) -> AppAction {
    AppAction::Local(cmd)
}

pub(crate) fn draw(
    frame: &mut Frame,
    t: &ThemePalette,
    l: Language,
    ed: &Setup,
    hits: &mut UiHitMap,
) {
    let screen = frame.area();
    fill(frame, screen, t.bg);
    if screen.width < 20 || screen.height < 6 {
        return;
    }
    let a = centered_rect(screen, 106, 27);
    fill(frame, a, t.modal_bg);
    let w = a.width as usize;
    let h = a.height;
    let p = ed.plan.profile;
    let top = row(a, 0);
    fill(frame, top, t.header_bg);
    let mut head = Bar::new(top, hits);
    if w >= 46 {
        head.text(" imbusy  DEMO ", tag(t, t.warn));
    }
    head.text(l.pick("  My work  ", "  我的工作  "), strong(t.fg_bright));
    if w >= 67 {
        head.text(
            l.pick("One team · Offline", "一个小组 · 离线模拟"),
            fg(t.fg_muted),
        );
    }
    let lang = l.pick(" I 中文 ", " I EN ");
    let cancel = l.pick(" Esc Back ", " Esc 返回 ");
    let pad = head
        .left()
        .saturating_sub(display_width(lang) + display_width(cancel) + 1);
    head.text(" ".repeat(pad), fg(t.fg));
    if w >= 36 {
        head.link(lang, strong(t.accent_primary), AppAction::ToggleLanguage);
    }
    head.link(cancel, strong(t.fg_bright), local(Command::Cancel));
    head.paint(frame);

    let big = h >= 24 && w >= 52;
    let normal = h >= 19 && w >= 52;
    let plan = &ed.plan;
    let mode = |key| l.board(key);
    let controls = row(a, h - 1);
    fill(frame, controls, t.header_bg);
    let mut bar = Bar::new(controls, hits);
    if ed.field().is_some() {
        bar.link(
            if ed.field() == Some(Field::Save) {
                l.pick(" Enter Save ", " Enter 保存 ")
            } else {
                l.pick(" Enter Preview ", " Enter 预览 ")
            },
            tag(t, t.ok),
            local(Command::Accept),
        );
        bar.link(
            l.pick("   Esc Cancel   ", "   Esc 取消   "),
            strong(t.fg_bright),
            local(Command::Cancel),
        );
        if ed.field() != Some(Field::Save) {
            bar.text(l.pick("Ctrl+U Clear", "Ctrl+U 清空"), fg(t.fg_muted));
        }
    } else {
        bar.link(
            l.pick(" Enter Start ", " Enter 开始 "),
            tag(t, t.ok),
            local(Command::Accept),
        );
        if w >= 42 {
            for (m, key, name) in [
                (DisplayMode::Kanban, "w", mode("kanban")),
                (DisplayMode::Explore, "u", mode("explore")),
            ] {
                bar.text("  ", fg(t.fg));
                bar.link(
                    format!(" {key} {name} "),
                    if ed.mode == m {
                        tag(t, t.accent_primary)
                    } else {
                        fg(t.fg)
                    },
                    local(Command::Mode(m)),
                );
            }
        }
        if w >= 57 {
            bar.link(
                l.pick("   r Reset", "   r 重置"),
                fg(t.fg),
                local(Command::Reset),
            );
        }
        if w >= 70 {
            let count = if l == Language::Zh {
                format!("{} 名助手  ", plan.count())
            } else {
                format!(
                    "{} {}  ",
                    plan.count(),
                    if plan.count() == 1 { "agent" } else { "agents" }
                )
            };
            bar.text(
                " ".repeat(bar.left().saturating_sub(display_width(&count))),
                fg(t.fg),
            );
            bar.text(count, fg(t.fg_muted));
        }
    }
    bar.paint(frame);

    let mut source = Bar::new(row(a, 1), hits);
    source.link(
        if w >= 68 {
            l.pick("  o  Table or folder  ", "  o  表格或文件夹  ")
        } else {
            l.pick(" o File ", " o 表格 ")
        },
        strong(t.accent_primary),
        local(Command::Edit(Field::Source)),
    );
    if w >= 46 {
        source.link(
            if w >= 75 {
                l.pick(" h Headings ", " h 粘贴表头 ")
            } else {
                l.pick(" h Row ", " h 表头 ")
            },
            strong(t.accent_primary),
            local(Command::Edit(Field::Headings)),
        );
    }
    if w >= 36 {
        source.link(
            if w >= 75 {
                l.pick("  T Show my checklist ", "  T 显示清单原文 ")
            } else {
                l.pick(" T List ", " T 清单 ")
            },
            strong(t.accent_secondary),
            local(Command::Edit(Field::Checklist)),
        );
    }
    if w >= 39 {
        let save = l.pick(" s Save ", " s 保存 ");
        let load = l.pick(" p Recall ", " p 取用 ");
        source.text(
            " ".repeat(
                source
                    .left()
                    .saturating_sub(display_width(save) + display_width(load) + 1),
            ),
            fg(t.fg),
        );
        source.link(save, strong(t.ok), local(Command::Edit(Field::Save)));
        source.link(load, strong(t.fg_bright), local(Command::Recall));
    }
    source.paint(frame);

    if normal {
        let r = row(a, 2);
        let mut hint = Bar::new(r, hits);
        if let Some(message) = ed.error.or(ed.notice) {
            hint.text(
                format!("  {message}"),
                strong(if ed.error.is_some() { t.warn } else { t.ok }),
            );
        } else if let Some(d) = &plan.detection {
            let mark = if !d.matched() {
                l.pick("No match", "未识别")
            } else if d.profile == p && d.software == plan.software {
                l.pick("Suggested", "自动推荐")
            } else {
                l.pick("Overridden", "手动调整")
            };
            hint.text(
                format!("  {mark}    "),
                strong(if d.matched() { t.ok } else { t.warn }),
            );
            hint.text(
                format!("{}   ·   {}", d.origin.name(l), d.clues(l)),
                fg(t.fg),
            );
        } else if !plan.checklist.is_empty() {
            hint.text(
                l.pick(
                    "  Checklist titles and tasks will be visible.",
                    "  将原样显示清单的标题和任务名。",
                ),
                strong(t.warn),
            );
        } else {
            hint.text(
                l.pick(
                    "  Pick a job, drop a Git folder or table, or paste headings.",
                    "  可选岗位、拖入 Git 项目或表格，也可以粘贴一行表头。",
                ),
                fg(t.fg_muted),
            );
        }
        hint.paint(frame);
    }
    let bottom = if normal { h - 6 } else { h - 3 };
    let stride = if big { 2 } else { 1 };
    let y = if normal { 3 } else { 2 };
    if h >= 13 && w >= 45 {
        let split = (a.width / 3).clamp(18, 32);
        let last = Profile::ALL.len() as u16 - 1;
        let roles = Rect::new(a.x, a.y + y, split, 2 + stride * last);
        let preview = Rect::new(
            roles.right() + 1,
            roles.y,
            a.width - split - 1,
            roles.height,
        );
        fill(frame, roles, t.panel_bg);
        fill(frame, preview, t.composer_bg);
        frame.render_widget(
            Line::styled(l.pick("  ↑↓ Job", "  ↑↓ 选择岗位"), strong(t.fg_muted)),
            row(roles, 0),
        );
        for (i, role) in Profile::ALL.into_iter().enumerate() {
            let r = row(roles, 1 + i as u16 * stride);
            let active = role == p;
            let style = if active {
                fill(frame, r, t.accent_primary);
                tag(t, t.accent_primary)
            } else {
                fg(t.fg)
            };
            let badge = if plan
                .detection
                .as_ref()
                .is_some_and(|d| d.matched() && d.profile == role)
            {
                " ✓"
            } else {
                ""
            };
            let text = format!(
                "{}{}{badge}",
                if active { " ▸ " } else { "   " },
                role.name(l)
            );
            frame.render_widget(fit(Line::styled(text, style), r.width as usize), r);
            hits.register(
                Rect {
                    height: if i as u16 == last { 1 } else { stride },
                    ..r
                },
                local(Command::Select(role)),
            );
        }
        let mut title = Bar::new(row(preview, 0), hits);
        title.link(
            format!("  0  {}", plan.title(l)),
            strong(t.fg_bright),
            local(Command::Edit(Field::Title)),
        );
        let hint = l.pick("Click or type 0–5 to rename  ", "点击或按 0–5 改名  ");
        let has_hint = display_width(hint) + 2 < title.left();
        if has_hint {
            title.text(" ".repeat(title.left() - display_width(hint)), fg(t.fg));
            title.text(hint, fg(t.fg_muted));
        }
        title.paint(frame);
        for i in 0..5.min(plan.count() - ed.first) {
            let idx = i + ed.first;
            let r = row(preview, 1 + i as u16 * stride);
            let mut line = Bar::new(r, hits);
            line.text(format!("  {}  ", i + 1), strong(t.accent_primary));
            line.text(plan.task(l, idx).to_string(), strong(t.fg_bright));
            if plan.label(idx).is_none() && (idx < 5 || plan.software.is_some()) {
                let output = format!("→  {}  ", plan.output(l, idx));
                let space = display_width(&output);
                if line.left() >= space + 2 {
                    line.text(" ".repeat(line.left() - space), fg(t.fg));
                    line.text(output, fg(t.fg_muted));
                }
            }
            line.paint(frame);
            hits.register(
                Rect {
                    height: stride,
                    ..r
                },
                local(Command::Edit(Field::Task(idx))),
            );
        }
        let r = row(preview, 1 + stride * 5);
        if plan.count() > 5 {
            let text = format!(
                "  {}  {}–{} / {}",
                l.pick("Tab Next", "Tab 翻页"),
                ed.first + 1,
                (ed.first + 5).min(plan.count()),
                plan.count()
            );
            frame.render_widget(Line::styled(text, strong(t.accent_secondary)), r);
            hits.register(r, local(Command::Page));
        } else if !has_hint {
            frame.render_widget(
                fit(
                    Line::styled(l.pick("  0–5 Edit names", "  0–5 修改名称"), fg(t.fg_muted)),
                    r.width as usize,
                ),
                r,
            );
        }
    } else {
        let mut choice = Bar::new(row(a, 2), hits);
        choice.link(
            format!(" ↑↓ {} ", p.name(l)),
            tag(t, t.accent_primary),
            local(Command::Select(ed.next(false))),
        );
        choice.paint(frame);
        for i in 0..(plan.count() - ed.first)
            .min(h.saturating_sub(6) as usize)
            .min(5)
        {
            let mut bar = Bar::new(row(a, 3 + i as u16), hits);
            bar.link(
                format!(" {}  {}", i + 1, plan.task(l, i + ed.first)),
                fg(t.fg),
                local(Command::Edit(Field::Task(i + ed.first))),
            );
            bar.paint(frame);
        }
    }
    if normal {
        if h >= 26 {
            for (offset, kind, body) in [
                (3, l.pick("Goal", "目标"), plan.goal(l)),
                (2, l.pick("Check", "验收"), plan.rule(l)),
                (1, l.pick("Proof", "凭证"), plan.proof(l)),
            ] {
                let line = Line::from(vec![
                    Span::styled(format!("  {kind:<6}  "), strong(t.accent_secondary)),
                    Span::styled(body, fg(t.fg_bright)),
                ]);
                frame.render_widget(fit(line, w), row(a, bottom - offset));
            }
        } else {
            let line = Line::from(vec![
                Span::styled(
                    l.pick("  Goal   ", "  目标    "),
                    strong(t.accent_secondary),
                ),
                Span::styled(plan.goal(l), fg(t.fg_bright)),
            ]);
            frame.render_widget(fit(line, w), row(a, bottom - 1));
        }
    }
    let r = row(a, bottom);
    fill(frame, r, t.header_bg);
    let mut batch = Bar::new(r, hits);
    if let Some(dev) = plan.software {
        if w >= 46 {
            batch.text(
                l.pick("  Simulated work    ", "  模拟工作    "),
                strong(t.fg_bright),
            );
        }
        batch.link(" ← ", tag(t, t.panel_bg), local(Command::Adjust(-1)));
        batch.link(
            format!("  {}  ", dev.intent.label(l)),
            strong(t.warn),
            local(Command::Adjust(1)),
        );
        batch.link(" → ", tag(t, t.panel_bg), local(Command::Adjust(1)));
        if w >= 61 {
            batch.text(
                l.pick("   ←→ Choose task type", "   ←→ 切换工作类型"),
                strong(t.accent_primary),
            );
        }
    } else {
        if w >= 46 {
            batch.text(
                l.pick("  Simulated batch    ", "  模拟批量    "),
                strong(t.fg_bright),
            );
        }
        batch.link(" − ", tag(t, t.panel_bg), local(Command::Adjust(-1)));
        batch.link(
            format!("  {} {}  ", plan.volume, plan.unit(l)),
            strong(t.warn),
            local(Command::Edit(Field::Volume)),
        );
        batch.link(" + ", tag(t, t.panel_bg), local(Command::Adjust(1)));
        if w >= 62 {
            batch.text(l.pick("    ←→ Adjust", "    ←→ 调整"), fg(t.fg));
        }
        batch.link(
            l.pick("   v Set size & unit", "   v 数量和单位"),
            strong(t.accent_primary),
            local(Command::Edit(Field::Volume)),
        );
    }
    batch.paint(frame);
    if let Some(f) = ed.field() {
        input(frame, a, ed, t, l, f);
    } else if !normal && ed.error.or(ed.notice).is_none() && plan.software.is_some() {
        let hint = if plan.has_custom_names() {
            l.pick("Custom names visible", "自填名称会显示")
        } else if plan
            .detection
            .as_ref()
            .is_some_and(|d| d.origin == crate::local::Origin::Git)
        {
            l.pick("Git masked · Simulated changes", "Git 已脱敏 · 仅模拟改动")
        } else {
            l.pick("Simulated changes", "仅模拟改动")
        };
        frame.render_widget(
            fit(Line::styled(format!(" {hint}"), fg(t.fg_muted)), w),
            row(a, h - 2),
        );
    } else if !normal && let Some(message) = ed.error.or(ed.notice) {
        frame.render_widget(
            fit(
                Line::styled(
                    format!("  {message}"),
                    strong(if ed.error.is_some() { t.warn } else { t.ok }),
                ),
                w,
            ),
            row(a, h - 2),
        );
    } else if normal {
        let text = if plan.has_custom_names() {
            l.pick(
                "Your custom names appear on screen and in exports. Progress is simulated.",
                "自填名称会出现在屏幕和导出图中，所有进度均为模拟。",
            )
        } else if plan.software.is_some() {
            l.pick(
                "Repo names, branches and code stay private. All changes are simulated.",
                "真实目录名、分支名和代码不会显示。任务、补丁和测试结果均为模拟。",
            )
        } else {
            l.pick(
                "Quantities are simulated. Source paths and original figures stay hidden.",
                "数量随模拟任务推进。原始路径和表内数字不会显示。",
            )
        };
        frame.render_widget(
            fit(Line::styled(format!("  {text}"), fg(t.fg_muted)), w),
            row(a, bottom + 2),
        );
    }
}

// For masked inputs all displayed text, including errors, comes from fixed messages.
fn input(frame: &mut Frame, a: Rect, ed: &Setup, t: &ThemePalette, l: Language, f: Field) {
    let h = 4.min(a.height - 2);
    let box_r = Rect::new(a.x, a.bottom() - 1 - h, a.width, h);
    fill(frame, box_r, t.composer_bg);
    let w = a.width as usize;
    if f == Field::Save {
        let question = l.pick(
            "Save or replace my-work.toml?",
            "保存本次设置，替换上次保存的 my-work.toml？",
        );
        let details = l.pick(
            "Saves the template, settings and custom names in plain text. No paths, branch names or file contents.",
            "将以明文保存模板、设置和自填名称。不会保存原始路径、真实分支名或文件内容。",
        );
        frame.render_widget(
            fit(Line::styled(format!("  {question}"), strong(t.warn)), w),
            row(box_r, 0),
        );
        for (i, line) in wrap(ed.error.unwrap_or(details), w - 4)
            .into_iter()
            .take(3)
            .enumerate()
        {
            frame.render_widget(
                Line::styled(format!("  {line}"), fg(t.fg_bright)),
                row(box_r, 1 + i as u16),
            );
        }
        return;
    }
    let (name, prompt, help) = match f {
        Field::Save => unreachable!(),
        Field::Source => (
            l.pick("Private path", "隐藏路径"),
            l.pick(
                "Paste a path or drop a Git project, table or folder",
                "粘贴路径，或拖入 Git 项目、表格或文件夹",
            ),
            l.pick(
                "Git folders, XLSX, CSV, TSV, TXT or MD. Only general clues are shown.",
                "支持 Git 目录、XLSX、CSV、TSV、TXT 和 MD。只展示通用线索。",
            ),
        ),
        Field::Headings => (
            l.pick("Hidden text", "隐藏原文"),
            l.pick(
                "Copy column names from your sheet and paste here",
                "从表格复制一行列名，在此粘贴",
            ),
            l.pick(
                "Only the first row is matched. No file is opened. Original text stays hidden.",
                "只用首行推荐岗位，不打开任何文件，不显示或保存表头原文。",
            ),
        ),
        Field::Checklist => (
            l.pick("Visible text", "公开文字"),
            l.pick(
                "Paste or drag a UTF-8 TXT or MD checklist",
                "粘贴或拖入 UTF-8 文本或 Markdown 清单",
            ),
            l.pick(
                "Its title and tasks will be shown. Use sanitized names only.",
                "清单的标题和任务名将原样显示，请先去掉敏感信息。",
            ),
        ),
        Field::Volume => (
            l.pick("Batch size", "模拟批量"),
            l.pick(
                "Enter 1–99999 and an optional unit, e.g. 80 boxes",
                "输入 1 到 99999，可带单位，如 80 箱、200 件",
            ),
            l.pick(
                "A unit is visible on screen. Enter just a number to keep the current unit.",
                "单位会显示在屏幕上。只输入数字则沿用原单位。",
            ),
        ),
        Field::Title | Field::Task(_) => (
            l.pick("New name", "新名称"),
            l.pick("Type the new name", "输入新名称"),
            l.pick(
                "Visible on screen and in exports. Use a short, non-sensitive name.",
                "新名称会出现在屏幕和导出图中，请勿填写敏感信息。",
            ),
        ),
    };
    let title = Line::from(vec![
        Span::styled(
            format!(" {name} "),
            tag(
                t,
                if f == Field::Checklist {
                    t.warn
                } else {
                    t.accent_primary
                },
            ),
        ),
        Span::styled(format!("  {prompt}"), strong(t.fg_bright)),
    ]);
    frame.render_widget(fit(title, w), row(box_r, 0));
    let display = ed.preview();
    let limit = w.saturating_sub(6);
    let mut value = display;
    while display_width(value) > limit {
        value = &value[value.chars().next().unwrap().len_utf8()..];
    }
    frame.render_widget(
        fit(
            Line::styled(format!("  › {value}▏"), strong(t.accent_primary)),
            w,
        ),
        row(box_r, 1),
    );
    let (text, c) = ed.error.map_or(
        (
            help,
            if f == Field::Checklist {
                t.warn
            } else {
                t.fg_muted
            },
        ),
        |error| (error, t.err),
    );
    for (i, line) in wrap(text, w - 4)
        .into_iter()
        .take((h - 2) as usize)
        .enumerate()
    {
        frame.render_widget(
            Line::styled(format!("  {line}"), fg(c)),
            row(box_r, 2 + i as u16),
        );
    }
}
