//! Repository briefs for the multi-project simulation. Each is also a standalone mission.
//! Keep the brief, examples and checks together so reports tell the same story
//! as the collaboration map.

mod reports;
mod scenes;

pub use scenes::*;

use super::{
    CheckScenario, MissionKind, MissionSpec, PipelineStage, RoleSpec, STARTUP_ROLES, TaskName,
};

// At the largest team size, pair the first four engineers with independent
// reviewers. Reuse the language and wave, give each reviewer a separate file.
pub const ATLAS_ROLES: &[RoleSpec] = &{
    let base = STARTUP_ROLES.len();
    let mut roles = [STARTUP_ROLES[0]; STARTUP_ROLES.len() + 4];
    let mut i = 0;
    while i < base {
        roles[i] = STARTUP_ROLES[i];
        i += 1;
    }
    roles[base] = RoleSpec {
        handle: "@field-rfc",
        title: "Field Requirements",
        ..roles[0]
    };
    roles[base + 1] = RoleSpec {
        handle: "@oracle-rs",
        title: "Reference Model",
        ..roles[1]
    };
    roles[base + 2] = RoleSpec {
        handle: "@compat-go",
        title: "Client Compatibility",
        ..roles[2]
    };
    roles[base + 3] = RoleSpec {
        handle: "@a11y-ts",
        title: "Accessibility Review",
        ..roles[3]
    };
    roles
};

pub struct Project {
    pub id: &'static str,
    pub company: &'static str,
    pub prefix: &'static str,
    pub goal: &'static str,
    pub milestones: [&'static str; 4],
    files: [&'static str; 7],
    tasks: &'static [(&'static str, &'static str, &'static str)],
    checks: [CheckScenario; 3],
    storage: &'static [&'static str],
    sdk: &'static [&'static str],
    qa: &'static [&'static str],
    core: &'static [&'static str],
    api: &'static [&'static str],
}

impl Project {
    pub fn mission(&'static self) -> MissionSpec {
        MissionSpec {
            local: None,
            id: self.id.into(),
            kind: MissionKind::Engineering,
            ticket_prefix: self.prefix.into(),
            company: self.company.into(),
            repo_name: self.id.into(),
            branch: format!(
                "feat/{}",
                self.files[1]
                    .trim_start_matches("src/")
                    .trim_end_matches(".rs")
            ),
            sprint_goal: self.goal.into(),
            milestones: self.milestones.iter().map(|s| (*s).into()).collect(),
            artifacts: ATLAS_ROLES
                .iter()
                .map(|role| self.patch(*role).default_path.into())
                .collect(),
        }
    }

    pub fn task(&self, handle: &str) -> Option<TaskName> {
        self.tasks
            .iter()
            .find(|t| t.0 == handle)
            .map(|&(_, short, title)| TaskName { short, title })
    }

    pub fn check(&self, stage: PipelineStage) -> Option<CheckScenario> {
        match stage {
            PipelineStage::SpecArch => Some(self.checks[0]),
            PipelineStage::CoreEngine => Some(self.checks[1]),
            PipelineStage::ApiSdk => Some(self.checks[2]),
            _ => None,
        }
    }
}

pub const NOTES: &[&str] = &[
    "Checking the boundary cases in {file}.",
    "Comparing the output with the previous release.",
    "Checking the sample in {artifact} from {peer}.",
    "Replaying a partial batch before the full run.",
    "Checking the oldest input record against the new format.",
    "Confirming that replay gives the same result twice.",
];

impl MissionSpec {
    pub fn project(&self) -> Option<&'static Project> {
        all_projects().find(|p| p.id == self.id)
    }
}

const fn check(
    command: &'static str,
    problem: &'static str,
    recovery: &'static str,
) -> CheckScenario {
    CheckScenario {
        command,
        problem,
        recovery,
    }
}
