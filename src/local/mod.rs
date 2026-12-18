//! Local files provide hints for a fictional shift. Only an explicit
//! checklist is allowed to carry the user's own wording into the UI.
mod ledger;
mod recognize;
mod setup;
mod sheet;
mod workflow;

pub use ledger::{HISTORY_SECONDS, Ledger, Sample};
pub use recognize::{Detection, Origin, recognize};
pub use setup::{Command, Field, Setup};
pub use workflow::Profile;

use crate::content::{Language, MissionKind, MissionSpec};
use std::{path::Path, sync::Arc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub profile: Profile,
    pub volume: u32,
    pub detection: Option<Detection>,
    pub checklist: Vec<String>,
    pub title: Option<String>,
    edits: std::collections::BTreeMap<usize, String>,
}

impl Plan {
    pub fn new(profile: Profile) -> Self {
        Self {
            profile,
            volume: profile.volume(),
            detection: None,
            checklist: Vec::new(),
            title: None,
            edits: Default::default(),
        }
    }

    pub fn detected(d: Detection) -> Self {
        let mut plan = Self::new(d.profile);
        plan.detection = Some(d);
        plan
    }

    pub fn set_profile(&mut self, profile: Profile) {
        if self.profile != profile {
            self.profile = profile;
            self.volume = profile.volume();
            self.edits.clear();
        }
    }

    pub fn load_tasks(&mut self, path: &Path, l: Language) -> Result<(), &'static str> {
        let (title, tasks) = recognize::read_checklist(path, l)?;
        self.edits.clear();
        self.title = title;
        self.checklist = tasks;
        Ok(())
    }

    pub fn title(&self, l: Language) -> &str {
        self.title
            .as_deref()
            .unwrap_or_else(|| self.profile.name(l))
    }

    pub fn task(&self, l: Language, i: usize) -> &str {
        self.label(i).unwrap_or_else(|| self.profile.task(l, i))
    }

    pub fn label(&self, i: usize) -> Option<&str> {
        self.edits
            .get(&i)
            .or_else(|| self.checklist.get(i))
            .map(String::as_str)
    }

    pub fn count(&self) -> usize {
        if self.checklist.is_empty() {
            5
        } else {
            self.checklist.len()
        }
    }

    pub fn mission(self) -> MissionSpec {
        let en = Language::En;
        let p = self.profile;
        MissionSpec {
            id: format!("local-{}", p.id()),
            company: "My team".into(),
            ticket_prefix: "DAY".into(),
            kind: MissionKind::Engineering,
            repo_name: self.title(en).to_string(),
            branch: "daily".into(),
            sprint_goal: p.goal(en).into(),
            milestones: (0..self.count())
                .map(|i| self.task(en, i).to_owned())
                .collect(),
            artifacts: (0..5).map(|i| p.output(en, i).to_string()).collect(),
            local: Some(Arc::new(self)),
        }
    }
}
