//! Recognition only suggests a job. A checklist, direct edits or a saved
//! setup can supply the labels a user has chosen to display.
mod git;
mod ledger;
mod output;
mod recognize;
mod saved;
mod setup;
mod sheet;
mod software;
mod workflow;

pub(crate) use git::repository;
pub use git::{Intent, Software, Stack};
pub use ledger::{HISTORY_SECONDS, Ledger, Sample};
pub(crate) use output::aliases;
pub use output::write_private;
pub use recognize::{Detection, Origin, recognize};
pub use setup::{Command, Field, Setup};
pub use workflow::Profile;

use crate::content::{Language, MissionKind, MissionSpec};
use std::{path::Path, sync::Arc};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Rename {
    position: usize,
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub profile: Profile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software: Option<Software>,
    pub volume: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip)]
    pub detection: Option<Detection>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checklist: Vec<String>,
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    edits: Vec<Rename>,
}

impl Plan {
    pub fn new(profile: Profile) -> Self {
        Self {
            profile,
            software: (profile == Profile::Software).then(Software::default),
            volume: profile.volume(),
            unit: None,
            detection: None,
            checklist: Vec::new(),
            title: None,
            edits: Default::default(),
        }
    }

    pub fn detected(d: Detection) -> Self {
        let mut plan = Self::new(d.profile);
        plan.software = d.software;
        plan.detection = Some(d);
        plan
    }

    pub fn set_profile(&mut self, profile: Profile) {
        if self.profile != profile {
            self.profile = profile;
            self.software = (profile == Profile::Software).then(|| {
                self.detection
                    .as_ref()
                    .and_then(|d| d.software)
                    .unwrap_or_default()
            });
            self.volume = profile.volume();
            self.unit = None;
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

    pub fn has_custom_names(&self) -> bool {
        self.title.is_some() || !self.checklist.is_empty() || !self.edits.is_empty()
    }

    pub fn unit(&self, l: Language) -> &str {
        self.unit.as_deref().unwrap_or_else(|| self.profile.unit(l))
    }

    fn validate_unit(unit: &str, l: Language) -> Result<(), &'static str> {
        if unit.is_empty()
            || unit.chars().count() > 10
            || !unit.chars().all(char::is_alphabetic)
            || !(1..=10).contains(&unicode_width::UnicodeWidthStr::width(unit))
        {
            return Err(l.pick(
                "Use a short unit such as boxes or pallets, up to 10 columns.",
                "请用简短的单位，如箱、件或托盘，最长 10 列。",
            ));
        }
        Ok(())
    }

    pub fn title(&self, l: Language) -> &str {
        self.title.as_deref().unwrap_or_else(|| {
            self.software
                .map_or_else(|| self.profile.name(l), |s| s.title(l))
        })
    }

    pub fn task(&self, l: Language, i: usize) -> &str {
        self.label(i).unwrap_or_else(|| self.default_task(l, i).0)
    }

    pub fn label(&self, i: usize) -> Option<&str> {
        self.edits
            .iter()
            .find(|e| e.position == i + 1)
            .map(|e| &e.name)
            .or_else(|| self.checklist.get(i))
            .map(String::as_str)
    }

    fn rename(&mut self, i: usize, name: String) {
        if let Some(item) = self.checklist.get_mut(i) {
            *item = name;
        } else {
            self.edits.retain(|e| e.position != i + 1);
            self.edits.push(Rename {
                position: i + 1,
                name,
            });
        }
    }

    pub(crate) fn validate(&self, l: Language) -> Result<(), &'static str> {
        use recognize::validate_label;
        if self.software.is_some() != (self.profile == Profile::Software)
            || (self.software.is_some() && self.unit.is_some())
        {
            return Err(l.pick(
                "Choose a software template without a batch unit.",
                "软件开发使用代码任务，请勿设置批量单位。",
            ));
        }
        if !(1..=99_999).contains(&self.volume) || self.count() > crate::sim::HARD_MAX_AGENTS {
            return Err(l.pick(
                "Expected 1–99999 items and 1–24 tasks.",
                "每批数量限 1 到 99999，任务限 1 到 24 项",
            ));
        }
        if let Some(unit) = &self.unit {
            Self::validate_unit(unit, l)?;
        }
        for text in self.title.iter().chain(&self.checklist) {
            validate_label(text, l)?;
        }
        for (i, e) in self.edits.iter().enumerate() {
            if !self.checklist.is_empty()
                || !(1..=self.count()).contains(&e.position)
                || self.edits[..i].iter().any(|j| j.position == e.position)
            {
                return Err(l.pick("Invalid task position.", "任务位置无效"));
            }
            validate_label(&e.name, l)?;
        }
        Ok(())
    }

    pub fn count(&self) -> usize {
        if self.checklist.is_empty() {
            if self.software.is_some() { 8 } else { 5 }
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
            ticket_prefix: if self.software.is_some() {
                "DEV"
            } else {
                "DAY"
            }
            .into(),
            kind: MissionKind::Engineering,
            repo_name: self
                .software
                .map_or_else(|| self.title(en).to_string(), |s| s.alias().to_owned()),
            branch: self.software.map_or("daily", |s| s.branch()).into(),
            sprint_goal: self.goal(en).into(),
            milestones: (0..self.count())
                .map(|i| self.task(en, i).to_owned())
                .collect(),
            artifacts: (0..if self.software.is_some() {
                self.count()
            } else {
                5
            })
                .map(|i| self.output(en, i).to_string())
                .collect(),
            local: Some(Arc::new(self)),
        }
    }
}
