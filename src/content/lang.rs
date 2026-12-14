/// Programming and markup languages represented in the static engineering corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeLang {
    Rust,
    TypeScript,
    Python,
    Go,
    Cpp,
    Zig,
    Swift,
    Kotlin,
    Sql,
    Shell,
    Wgsl,
    Proto,
    Markdown,
}

impl CodeLang {
    pub fn badge(self) -> &'static str {
        match self {
            Self::Rust => "rs",
            Self::TypeScript => "ts",
            Self::Python => "py",
            Self::Go => "go",
            Self::Cpp => "cpp",
            Self::Zig => "zig",
            Self::Swift => "swift",
            Self::Kotlin => "kt",
            Self::Sql => "sql",
            Self::Shell => "sh",
            Self::Wgsl => "wgsl",
            Self::Proto => "proto",
            Self::Markdown => "md",
        }
    }
}
