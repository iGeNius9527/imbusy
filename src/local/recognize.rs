//! Recognition is a one-shot projection onto a fixed bilingual vocabulary.
//! No names or values obtained here are retained by the running simulation.
use super::Profile;
use crate::content::Language;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Header,
    FileName,
    Directory,
    Git,
}

impl Origin {
    pub fn name(self, l: Language) -> &'static str {
        match self {
            Self::Header => l.pick("Column headings", "表头"),
            Self::FileName => l.pick("File name", "文件名"),
            Self::Directory => l.pick("Folder names", "目录内名称"),
            Self::Git => l.pick("Git project", "Git 项目"),
        }
    }
}

type Pair = (&'static str, &'static str);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detection {
    pub profile: Profile,
    pub origin: Origin,
    pub(super) clues: Vec<Pair>,
    pub(crate) software: Option<super::Software>,
}
impl Detection {
    pub fn clues(&self, l: Language) -> String {
        if self.clues.is_empty() {
            return l
                .pick(
                    "No clear match, using daily work",
                    "未找到明确线索，使用日常事务",
                )
                .to_owned();
        }
        self.clues
            .iter()
            .map(|&(en, zh)| l.pick(en, zh))
            .collect::<Vec<_>>()
            .join(" · ")
    }
    pub fn matched(&self) -> bool {
        !self.clues.is_empty()
    }
}

// Match each concept only once, even in a folder full of daily exports.
// A specific operation (e.g. a picking slip) beats a generic order number.
struct Signal(Profile, u8, Pair, &'static [&'static str]);
use Profile::*;
const SIGNALS: &[Signal] = &[
    Signal(
        Warehouse,
        6,
        ("Stock count", "盘点"),
        &[
            "盘点",
            "实盘",
            "复盘数量",
            "盘盈",
            "盘亏",
            "实存",
            "stocktake",
            "stock take",
            "stock count",
            "cycle count",
            "physical count",
            "counted qty",
            "counted quantity",
        ],
    ),
    Signal(
        Warehouse,
        3,
        ("Stock", "库存"),
        &[
            "库存",
            "存货",
            "存量",
            "结存",
            "账面数量",
            "仓库",
            "仓储",
            "仓管",
            "inventory",
            "stock",
            "on hand",
            "warehouse",
            "balance qty",
        ],
    ),
    Signal(
        Warehouse,
        3,
        ("Bin", "库位"),
        &[
            "库位",
            "仓位",
            "货位",
            "货架",
            "储位",
            "bin",
            "bins",
            "shelf",
            "storage location",
        ],
    ),
    Signal(
        Warehouse,
        1,
        ("Item code", "货号"),
        &[
            "货号",
            "物料编码",
            "商品编码",
            "sku",
            "item code",
            "material code",
        ],
    ),
    Signal(
        Receiving,
        7,
        ("Receiving", "入库"),
        &[
            "入库",
            "进货",
            "收货单",
            "实收数量",
            "goods receipt",
            "grn",
            "inbound",
            "received qty",
            "receiving",
            "putaway",
        ],
    ),
    Signal(
        Receiving,
        5,
        ("Arrival", "到货"),
        &[
            "到货",
            "验收",
            "上架",
            "到仓",
            "到件",
            "delivery note",
            "arrival date",
            "arrival qty",
        ],
    ),
    Signal(
        Receiving,
        3,
        ("Purchase", "采购"),
        &[
            "采购",
            "供应商",
            "purchase order",
            "purchase qty",
            "supplier",
            "vendor",
        ],
    ),
    Signal(
        Packing,
        7,
        ("Packing", "打包"),
        &[
            "打包",
            "拣货",
            "配货",
            "装箱",
            "出库",
            "复装",
            "包裹",
            "发货",
            "packing",
            "pick list",
            "picking",
            "dispatch",
            "outbound",
            "parcel",
            "shipment",
        ],
    ),
    Signal(
        Packing,
        5,
        ("Shipping label", "面单"),
        &[
            "快递单",
            "物流单",
            "面单",
            "运单",
            "承运商",
            "tracking number",
            "tracking no",
            "shipping label",
            "waybill",
            "carrier",
        ],
    ),
    Signal(
        Sales,
        5,
        ("Sales", "销售"),
        &[
            "销售",
            "跟单",
            "报价",
            "合同金额",
            "销售额",
            "sales",
            "quotation",
            "quote amount",
        ],
    ),
    Signal(
        Sales,
        3,
        ("Order", "订单"),
        &[
            "订单",
            "下单时间",
            "交付日期",
            "order",
            "orders",
            "order date",
            "order number",
            "order id",
        ],
    ),
    Signal(
        Sales,
        2,
        ("Customer", "客户"),
        &["客户", "买家", "customer", "client", "buyer"],
    ),
    Signal(
        Support,
        7,
        ("Service ticket", "工单"),
        &[
            "工单",
            "售后",
            "客服",
            "客诉",
            "投诉",
            "报修",
            "ticket",
            "tickets",
            "support",
            "helpdesk",
            "complaint",
        ],
    ),
    Signal(
        Support,
        4,
        ("Follow-up", "回访"),
        &[
            "回访",
            "满意度",
            "首次响应",
            "处理时长",
            "解决时间",
            "satisfaction",
            "resolution time",
            "response time",
            "follow up",
        ],
    ),
    Signal(
        Office,
        2,
        ("Tasks", "待办"),
        &[
            "待办",
            "事项",
            "任务",
            "工作清单",
            "todo",
            "tasks",
            "checklist",
        ],
    ),
];

fn normalize(text: &str) -> String {
    let mut result = String::from(" ");
    let mut prev = None;
    for c in text.chars() {
        if !c.is_alphanumeric() {
            if !result.ends_with(' ') {
                result.push(' ');
            }
        } else {
            if c.is_ascii_uppercase() && prev.is_some_and(|v: char| v.is_ascii_lowercase()) {
                result.push(' ');
            }
            result.push(c.to_ascii_lowercase());
        }
        prev = Some(c);
    }
    result.push(' ');
    result
}

#[derive(Default)]
struct Scan {
    hits: [bool; SIGNALS.len()],
}
impl Scan {
    fn inspect(&mut self, text: &str) {
        let text = normalize(text);
        for (hit, signal) in self.hits.iter_mut().zip(SIGNALS) {
            *hit |= signal.3.iter().any(|needle| {
                if needle.is_ascii() {
                    text.contains(&format!(" {needle} "))
                } else {
                    text.contains(needle)
                }
            });
        }
    }
    fn suggest(&self, origin: Origin) -> Detection {
        let matches = || {
            SIGNALS
                .iter()
                .zip(self.hits)
                .filter_map(|(signal, hit)| hit.then_some(signal))
        };
        let mut result = Detection {
            profile: Office,
            origin,
            clues: Vec::new(),
            software: None,
        };
        let mut best = (0, 0);
        for profile in Profile::BUSINESS {
            let signals = || matches().filter(|s| s.0 == profile);
            let score = (
                signals().map(|s| s.1).sum::<u8>(),
                signals().map(|s| s.1).max().unwrap_or(0),
            );
            if score > best {
                result.profile = profile;
                result.clues = signals().map(|s| s.2).take(3).collect();
                best = score;
            } else if score == best && score.0 != 0 {
                result.profile = Office;
                result.clues.clear();
            }
        }
        result
    }
}

pub(super) const LIMIT: u64 = 32 * 1024;

/// Explicitly pasted headings have no fallback path and never name a file.
pub(super) fn pasted_header(line: &str) -> Detection {
    let mut scan = Scan::default();
    scan.inspect(line);
    scan.suggest(Origin::Header)
}

fn header(file: File) -> std::io::Result<String> {
    let mut reader = BufReader::new(file.take(LIMIT));
    // Test complete UTF-16 code units. The low byte in 上 (U+4E0A) is also
    // the ASCII newline byte. A bare CR must stop us before any data row.
    if let Some((encoding, _)) = encoding_rs::Encoding::for_bom(reader.fill_buf()?)
        && (encoding == encoding_rs::UTF_16LE || encoding == encoding_rs::UTF_16BE)
    {
        reader.consume(2);
        let mut bytes = reader.bytes();
        let mut label = Vec::new();
        while let Some(a) = bytes.next().transpose()? {
            let Some(b) = bytes.next().transpose()? else {
                break;
            };
            let c = if encoding == encoding_rs::UTF_16LE {
                u16::from_le_bytes([a, b])
            } else {
                u16::from_be_bytes([a, b])
            };
            if matches!(c, 10 | 13) {
                break;
            }
            label.push(c);
        }
        return Ok(String::from_utf16_lossy(&label));
    }
    let mut data = Vec::new();
    for byte in reader.bytes() {
        let byte = byte?;
        if matches!(byte, b'\r' | b'\n') {
            break;
        }
        data.push(byte);
    }
    Ok(String::from_utf8(data)
        .unwrap_or_else(|err| encoding_rs::GBK.decode(err.as_bytes()).0.into_owned()))
}

fn file_name(path: &Path) -> &str {
    path.file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
}

pub fn recognize(path: &Path, l: Language) -> Result<Detection, &'static str> {
    let io = l.pick(
        "Cannot read this source. Choose an accessible file or folder.",
        "读取失败，请选择可访问的文件或文件夹",
    );
    let info = fs::symlink_metadata(path).map_err(|_| io)?;
    let mut scan = Scan::default();
    if info.is_dir() {
        // A repository can contain sales reports or warehouse fixtures.
        // Code takes precedence over business words in its file names.
        if let Some(repo) = super::git::repository(path) {
            return Ok(repo);
        }
        for e in fs::read_dir(path).map_err(|_| io)?.take(256).flatten() {
            if e.file_name().as_encoded_bytes().starts_with(b".")
                || e.file_name().as_encoded_bytes().starts_with(b"~$")
            {
                continue;
            }
            if e.file_type().is_ok_and(|f| f.is_file() || f.is_dir()) {
                scan.inspect(file_name(&e.path()));
            }
        }
        let mut suggestion = scan.suggest(Origin::Directory);
        if !suggestion.matched() {
            let mut folder = Scan::default();
            if let Ok(p) = fs::canonicalize(path) {
                folder.inspect(file_name(&p));
            }
            suggestion = folder.suggest(Origin::Directory);
        }
        return Ok(suggestion);
    }
    if !info.is_file() {
        return Err(l.pick(
            "Choose a regular file or folder, not a shortcut.",
            "请选择普通文件或文件夹，不能使用链接或设备",
        ));
    }
    let ext = path
        .extension()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "csv" | "tsv" | "txt" | "md" => {
            scan.inspect(&header(File::open(path).map_err(|_| io)?).map_err(|_| io)?)
        }
        "xlsx" => {
            let labels =
                super::sheet::headings(File::open(path).map_err(|_| io)?).map_err(|_| {
                    l.pick(
                "Cannot read this workbook. Export the first sheet as CSV or choose a profile.",
                "无法读取工作簿，请把首张表导出为 CSV 或手动选岗位"
            )
                })?;
            for label in labels {
                scan.inspect(&label);
            }
        }
        _ => {
            return Err(l.pick(
                "Choose an XLSX, CSV, TSV, TXT, MD or a folder. Export older spreadsheets to CSV.",
                "请选择 XLSX、CSV、TSV、TXT、MD 或文件夹，旧表格请先导出 CSV",
            ));
        }
    }
    let header = scan.suggest(Origin::Header);
    if header.matched() {
        return Ok(header);
    }
    let mut name = Scan::default();
    name.inspect(file_name(path));
    Ok(name.suggest(Origin::FileName))
}

pub(super) fn read_checklist(
    path: &Path,
    l: Language,
) -> Result<(Option<String>, Vec<String>), &'static str> {
    let err = l.pick(
        "Use a UTF-8 .txt or .md checklist up to 32 KiB.",
        "请使用 32 KiB 以内的 UTF-8 文本或 Markdown 清单",
    );
    if !matches!(
        path.extension()
            .and_then(|x| x.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "txt" | "md"
    ) || !fs::symlink_metadata(path).is_ok_and(|s| s.is_file())
    {
        return Err(err);
    }
    let mut text = String::new();
    File::open(path)
        .map_err(|_| err)?
        .take(LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|_| err)?;
    if text.len() as u64 > LIMIT {
        return Err(err);
    }
    let mut tasks = vec![];
    let mut title = None;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (is_title, label) = if let Some(heading) = line.strip_prefix("# ") {
            (true, heading.trim())
        } else {
            let mut item = line;
            for prefix in ["- ", "* ", "+ ", "[ ] ", "[x] ", "[X] "] {
                if let Some(t) = item.strip_prefix(prefix) {
                    item = t.trim_start();
                }
            }
            (false, item)
        };
        validate_label(label, l)?;
        if is_title {
            if title.is_some() || !tasks.is_empty() {
                return Err(l.pick(
                    "Use one optional # title at the start of the list.",
                    "只在清单开头使用一行 # 标题",
                ));
            }
            title = Some(label.to_owned());
        } else {
            tasks.push(label.to_owned());
        }
    }
    if tasks.is_empty() || tasks.len() > crate::sim::HARD_MAX_AGENTS {
        return Err(l.pick(
            "List 1 to 24 tasks, one per line.",
            "请写 1 到 24 个任务，每行一项",
        ));
    }
    Ok((title, tasks))
}

pub(super) fn validate_label(label: &str, l: Language) -> Result<(), &'static str> {
    if label.is_empty()
        || label.chars().count() > 72
        || label.chars().any(|c| {
            c.is_control()
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{2028}'|'\u{2029}')
        })
    {
        return Err(l.pick(
            "Use a plain name of 1 to 72 characters.",
            "请用 1 到 72 个字符的纯文本名称",
        ));
    }
    Ok(())
}
