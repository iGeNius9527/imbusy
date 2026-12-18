//! The fixtures are deliberately unrelated projects with identical public
//! hints. Run each binary in its own folder, without changing the host cwd.
use clap::Parser;
use imbusy::{
    app::{App, CollabViewHandle},
    cli::CliArgs,
    config::ResolvedConfig,
    content::Language,
    local::{Intent, Origin, Plan, Profile, Software, Stack, recognize},
};
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Repo(PathBuf);
impl Repo {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "Private Project {}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn file(&self, name: &str, body: impl AsRef<[u8]>) {
        let p = self.0.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    }
    fn rust(id: &str) -> Self {
        let dir = Self::new();
        dir.file(".git/HEAD", format!("ref: refs/heads/fix/{id}\n"));
        dir.file(".git/config", format!("[remote \"origin\"]\nurl = {id}\n"));
        dir.file(".git/logs/HEAD", format!("Author {id} <{id}@example.org>"));
        dir.file("Cargo.toml", format!("[package]\nname='{id}'\n"));
        dir.file("src/lib.rs", format!("// {id}"));
        dir.file(&format!("tests/{id}.rs"), id);
        dir.file("docs/plan.md", id);
        dir.file(".github/workflows/checks.yml", id);
        dir.file("库存盘点.csv", format!("库位,实盘数量\n{id},9876543"));
        dir
    }
    fn plan(&self) -> Plan {
        Plan::detected(recognize(&self.0, Language::En).unwrap())
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_imbusy"))
            .current_dir(&self.0)
            .env("XDG_CONFIG_HOME", self.0.join("settings"))
            .args(["--seed", "42"])
            .args(args)
            .output()
            .unwrap()
    }
    fn svg(&self, args: &[&str]) -> String {
        let mut all = args.to_vec();
        all.extend([
            "--dump-svg",
            "view.svg",
            "--width",
            "112",
            "--height",
            "32",
            "--advance-ms",
            "2250",
        ]);
        let out = self.run(&all);
        assert!(out.status.success(), "{args:?} {out:?}");
        assert!(out.stdout.is_empty() && out.stderr.is_empty());
        fs::read_to_string(self.0.join("view.svg")).unwrap()
    }
    fn app(&self, args: &[&str]) -> App {
        let cli = CliArgs::parse_from(
            [
                "imbusy",
                "--config",
                "config/config.example.toml",
                "--seed",
                "42",
            ]
            .into_iter()
            .chain(args.iter().copied()),
        );
        App::from_config(ResolvedConfig::launch_in(&cli, &self.0).unwrap())
    }
}
impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn key(app: &mut App, k: KeyCode) {
    app.handle_key(KeyEvent::new(k, KeyModifiers::NONE));
}
// CJK glyphs can be positioned in separate SVG text elements.
fn glyphs(svg: &str) -> String {
    svg.lines()
        .filter(|line| line.trim_start().starts_with("<text "))
        .filter_map(|line| line.split_once('>')?.1.strip_suffix("</text>"))
        .collect()
}
fn private(text: &str) {
    let visible = glyphs(text);
    for term in [
        "Private Project",
        "PrivateOne",
        "HiddenTwo",
        "9876543",
        "example.org",
        "库存盘点.csv",
        "refs/heads/",
    ] {
        assert!(
            !text.contains(term) && !visible.contains(term),
            "leaked {term}"
        );
    }
}

#[test]
fn repository_identity_cannot_affect_the_demo_or_saved_template() {
    let dir = Repo::rust("PrivateOne");
    let other = Repo::rust("HiddenTwo");
    let plan = dir.plan();
    let d = plan.detection.as_ref().unwrap();
    assert_eq!(d.profile, Profile::Software);
    assert_eq!(d.origin, Origin::Git);
    assert_eq!(d.clues(Language::En), "Rust · Bug fix · Tests · Docs · CI");
    assert_eq!(
        plan.software,
        Some(Software {
            stack: Stack::Rust,
            intent: Intent::Fix
        })
    );
    assert_eq!(plan, other.plan());
    let saved = toml::to_string(&plan).unwrap();
    private(&saved);
    assert!(!saved.contains("clues") && !saved.contains("detection"));
    let recalled: Plan = toml::from_str(&saved).unwrap();
    assert_eq!(recalled.software, plan.software);
    assert!(recalled.detection.is_none());
    for args in [
        &[][..],
        &["--setup"],
        &["--mode", "explore"],
        &["--local", ".", "--lang", "zh"],
        &["--use-cwd"],
    ] {
        let a = dir.svg(args);
        private(&a);
        assert!(a.contains("Rust"), "{args:?}");
        assert!(a == other.svg(args), "non-anonymous export for {args:?}");
    }
    for source in [&["--list", "--local", "."][..], &["--list", "--use-cwd"]] {
        let out = dir.run(source);
        assert!(out.status.success() && out.stderr.is_empty());
        let result = String::from_utf8(out.stdout).unwrap();
        private(&result);
        for term in [
            "Software development",
            "Bug fix",
            "Fix duplicate rows",
            "8 agents",
        ] {
            assert!(result.contains(term), "{term}");
        }
    }
}

#[test]
fn only_the_root_and_a_small_dictionary_of_categories_are_recognized() {
    let dir = Repo::new();
    dir.file("src/.git/HEAD", "ref: refs/heads/fix/PrivateOne");
    dir.file("tests/Cargo.toml", "PrivateOne");
    dir.file("package.json", "PrivateOne");
    assert_ne!(dir.plan().profile, Profile::Software);
    for (prefix, intent) in [
        ("fix", Intent::Fix),
        ("HOTFIX", Intent::Fix),
        ("feat", Intent::Feature),
        ("tests", Intent::Test),
        ("docs", Intent::Docs),
        ("release", Intent::Release),
        ("refactor", Intent::Refactor),
        ("fixes-for", Intent::Develop),
        ("PrivateOne", Intent::Develop),
        ("longlonglonglong", Intent::Develop),
    ] {
        dir.file(
            ".git/HEAD",
            format!("ref: refs/heads/{prefix}/PrivateOne\n"),
        );
        let plan = dir.plan();
        private(&format!("{plan:?}"));
        assert_eq!(
            plan.software,
            Some(Software {
                stack: Stack::Web,
                intent
            })
        );
    }
    for bytes in [
        b"ea5d0e46963f32251c14c8429bf99285aab03c24\n".as_slice(),
        b"ref: refs/tags/fix/PrivateOne\n",
        b"ref: refs/heads/fix\n",
        b"ref: refs/heads/\xff/PrivateOne",
        b"",
    ] {
        dir.file(".git/HEAD", bytes);
        assert_eq!(dir.plan().software.unwrap().intent, Intent::Develop);
    }
    assert_ne!(
        recognize(&dir.0.join("tests"), Language::Zh)
            .unwrap()
            .profile,
        Profile::Software
    );
}

#[test]
fn worktree_pointers_and_manifest_contents_are_opaque() {
    for (manifest, stack) in [
        ("Cargo.toml", Stack::Rust),
        ("go.mod", Stack::Go),
        ("Package.swift", Stack::Apple),
        ("pyproject.toml", Stack::Python),
        ("build.gradle.kts", Stack::Jvm),
        ("PrivateOne.csproj", Stack::Dotnet),
        ("PrivateOne.uproject", Stack::Native),
        ("package.json", Stack::Web),
        ("README.md", Stack::General),
    ] {
        let dir = Repo::new();
        dir.file(".git", "gitdir: PrivateOne\n");
        dir.file("PrivateOne/HEAD", "ref: refs/heads/feat/HiddenTwo");
        dir.file(manifest, [0xff, 0xfe, 0x00]);
        let plan = dir.plan();
        assert_eq!(
            plan.software,
            Some(Software {
                stack,
                intent: Intent::Develop
            })
        );
        private(&format!("{plan:?}"));
    }
}

#[cfg(unix)]
#[test]
fn symlinked_markers_and_metadata_are_ignored() {
    use std::os::unix::fs::symlink;
    let source = Repo::rust("PrivateOne");
    let dir = Repo::new();
    symlink(source.0.join(".git"), dir.0.join(".git")).unwrap();
    assert_ne!(dir.plan().profile, Profile::Software);
    fs::remove_file(dir.0.join(".git")).unwrap();
    fs::create_dir(dir.0.join(".git")).unwrap();
    for name in [".git/HEAD", "Cargo.toml", "tests", "docs", ".github"] {
        symlink(source.0.join(name), dir.0.join(name)).unwrap();
    }
    let plan = dir.plan();
    assert_eq!(plan.software, Some(Software::default()));
    assert_eq!(plan.detection.unwrap().clues(Language::En), "Development");
}

#[test]
fn startup_respects_explicit_choices_and_can_be_disabled() {
    let dir = Repo::rust("PrivateOne");
    let normal = Repo::new();
    let fallback = normal.svg(&[]);
    assert!(fallback == dir.svg(&["--no-auto-git"]));
    assert!(fallback == dir.svg(&["--scene", "rush"]));
    for args in [
        &["--board", "stories"][..],
        &["--scene", "software"],
        &["--tour"],
        &["--showcase"],
        &["--mission", "order-service"],
        &["--cue", "join"],
    ] {
        assert!(dir.svg(args) == normal.svg(args), "{args:?}");
    }
    assert!(dir.svg(&["--scene", "rush", "--use-cwd"]) == fallback);
    assert!(dir.svg(&["--mode", "explore"]).contains("World Tree"));
    assert!(dir.svg(&["--profile", "warehouse"]).contains("Stock count"));
    assert!(
        dir.svg(&["--local", ".", "--profile", "packing"])
            .contains("Packing orders")
    );
    assert!(
        dir.svg(&["--local", "库存盘点.csv"])
            .contains("Stock count")
    );
    assert!(
        dir.svg(&["--no-auto-git", "--local", "."])
            .contains("Rust tools")
    );
    dir.file("demo.txt", "Inspect locks\nClose the gate");
    assert!(dir.svg(&["--tasks", "demo.txt"]).contains("Inspect locks"));
    dir.file("settings/imbusy/config.toml", "auto_git = false");
    assert!(dir.svg(&[]) == fallback);
    dir.file("settings/imbusy/config.toml", "lang='zh'");
    assert!(glyphs(&dir.svg(&[])).contains("已脱敏"));
    dir.file("preset.toml", "lang='en'");
    assert!(dir.svg(&["--config", "preset.toml"]) == fallback);
    dir.file("preset.toml", "auto_git=true");
    assert!(dir.svg(&["--config", "preset.toml"]).contains("Rust tools"));
    dir.file("preset.toml", "auto_git=true\nscene='rush'");
    assert!(dir.svg(&["--config", "preset.toml"]) == fallback);
    dir.file("preset.toml", "auto_git=true\nprofile='warehouse'");
    assert!(
        dir.svg(&["--config", "preset.toml"])
            .contains("Stock count")
    );
    assert_eq!(
        dir.run(&["--list", "--lang", "en"]).stdout,
        normal.run(&["--list"]).stdout
    );
}

#[test]
fn exporting_cannot_overwrite_the_selected_config_or_git_metadata() {
    let dir = Repo::rust("PrivateOne");
    dir.file("settings/imbusy/config.toml", "auto_git=true");
    let attempt = |name: &str| {
        let p = dir.0.join(name);
        let original = fs::read(&p).unwrap();
        let out = dir.run(&["--dump-svg", name]);
        assert!(!out.status.success());
        private(&String::from_utf8_lossy(&out.stderr));
        assert_eq!(fs::read(p).unwrap(), original);
    };
    attempt("settings/imbusy/config.toml");
    attempt(".git/HEAD");
    attempt(".git/config");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.0.join(".git"), dir.0.join("alias")).unwrap();
        attempt("alias/HEAD");
    }
    let worktree = Repo::new();
    worktree.file(".git", "gitdir: PrivateOne");
    assert!(!worktree.run(&["--dump-svg", ".git"]).status.success());
    assert_eq!(
        fs::read_to_string(worktree.0.join(".git")).unwrap(),
        "gitdir: PrivateOne"
    );
}

#[test]
fn masked_drop_and_preview_use_one_live_team_in_both_modes() {
    use KeyCode::*;
    let dir = Repo::rust("PrivateOne");
    let mut app = dir.app(&["--scene", "rush", "--mode", "kanban", "--lang", "zh"]);
    let before = app.render_svg_snapshot(100, 26);
    for cancel in [true, false] {
        key(&mut app, Char('L'));
        key(&mut app, Char('o'));
        app.handle_event(Event::Paste(format!("\"{}\"", dir.0.display())));
        assert_eq!(app.setup.as_ref().unwrap().preview(), "••••••••");
        private(&app.render_svg_snapshot(100, 26));
        key(&mut app, Enter);
        assert!(app.sim.current_mission().local.is_none());
        let draft = app.setup.as_ref().unwrap();
        assert_eq!(draft.plan.software.unwrap().intent, Intent::Fix);
        for (w, h) in [(48, 13), (80, 19), (100, 26), (160, 44)] {
            private(&app.render_svg_snapshot(w, h));
        }
        key(&mut app, Right);
        assert_eq!(
            app.setup.as_ref().unwrap().plan.software.unwrap().intent,
            Intent::Feature
        );
        key(&mut app, Tab);
        assert_eq!(app.setup.as_ref().unwrap().first, 5);
        key(&mut app, Down);
        assert_eq!(app.setup.as_ref().unwrap().first, 0);
        assert!(app.setup.as_ref().unwrap().plan.software.is_none());
        key(&mut app, Up);
        key(&mut app, Left);
        key(&mut app, Char('r'));
        assert_eq!(
            app.setup.as_ref().unwrap().plan.software.unwrap().intent,
            Intent::Fix
        );
        key(&mut app, if cancel { Esc } else { Enter });
        if cancel {
            assert!(app.render_svg_snapshot(100, 26) == before);
        }
    }
    assert_eq!(app.sim.workers.len(), 8);
    let atlas = app.atlas.as_ref().unwrap();
    assert_eq!(atlas.teams(&app.sim).len(), 1);
    assert!(atlas.ledger.is_none());
    for _ in 0..40 {
        app.advance(50);
    }
    let focus = app.focused;
    for view in [CollabViewHandle::Kanban, CollabViewHandle::World] {
        assert_eq!(app.synergy_mode, view);
        assert_eq!(app.focused, focus);
        let svg = app.render_svg_snapshot(120, 34);
        private(&svg);
        for label in ["已脱敏", "缺陷修复", "Rust"] {
            assert!(glyphs(&svg).contains(label), "{label}");
        }
        key(&mut app, Char('b'));
    }
    for k in [
        Enter,
        Esc,
        Char('!'),
        Esc,
        Char('?'),
        Esc,
        Char('I'),
        Char('e'),
        Esc,
    ] {
        key(&mut app, k);
        private(&app.render_svg_snapshot(100, 30));
    }
}

#[test]
fn software_teams_have_simulated_changes_and_restart_without_a_batch_counter() {
    let dir = Repo::rust("PrivateOne");
    for n in [1, 8, 24] {
        let mut app = dir.app(&["--use-cwd", "--agents", &n.to_string()]);
        assert_eq!(app.sim.workers.len(), n);
        let m = app.sim.current_mission();
        assert!(m.is_software() && !m.is_shift());
        assert_eq!(m.work_sample(m.role_at(1)).1, "src/import.rs");
        let mut labels = std::collections::HashSet::new();
        for i in 0..n {
            assert!(labels.insert(Language::Zh.task(m, i)));
            let (patch, path) = m.work_sample(m.role_at(i));
            assert_eq!(path, patch.default_path);
            assert!(!patch.lines.is_empty());
        }
        let mut review = false;
        for _ in 0..4000 {
            app.advance(50);
            let a = app.atlas.as_ref().unwrap();
            assert!(a.ledger.is_none());
            review |= a.shipped[0];
            if a.round >= 3 {
                break;
            }
        }
        assert!(review && app.atlas.as_ref().unwrap().round >= 3, "{n}");
    }
}

#[test]
fn software_report_links_the_visible_patch_to_its_simulated_check() {
    use KeyCode::*;
    use imbusy::action::AppAction;
    let dir = Repo::rust("PrivateOne");
    let mut app = dir.app(&["--use-cwd", "--lang", "zh"]);
    for _ in 0..36 {
        app.advance(50);
    }
    app.dispatch(AppAction::FocusPane(1));
    key(&mut app, Enter);
    assert!(app.zoomed);
    let svg = app.render_svg_snapshot(120, 34);
    private(&svg);
    let text = glyphs(&svg);
    for term in [
        "已脱敏",
        "修复重复写入",
        "src/import.rs",
        "模拟测试",
        "cargo test import_retry",
        "同组任务",
        "最近动态",
        "未通过",
    ] {
        assert!(text.contains(term), "{term}");
    }
    assert!(!text.contains("1420"));
    let hit = app.hit_map.hit_test_action(110, 12);
    assert!(matches!(hit, Some(AppAction::FocusPane(2))));
    app.dispatch(hit.unwrap());
    assert_eq!(app.focused, 2);
    assert!(glyphs(&app.render_svg_snapshot(120, 34)).contains("src/report.rs"));
    key(&mut app, Up);
    assert_eq!(app.focused, 1);
    for _ in 0..62 {
        app.advance(50);
    }
    assert!(glyphs(&app.render_svg_snapshot(100, 26)).contains("已通过"));
    key(&mut app, Char('I'));
    for i in 0..8 {
        app.dispatch(AppAction::FocusPane(i));
        let file = app
            .sim
            .current_mission()
            .work_sample(app.sim.workers[i].role)
            .1
            .to_owned();
        let report = app.render_svg_snapshot(112, 30);
        let text = glyphs(&report);
        assert!(text.contains(&file) && text.contains("Mock test"), "{file}");
        private(&report);
    }
    for (w, h) in [
        (20, 6),
        (35, 9),
        (58, 13),
        (70, 18),
        (80, 24),
        (86, 21),
        (152, 44),
    ] {
        private(&app.render_svg_snapshot(w, h));
    }
    key(&mut app, Esc);
    assert!(!app.zoomed);
    assert_eq!(app.focused, 7);
}

#[test]
fn manual_template_and_task_edits_are_explicit_and_portable() {
    use KeyCode::*;
    let dir = Repo::rust("PrivateOne");
    let mut app = dir.app(&["--profile", "software", "--setup"]);
    assert!(app.setup.as_ref().unwrap().plan.detection.is_none());
    let mut goals = std::collections::HashSet::new();
    for _ in 0..7 {
        let plan = &app.setup.as_ref().unwrap().plan;
        assert!(goals.insert(plan.goal(Language::Zh)));
        let m = plan.clone().mission();
        assert_eq!(m.acceptance().condition, Language::En.rule(&m));
        assert_eq!(m.acceptance().evidence, Language::En.proof(&m));
        private(&app.render_svg_snapshot(100, 28));
        key(&mut app, Right);
    }
    key(&mut app, Char('v'));
    assert!(app.setup.as_ref().unwrap().field().is_none());
    key(&mut app, Tab);
    key(&mut app, Char('2'));
    app.handle_event(Event::Paste("Verify sample upload".into()));
    key(&mut app, Enter);
    let text = glyphs(&app.render_svg_snapshot(100, 28));
    assert!(text.contains("Verify sample upload") && text.contains("custom names"));
    key(&mut app, Enter);
    let plan = app.sim.current_mission().local.as_ref().unwrap();
    assert_eq!(plan.task(Language::Zh, 6), "Verify sample upload");
    assert!(plan.has_custom_names());
    assert!(
        !dir.run(&["--profile", "software", "--volume", "60", "--list"])
            .status
            .success()
    );
}

#[test]
fn a_fixed_intent_and_stack_select_related_examples() {
    let dir = Repo::new();
    for (marker, file, command) in [
        ("package.json", "src/import.ts", "npm test"),
        ("pyproject.toml", "tools/import_rows.py", "pytest"),
        ("go.mod", "internal/imports/rows.go", "go test"),
        ("Cargo.toml", "src/import.rs", "cargo test"),
    ] {
        dir.file(marker, "PrivateOne");
        dir.file(".git/HEAD", "ref: refs/heads/feature/HiddenTwo\n");
        let plan = dir.plan();
        assert_eq!(plan.output(Language::En, 1), file);
        assert_eq!(plan.output(Language::En, 2), "api/reasons.go");
        assert!(plan.rule(Language::En).contains("reason"));
        assert!(plan.software.unwrap().test().starts_with(command));
        private(&format!("{plan:?}"));
    }
    dir.file(".git/HEAD", "ref: refs/heads/release/HiddenTwo\n");
    let plan = dir.plan();
    assert!(plan.proof(Language::Zh).contains("回滚"));
    assert_eq!(plan.output(Language::En, 4), "tests/rollback.sh");
}
