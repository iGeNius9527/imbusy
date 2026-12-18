//! Project names and Git strings stop at this boundary. Only choices
//! from the built-in program and task catalogs can leave the recognizer.
use super::{Detection, Origin, Profile};
use crate::content::Language;
use serde::{Deserialize, Serialize};
use std::{fs, io::Read, path::Path};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stack {
    #[default]
    General,
    Rust,
    Web,
    Python,
    Go,
    Jvm,
    Native,
    Apple,
    Dotnet,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Intent {
    #[default]
    Develop,
    Fix,
    Feature,
    Test,
    Docs,
    Release,
    Refactor,
}

/// A reusable, anonymous choice of demo templates. No free-form strings.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Software {
    pub stack: Stack,
    pub intent: Intent,
}

impl Stack {
    pub fn label(self) -> &'static str {
        match self {
            Self::General => "Git",
            Self::Rust => "Rust",
            Self::Web => "Web",
            Self::Python => "Python",
            Self::Go => "Go",
            Self::Jvm => "JVM",
            Self::Native => "C/C++",
            Self::Apple => "Swift",
            Self::Dotnet => ".NET",
        }
    }
}

impl Intent {
    pub(super) fn next(self, delta: i32) -> Self {
        let choices = [
            Self::Develop,
            Self::Fix,
            Self::Feature,
            Self::Test,
            Self::Docs,
            Self::Release,
            Self::Refactor,
        ];
        let pos = choices.iter().position(|&v| v == self).unwrap_or(0);
        choices[(pos as i32 + delta.signum()).rem_euclid(choices.len() as i32) as usize]
    }

    pub fn label(self, l: Language) -> &'static str {
        let (en, zh) = match self {
            Self::Develop => ("Development", "开发"),
            Self::Fix => ("Bug fix", "缺陷修复"),
            Self::Feature => ("New feature", "新功能"),
            Self::Test => ("Testing", "测试"),
            Self::Docs => ("Documentation", "文档"),
            Self::Release => ("Release", "版本发布"),
            Self::Refactor => ("Refactor", "重构"),
        };
        l.pick(en, zh)
    }
}

// A regular .git file is a common worktree/submodule marker. Treat it as
// opaque, even when its target looks local. Never look for an ancestor repo.
fn ordinary(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

fn intent(head: &Path) -> Option<Intent> {
    if !ordinary(head) {
        return None;
    }
    // Read no more than the fixed prefix and a short category. Neither
    // detached hashes nor the rest of a branch name are display material.
    let mut input = fs::File::open(head).ok()?;
    let mut prefix = [0u8; 16];
    input.read_exact(&mut prefix).ok()?;
    if &prefix != b"ref: refs/heads/" {
        return None;
    }
    let mut category = Vec::with_capacity(12);
    for _ in 0..13 {
        let mut byte = [0];
        input.read_exact(&mut byte).ok()?;
        match byte[0] {
            b'/' => {
                return Some(match category.as_slice() {
                    b"bug" | b"bugfix" | b"fix" | b"hotfix" => Intent::Fix,
                    b"feat" | b"feature" => Intent::Feature,
                    b"tests" | b"test" | b"qa" => Intent::Test,
                    b"doc" | b"docs" => Intent::Docs,
                    b"release" | b"deploy" => Intent::Release,
                    b"refactor" | b"perf" | b"cleanup" => Intent::Refactor,
                    _ => return None,
                });
            }
            c if c.is_ascii_alphabetic() => category.push(c.to_ascii_lowercase()),
            _ => return None,
        }
    }
    None
}

// Check a fixed set of root entries only. No manifest contents, file
// counts or source code are needed. Keep the priority deterministic.
fn stack(root: &Path) -> Stack {
    for (kind, names) in [
        (Stack::Rust, &["Cargo.toml"][..]),
        (Stack::Go, &["go.mod", "go.work"][..]),
        (Stack::Apple, &["Package.swift"][..]),
        (
            Stack::Python,
            &[
                "pyproject.toml",
                "setup.py",
                "Pipfile",
                "requirements.txt",
                "setup.cfg",
            ][..],
        ),
        (
            Stack::Jvm,
            &[
                "pom.xml",
                "build.gradle",
                "build.gradle.kts",
                "settings.gradle.kts",
            ][..],
        ),
        (Stack::Dotnet, &["global.json", "Directory.Build.props"][..]),
        (Stack::Native, &["CMakeLists.txt", "meson.build"][..]),
        (
            Stack::Web,
            &["package.json", "tsconfig.json", "deno.json", "index.html"][..],
        ),
    ] {
        if names.iter().any(|name| ordinary(&root.join(name))) {
            return kind;
        }
    }
    let mut native = false;
    let mut dotnet = false;
    if let Ok(items) = fs::read_dir(root) {
        for item in items.take(256).flatten() {
            if !item.file_type().is_ok_and(|ty| ty.is_file()) {
                continue;
            }
            match item.path().extension().and_then(|x| x.to_str()) {
                Some("sln" | "slnx" | "csproj" | "fsproj") => dotnet = true,
                Some("uproject" | "vcxproj") => native = true,
                _ => (),
            }
        }
    }
    if native {
        Stack::Native
    } else if dotnet {
        Stack::Dotnet
    } else {
        Stack::General
    }
}

pub(crate) fn repository(root: &Path) -> Option<Detection> {
    if !fs::symlink_metadata(root).ok()?.is_dir() {
        return None;
    }
    let git = root.join(".git");
    let marker = fs::symlink_metadata(&git).ok()?;
    if !marker.is_dir() && !marker.is_file() {
        return None;
    }
    let intent = if marker.is_dir() {
        intent(&git.join("HEAD")).unwrap_or_default()
    } else {
        Intent::default()
    };
    let stack = stack(root);
    let mut clues = Vec::new();
    if stack != Stack::General {
        clues.push((stack.label(), stack.label()));
    }
    clues.push((intent.label(Language::En), intent.label(Language::Zh)));
    let directory = |name| fs::symlink_metadata(root.join(name)).is_ok_and(|m| m.is_dir());
    if directory("tests") || directory("test") || directory("__tests__") {
        clues.push(("Tests", "测试目录"));
    }
    if directory("docs") {
        clues.push(("Docs", "项目文档"));
    }
    if ordinary(&root.join(".gitlab-ci.yml"))
        || ordinary(&root.join("Jenkinsfile"))
        || (directory(".github") && directory(".github/workflows"))
    {
        clues.push(("CI", "持续集成"));
    }
    Some(Detection {
        origin: Origin::Git,
        profile: Profile::Software,
        software: Some(Software { stack, intent }),
        clues,
    })
}
