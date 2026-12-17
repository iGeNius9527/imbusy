//! Use spare space for the gates, peer review and file exchanges that
//! explain a column. Do not add fake cards just to fill an idle lane.
use super::*;

impl Lane<'_, '_> {
    pub(super) fn notes(&mut self, frame: &mut Frame, r: Rect, empty: bool) {
        let s = self.snapshot;
        let t = self.t;
        let l = s.lang;
        let mut y = 0;
        let w = r.width as usize;
        let mut note = |line: Line<'static>, target: Option<AppAction>| {
            if y < r.height {
                let rect = row(r, y);
                frame.render_widget(fit(line, w), rect);
                if let Some(a) = target {
                    self.hits.register(rect, a);
                }
                y += 1;
            }
        };
        let text = |s: String, color| Line::styled(format!(" {s}"), fg(color));
        let heading = |label: &str| {
            let len = w.saturating_sub(display_width(label) + 3);
            Line::from(vec![
                Span::styled(format!(" {label} "), strong(t.fg_muted)),
                Span::styled("─".repeat(len), fg(t.border_muted)),
            ])
        };
        if empty {
            let hint = match self.number {
                0 => l.pick("Queue clear", "没有排队的任务"),
                1 => l.pick("No active tasks", "暂无进行中的任务"),
                2 => l.pick("No open checks", "暂无待核对的任务"),
                _ => l.pick("No finished tasks", "暂无已完成的任务"),
            };
            note(text(hint.into(), t.fg_muted), None);
            if r.height > 6 {
                note(Line::default(), None);
            }
        }
        if r.height < 5 {
            return;
        }
        if self.number <= 1
            && let Some(a) = s.atlas.as_ref()
        {
            let intake = self.number == 0;
            let mut links = a
                .links
                .iter()
                .filter(|d| {
                    if intake {
                        d.to == a.active
                    } else {
                        d.from == a.active
                    }
                })
                .peekable();
            if links.peek().is_some() {
                note(
                    heading(if intake {
                        l.pick("Waiting for", "接收内容")
                    } else {
                        l.pick("Deliveries", "交付内容")
                    }),
                    None,
                );
                for d in links {
                    let (project, worker) = a.endpoints(*d)[usize::from(!intake)];
                    let arrow = if intake { "←" } else { "→" };
                    let link = Some(AppAction::FocusAssignment { project, worker });
                    let peer = &a.projects[project];
                    let (state, ink) = crate::ui::views::world::route_status(l, *d, a, t);
                    note(
                        Line::styled(
                            format!(" {arrow} {}", l.project(peer.mission)),
                            strong(t.fg_bright),
                        ),
                        link,
                    );
                    let mut line = text(l.file(d.file).to_owned(), t.fg);
                    if line.width() + display_width(&state) + 1 < w {
                        line.push_span(Span::styled(format!("  {state}"), strong(ink)));
                        note(line, link);
                    } else {
                        note(line, link);
                        note(text(state, ink), link);
                    }
                    if w >= 25 {
                        note(
                            text(format!("   {}", l.actor(peer.mission, worker)), t.fg_muted),
                            link,
                        );
                    }
                }
                return;
            }
        }
        match self.number {
            0 => {
                note(heading(l.pick("Progress", "阶段进度")), None);
                for lead in s.nodes.iter().filter(|n| n.is_wave_gatekeeper) {
                    let members = || s.nodes.iter().filter(|n| n.stage == lead.stage);
                    let done = members().filter(|n| n.lane == FlowLane::MergedDone).count();
                    let total = members().count();
                    let name = l.stage(s.mission, lead.stage);
                    let link = Some(AppAction::FocusPane(lead.index));
                    let color = if done == total { t.ok } else { t.fg };
                    let mut line = text(format!("{name}  {done}/{total}"), color);
                    if w >= 30 {
                        line.push_span(Span::styled(
                            format!("  {}", l.actor(s.mission, lead.index)),
                            fg(t.fg_muted),
                        ));
                    }
                    note(line, link);
                }
            }
            1 => {
                if empty {
                    note(heading(l.pick("Goal", "目标")), None);
                    for line in team::wrap(l.goal(s.mission), w - 2) {
                        note(text(line, t.fg), None);
                    }
                }
            }
            2 => {
                let mut target = None;
                let condition =
                    if let Some(r) = s.atlas.as_ref().and_then(|a| a.projects[a.active].repair) {
                        note(heading(l.pick("Partner check", "交接核对")), None);
                        target = Some(AppAction::FocusPane(r.worker));
                        note(text(l.actor(s.mission, r.worker).into(), t.warn), target);
                        l.issue(r.delivery.file)
                    } else {
                        note(heading(l.pick("Acceptance", "验收标准")), None);
                        if let Some(j) = s.review {
                            target = Some(AppAction::FocusPane(j.owner()));
                        }
                        l.rule(s.mission)
                    };
                for line in team::wrap(condition, w - 2) {
                    note(text(line, t.fg), target);
                }
                if r.height >= 11 {
                    note(Line::default(), None);
                    note(heading(l.pick("How to check", "验证方法")), None);
                    for line in team::wrap(l.proof(s.mission), w - 2) {
                        note(text(line, t.fg), target);
                    }
                }
            }
            _ => {
                note(heading(l.pick("Activity", "最近动态")), None);
                for b in s.beats.iter().rev().take(6) {
                    let (line, target) = team::activity(s, b, t);
                    note(line, target);
                }
            }
        }
    }
}
