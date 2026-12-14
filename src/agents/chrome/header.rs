//! A read-only summary of the worker's own activity. No welcome screens,
//! account details, or client-specific commands are part of the report.
use super::{
    AgentChromeTelemetry, BuiltinPersona::*, Ink, PersonaSpec, Row, Transfer, fit, paint, pair,
};
use crate::{theme::ThemePalette, util::short_filename};

impl PersonaSpec {
    pub fn render_summary(
        &self,
        tel: &AgentChromeTelemetry<'_>,
        width: u16,
        max_rows: u16,
        theme: &ThemePalette,
    ) -> Vec<Row> {
        let w = usize::from(width);
        if w < 14 || max_rows == 0 {
            return Vec::new();
        }
        let p = Ink::new(self, theme);
        let e = tel.recent;
        let file = short_filename(tel.active_file);
        let branch = || Row::from(paint(tel.branch.to_owned(), p.muted));
        let change = || {
            Row::from(vec![
                paint(format!("+{} ", e.added), p.ok),
                paint(format!("-{}", e.removed), p.err),
            ])
        };
        let field = |name: &str, value: &str| {
            Row::from(vec![
                paint(format!("{name}  "), p.accent),
                paint(value.to_owned(), p.text),
            ])
        };
        let route = || match tel.transfer {
            Transfer::Queued { owner, file, .. } | Transfer::Incoming { owner, file } => field(
                owner,
                &format!("→ {}  {}", tel.role_tag, short_filename(file)),
            ),
            Transfer::Running { waiting } => field(tel.role_tag, &format!("→ {waiting} pending")),
            Transfer::Sent { recipients } => {
                field(tel.role_tag, &format!("→ {recipients} released"))
            }
        };
        let command = || match e.latest_command {
            Some(command) => field("Last run", command),
            None => field("File", file),
        };
        let outcome = || match e.latest_result {
            Some(true) => paint("PASS", p.ok),
            Some(false) => paint("FAIL", p.err),
            None if e.latest_command.is_some() => paint("PENDING", p.secondary),
            None => paint("NO RUNS", p.muted),
        };

        let mut lines = match self.layout {
            Outline => vec![
                Row::from(vec![
                    paint(format!("{:02} ", e.reads), p.accent),
                    paint("inspections   ", p.muted),
                    paint(format!("{:02} ", e.edits), p.accent),
                    paint("edits   ", p.muted),
                    paint(format!("{:02} ", e.commands), p.accent),
                    paint("runs", p.muted),
                ]),
                field("Scope", file),
            ],
            Panel => vec![
                pair(field("Artifact", file), change(), w),
                pair(field("Owner", tel.role_tag), branch(), w),
            ],
            Steps => {
                let stage = match tel.transfer {
                    Transfer::Queued { .. } | Transfer::Incoming { .. } => 0,
                    Transfer::Sent { .. } => 4,
                    Transfer::Running { .. } => match tel.phase_label {
                        "SYNC" => 4,
                        "TEST" => 3,
                        "DIFF" | "DOC" => 2,
                        _ => 1,
                    },
                };
                let mut strip = Row::default();
                for (i, name) in ["Intake", "Plan", "Work", "Check", "Send"]
                    .iter()
                    .enumerate()
                {
                    let style = if i == stage {
                        p.tag
                    } else if i < stage {
                        p.ok
                    } else {
                        p.muted
                    };
                    let text = if w >= 38 {
                        format!(" {name} ")
                    } else {
                        format!(" {} ", i + 1)
                    };
                    strip.push_span(paint(text, style));
                }
                vec![
                    strip,
                    field("Step", &format!("{} of 5  ·  {file}", stage + 1)),
                ]
            }
            Compact => vec![pair(field(tel.gate, file), change(), w)],
            Sidebar => vec![field("Project", tel.repo_name), field("Track", tel.branch)],
            Journal => vec![
                pair(
                    field("Log", tel.session_code),
                    paint(format!("{}s active", tel.elapsed_secs), p.muted).into(),
                    w,
                ),
                field("Entry", file),
            ],
            Cards => vec![
                pair(field("Runs", &e.commands.to_string()), outcome().into(), w),
                command(),
            ],
            Queue => vec![route(), field("Output", file)],
            Rail => {
                let chart: String = e
                    .levels
                    .iter()
                    .map(|i| [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'][usize::from(*i).min(8)])
                    .collect();
                vec![
                    pair(field("Events", &chart), change(), w),
                    Row::from(paint("notes   files   runs   results   delivery", p.muted)),
                ]
            }
            Patch => {
                let total = u64::from(e.added) + u64::from(e.removed);
                let len = w.min(40);
                let plus = (len as u64 * u64::from(e.added) / total.max(1)) as usize;
                let meter = if total == 0 {
                    paint("·".repeat(len), p.rule).into()
                } else {
                    Row::from(vec![
                        paint("━".repeat(plus), p.ok),
                        paint("━".repeat(len - plus), p.err),
                    ])
                };
                vec![field("Review", file), pair(meter, change(), w)]
            }
            Shell => vec![
                pair(
                    field("Recorded runs", &e.commands.to_string()),
                    outcome().into(),
                    w,
                ),
                command(),
            ],
            Thread => vec![
                route(),
                field("Route", &format!("{}  /  {}", tel.repo_name, tel.gate)),
            ],
            Script | Image | Video | Audio => vec![pair(
                field(self.modality.badge(), file),
                paint(tel.role_tag.to_owned(), p.secondary).into(),
                w,
            )],
        };
        lines.truncate(usize::from(max_rows));
        lines.into_iter().map(|line| fit(line, w)).collect()
    }
}
