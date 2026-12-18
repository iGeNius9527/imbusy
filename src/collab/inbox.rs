//! A small point-in-time work index, built only while the inbox is open.
//! Index business terms and handoff endpoints, never the full transcripts.
use super::{CollabSnapshot, atlas::AtlasSnapshot, work::Assignment};
use crate::content::Language;
use crate::sim::{ReviewStage, Simulation, TaskAlert, atlas::Atlas};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Repair,
    Failed,
    Changes,
    Review,
    Hold,
    Active,
    Blocked,
    Queued,
    Done,
}

pub struct Entry {
    pub project: usize,
    pub worker: usize,
    pub repo: String,
    pub title: String,
    pub person: &'static str,
    pub company: String,
    pub key: String,
    pub handle: &'static str,
    pub task: String,
    pub status: &'static str,
    pub detail: String,
    pub files: String,
    pub priority: Priority,
    text: String,
}

#[derive(Default)]
pub struct Inbox {
    pub lang: Language,
    pub query: String,
    pub cursor: usize,
    pub attention: usize,
    entries: Vec<Entry>,
    matches: Vec<usize>,
}

impl Inbox {
    pub fn capture(foreground: &Simulation, atlas: Option<&Atlas>) -> Self {
        Self::localized(foreground, atlas, Language::En)
    }

    pub fn localized(foreground: &Simulation, atlas: Option<&Atlas>, lang: Language) -> Self {
        let mut inbox = Self {
            lang,
            ..Self::default()
        };
        let portfolio = atlas.map(|a| AtlasSnapshot::capture(a, foreground));
        if let Some(a) = atlas {
            for (i, team) in a.teams(foreground).into_iter().enumerate() {
                inbox.add_team(team, i, portfolio.as_ref());
            }
        } else {
            inbox.add_team(foreground, 0, None);
        }
        inbox
            .entries
            .sort_by_key(|e| (e.priority, e.project, e.worker));
        inbox.attention = inbox
            .entries
            .iter()
            .take_while(|e| e.priority <= Priority::Review)
            .count();
        inbox.filter();
        inbox
    }

    fn add_team(&mut self, team: &Simulation, project: usize, atlas: Option<&AtlasSnapshot<'_>>) {
        let snap = CollabSnapshot::capture(team, 0);
        let summary = atlas.map(|a| &a.projects[project]);
        let m = snap.mission;
        let l = self.lang;
        let langs = [Language::En, Language::Zh];
        for node in &snap.nodes {
            let worker = node.index;
            let mut terms = vec![node.short_file.to_owned()];
            let mut files = Vec::new();
            if let Some(atlas) = atlas {
                for d in &atlas.links {
                    for endpoint in atlas.endpoints(*d) {
                        if endpoint == (project, worker) {
                            let (other, arrow) = if project == d.from {
                                (d.to, "→")
                            } else {
                                (d.from, "←")
                            };
                            let peer = atlas.projects[other].mission;
                            terms.push(format!("{} {}", d.file, peer.id));
                            for language in langs {
                                terms.push(format!(
                                    "{} {}",
                                    language.file(d.file),
                                    language.project(peer)
                                ));
                            }
                            files.push(format!("{arrow} {} · {}", l.file(d.file), l.project(peer)));
                        }
                    }
                }
            }
            let assignment = Assignment::for_worker(summary, snap.review, worker);
            for language in langs {
                terms.push(format!(
                    "{} {} {} {} {} {} {} {}",
                    language.company(&m.company),
                    language.project(m),
                    language.actor(m, worker),
                    language.task(m, worker),
                    language.explanation(m, worker),
                    language.status(assignment, node),
                    language.assignment(m, worker, assignment),
                    language.stage(m, node.stage)
                ));
            }
            let task = l.assignment(m, worker, assignment);
            let status = l.status(assignment, node);
            let (priority, detail) = if let Assignment::Repair(r) = assignment {
                (Priority::Repair, {
                    terms.push(format!(
                        "{} {} {}",
                        r.delivery.file,
                        r.job.incident.failure,
                        r.job.task()
                    ));
                    l.issue(r.delivery.file).to_owned()
                })
            } else if let Assignment::Check(job) = assignment {
                let priority = if job.stage == ReviewStage::Changes {
                    Priority::Changes
                } else {
                    Priority::Review
                };
                (
                    priority,
                    if job.stage == ReviewStage::Changes {
                        l.proof(m)
                    } else {
                        l.rule(m)
                    }
                    .to_owned(),
                )
            } else if let Assignment::Intake(link) = assignment {
                (
                    Priority::Hold,
                    format!("{} {}", l.pick("Waiting for", "等待"), l.file(link.file)),
                )
            } else if let Some(alert) = node.alert {
                if let TaskAlert::Blocked(cause) = alert {
                    let owner = snap
                        .nodes
                        .iter()
                        .find(|n| n.task.short == cause)
                        .map_or(cause, |c| l.actor(m, c.index));
                    (
                        Priority::Blocked,
                        format!("{} {owner}", l.pick("Blocked by", "等待")),
                    )
                } else {
                    (Priority::Failed, l.problem(alert.detail()).to_owned())
                }
            } else if team.workers[worker].dag_state.is_waiting() {
                let parent = snap
                    .parent(worker)
                    .map_or(l.pick("previous task", "上一步"), |n| {
                        l.actor(m, n.index)
                    });
                (
                    Priority::Queued,
                    format!(
                        "{} {parent} · {}",
                        l.pick("Waiting for", "等待"),
                        l.explanation(m, worker)
                    ),
                )
            } else if team.workers[worker].dag_state.is_done() {
                (Priority::Done, l.explanation(m, worker).to_owned())
            } else {
                (Priority::Active, l.explanation(m, worker).to_owned())
            };
            if files.is_empty() {
                files.push(format!(
                    "{}  ·  {}",
                    l.pick("Acceptance", "验收标准"),
                    l.rule(m)
                ));
            }
            let files = files.join("   ");
            let terms = terms.join(" ");
            let text = if m.local.is_some() {
                format!("{detail} {files} {task} {status} {terms}")
            } else {format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {detail} {files} {task} {status} {terms} {} {}",
                m.id,
                m.repo_name,
                m.company,
                m.branch,
                node.ticket_key,
                node.handle,
                node.role_title,
                node.active_file,
                node.task.short,
                node.task.title,
                node.gate_label,
                node.persona_id, assignment.status(node),assignment.task(node)
            )}
            .to_lowercase();
            self.entries.push(Entry {
                project,
                worker,
                repo: m.id.clone(),
                title: l.project(m).to_owned(),
                person: l.actor(m, worker),
                company: m.company.clone(),
                key: node.ticket_key.clone(),
                handle: node.handle,
                status,
                task: task.to_owned(),
                priority,
                files,
                detail,
                text,
            });
        }
    }

    pub fn filter(&mut self) {
        let query = self.query.to_lowercase();
        self.cursor = 0;
        self.matches.clear();
        self.matches.extend(
            self.entries
                .iter()
                .enumerate()
                .filter(|(_, e)| query.split_whitespace().all(|word| e.text.contains(word)))
                .map(|(idx, _)| idx),
        );
    }

    pub fn results(&self) -> usize {
        self.matches.len()
    }

    pub fn entry(&self, row: usize) -> Option<&Entry> {
        self.matches.get(row).and_then(|&idx| self.entries.get(idx))
    }

    pub fn move_by(&mut self, delta: isize) {
        self.cursor = self
            .cursor
            .saturating_add_signed(delta)
            .min(self.results().saturating_sub(1));
    }
}
