//! Fictional fixtures. The demo may learn what kind of work to show, never
//! whose file or which live amounts were used for recognition.
use clap::Parser;
use imbusy::{
    app::App,
    cli::CliArgs,
    config::ResolvedConfig,
    content::Language,
    local::{Origin, Plan, Profile, recognize},
};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
use zip::{ZipWriter, write::SimpleFileOptions};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "imbusy-work-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
    fn file(&self, name: &str, body: impl AsRef<[u8]>) -> PathBuf {
        let p = self.0.join(name);
        fs::write(&p, body).unwrap();
        p
    }
    fn workbook(&self, target: &str, sheet: &str) -> PathBuf {
        let p = self.0.join("private-export.xlsx");
        let mut writer = ZipWriter::new(fs::File::create(&p).unwrap());
        for (name,xml) in [
            ("xl/workbook.xml",r#"<workbook><sheets><sheet name="SecretJob" r:id="rId9"/></sheets></workbook>"#.to_owned()),
            ("xl/_rels/workbook.xml.rels",format!(r#"<Relationships><Relationship Id="rId9" Target="{target}"/></Relationships>"#)),
            ("xl/worksheets/other.xml",format!("<worksheet><sheetData>{sheet}</sheetData></worksheet>")),
            ("xl/sharedStrings.xml","<sst><si><t>工单</t></si><si><r><t>实盘</t></r><r><t>数量</t></r></si><si><t>PrivatePerson</t></si></sst>".into()),
        ] {
            writer.start_file(name,SimpleFileOptions::default()).unwrap();
            writer.write_all(xml.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
        p
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn settings(args: &[&str]) -> Result<ResolvedConfig, String> {
    let cli = CliArgs::try_parse_from(
        [
            "imbusy",
            "--config",
            "config/config.example.toml",
            "--seed",
            "42",
        ]
        .into_iter()
        .chain(args.iter().copied()),
    )
    .map_err(|_| "cli".to_owned())?;
    ResolvedConfig::load(&cli)
}

#[test]
fn header_beats_name_and_real_values_cannot_change_the_simulation() {
    let dir = Fixture::new();
    let header = "\u{feff}货号,库位,实盘数量,差异,PrivatePerson\r\n";
    let path = dir.file(
        "sales-private-name.csv",
        format!("{header}SecretJob,612959,工单,打包,快递单号"),
    );
    let d = recognize(&path, Language::Zh).unwrap();
    assert_eq!(d.profile, Profile::Warehouse);
    assert_eq!(d.origin, Origin::Header);
    assert!(d.clues(Language::Zh).contains("库位"));
    let args = [
        "--local",
        path.to_str().unwrap(),
        "--lang",
        "zh",
        "--volume",
        "96",
    ];
    let mut old = App::from_config(settings(&args).unwrap());
    let before = old.render_svg_snapshot(144, 40);
    assert!(before.contains("库存盘点"));
    for s in [
        "PrivatePerson",
        "SecretJob",
        "612959",
        "sales-private-name",
        "/Users/",
        "@core-rs",
    ] {
        assert!(!before.contains(s), "{s}");
    }
    let original = fs::read(&path).unwrap();
    let args2 = [
        "--local",
        path.to_str().unwrap(),
        "--dump-svg",
        path.to_str().unwrap(),
    ];
    assert!(settings(&args2).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    fs::write(&path, format!("{header}unrelated,917951\r\nmore,rows")).unwrap();
    let mut new = App::from_config(settings(&args).unwrap());
    assert_eq!(before, new.render_svg_snapshot(144, 40));
    assert_eq!(old.sim.current_mission().local.as_ref().unwrap().volume, 96);
    for _ in 0..140 {
        old.advance(50);
        new.advance(50);
    }
    assert_eq!(
        old.render_svg_snapshot(80, 24),
        new.render_svg_snapshot(80, 24)
    );
}
#[test]
fn first_worksheet_handles_shared_strings_inline_rich_text_and_ignores_formulas() {
    let d = Fixture::new();
    let row = r#"<row><c t="s"><v>1</v></c><c t="inlineStr"><is><t>库位</t></is></c><c t="str"><f>unexpected</f><v>工单</v></c></row><row><c t="s"><v>0</v></c></row>"#;
    for name in ["worksheets/other.xml", "/xl/worksheets/other.xml"] {
        let path = d.workbook(name, row);
        let hint = recognize(&path, Language::Zh).unwrap();
        assert_eq!(hint.profile, Profile::Warehouse);
        assert_eq!(hint.origin, Origin::Header);
        assert_eq!(hint.clues(Language::Zh), "盘点 · 库位");
    }
    for name in [
        "file:///home/secret",
        "worksheets/../../outside.xml",
        "https://example.com/sheet",
    ] {
        assert!(recognize(&d.workbook(name, row), Language::En).is_err());
    }
    let bad = d.file("private-corrupt.xlsx", b"not a zip");
    assert!(
        !recognize(&bad, Language::En)
            .unwrap_err()
            .contains("private")
    );
}
#[test]
fn english_chinese_and_common_export_encodings() {
    let d = Fixture::new();
    let en = Language::En;
    for (line, role) in [
        ("orderId,customer,tracking_number,packing", Profile::Packing),
        ("Ticket ID\tResponse time", Profile::Support),
        ("采购单号,供应商,到货日期,实收数量", Profile::Receiving),
        ("sales amount,customer", Profile::Sales),
        ("盘点日期,库位,数量", Profile::Warehouse),
    ] {
        let utf16 = std::iter::once(0xfeffu16)
            .chain(format!("{line}\r\n工单").encode_utf16())
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>();
        let (gbk, _, _) = encoding_rs::GBK.encode(line);
        for data in [&utf16[..], gbk.as_ref(), line.as_bytes()] {
            assert_eq!(
                recognize(&d.file("table.tsv", data), en).unwrap().profile,
                role,
                "{line}"
            );
        }
    }
    assert_eq!(
        recognize(&d.file("库存盘点.csv", "x,y\n工单"), en)
            .unwrap()
            .origin,
        Origin::FileName
    );
    let unknown = recognize(&d.file("neutral.csv", "x,y\n入库,库存"), en).unwrap();
    assert_eq!(unknown.profile, Profile::Office);
    assert!(!unknown.matched());
    assert_eq!(
        recognize(&d.file("plan.md", "dinner,preorder,repacking"), en)
            .unwrap()
            .profile,
        Profile::Office
    );
}

#[test]
fn directory_skips_hidden_entries_links_nested_files_and_contents() {
    let dir = Fixture::new();
    let neutral = dir.file("unknown.csv", "盘点,库位,库存\n");
    dir.file(".inventory.xlsx", "");
    dir.file("~$库存.csv", "");
    fs::create_dir(dir.0.join("archive")).unwrap();
    dir.file("archive/库存盘点.csv", "");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&neutral, dir.0.join("盘点链接.csv")).unwrap();
        assert!(recognize(&dir.0.join("盘点链接.csv"), Language::Zh).is_err());
    }
    assert!(neutral.is_file());
    let d = recognize(&dir.0, Language::En).unwrap();
    assert!(!d.matched());
    dir.file("待拣货明细.xlsx", "not a workbook");
    assert_eq!(
        recognize(&dir.0, Language::En).unwrap().profile,
        Profile::Packing
    );
}
#[test]
fn checklist_requires_an_explicit_flag_and_plain_bounded_labels() {
    let d = Fixture::new();
    let path = d.file(
        "private.md",
        "# 下午交班\n- [ ] 清点保温杯\n- [x] 差异复查\n* 交班签字\n",
    );
    let src = path.to_str().unwrap();
    let auto = settings(&["--local", src]).unwrap();
    assert!(
        auto.missions[auto.mission_idx]
            .local
            .as_ref()
            .unwrap()
            .checklist
            .is_empty()
    );
    let mut app = App::from_config(settings(&["--tasks", src, "--lang", "zh"]).unwrap());
    assert_eq!(app.sim.workers.len(), 3);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(144, 40)).unwrap();
    term.draw(|f| app.render_frame(f)).unwrap();
    let view = term
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol().trim())
        .collect::<String>();
    for s in ["下午交班", "清点保温杯", "差异复查", "交班签字"] {
        assert!(view.contains(s), "{s}");
    }
    for body in [
        String::new(),
        "\x1b[31mhijack".to_owned(),
        "oops\u{202e}txt".into(),
        "# title\n# other".into(),
        "item\n".repeat(25),
        "x".repeat(73),
    ] {
        let err = Plan::new(Profile::Office)
            .load_tasks(&d.file("list.txt", body), Language::En)
            .unwrap_err();
        assert!(!err.contains("hijack"));
    }
}
#[test]
fn local_is_a_single_team_override_and_never_enters_the_demo_tour() {
    let d = Fixture::new();
    let p = d.file(
        "work.toml",
        "profile='warehouse'\nvolume=36\nshowcase=true\nscene='rush'\nuse_cwd=true\n",
    );
    let path = p.to_str().unwrap();
    for mode in ["kanban", "explore"] {
        let cli = CliArgs::parse_from(["imbusy", "--config", path, "--mode", mode]);
        let mut app = App::from_config(ResolvedConfig::load(&cli).unwrap());
        assert_eq!(app.atlas.as_ref().unwrap().teams(&app.sim).len(), 1);
        assert_eq!(app.sim.workers.len(), 5);
        assert_eq!(app.sim.current_mission().local.as_ref().unwrap().volume, 36);
        assert!(app.render_svg_snapshot(144, 40).contains("Stock count"));
    }
    let cli = CliArgs::parse_from(["imbusy", "--config", path, "--scene", "software"]);
    let cfg = ResolvedConfig::load(&cli).unwrap();
    assert!(cfg.missions[cfg.mission_idx].local.is_none());
    assert!(settings(&["--volume", "0", "--profile", "warehouse"]).is_err());
    assert!(settings(&["--profile", "packing", "--scene", "rush"]).is_err());
    assert!(
        settings(&["--local", "missing-secret-file.xlsx"])
            .unwrap_err()
            .find("secret")
            .is_none()
    );
}

#[test]
fn a_drop_is_masked_and_does_not_apply_until_the_second_enter() {
    use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    let d = Fixture::new();
    let input = d.file(
        "Hidden Company.csv",
        "库位,账面数,实盘数量,PrivateLabel\nSecretClient,557713,1000,SECRET\n",
    );
    let key = |app: &mut App, k| app.handle_key(KeyEvent::new(k, KeyModifiers::NONE));
    let mut app = App::from_config(
        settings(&["--scene", "rush", "--lang", "zh", "--mode", "kanban"]).unwrap(),
    );
    app.advance(50);
    let original = app.render_svg_snapshot(100, 28);
    key(&mut app, KeyCode::Char('L'));
    let source = input.to_str().unwrap();
    #[cfg(unix)]
    let pasted = source.replace(' ', r"\ ");
    #[cfg(not(unix))]
    let pasted = format!("\"{source}\"");
    app.handle_event(Event::Paste(pasted));
    let hidden = |app: &mut App| {
        let svg = app.render_svg_snapshot(100, 28);
        for word in [
            "Hidden",
            "PrivateLabel",
            "SecretClient",
            "557713",
            "SECRET",
            "imbusy-work-",
            "Company.csv",
        ] {
            assert!(!svg.contains(word), "leaked {word}");
        }
    };
    assert_eq!(app.setup.as_ref().unwrap().preview(), "••••••••");
    hidden(&mut app);
    assert!(!app.advance(500));
    key(&mut app, KeyCode::Enter);
    let draft = app.setup.as_ref().unwrap();
    assert!(draft.preview().is_empty());
    assert!(draft.field().is_none());
    assert_eq!(
        draft.plan.detection.as_ref().unwrap().profile,
        Profile::Warehouse
    );
    hidden(&mut app);
    assert!(app.sim.current_mission().local.is_none());
    key(&mut app, KeyCode::Esc);
    assert_eq!(original, app.render_svg_snapshot(100, 28));
    key(&mut app, KeyCode::Char('L'));
    key(&mut app, KeyCode::Char('o'));
    app.handle_event(Event::Paste(format!("\"{source}\"\r\n")));
    for _ in 0..2 {
        key(&mut app, KeyCode::Enter);
    }
    assert!(app.setup.is_none());
    let plan = app.sim.current_mission().local.as_ref().unwrap();
    assert_eq!(plan.profile, Profile::Warehouse);
    assert_eq!(plan.volume, 120);
    assert_eq!(app.sim.workers.len(), 5);
    assert_eq!(app.atlas.as_ref().unwrap().teams(&app.sim).len(), 1);
    fs::remove_file(input).unwrap();
    for c in ['b', 'b', '!', '!', 'z', 'z', 'L'] {
        key(&mut app, KeyCode::Char(c));
        hidden(&mut app);
    }
    assert_eq!(app.setup.as_ref().unwrap().plan.profile, Profile::Warehouse);
}

#[test]
fn invalid_source_stays_private_and_the_checklist_requires_an_explicit_choice() {
    use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    let d = Fixture::new();
    let input = d.file(
        "private packing.txt",
        "# Dispatch\nWeigh crates\nSign manifest\n",
    );
    let key = |app: &mut App, k| app.handle_key(KeyEvent::new(k, KeyModifiers::NONE));
    let mut app = App::from_config(settings(&["--setup", "--lang", "en"]).unwrap());
    for text in [
        "https://example.invalid/PrivatePath.csv",
        "PrivatePath missing.csv",
        "a.csv\nPrivatePath.csv",
    ] {
        app.handle_event(Event::Paste(text.to_string()));
        key(&mut app, KeyCode::Enter);
        let ed = app.setup.as_ref().unwrap();
        assert!(ed.error.is_some());
        assert!(!app.render_svg_snapshot(80, 24).contains("PrivatePath"));
        key(&mut app, KeyCode::Esc);
    }
    app.handle_event(Event::Paste(input.to_string_lossy().into_owned()));
    key(&mut app, KeyCode::Enter);
    assert!(app.setup.as_ref().unwrap().plan.checklist.is_empty());
    assert!(!app.render_svg_snapshot(96, 24).contains("Weigh crates"));
    key(&mut app, KeyCode::Char('T'));
    let screen = app.render_svg_snapshot(96, 24);
    assert!(screen.contains("Visible text"));
    app.handle_event(Event::Paste(input.to_string_lossy().into_owned()));
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.setup.as_ref().unwrap().plan.count(), 2);
    key(&mut app, KeyCode::Enter);
    assert!(app.render_svg_snapshot(120, 32).contains("Dispatch"));
    for c in ['+', '-', 'r'] {
        key(&mut app, KeyCode::Char(c));
        assert_eq!(app.sim.workers.len(), 2);
    }
    fs::write(
        &input,
        (1..=24).map(|i| format!("Item {i}\n")).collect::<String>(),
    )
    .unwrap();
    for c in ['L', 'T'] {
        key(&mut app, KeyCode::Char(c));
    }
    app.handle_event(Event::Paste(input.to_string_lossy().into_owned()));
    key(&mut app, KeyCode::Enter);
    for _ in 0..4 {
        key(&mut app, KeyCode::Tab);
    }
    assert_eq!(app.setup.as_ref().unwrap().first, 20);
    key(&mut app, KeyCode::Char('4'));
    app.handle_event(Event::Paste("Hand over keys".into()));
    key(&mut app, KeyCode::Enter);
    assert_eq!(
        app.setup.as_ref().unwrap().plan.task(Language::En, 23),
        "Hand over keys"
    );
    app.render_svg_snapshot(40, 14);
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.sim.workers.len(), 24);
}

#[test]
fn a_portable_work_setup_is_validated_and_cannot_supply_file_paths() {
    let d = Fixture::new();
    let toml = "mode='explore'\n[work]\nprofile='receiving'\nvolume=44\ntitle='Morning'\nchecklist=['Unload','Check cases','Put away']\n";
    let p = d.file("my-work.toml", toml);
    let path = p.to_str().unwrap();
    let cli = CliArgs::parse_from(["imbusy", "--config", path]);
    let app = App::from_config(ResolvedConfig::load(&cli).unwrap());
    assert_eq!(app.sim.workers.len(), 3);
    let m = app.sim.current_mission();
    assert_eq!(Language::En.project(m), "Morning");
    assert_eq!(Language::Zh.task(m, 2), "Put away");
    let cmd = std::process::Command::new(env!("CARGO_BIN_EXE_imbusy"))
        .args(["--list", "--config", path])
        .output()
        .unwrap();
    assert!(cmd.status.success());
    assert!(String::from_utf8(cmd.stdout).unwrap().contains("Put away"));
    for mutation in [
        toml.to_owned() + "local='/bogus.csv'\n",
        toml.to_owned() + "detection={origin='FileName'}\n",
        toml.replace("44", "0"),
        toml.replace("44", "100000"),
        toml.replace("Unload", "x\u{202e}y"),
        toml.replace("Unload", ""),
        toml.to_owned() + "[[work.edits]]\nposition=1\nname='wrong'\n",
    ] {
        fs::write(&p, mutation).unwrap();
        assert!(ResolvedConfig::load(&cli).is_err());
    }
}

#[test]
fn utf16_reads_whole_characters_and_stops_at_bare_carriage_return() {
    let d = Fixture::new();
    for separator in ["\r", "\n", "\r\n"] {
        let line = format!("上架,收货单,供应商{separator}工单,报修,售后,库存,面单,打包");
        for convert in [u16::to_le_bytes, u16::to_be_bytes] {
            let bytes = std::iter::once(0xfeff)
                .chain(line.encode_utf16())
                .flat_map(convert)
                .collect::<Vec<_>>();
            let hint = recognize(&d.file("table.csv", bytes), Language::Zh).unwrap();
            assert_eq!(hint.profile, Profile::Receiving);
            let neutral = format!("普通标题{separator}工单,库存,包裹,快递单");
            let bytes = std::iter::once(0xfeff)
                .chain(neutral.encode_utf16())
                .flat_map(convert)
                .collect::<Vec<_>>();
            assert!(
                !recognize(&d.file("table.csv", bytes), Language::Zh)
                    .unwrap()
                    .matched()
            );
        }
    }
}
#[test]
fn numeric_xml_references_and_cdata_are_header_text() {
    let d = Fixture::new();
    let row = r#"<row><c t="inlineStr"><is><t>&#x5e93;&#x4f4d;</t></is></c><c t="str"><v><![CDATA[实盘]]></v></c></row>"#;
    let path = d.workbook("worksheets/other.xml", row);
    let matched = recognize(&path, Language::En).unwrap();
    assert_eq!(matched.clues(Language::Zh), "盘点 · 库位");
}

#[test]
fn export_can_replace_a_preview_without_modifying_an_input_or_its_aliases() {
    let dir = Fixture::new();
    let bytes = b"bin,stock count\nA1,934285\n";
    let input = dir.file("source.csv", bytes);
    let output = dir.0.join("preview.svg");
    let config = dir.file("my-work.toml", "lang='en'");
    let export = |out: &std::path::Path| {
        std::process::Command::new(env!("CARGO_BIN_EXE_imbusy"))
            .arg("--config")
            .arg(&config)
            .arg("--local")
            .arg(&input)
            .arg("--dump-svg")
            .arg(out)
            .output()
            .unwrap()
    };
    assert!(!export(&input).status.success());
    assert!(!export(&config).status.success());
    assert_eq!(fs::read_to_string(&config).unwrap(), "lang='en'");
    fs::hard_link(&input, &output).unwrap();
    let _ = export(&output);
    assert_eq!(fs::read(&input).unwrap(), bytes);
    fs::remove_file(&output).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&input, &output).unwrap();
        assert!(!export(&output).status.success());
        fs::remove_file(&output).unwrap();
    }
    for _ in 0..2 {
        assert!(export(&output).status.success());
        let svg = fs::read_to_string(&output).unwrap();
        assert!(svg.contains("Stock count") && !svg.contains("934285"));
        assert_eq!(fs::read(&input).unwrap(), bytes);
    }
}

#[test]
fn all_checklist_sizes_preserve_order_and_wait_for_the_entire_group() {
    let d = Fixture::new();
    for n in 1..=24 {
        let body = (1..=n)
            .map(|i| format!("Check shelf {i}\n"))
            .collect::<String>();
        let p = d.file("shift.md", body);
        let mut app = App::from_config(
            settings(&["--tasks", p.to_str().unwrap(), "--profile", "warehouse"]).unwrap(),
        );
        assert_eq!(app.sim.workers.len(), n);
        let waves = &app.sim.dag.waves;
        assert_eq!(
            waves
                .iter()
                .flat_map(|w| w.member_indices.iter().copied())
                .collect::<Vec<_>>(),
            (0..n).collect::<Vec<_>>()
        );
        if n >= 5 {
            assert_eq!(waves.last().unwrap().member_indices, vec![n - 1]);
            let owners = app.atlas.as_ref().unwrap().ledger.as_ref().unwrap().owners;
            assert_eq!(owners, [1, waves[2].gatekeeper_idx]);
        }
        for _ in 0..2000 {
            app.advance(50);
            let mut ready = true;
            for wave in &app.sim.dag.waves {
                let mut complete = true;
                for &i in &wave.member_indices {
                    let w = &app.sim.workers[i];
                    if !ready {
                        assert!(
                            w.dag_state.is_waiting(),
                            "task {i} in list of {n} ran too early"
                        );
                    }
                    complete &= w.dag_state.is_done();
                }
                ready &= complete;
            }
            if app.atlas.as_ref().unwrap().round == 3 {
                break;
            }
        }
        assert_eq!(
            app.atlas.as_ref().unwrap().round,
            3,
            "stalled with {n} tasks"
        );
    }
}

#[test]
fn paste_headings_without_a_file_retains_only_the_first_rows_matching_terms() {
    use imbusy::local::Field;
    use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    let key = |app: &mut App, k| app.handle_key(KeyEvent::new(k, KeyModifiers::NONE));
    for (manual, text, profile) in [
        (
            false,
            "SecretCol\t面单号\t拣货区\r\n934285\t库存\t库位\t实盘数量",
            Profile::Packing,
        ),
        (
            true,
            "SecretCol,到货日期,实收数量\n934285,工单,售后,回访",
            Profile::Receiving,
        ),
        (
            true,
            "SecretCol,Counted quantity,bin\r934285,shipment,parcel",
            Profile::Warehouse,
        ),
        (
            true,
            "SecretCol\tremarks\n934285,shipment,parcel",
            Profile::Office,
        ),
    ] {
        let mut app = App::from_config(settings(&["--setup"]).unwrap());
        if manual {
            key(&mut app, KeyCode::Char('h'));
        }
        app.handle_event(Event::Paste(text.to_owned()));
        assert_eq!(app.setup.as_ref().unwrap().field(), Some(Field::Headings));
        assert_eq!(app.setup.as_ref().unwrap().preview(), "••••••••");
        for _ in 0..2 {
            let svg = app.render_svg_snapshot(80, 24);
            assert!(!svg.contains("SecretCol") && !svg.contains("934285"));
            key(&mut app, KeyCode::Enter);
        }
        let work = app.sim.current_mission().local.as_ref().unwrap();
        assert_eq!(work.profile, profile);
        assert_eq!(work.detection.as_ref().unwrap().origin, Origin::Header);
        let saved = toml::to_string_pretty(&**work).unwrap();
        let svg = app.render_svg_snapshot(120, 40);
        for label in [
            "SecretCol",
            "934285",
            "面单号",
            "Counted quantity",
            "remarks",
        ] {
            assert!(!saved.contains(label) && !svg.contains(label));
        }
    }
    let mut app = App::from_config(settings(&["--setup"]).unwrap());
    key(&mut app, KeyCode::Char('h'));
    for s in ["  ".to_string(), "x".repeat(32769), "\x1b[2J".to_string()] {
        app.handle_event(Event::Paste(s));
        key(&mut app, KeyCode::Enter);
        assert!(app.setup.as_ref().unwrap().error.is_some());
        key(&mut app, KeyCode::Esc);
        key(&mut app, KeyCode::Char('h'));
    }
    // A file path typed into the headings field must never open that file.
    let dir = Fixture::new();
    let source = dir.file("discreet.csv", "拣货,运单,面单号");
    app.handle_event(Event::Paste(source.to_string_lossy().into_owned()));
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.setup.unwrap().plan.profile, Profile::Office);
}

#[test]
fn only_explicit_display_units_can_override_a_template() {
    for unit in [
        "",
        "X Y",
        "box\n",
        "shipmentXYZ",
        "x\u{2066}y",
        "箱箱箱箱箱箱",
        "20",
    ] {
        assert!(settings(&["--profile", "warehouse", "--unit", unit]).is_err());
    }
    assert!(settings(&["--unit", "bags"]).is_err());
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_imbusy"))
        .args([
            "--config",
            "config/config.example.toml",
            "--list",
            "--profile",
            "packing",
            "--volume",
            "42",
            "--unit",
            "bags",
        ])
        .output()
        .unwrap();
    assert!(r.status.success());
    assert!(String::from_utf8(r.stdout).unwrap().contains("42 bags"));
    let d = Fixture::new();
    let p = d.file("config.toml", "profile='office'\nunit='pages'\nvolume=12");
    let path = p.to_str().unwrap();
    for (opts, unit) in [
        (vec![], "pages"),
        (vec!["--unit", "orders"], "orders"),
        (vec!["--profile", "packing"], "parcels"),
    ] {
        let cli = CliArgs::parse_from(["imbusy", "--config", path].into_iter().chain(opts));
        let app = App::from_config(ResolvedConfig::load(&cli).unwrap());
        assert_eq!(
            app.sim
                .current_mission()
                .local
                .as_ref()
                .unwrap()
                .unit(Language::En),
            unit
        );
    }
}
