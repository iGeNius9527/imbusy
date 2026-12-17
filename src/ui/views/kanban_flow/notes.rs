//! Use spare space for the gates, peer review and file exchanges that
//! explain a column. Do not add fake cards just to fill an idle lane.
use super::*;
use crate::sim::StoryBeatKind;

impl Lane<'_, '_> {
    pub(super) fn notes(&mut self, frame: &mut Frame, r: Rect, empty: bool) {
        let s = self.snapshot;
        let t = self.t;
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
            let len = w.saturating_sub(label.len() + 3);
            Line::from(vec![
                Span::styled(format!(" {label} "), strong(t.fg_muted)),
                Span::styled("─".repeat(len), fg(t.border_muted)),
            ])
        };
        if empty {
            let hint = match self.number {
                0 => "Queue clear",
                1 => "No active builds",
                2 => "No open checks",
                _ => "No tasks ready",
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
                    heading(if intake { "INPUT FILES" } else { "DELIVERIES" }),
                    None,
                );
                for d in links {
                    let (project, worker) = a.endpoints(*d)[usize::from(!intake)];
                    let arrow = if intake { "←" } else { "→" };
                    let link = Some(AppAction::FocusAssignment { project, worker });
                    let peer = &a.projects[project];
                    let (state, ink) = crate::ui::views::world::delivery_label(*d, a, t, w < 28);
                    note(
                        Line::styled(format!(" {arrow} {}", peer.mission.id), strong(t.fg_bright)),
                        link,
                    );
                    let mut line = text(d.file.to_owned(), t.fg);
                    if line.width() + state.len() + 1 < w {
                        line.push_span(Span::styled(format!("  {state}"), strong(ink)));
                        note(line, link);
                    } else {
                        note(line, link);
                        note(text(state, ink), link);
                    }
                    if w >= 25 {
                        note(
                            text(format!("   {}", peer.handle(worker)), t.fg_muted),
                            link,
                        );
                    }
                }
                return;
            }
        }
        match self.number {
            0 => {
                note(heading("STAGES"), None);
                for lead in s.nodes.iter().filter(|n| n.is_wave_gatekeeper) {
                    let members = || s.nodes.iter().filter(|n| n.stage == lead.stage);
                    let done = members().filter(|n| n.lane == FlowLane::MergedDone).count();
                    let total = members().count();
                    let label = lead.stage.studio_short_name(s.mission.kind);
                    let name = label.split('/').next().unwrap_or(label);
                    let link = Some(AppAction::FocusPane(lead.index));
                    let color = if done == total { t.ok } else { t.fg };
                    let mut line = text(
                        format!("{} {name:<6} {done}/{total}", lead.gate_label),
                        color,
                    );
                    if w >= 30 {
                        line.push_span(Span::styled(format!("  {}", lead.handle), fg(t.fg_muted)));
                    }
                    note(line, link);
                }
            }
            1 => {
                if empty {
                    note(heading("SPRINT GOAL"), None);
                    for line in team::wrap(&s.mission.sprint_goal, w - 2) {
                        note(text(line, t.fg), None);
                    }
                }
            }
            2 => {
                let mut target = None;
                let condition =
                    if let Some(r) = s.atlas.as_ref().and_then(|a| a.projects[a.active].repair) {
                        note(heading("PARTNER CHECK"), None);
                        target = Some(AppAction::FocusPane(r.worker));
                        note(text(r.handle.into(), t.warn), target);
                        r.job.review()
                    } else {
                        note(heading("ACCEPTANCE"), None);
                        if let Some(j) = s.review {
                            target = Some(AppAction::FocusPane(j.owner()));
                        }
                        s.mission.acceptance().condition
                    };
                for line in team::wrap(condition, w - 2) {
                    note(text(line, t.fg), target);
                }
                if r.height >= 11 {
                    note(Line::default(), None);
                    note(heading("EVIDENCE"), None);
                    for line in team::wrap(s.mission.acceptance().evidence, w - 2) {
                        note(text(line, t.fg), target);
                    }
                }
            }
            _ => {
                note(heading("ACTIVITY"), None);
                for b in s.beats.iter().rev().take(6) {
                    let (label, color) = match b.kind {
                        StoryBeatKind::CheckRetry => ("RETRY", t.warn),
                        StoryBeatKind::NexusEvent => ("FAILED", t.err),
                        StoryBeatKind::Review(check) => (check.label(), t.accent_secondary),
                        StoryBeatKind::MainlineWeave => ("MERGED", t.ok),
                        StoryBeatKind::CheckPassed => ("PASSED", t.ok),
                        StoryBeatKind::ChapterSealed => ("SENT", t.ok),
                        StoryBeatKind::StoryBegins => ("START", t.fg_muted),
                    };
                    let owner = s.nodes.iter().find(|n| n.handle == b.actor_handle);
                    let link = owner.map(|n| AppAction::FocusPane(n.index));
                    let mut line = text(format!("{} ", b.clock_hms), t.fg_muted);
                    line.push_span(Span::styled(label, strong(color)));
                    if let Some(o) = owner
                        && line.width() + o.handle.len() + 1 < w
                    {
                        line.push_span(Span::styled(format!(" {}", o.handle), fg(t.fg)));
                    }
                    note(line, link);
                }
            }
        }
    }
}
