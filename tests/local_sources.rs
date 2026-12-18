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
