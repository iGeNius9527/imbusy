//! Transactional editor. A pasted path exists only during input and
//! recognition. Only the screened draft is ever passed to the simulator.
use super::{Plan, Profile, recognize, recognize::validate_label, saved::Saved};
use crate::{collab::DisplayMode, content::Language};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Source,
    Headings,
    Checklist,
    Volume,
    Title,
    Save,
    Task(usize),
}

impl Field {
    pub fn masked(self) -> bool {
        matches!(self, Self::Source | Self::Headings | Self::Checklist)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Select(Profile),
    Adjust(i32),
    Edit(Field),
    Page,
    Recall,
    Mode(DisplayMode),
    Reset,
    Accept,
    Cancel,
}

pub struct Setup {
    pub plan: Plan,
    pub mode: DisplayMode,
    pub first: usize,
    pub error: Option<&'static str>,
    pub notice: Option<&'static str>,
    field: Option<Field>,
    buffer: String,
}
impl Setup {
    pub fn new(plan: Plan, mode: DisplayMode) -> Self {
        Self {
            plan,
            mode,
            first: 0,
            error: None,
            notice: None,
            field: None,
            buffer: String::new(),
        }
    }
    pub fn field(&self) -> Option<Field> {
        self.field
    }
    pub fn preview(&self) -> &str {
        if self.field.is_some_and(Field::masked) && !self.buffer.is_empty() {
            "••••••••"
        } else {
            &self.buffer
        }
    }
    pub fn next(&self, up: bool) -> Profile {
        let list = Profile::ALL;
        let i = list
            .iter()
            .position(|&p| p == self.plan.profile)
            .unwrap_or(0);
        list[(i + if up { list.len() - 1 } else { 1 }) % list.len()]
    }
    pub fn clear(&mut self) {
        self.buffer = String::new();
        self.error = None;
    }
    pub fn backspace(&mut self) {
        self.buffer.pop();
        self.error = None;
    }
    pub fn input(&mut self, s: &str, l: Language) {
        let Some(field) = self.field else { return };
        // A spreadsheet selection can include many rows. Retain only
        // the first one, including its column separators.
        let s = if field == Field::Headings {
            s.split(['\r', '\n']).next().unwrap_or_default()
        } else {
            s.trim_end_matches(['\r', '\n'])
        };
        if field == Field::Save {
            return;
        }
        if field == Field::Volume {
            if s.len() + self.buffer.len() > 48
                || !s
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == ' ' || c.is_alphabetic())
            {
                self.error = Some(volume_error(l));
                return;
            }
        } else if field == Field::Headings {
            if s.len() + self.buffer.len() > recognize::LIMIT as usize
                || s.chars().any(|c| c != '\t' && c.is_control())
            {
                self.error = Some(l.pick(
                    "Use a plain row of headings up to 32 KiB.",
                    "请粘贴一行 32 KiB 以内的纯文本表头",
                ));
                return;
            }
        } else if field.masked() {
            if s.len() + self.buffer.len() > 4096 || s.chars().any(char::is_control) {
                self.error = Some(l.pick(
                    "Enter a single file or folder path.",
                    "请只输入一个文件或文件夹路径",
                ));
                return;
            }
        } else if s.chars().count() + self.buffer.chars().count() > 72
            || validate_label(s, l).is_err()
        {
            self.error = Some(l.pick(
                "Use one short name, up to 72 characters.",
                "请只输入一行名称，最多 72 个字符",
            ));
            return;
        }
        self.buffer.push_str(s);
        self.error = None;
    }
    fn commit_field(&mut self, field: Field, l: Language) -> Result<(), &'static str> {
        let text = self.buffer.trim();
        match field {
            Field::Headings => {
                if text.is_empty() {
                    return Err(l.pick("Paste a row of headings.", "请粘贴一行表头"));
                }
                self.plan = Plan::detected(recognize::pasted_header(text));
                self.first = 0;
            }
            Field::Source | Field::Checklist => {
                let path =
                    drag_path(text).ok_or(l.pick("Enter one local path.", "请输入一个本地路径"))?;
                if field == Field::Source {
                    self.plan = Plan::detected(recognize(&path, l)?);
                } else {
                    self.plan.load_tasks(&path, l)?;
                }
                self.first = 0;
            }
            Field::Volume => {
                let end = text.bytes().take_while(u8::is_ascii_digit).count();
                let volume = text[..end]
                    .parse::<u32>()
                    .ok()
                    .filter(|n| (1..=99999).contains(n))
                    .ok_or(volume_error(l))?;
                let unit = text[end..].trim();
                if !unit.is_empty() {
                    Plan::validate_unit(unit, l)?;
                    self.plan.unit = Some(unit.to_owned());
                }
                self.plan.volume = volume;
            }
            Field::Title => {
                validate_label(text, l)?;
                self.plan.title = Some(text.to_owned());
            }
            Field::Task(i) => {
                validate_label(text, l)?;
                self.plan.rename(i, text.to_owned());
            }
            Field::Save => {
                Saved {
                    work: self.plan.clone(),
                    mode: self.mode,
                }
                .remember(l)?;
                self.notice = Some(l.pick(
                    "Saved. Use p to recall this setup.",
                    "方案已保存。下次按 p 即可取用。",
                ));
            }
        }
        Ok(())
    }
    /// Only Accept on the preview applies the draft. Accept in the input
    /// line always returns to the preview, including after reading a file.
    pub fn update(&mut self, cmd: Command, l: Language) {
        if let Some(field) = self.field {
            match cmd {
                Command::Accept => {
                    if self.error.is_some() {
                        return;
                    }
                    if let Err(message) = self.commit_field(field, l) {
                        if field.masked() {
                            self.clear();
                        }
                        self.error = Some(message);
                        return;
                    }
                }
                Command::Cancel => (),
                _ => return,
            }
            self.field = None;
            self.clear();
            return;
        }
        self.error = None;
        self.notice = None;
        match cmd {
            Command::Recall => match Saved::recall(l) {
                Ok(p) => {
                    self.plan = p.work;
                    self.mode = p.mode;
                    self.first = 0;
                    self.notice = Some(l.pick(
                        "Saved setup loaded for preview.",
                        "已载入保存的方案，按 Enter 开始。",
                    ));
                }
                Err(e) => self.error = Some(e),
            },
            Command::Select(p) => {
                self.first = 0;
                self.plan.set_profile(p);
            }
            Command::Edit(Field::Volume) if self.plan.software.is_some() => (),
            Command::Adjust(n) => {
                if let Some(dev) = self.plan.software.as_mut() {
                    dev.intent = dev.intent.next(n);
                } else {
                    self.plan.volume = self.plan.volume.saturating_add_signed(n).clamp(1, 99999);
                }
            }
            Command::Mode(m) => self.mode = m,
            Command::Edit(Field::Task(i)) if i >= self.plan.count() => (),
            Command::Edit(f) => self.field = Some(f),
            Command::Reset => {
                let profile = self.plan.profile;
                self.plan = match self.plan.detection.take() {
                    Some(d) if d.profile == profile && d.software.is_some() => Plan::detected(d),
                    _ => Plan::new(profile),
                };
                self.first = 0;
            }
            Command::Page => {
                self.first += 5;
                if self.first >= self.plan.count() {
                    self.first = 0;
                }
            }
            Command::Accept | Command::Cancel => (),
        }
    }
}

fn volume_error(l: Language) -> &'static str {
    l.pick(
        "Enter a quantity from 1 to 99999.",
        "请输入 1 到 99999 的整数",
    )
}

/// Finder may supply outer quotes or shell-escaped spaces. Never evaluate
/// a pasted string, expand variables, run commands, or resolve URLs.
fn drag_path(s: &str) -> Option<PathBuf> {
    let s = ['\'', '"']
        .into_iter()
        .find_map(|q| s.strip_prefix(q)?.strip_suffix(q))
        .unwrap_or(s);
    if s.is_empty() || s.contains("://") || s.starts_with(r"\\") || s.starts_with("//") {
        return None;
    }
    #[cfg(unix)]
    {
        let mut out = String::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\\'
                && chars
                    .peek()
                    .is_some_and(|c| " ()[]&!$#'\"*?;|<>\\\u{60}".contains(*c))
            {
                out.push(chars.next()?);
            } else {
                out.push(c);
            }
        }
        if let Some(rest) = out.strip_prefix("~/") {
            return std::env::home_dir().map(|p| p.join(rest));
        }
        Some(out.into())
    }
    #[cfg(not(unix))]
    Some(s.into())
}
