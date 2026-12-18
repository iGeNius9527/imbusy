//! One opt-in, portable TOML setup. A saved draft contains display names
//! and simulated settings only. The recognizer never reads this file.
use super::Plan;
use crate::{collab::DisplayMode, content::Language};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const MARKER: &str = "# imbusy my-work v1\n";

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    pub mode: DisplayMode,
    pub work: Plan,
}

fn path() -> io::Result<PathBuf> {
    crate::config::default_config_path()
        .filter(|p| p.is_absolute())
        .map(|p| p.with_file_name("my-work.toml"))
        .ok_or(io::ErrorKind::NotFound.into())
}

impl Saved {
    pub(super) fn recall(l: Language) -> Result<Self, &'static str> {
        path().and_then(|p| Self::read(&p, l)).map_err(|_| {
            l.pick(
                "No usable saved setup. Press s to save one.",
                "没有可用的个人方案。按 s 保存一份。",
            )
        })
    }
    pub(super) fn remember(&self, l: Language) -> Result<(), &'static str> {
        path().and_then(|p| self.write(&p, l)).map_err(|_| {
            l.pick(
                "Cannot save my-work.toml. Check the folder or existing file.",
                "无法保存 my-work.toml，请检查配置目录或已有文件",
            )
        })
    }
    fn read(path: &Path, l: Language) -> io::Result<Self> {
        if !fs::symlink_metadata(path)?.is_file() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut data = String::new();
        fs::File::open(path)?
            .take(32769)
            .read_to_string(&mut data)?;
        if data.len() > 32768 || !data.starts_with(MARKER) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let saved: Self = toml::from_str(&data).map_err(|_| io::ErrorKind::InvalidData)?;
        saved
            .work
            .validate(l)
            .map_err(|_| io::ErrorKind::InvalidData)?;
        Ok(saved)
    }
    fn write(&self, path: &Path, l: Language) -> io::Result<()> {
        self.work
            .validate(l)
            .map_err(|_| io::ErrorKind::InvalidData)?;
        // Do not replace a symlink, an unrelated file or unreadable settings.
        match Self::read(path, l) {
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
        }
        let body = toml::to_string_pretty(self).map_err(|_| io::ErrorKind::InvalidData)?;
        fs::create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
        let tmp = path.with_file_name(format!(".my-work-{}.tmp", std::process::id()));
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp)?;
        let result = write!(f, "{MARKER}{body}").and_then(|_| f.sync_all());
        drop(f);
        let result = result.and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::{Profile, recognize};
    #[test]
    fn saved_draft_is_portable_and_omits_detection_and_overwritten_names() {
        let dir = std::env::temp_dir().join(format!("imbusy-save-work-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let source = dir.join("Private-folder.csv");
        fs::write(&source, "实盘数量,库位,PrivateCo\n598871,3017,PatientZero").unwrap();
        let l = Language::Zh;
        let mut plan = Plan::detected(recognize(&source, l).unwrap());
        assert_eq!(plan.profile, Profile::Warehouse);
        plan.volume = 73;
        plan.rename(1, "Obsolete".into());
        plan.rename(1, "核对散货区".into());
        plan.title = Some("下午班".into());
        let mut saved = Saved {
            work: plan,
            mode: DisplayMode::Explore,
        };
        let output = dir.join("my-work.toml");
        saved.write(&output, l).unwrap();
        let text = fs::read_to_string(&output).unwrap();
        for term in [
            "Private",
            "实盘数量",
            "库位",
            "598871",
            "PatientZero",
            "Obsolete",
            "detection",
            "clues",
            "origin",
        ] {
            assert!(!text.contains(term), "{term}");
        }
        fs::remove_file(source).unwrap();
        let new = Saved::read(&output, l).unwrap();
        assert!(new.work.detection.is_none());
        assert_eq!(new.work.volume, 73);
        assert_eq!(new.work.task(l, 1), "核对散货区");
        assert_eq!(new.work.task(l, 0), "整理库位清单");
        assert_eq!(new.work.task(Language::En, 0), "List storage bins");
        assert_eq!(new.mode, DisplayMode::Explore);
        saved.work.volume = 14;
        saved.write(&output, l).unwrap();
        assert_eq!(Saved::read(&output, l).unwrap().work.volume, 14);
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            assert_eq!(output.metadata().unwrap().permissions().mode() & 0o077, 0);
            let alias = dir.join("alias");
            symlink(&output, &alias).unwrap();
            assert!(Saved::read(&alias, l).is_err());
            assert!(saved.write(&alias, l).is_err());
        }
        fs::write(&output, "This file is unrelated.").unwrap();
        assert!(saved.write(&output, l).is_err());
        assert_eq!(
            fs::read_to_string(&output).unwrap(),
            "This file is unrelated."
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
