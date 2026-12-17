//! A card loses secondary lines before it loses its slot and task name.
use super::*;

impl Lane<'_, '_> {
    pub(super) fn card(&self, frame: &mut Frame, r: Rect, n: &CollabNode<'_>, even: bool) {
        let (s, t) = (self.snapshot, self.t);
        let a = s.assignment(n);
        let selected = n.is_focused;
        let tint = ink(t, a, n);
        let bg = if selected {
            t.header_bg
        } else if even {
            t.panel_bg
        } else {
            t.composer_bg
        };
        fill(frame, r, bg);
        let fg_name = if selected {
            t.fg_bright
        } else if matches!(n.alert, Some(TaskAlert::Blocked(_))) {
            t.warn
        } else if a.lane(n) == FlowLane::MergedDone {
            t.fg
        } else {
            t.fg_bright
        };
        let status = a.status(n);
        let job = a.task(n);
        let w = r.width as usize;
        let code = if selected {
            format!("▸{:02} ", n.slot_id)
        } else {
            format!(" {:02} ", n.slot_id)
        };
        let chip = if selected {
            tag(t, t.accent_primary)
        } else if n.alert.is_some() || !matches!(a, Assignment::Build) {
            strong(tint)
        } else {
            fg(t.fg_muted)
        };
        let style = if selected {
            tag(t, t.accent_primary)
        } else if n.alert.is_some() || n.is_key_gate() || r.height > 1 {
            strong(fg_name)
        } else {
            fg(fg_name)
        };
        let title = Line::from(vec![Span::styled(code, chip), Span::styled(job, style)]);
        let label = match a.lane(n) {
            FlowLane::InProgress | FlowLane::VerifyingHandoff
                if n.alert.is_none() && matches!(a, Assignment::Build) =>
            {
                format!("{}%", a.percent(n))
            }
            FlowLane::MergedDone => "✓".to_string(),
            FlowLane::Blocked if n.alert.is_none() && matches!(a, Assignment::Build) => s
                .parent(n.index)
                .map_or(String::new(), |p| format!("←{:02}", p.slot_id)),
            _ => status.to_string(),
        };
        let right = if r.height == 1
            && title.width() + display_width(n.handle) + 3 <= w
            && n.alert.is_none()
        {
            Line::styled(format!("{} ", n.handle), fg(t.fg_muted))
        } else if (r.height == 1 || label != status)
            && title.width() + display_width(&label) + 2 <= w
        {
            Line::styled(format!("{label} "), strong(tint))
        } else {
            Line::default()
        };
        if right.width() == 0 {
            frame.render_widget(fit(title, w), row(r, 0));
        } else {
            paint_pair(frame, row(r, 0), title, right);
        }
        if r.height == 1 {
            return;
        }
        let side = if selected {
            t.accent_primary
        } else {
            self.tint
        };
        let label = |body: String, style| {
            Line::from(vec![
                Span::styled("▏", fg(side)),
                Span::styled(format!(" {body}"), style),
            ])
        };
        let owner = label(
            n.handle.to_owned(),
            if selected {
                strong(t.accent_primary)
            } else {
                fg(t.fg)
            },
        );
        let show_ticket = owner.width() + n.ticket_key.len() + 2 < w
            && matches!(a, Assignment::Build)
            && n.alert.is_none();
        let meta = if show_ticket {
            Line::styled(format!("{} ", n.ticket_key), fg(t.fg_muted))
        } else if n.alert.is_none()
            && matches!(a, Assignment::Build)
            && matches!(n.lane, FlowLane::Blocked | FlowLane::MergedDone)
        {
            let stage = n.stage.studio_short_name(s.mission.kind);
            let short = stage.split('/').next().unwrap_or(stage);
            let gate = n.gate_label;
            let text = if owner.width() + gate.len() + short.len() + 3 <= w {
                format!("{gate} {short} ")
            } else {
                format!("{gate} ")
            };
            Line::styled(text, fg(t.fg_muted))
        } else if owner.width() + status.len() + 2 <= w {
            Line::styled(format!("{status} "), fg(tint))
        } else {
            Line::default()
        };
        paint_pair(frame, row(r, 1), owner, meta);
        if r.height < 3 {
            return;
        }
        let (why, color) = self.detail(n, a);
        frame.render_widget(fit(label(why, fg(color)), w), row(r, 2));
        if r.height < 4 {
            return;
        }
        let delivery = match a {
            Assignment::Repair(r) => Some(r.delivery),
            Assignment::Intake(d) => Some(d),
            _ => None,
        };
        let manifest = delivery.and_then(|d| s.atlas.as_ref()?.orders?.manifest(d));
        let short = match a {
            Assignment::Build if w > 27 && display_width(n.active_file) + 3 < w => {
                n.active_file.to_owned()
            }
            Assignment::Build => n.short_file.to_owned(),
            Assignment::Check(j) => format!("Release v{}", j.revision),
            Assignment::Repair(r) => manifest.map_or_else(
                || format!("Attempt {}", r.delivery.attempt),
                |m| format!("{} rows", m.records),
            ),
            Assignment::Intake(d) => manifest.map_or_else(
                || {
                    d.revision
                        .map_or_else(|| "Await release".into(), |rev| format!("Release v{rev}"))
                },
                |m| format!("{} expected", m.expected),
            ),
        };
        let suffix = if show_ticket && w >= 25 && display_width(&short) + status.len() + 5 <= w {
            Line::styled(format!("{status} "), strong(tint))
        } else {
            Line::default()
        };
        paint_pair(frame, row(r, 3), label(short, fg(t.fg_muted)), suffix);
        if r.height < 5 {
            return;
        }
        if matches!(a, Assignment::Intake(_)) {
            frame.render_widget(
                fit(label("Await receipt".into(), fg(t.fg_muted)), w),
                row(r, 4),
            );
            return;
        }
        let progress = a.percent(n) as usize;
        let nbar = w.saturating_sub(10);
        let done = nbar * progress.min(100) / 100;
        let meter = Line::from(vec![
            Span::styled("▏ ", fg(side)),
            Span::styled("━".repeat(done), strong(tint)),
            Span::styled("─".repeat(nbar - done), fg(t.border_muted)),
            Span::styled(format!(" {progress:>3}%"), fg(tint)),
        ]);
        frame.render_widget(meter, row(r, 4));
        if r.height >= 6 {
            let desc = match a {
                Assignment::Build => n.task.title,
                Assignment::Check(j) => j.action(),
                Assignment::Intake(_) => return,
                Assignment::Repair(r) => r.job.task(),
            };
            frame.render_widget(fit(label(desc.to_string(), fg(t.fg)), w), row(r, 5));
        }
    }

    fn detail(&self, n: &CollabNode<'_>, a: Assignment) -> (String, Color) {
        let (s, t) = (self.snapshot, self.t);
        match a {
            Assignment::Repair(r) => (r.job.incident.failure.into(), t.warn),
            Assignment::Intake(d) => {
                let name = &s.atlas.as_ref().expect("linked assignment").projects[d.from]
                    .mission
                    .id;
                (format!("From {name}"), t.warn)
            }
            Assignment::Check(j) => {
                let [from, to] = j.handoff().map(|id| id.map_or("CI", |i| s.nodes[i].handle));
                (format!("{from} → {to}"), t.accent_secondary)
            }
            Assignment::Build => {
                if let Some(alert) = n.alert {
                    return match alert {
                        TaskAlert::Blocked(cause) => (format!("Blocked by {cause}"), t.warn),
                        _ => (alert.detail().into(), ink(t, a, n)),
                    };
                }
                if self.shared_input.is_some() {
                    return (n.role_title.to_string(), t.fg_muted);
                }
                if n.lane == FlowLane::Blocked
                    && let Some(p) = s.parent(n.index)
                {
                    return (format!("Wait for {}", p.handle), t.fg_muted);
                }
                let mut next = s.children(n.index);
                if let Some(first) = next.next() {
                    let count = next.count();
                    let suffix = if count == 0 {
                        String::new()
                    } else {
                        format!(" +{count}")
                    };
                    (format!("→ {}{suffix}", first.handle), self.tint)
                } else if let Some(p) = s.parent(n.index) {
                    (format!("← {}", p.handle), t.fg_muted)
                } else {
                    (n.role_title.to_string(), t.fg_muted)
                }
            }
        }
    }
}
