//! Read the first worksheet's header, without extracting a workbook to disk.
//! Workbook relationships only select streams inside the same archive. No
//! macros, formulas, linked data or external targets are executed or fetched.
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufReader, Read},
};
use zip::ZipArchive;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MANIFEST: u64 = 256 * 1024;
const HEADER: u64 = 256 * 1024;
const STRINGS: u64 = 2 * 1024 * 1024;

fn attr(tag: &BytesStart<'_>, key: &[u8]) -> Option<String> {
    tag.attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == key)
        .and_then(|a| a.unescape_value().ok().map(|s| s.into_owned()))
}

fn stream(
    book: &mut ZipArchive<File>,
    name: &str,
    limit: u64,
    mut consume: impl FnMut(Event<'_>) -> Result<bool>,
) -> Result<()> {
    let file = book.by_name(name)?;
    let mut reader = Reader::from_reader(BufReader::new(file.take(limit)));
    reader.config_mut().expand_empty_elements = true;
    let mut buf = Vec::new();
    loop {
        let event = reader.read_event_into(&mut buf)?;
        if matches!(event, Event::Eof | Event::DocType(_)) {
            return Err("Incomplete or unsupported worksheet".into());
        }
        if consume(event)? {
            return Ok(());
        }
        buf.clear();
    }
}

fn first_sheet(book: &mut ZipArchive<File>) -> Result<String> {
    let mut id = None;
    stream(book, "xl/workbook.xml", MANIFEST, |e| {
        if let Event::Start(tag) = e
            && tag.local_name().as_ref() == b"sheet"
        {
            id = attr(&tag, b"id");
            return Ok(true);
        }
        Ok(false)
    })?;
    let id = id.ok_or("Missing sheet reference")?;
    let mut target = None;
    stream(book, "xl/_rels/workbook.xml.rels", MANIFEST, |e| {
        if let Event::Start(tag) = e
            && tag.local_name().as_ref() == b"Relationship"
            && attr(&tag, b"Id").as_deref() == Some(&id)
        {
            if attr(&tag, b"TargetMode")
                .as_deref()
                .is_none_or(|s| s == "Internal")
            {
                target = attr(&tag, b"Target");
            }
            return Ok(true);
        }
        Ok(false)
    })?;
    let target = target.ok_or("Missing worksheet")?;
    let relative = target.strip_prefix("/xl/").unwrap_or(&target);
    if !relative.starts_with("worksheets/")
        || relative.contains("..")
        || !relative.ends_with(".xml")
    {
        return Err("Invalid sheet reference".into());
    }
    Ok(format!("xl/{relative}"))
}

// Read only the shared-string entries referenced by header cells. Stop as
// soon as all references have been resolved, even in a long string table.
fn shared_strings(
    book: &mut ZipArchive<File>,
    mut wanted: BTreeSet<usize>,
    out: &mut Vec<String>,
) -> Result<()> {
    let mut i = 0;
    let mut in_text = false;
    let mut value = String::new();
    stream(book, "xl/sharedStrings.xml", STRINGS, |e| {
        match e {
            Event::Start(tag) if tag.local_name().as_ref() == b"t" => in_text = wanted.contains(&i),
            Event::Text(text) if in_text => value.push_str(&text.decode()?),
            Event::CData(text) if in_text => value.push_str(&text.decode()?),
            Event::GeneralRef(r) if in_text => value.push(r.resolve_char_ref()?.unwrap_or(' ')),
            Event::End(tag) if tag.local_name().as_ref() == b"t" => in_text = false,
            Event::End(tag) if tag.local_name().as_ref() == b"si" => {
                if wanted.remove(&i) {
                    out.push(std::mem::take(&mut value));
                    if wanted.is_empty() {
                        return Ok(true);
                    }
                }
                i += 1;
            }
            _ => {}
        }
        Ok(false)
    })
}

pub(super) fn headings(file: File) -> Result<Vec<String>> {
    if file.metadata()?.len() > 64 * 1024 * 1024 {
        return Err("Workbook too large".into());
    }
    let mut book = ZipArchive::new(file)?;
    if book.len() > 2048 {
        return Err("Too many archive entries".into());
    }
    let name = first_sheet(&mut book)?;
    let mut out = Vec::new();
    let mut indexes = BTreeSet::new();
    let mut first = false;
    let mut kind = String::new();
    let mut text = String::new();
    let mut capture = false;
    let mut formula = false;
    stream(&mut book, &name, HEADER, |e| {
        match e {
            Event::Start(tag) => match tag.local_name().as_ref() {
                b"row" => first = true,
                b"c" if first => {
                    kind = attr(&tag, b"t").unwrap_or_default();
                    text.clear();
                    formula = false;
                }
                b"f" => formula = true,
                b"v" | b"t" if first => capture = true,
                _ => {}
            },
            Event::Text(t) if capture => text.push_str(&t.decode()?),
            Event::CData(t) if capture => text.push_str(&t.decode()?),
            Event::GeneralRef(r) if capture => text.push(r.resolve_char_ref()?.unwrap_or(' ')),
            Event::End(tag) => match tag.local_name().as_ref() {
                b"v" | b"t" => capture = false,
                b"c" if first && !formula && !text.is_empty() => {
                    if kind == "s" {
                        indexes.insert(text.trim().parse()?);
                    } else if kind == "inlineStr" || kind == "str" {
                        out.push(std::mem::take(&mut text));
                    }
                    if out.len() + indexes.len() > 256 {
                        return Err("Too many columns".into());
                    }
                }
                b"row" | b"sheetData" => return Ok(true),
                _ => {}
            },
            _ => {}
        }
        Ok(false)
    })?;
    if !indexes.is_empty() {
        shared_strings(&mut book, indexes, &mut out)?;
    }
    Ok(out)
}
