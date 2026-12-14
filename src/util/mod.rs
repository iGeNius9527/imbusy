//! Pure zero-dependency text width, truncation, and path formatting helpers.
//!
//! Kept at Layer 0 (zero internal crate dependencies) so `agents`, `sim`, `collab`, and `ui`
//! can share exact column-width math without introducing cyclic dependencies.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Returns the terminal column display width of `s`.
#[inline]
pub fn display_width(s: &str) -> usize {
    UnicodeWidthStr::width(s)
}

/// Truncates a UTF-8 string cleanly to fit within `max_cols` terminal character cells,
/// appending `…` when truncated and `max_cols >= 2`.
pub fn truncate_to_width(s: &str, max_cols: usize) -> String {
    if max_cols == 0 {
        return String::new();
    }
    let mut width = 0usize;
    let mut out = String::new();

    for ch in s.chars() {
        let w = UnicodeWidthChar::width(ch).unwrap_or(0);
        if width + w > max_cols {
            if max_cols >= 2 && !out.is_empty() {
                while width + 1 > max_cols {
                    if let Some(removed) = out.pop() {
                        width = width.saturating_sub(UnicodeWidthChar::width(removed).unwrap_or(0));
                    } else {
                        break;
                    }
                }
                out.push('…');
            }
            return out;
        }
        out.push(ch);
        width += w;
    }
    out
}

/// Extracts the trailing `parent/file.ext` (at most 2 path components) for compact UI badges.
pub fn short_filename(path: &str) -> &str {
    let mut slash_positions = path.rmatch_indices('/');
    let _ = slash_positions.next();
    if let Some((idx, _)) = slash_positions.next() {
        &path[idx + 1..]
    } else {
        path
    }
}
