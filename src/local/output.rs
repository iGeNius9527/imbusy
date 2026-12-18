//! A saved setup and an SVG can contain user-supplied labels. Write into
//! a fresh file, then replace the directory entry without truncating any
//! other name for the same file.
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

pub(crate) fn aliases(input: &Path, output: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(a), Ok(b)) = (input.metadata(), output.metadata())
            && (a.dev(), a.ino()) == (b.dev(), b.ino())
        {
            return true;
        }
    }
    matches!((input.canonicalize(),output.canonicalize()),(Ok(a),Ok(b)) if a==b)
}

fn git_metadata(path: &Path) -> bool {
    path.iter().any(|part| part.eq_ignore_ascii_case(".git"))
}

pub fn write_private(path: &Path, text: &str) -> io::Result<()> {
    // A repository can also be the selected source. Never replace its
    // worktree marker or anything under .git, even via a directory alias.
    if git_metadata(path) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    if let Ok(m) = fs::symlink_metadata(path)
        && (!m.is_file() || m.permissions().readonly())
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let existing = dir
        .ancestors()
        .find(|p| !p.as_os_str().is_empty() && p.exists())
        .unwrap_or(Path::new("."));
    if git_metadata(&existing.canonicalize()?) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    fs::create_dir_all(dir)?;
    let tmp = path.with_file_name(format!(".imbusy-{}.tmp", std::process::id()));
    let mut opts = fs::OpenOptions::new();
    opts.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(&tmp)?;
    let result = file
        .write_all(text.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}
