//! Keep the task readable at one row per card. More room reveals who is
//! waiting, what they need and how far the selected worker has progressed.
use super::*;

impl Lane<'_, '_> {
    pub(super) fn card(&self, frame: &mut Frame, r: Rect, n: &CollabNode<'_>, even: bool) {
        let (s, t) = (self.snapshot, self.t);
        let l = s.lang;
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
        let name = l.actor(s.mission, n.index);
        let job = l.assignment(s.mission, n.index, a);
        let w = r.width as usize;
        let normal = if n.alert.is_some() {
            tint
        } else if a.lane(n) == FlowLane::MergedDone {
            t.fg
        } else {
            t.fg_bright
        };
        let style = if selected {
            tag(t, t.accent_primary)
        } else {
            strong(normal)
        };
        let title = Line::styled(
            format!("{}{job}", if selected { "▸ " } else { "  " }),
            style,
        );
        let active = matches!(a.lane(n), FlowLane::InProgress | FlowLane::VerifyingHandoff);
        let pct = a.percent(n).min(100);
        let badge = if r.height == 1 {
            name.to_owned()
        } else if n.alert.is_some() || !matches!(a, Assignment::Build) {
            l.status(a, n).to_owned()
        } else if active {
            format!("{pct}%")
        } else if a.lane(n) == FlowLane::MergedDone {
            "✓".to_owned()
        } else {
            String::new()
        };
        let show_badge = !badge.is_empty() && title.width() + display_width(&badge) + 2 <= w;
        let right = if show_badge {
            Line::styled(
                format!("{badge} "),
                strong(if r.height == 1 { t.fg_muted } else { tint }),
            )
        } else {
            Line::default()
        };
        paint_pair(frame, row(r, 0), title, right);
        if r.height == 1 {
            return;
        }
        let is_root = s.is_action_root(n.index);
        let rail = if selected || is_root || n.is_key_gate() {
            "▎"
        } else {
            "▏"
        };
        let side = if matches!(a, Assignment::Build)
            && matches!(n.alert, Some(TaskAlert::Failed(_)))
        {
            t.err
        } else if matches!(a, Assignment::Repair(_) | Assignment::Intake(_))
            || matches!(a, Assignment::Check(j) if j.stage == crate::sim::ReviewStage::Changes)
            || (matches!(a, Assignment::Build) && matches!(n.alert, Some(TaskAlert::Retrying(_))))
        {
            t.warn
        } else if selected {
            t.accent_primary
        } else {
            self.tint
        };
        let label = |body: &str, style| {
            Line::from(vec![
                Span::styled(rail, fg(side)),
                Span::styled(format!(" {body}"), style),
            ])
        };
        let (kind, kind_ink) = match WorkType::for_node(s, n) {
            WorkType::Bug => (l.pick("Bug", "缺陷"), t.err),
            WorkType::Review => (l.pick("Review", "审核"), t.accent_secondary),
            WorkType::Task => (l.pick("Task", "任务"), t.accent_primary),
            WorkType::Test => (l.pick("Test", "测试"), t.ok),
            WorkType::Delivery => (l.pick("Handoff", "交接"), t.warn),
            WorkType::Release => (l.pick("Release", "上线"), t.accent_secondary),
        };
        let owner = Line::styled(
            format!("{name} "),
            if selected {
                strong(t.accent_primary)
            } else {
                fg(t.fg_bright)
            },
        );
        let mut meta = Line::from(vec![
            Span::styled(format!("{rail} "), fg(side)),
            Span::styled(format!(" {kind} "), tag(t, kind_ink)),
        ]);
        let high = matches!(a, Assignment::Repair(_))
            || n.alert
                .is_some_and(|alert| !matches!(alert, TaskAlert::Blocked(_)))
            || (n.is_wave_gatekeeper && active);
        let priority = if high {
            l.pick("  ↑ High", "  ↑ 高优先")
        } else {
            ""
        };
        let warn = if n.alert.is_some() && !show_badge {
            format!("  {}", l.status(a, n))
        } else {
            priority.to_owned()
        };
        if meta.width() + display_width(&warn) + owner.width() < w {
            meta.push_span(Span::styled(warn, strong(t.warn)));
        } else if high && meta.width() + owner.width() + 3 <= w {
            meta.push_span(Span::styled(" ↑", strong(t.warn)));
        }
        if s.mission.is_software() && r.width >= 30 && !n.short_file.is_empty() {
            let file_tag = format!("  {}", n.short_file);
            if meta.width() + display_width(&file_tag) + owner.width() < w {
                meta.push_span(Span::styled(file_tag, fg(t.fg_muted)));
            }
        }
        paint_pair(frame, row(r, 1), meta, owner);
        if r.height < 3 {
            return;
        }
        let max_w = w.saturating_sub(3);
        let (mut why, mut color, mut diff_counts) = self.detail(n, a, max_w, is_root);
        if n.alert.is_some() && !show_badge && !matches!(n.alert, Some(TaskAlert::Blocked(_))) {
            let status = l.status(a, n);
            if !why.is_empty() && display_width(status) + 3 + display_width(&why) <= max_w {
                why = format!("{status} · {why}");
            } else {
                why = status.to_owned();
                diff_counts = None;
            }
            color = tint;
        } else if active && !show_badge && n.alert.is_none() && matches!(a, Assignment::Build) {
            why = format!("{pct}%  {why}");
            color = tint;
        }
        let mut next = 2;
        if !why.is_empty() {
            let detail_line = if let Some((added, removed)) = diff_counts {
                let mut spans = vec![Span::styled(rail, fg(side))];
                let suffix = format!("+{added} −{removed}");
                let lead = why.strip_suffix(&suffix).unwrap_or(&why);
                if !lead.is_empty() {
                    spans.push(Span::styled(format!(" {lead}"), fg(color)));
                    spans.push(Span::styled(format!("+{added}"), fg(t.ok)));
                } else {
                    spans.push(Span::styled(format!(" +{added}"), fg(t.ok)));
                }
                spans.push(Span::styled(format!(" −{removed}"), fg(t.err)));
                Line::from(spans)
            } else {
                label(&why, fg(color))
            };
            frame.render_widget(fit(detail_line, w), row(r, next));
            next += 1;
        }
        let meter = active && r.height >= 4;
        let stop = r.height - u16::from(meter);
        let desc = team::description(s, n);
        if desc != job && desc != why && next < stop {
            let lines = team::wrap(desc, w.saturating_sub(3));
            if lines.len() <= usize::from(stop - next) {
                for part in lines {
                    frame.render_widget(fit(label(&part, fg(t.fg_muted)), w), row(r, next));
                    next += 1;
                }
            } else if next == 2 && n.alert.is_none() {
                frame.render_widget(fit(label(l.status(a, n), fg(tint)), w), row(r, next));
            }
        }
        if meter {
            let phase_tag = if w >= 26 {
                let text = if s.mission.is_software()
                    && matches!(a, Assignment::Build)
                    && n.alert.is_none()
                {
                    if l == crate::content::Language::Zh {
                        match n.phase {
                            crate::sim::AgentPhase::Thinking => "思考",
                            crate::sim::AgentPhase::Exploring => "查阅",
                            crate::sim::AgentPhase::Coding => "编辑",
                            crate::sim::AgentPhase::Documenting => "文档",
                            crate::sim::AgentPhase::Verifying => "测试",
                            crate::sim::AgentPhase::Syncing => "同步",
                        }
                    } else {
                        n.phase.badge()
                    }
                } else {
                    l.status(a, n)
                };
                format!("{text} ")
            } else {
                String::new()
            };
            let len = w.saturating_sub(4 + display_width(&phase_tag));
            let done = len * pct as usize / 100;
            let mut spans = vec![Span::styled(format!("{rail} "), fg(side))];
            if !phase_tag.is_empty() {
                spans.push(Span::styled(phase_tag, strong(tint)));
            }
            spans.push(Span::styled("━".repeat(done), strong(tint)));
            spans.push(Span::styled("─".repeat(len - done), fg(t.border_muted)));
            frame.render_widget(Line::from(spans), row(r, stop));
        }
    }

    fn detail(
        &self,
        n: &CollabNode<'_>,
        a: Assignment,
        max_w: usize,
        is_root: bool,
    ) -> (String, Color, Option<(u32, u32)>) {
        let (s, t) = (self.snapshot, self.t);
        let l = s.lang;
        let name = |i| l.actor(s.mission, i);
        let blast = if is_root { s.blast_radius(n.index) } else { 0 };
        let blast_text = || {
            if l == crate::content::Language::Zh {
                format!("影响 {blast} 项")
            } else {
                format!("Blocks {blast}")
            }
        };
        let with_blast = |base: String| {
            if blast == 0 {
                return base;
            }
            let b = blast_text();
            let combined = format!("{base} · {b}");
            if display_width(&combined) <= max_w {
                combined
            } else {
                b
            }
        };
        let diff = (s.mission.is_software() && n.diff_added + n.diff_removed > 0)
            .then_some((n.diff_added, n.diff_removed));
        let diff_str = diff.map(|(added, removed)| format!("+{added} −{removed}"));
        match a {
            Assignment::Repair(r) => (with_blast(l.file(r.delivery.file).to_owned()), t.warn, None),
            Assignment::Intake(d) => {
                let m = s.atlas.as_ref().expect("linked assignment").projects[d.from].mission;
                let base = format!("{} {}", l.pick("From", "来自"), l.project(m));
                (with_blast(base), t.warn, None)
            }
            Assignment::Check(j) => {
                let [from, to] = j
                    .handoff()
                    .map(|id| id.map_or_else(|| l.pick("Auto check", "自动检查"), name));
                (
                    with_blast(format!("{from} → {to}")),
                    if blast > 0 {
                        t.warn
                    } else {
                        t.accent_secondary
                    },
                    None,
                )
            }
            Assignment::Build => {
                if let Some(alert) = n.alert {
                    match alert {
                        TaskAlert::Blocked(cause) => {
                            if let Some((up, up_pct)) = s.upstream_progress(n.index) {
                                let text = if up_pct > 0 {
                                    format!(
                                        "{} {} · {up_pct}%",
                                        l.pick("Blocked by", "等待"),
                                        name(up.index)
                                    )
                                } else {
                                    format!("{} {}", l.pick("Blocked by", "等待"), name(up.index))
                                };
                                return (text, t.warn, None);
                            }
                            if let Some(cause) =
                                s.nodes.iter().find(|other| other.task.short == cause)
                            {
                                return (
                                    format!(
                                        "{} {}",
                                        l.pick("Blocked by", "等待"),
                                        name(cause.index)
                                    ),
                                    t.warn,
                                    None,
                                );
                            }
                        }
                        _ => {
                            if blast > 0 {
                                let b = blast_text();
                                if let Some(first) = s.children(n.index).next() {
                                    let with_next = format!("{b} → {}", name(first.index));
                                    if display_width(&with_next) <= max_w {
                                        return (with_next, ink(t, a, n), None);
                                    }
                                }
                                if let (Some(counts), Some(ds)) = (diff, diff_str.as_deref()) {
                                    let with_diff = format!("{b} · {ds}");
                                    if display_width(&with_diff) <= max_w {
                                        return (with_diff, ink(t, a, n), Some(counts));
                                    }
                                }
                                return (b, ink(t, a, n), None);
                            }
                            if let (Some(counts), Some(ds)) = (diff, diff_str) {
                                return (ds, ink(t, a, n), Some(counts));
                            }
                            return (String::new(), t.warn, None);
                        }
                    }
                }
                if n.lane == FlowLane::Blocked
                    && let Some((up, up_pct)) = s.upstream_progress(n.index)
                {
                    if up_pct > 0 {
                        return (
                            format!(
                                "{} {} · {up_pct}%",
                                l.pick("Wait for", "等待"),
                                name(up.index)
                            ),
                            t.fg_muted,
                            None,
                        );
                    }
                    if self.shared_input.is_some() {
                        return (String::new(), t.fg_muted, None);
                    }
                    return (
                        format!("{} {}", l.pick("Wait for", "等待"), name(up.index)),
                        t.fg_muted,
                        None,
                    );
                }
                if self.shared_input.is_some() {
                    return (String::new(), t.fg_muted, None);
                }
                if n.lane == FlowLane::MergedDone
                    && let (Some(counts), Some(ds)) = (diff, diff_str.as_deref())
                {
                    if !n.short_file.is_empty() {
                        let with_file = format!("✓ {} {ds}", n.short_file);
                        if display_width(&with_file) <= max_w {
                            return (with_file, t.ok, Some(counts));
                        }
                    }
                    let with_check = format!("✓ {ds}");
                    if display_width(&with_check) <= max_w {
                        return (with_check, t.ok, Some(counts));
                    }
                    return (ds.to_owned(), t.ok, Some(counts));
                }
                let mut next = s.children(n.index);
                let (base, color) = if let Some(first) = next.next() {
                    let count = next.count();
                    let suffix = if count == 0 {
                        String::new()
                    } else {
                        format!(" +{count}")
                    };
                    (format!("→ {}{suffix}", name(first.index)), self.tint)
                } else if let Some(p) = s.parent(n.index) {
                    (format!("← {}", name(p.index)), t.fg_muted)
                } else {
                    (String::new(), t.fg_muted)
                };
                if let (Some(counts), Some(ds)) = (diff, diff_str) {
                    if base.is_empty() {
                        return (ds, color, Some(counts));
                    }
                    let combined = format!("{base} · {ds}");
                    if display_width(&combined) <= max_w {
                        return (combined, color, Some(counts));
                    }
                }
                (base, color, None)
            }
        }
    }
}
