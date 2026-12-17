//! A small point-in-time work index, built only while the inbox is open.
//! Index business terms and handoff endpoints, never the full transcripts.
use super::{CollabSnapshot, atlas::AtlasSnapshot};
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
    pub company: String,
    pub key: String,
    pub handle: &'static str,
    pub task: &'static str,
    pub status: &'static str,
    pub detail: String,
    pub files: String,
    pub priority: Priority,
    text: String,
}

#[derive(Default)]
pub struct Inbox {
    pub query: String,
    pub cursor: usize,
    pub attention: usize,
    entries: Vec<Entry>,
    matches: Vec<usize>,
}

impl Inbox {
    pub fn capture(foreground: &Simulation, atlas: Option<&Atlas>) -> Self {
        let mut inbox = Self::default();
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
        let repair = summary.and_then(|p| p.repair);
        let hold = summary.and_then(|p| p.waiting_for);
        let m = snap.mission;
        for node in &snap.nodes {
            let worker = node.index;
            let mut files = vec![node.short_file.to_owned()];
            if let Some(atlas) = atlas {
                for d in &atlas.links {
                    for endpoint in atlas.endpoints(*d) {
                        if endpoint == (project, worker) {
                            let (other, arrow) = if project == d.from {
                                (d.to, "→")
                            } else {
                                (d.from, "←")
                            };
                            let peer = &atlas.projects[other].mission.id;
                            files.push(format!("{arrow} {} · {peer}", d.file));
                        }
                    }
                }
            }
            let mut status = node.status();
            let mut task = node.task.short;
            let (priority, detail) = if let Some(r) = repair.filter(|r| r.worker == worker) {
                status = r.job.label();
                task = r.delivery.file;
                (
                    Priority::Repair,
                    format!("{} · {}", r.job.incident.failure, r.job.task()),
                )
            } else if let Some(job) = snap.review.filter(|j| j.owner() == worker) {
                status = job.stage.label();
                task = "Release check";
                let priority = if job.stage == ReviewStage::Changes {
                    Priority::Changes
                } else {
                    Priority::Review
                };
                (priority, job.action().to_owned())
            } else if let Some(link) = hold.filter(|_| team.release_owner() == worker) {
                status = "HOLD";
                task = link.file;
                (Priority::Hold, format!("Merge waits for {}", link.file))
            } else if let Some(alert) = node.alert {
                if let TaskAlert::Blocked(cause) = alert {
                    (Priority::Blocked, format!("Blocked by {cause}"))
                } else {
                    (Priority::Failed, alert.detail().to_owned())
                }
            } else if team.workers[worker].dag_state.is_waiting() {
                let parent = snap.parent(worker).map_or("upstream", |n| n.handle);
                (
                    Priority::Queued,
                    format!("Waiting for {parent} · {}", node.task.title),
                )
            } else if team.workers[worker].dag_state.is_done() {
                (Priority::Done, node.task.title.to_owned())
            } else {
                (Priority::Active, node.task.title.to_owned())
            };
            let files = files.join("   ");
            let text = format!(
                "{} {} {} {} {} {} {} {} {} {} {} {} {detail} {files} {task} {status}",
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
                node.persona_id
            )
            .to_lowercase();
            self.entries.push(Entry {
                project,
                worker,
                repo: m.id.clone(),
                company: m.company.clone(),
                key: node.ticket_key.clone(),
                handle: node.handle,
                status,
                task,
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
