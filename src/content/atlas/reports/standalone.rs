//! Keep the file, excerpt and test in one domain. A shared language is not
//! evidence that a worker is editing somebody else's file or even their repo.
use super::{sample, template, verify_role};
use crate::content::{
    CODE_SNIPPETS, CodeLang, CodeSnippet, ENGINEERING_DOCS, MissionSpec, RoleSpec,
};

impl MissionSpec {
    /// Stable for a worker through the initial read, the edit and the handoff.
    pub fn work_sample(&self, role: RoleSpec) -> (CodeSnippet, &str) {
        if let Some(software) = self.development() {
            let (path, lang, lines) = software.sample(self.role_index(role));
            let role = RoleSpec {
                primary_lang: lang,
                prefers_docs: lang == CodeLang::Markdown,
                ..role
            };
            return (sample(role, path, 1, lines), path);
        }
        if let Some(project) = self.project() {
            let patch = project.patch(role);
            return (patch, patch.default_path);
        }
        if let Some(patch) = example(&self.id, role) {
            return (patch, patch.default_path);
        }

        // Only the primary owner of an artifact can claim a path supplied by
        // the mission. Secondary reviewers retain their dedicated fixtures.
        let shared = template(None, role);
        let primary = matches!(
            role.handle,
            "@arch"
                | "@core-rs"
                | "@api-go"
                | "@web-ts"
                | "@web-stage"
                | "@kernel-cc"
                | "@sre-infra"
                | "@proto-idl"
                | "@zig-io"
                | "@data-sql"
                | "@mac-swift"
                | "@edge-kt"
                | "@gpu-wgsl"
        );
        if !primary {
            return (shared, shared.default_path);
        }
        let lang = role.primary_lang;
        let Some(path) = self.artifacts.iter().find(|art| {
            let ext = art.rsplit('.').next().unwrap_or_default();
            ext == lang.badge()
                || matches!(
                    (lang, ext),
                    (CodeLang::TypeScript, "tsx") | (CodeLang::Cpp, "cu" | "cc")
                )
        }) else {
            return (shared, shared.default_path);
        };
        if let Some(doc) = ENGINEERING_DOCS.iter().find(|d| d.default_path == path) {
            return (sample(role, doc.default_path, 1, doc.lines), path);
        }
        let patch = CODE_SNIPPETS
            .iter()
            .find(|s| s.lang == lang && s.default_path == path)
            .copied()
            .unwrap_or(shared);
        (patch, path)
    }

    pub(crate) fn verification(&self, role: RoleSpec) -> (&'static str, &'static [&'static str]) {
        if let Some(software) = self.development() {
            return (
                software.test(),
                &[
                    "PASS  initial import accepted",
                    "PASS  retry added no duplicates",
                ],
            );
        }
        if let Some(project) = self.project() {
            return project.verify(role);
        }
        if matches!(role.handle, "@core-rs" | "@api-go") {
            return (
                self.check_scenario(role.stage).command,
                &["boundary cases matched", "PASS  32 checks"],
            );
        }
        match (self.id.as_str(), role.handle) {
            (_, "@web-stage" | "@shader-fx" | "@cdn-edge") => (
                "just check-playback",
                &["PASS  cue points matched the master"],
            ),
            _ => verify_role(role),
        }
    }
}

fn example(id: &str, role: RoleSpec) -> Option<CodeSnippet> {
    let (path, lines): (&str, &[&str]) = match (id, role.handle) {
        ("store-video", "@web-stage") => (
            "web/src/player/InteractiveFilmStage.tsx",
            &[
                "-player.play()",
                "+player.seek(scroll.progress * player.duration)",
            ],
        ),
        (_, "@shader-fx") => (
            "shaders/grade.wgsl",
            &[
                "-return sample.rgb;",
                "+return mastering_matrix * sample.rgb;",
            ],
        ),
        (_, "@cdn-edge") => (
            "edge/renditions.rs",
            &[
                "-publish(master)?;",
                "+for profile in profiles {",
                "+    publish(encode(&master, profile)?)?;",
                "+}",
            ],
        ),
        _ => return None,
    };
    Some(sample(role, path, 24, lines))
}
