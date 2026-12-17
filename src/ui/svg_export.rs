use std::fmt::Write as _;

use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier},
};
use unicode_width::UnicodeWidthStr;

use crate::theme::ThemePalette;

/// Converts a rendered Ratatui `Buffer` into a standalone, crisp vector SVG terminal window.
///
/// Useful for generating zero-dependency documentation previews (`--dump-svg assets/preview.svg`)
/// and automated headless visual verification.
pub fn buffer_to_svg(buf: &Buffer, theme: &ThemePalette, title: &str) -> String {
    let cols = usize::from(buf.area.width);
    let rows = usize::from(buf.area.height);

    let cell_w = 8.4_f64;
    let cell_h = 17.0_f64;
    let pad_x = 18.0_f64;
    let chrome_top = 38.0_f64;
    let pad_bottom = 16.0_f64;

    let svg_w = (cols as f64 * cell_w + pad_x * 2.0).ceil();
    let svg_h = (rows as f64 * cell_h + chrome_top + pad_bottom).ceil();

    let default_bg = color_hex(theme.bg, "#0c151e");
    let default_fg = color_hex(theme.fg, "#d0dfec");
    let frame_bg = color_hex(theme.header_bg, "#192d39");
    let border_hex = color_hex(theme.border_muted, "#304354");

    let mut out = String::with_capacity(cols * rows * 28 + 2048);
    let _ = writeln!(
        out,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {svg_w} {svg_h}" width="{svg_w}" height="{svg_h}">"##
    );
    let _ = writeln!(
        out,
        r##"  <style>
    .t {{ font-family: ui-monospace, monospace; font-size: 13.5px; white-space: pre; dominant-baseline: alphabetic; }}
    .b {{ font-weight: 700; }}
    .i {{ font-style: italic; }}
  </style>"##
    );

    // Export a project report, with no simulated operating-system controls.
    let _ = writeln!(out, r##"  <title>{}</title>"##, escape_xml(title));
    let _ = writeln!(
        out,
        r##"  <rect width="{svg_w}" height="{svg_h}" fill="{default_bg}" stroke="{border_hex}"/>
  <rect width="{svg_w}" height="29" fill="{frame_bg}"/>
  <path d="M18 21v-6h4v6z M25 21V8h4v13z M32 21V12h4v9z" fill="{accent}"/>
  <text x="46" y="20" class="t b" fill="{fg}">{title}</text>"##,
        accent = color_hex(theme.accent_primary, "#7ad8d4"),
        fg = color_hex(theme.fg_bright, "#d0dfec"),
        title = escape_xml(&crate::util::truncate_to_width(
            title,
            cols.saturating_sub(3)
        ))
    );

    // Pass 1: Coalesced background rectangles per row
    for r in 0..rows {
        let y = chrome_top + (r as f64) * cell_h;
        let mut c = 0;
        while c < cols {
            let cell = &buf[(buf.area.x + c as u16, buf.area.y + r as u16)];
            let bg = color_hex(cell.bg, &default_bg);
            if bg != default_bg {
                let start_c = c;
                // Ratatui clears continuation cells. Their background belongs
                // to the full-width glyph, just like their foreground.
                c += UnicodeWidthStr::width(cell.symbol()).max(1);
                while c < cols {
                    let next = &buf[(buf.area.x + c as u16, buf.area.y + r as u16)];
                    if color_hex(next.bg, &default_bg) != bg {
                        break;
                    }
                    c += UnicodeWidthStr::width(next.symbol()).max(1);
                }
                let x = pad_x + (start_c as f64) * cell_w;
                let w = ((c.min(cols) - start_c) as f64) * cell_w + 0.35;
                let _ = writeln!(
                    out,
                    r##"  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="{bg}"/>"##,
                    h = cell_h + 0.4
                );
            } else {
                c += UnicodeWidthStr::width(cell.symbol()).max(1);
            }
        }
    }

    // Pass 2: Vector-exact 2x2 Block Quadrants (matching GPU terminal custom shaders)
    // + Coalesced foreground text runs!
    for r in 0..rows {
        let cell_y = chrome_top + (r as f64) * cell_h;
        let baseline_y = cell_y + 13.0;
        let mut c = 0;
        while c < cols {
            let cell = &buf[(buf.area.x + c as u16, buf.area.y + r as u16)];
            let sym = cell.symbol();
            if sym.is_empty() || sym == " " {
                c += 1;
                continue;
            }

            let fg = color_hex(cell.fg, &default_fg);
            let mods = cell.modifier;
            let start_c = c;

            // Render Unicode 2x4 Braille (`U+2801..U+28FF`) on an exact full-cell subpixel grid
            // (matching Ghostty / Kitty / WezTerm GPU shaders with zero vertical em-box row gaps)
            if let Some(bmask) = single_char_braille_mask(sym) {
                if bmask != 0 {
                    write_braille_dots(
                        &mut out,
                        pad_x + (start_c as f64) * cell_w,
                        cell_y,
                        cell_w,
                        cell_h,
                        bmask,
                        &fg,
                    );
                }
                c += 1;
                continue;
            }

            // Render Unicode 2x2 Quadrant / Half-Block glyphs as crisp seam-free sub-pixel <rect>s
            // (coalescing horizontal runs of ▀, ▄, █ for compact, razor-sharp CRT scanlines & ribbons)
            if let Some(qmask) = single_char_quadrant_mask(sym) {
                if matches!(qmask, 0b0011 | 0b1100 | 0b1111) {
                    c += 1;
                    while c < cols {
                        let next = &buf[(buf.area.x + c as u16, buf.area.y + r as u16)];
                        if single_char_quadrant_mask(next.symbol()) != Some(qmask)
                            || color_hex(next.fg, &default_fg) != fg
                        {
                            break;
                        }
                        c += 1;
                    }
                    let rx = pad_x + (start_c as f64) * cell_w;
                    let rw = ((c - start_c) as f64) * cell_w + 0.32;
                    let (ry, rh) = match qmask {
                        0b0011 => (cell_y, cell_h * 0.5 + 0.25),
                        0b1100 => (cell_y + cell_h * 0.5, cell_h * 0.5 + 0.25),
                        _ => (cell_y, cell_h + 0.35),
                    };
                    let _ = writeln!(
                        out,
                        r##"  <rect x="{rx:.2}" y="{ry:.2}" width="{rw:.2}" height="{rh:.2}" fill="{fg}"/>"##
                    );
                } else {
                    write_quadrant_rects(
                        &mut out,
                        pad_x + (start_c as f64) * cell_w,
                        cell_y,
                        cell_w,
                        cell_h,
                        qmask,
                        &fg,
                    );
                    c += 1;
                }
                continue;
            }

            // Keep pure ASCII runs grouped; emit Unicode glyphs individually anchored at exact column X
            // so font glyph fallback widths never shift subsequent borders!
            if sym.is_ascii() {
                let mut run = String::from(sym);
                c += 1;
                while c < cols {
                    let next = &buf[(buf.area.x + c as u16, buf.area.y + r as u16)];
                    let nsym = next.symbol();
                    if !nsym.is_ascii()
                        || nsym.is_empty()
                        || color_hex(next.fg, &default_fg) != fg
                        || next.modifier != mods
                    {
                        break;
                    }
                    run.push_str(nsym);
                    c += 1;
                }
                if !run.trim().is_empty() {
                    write_text_el(
                        &mut out,
                        pad_x + (start_c as f64) * cell_w,
                        baseline_y,
                        &fg,
                        mods,
                        &run,
                    );
                }
            } else {
                write_text_el(
                    &mut out,
                    pad_x + (start_c as f64) * cell_w,
                    baseline_y,
                    &fg,
                    mods,
                    sym,
                );
                let step = UnicodeWidthStr::width(sym).max(1);
                c += step;
            }
        }
    }

    out.push_str("</svg>\n");
    out
}

fn single_char_braille_mask(sym: &str) -> Option<u8> {
    let mut chars = sym.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    let code = u32::from(ch);
    if (0x2800..=0x28FF).contains(&code) {
        Some((code - 0x2800) as u8)
    } else {
        None
    }
}

fn write_braille_dots(out: &mut String, x: f64, y: f64, cw: f64, ch: f64, mask: u8, fg: &str) {
    const DOTS: [(u8, f64, f64); 8] = [
        (0x01, 0.25, 0.125),
        (0x02, 0.25, 0.375),
        (0x04, 0.25, 0.625),
        (0x40, 0.25, 0.875),
        (0x08, 0.75, 0.125),
        (0x10, 0.75, 0.375),
        (0x20, 0.75, 0.625),
        (0x80, 0.75, 0.875),
    ];
    for &(bit, fx, fy) in &DOTS {
        if (mask & bit) != 0 {
            let cx = x + cw * fx;
            let cy = y + ch * fy;
            let _ = writeln!(
                out,
                r##"  <circle cx="{cx:.2}" cy="{cy:.2}" r="1.22" fill="{fg}"/>"##
            );
        }
    }
}

fn single_char_quadrant_mask(sym: &str) -> Option<u8> {
    let mut chars = sym.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    // Bit layout: 1 = UL, 2 = UR, 4 = LL, 8 = LR
    match ch {
        '▘' => Some(0b0001),
        '▝' => Some(0b0010),
        '▀' => Some(0b0011),
        '▖' => Some(0b0100),
        '▌' => Some(0b0101),
        '▞' => Some(0b0110),
        '▛' => Some(0b0111),
        '▗' => Some(0b1000),
        '▚' => Some(0b1001),
        '▐' => Some(0b1010),
        '▜' => Some(0b1011),
        '▄' => Some(0b1100),
        '▙' => Some(0b1101),
        '▟' => Some(0b1110),
        '█' => Some(0b1111),
        _ => None,
    }
}

fn write_quadrant_rects(out: &mut String, x: f64, y: f64, cw: f64, ch: f64, mask: u8, fg: &str) {
    let hw = cw * 0.5;
    let hh = ch * 0.5;
    // Coalesce vertical half-blocks (▌ and ▐) into a single clean <rect>
    if mask == 0b0101 {
        let _ = writeln!(
            out,
            r##"  <rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" fill="{fg}"/>"##,
            w = hw + 0.25,
            h = ch + 0.32
        );
        return;
    }
    if mask == 0b1010 {
        let _ = writeln!(
            out,
            r##"  <rect x="{rx:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" fill="{fg}"/>"##,
            rx = x + hw,
            w = hw + 0.28,
            h = ch + 0.32
        );
        return;
    }
    for (bit, dx, dy) in [(1u8, 0.0, 0.0), (2, hw, 0.0), (4, 0.0, hh), (8, hw, hh)] {
        if (mask & bit) != 0 {
            let _ = writeln!(
                out,
                r##"  <rect x="{rx:.2}" y="{ry:.2}" width="{w:.2}" height="{h:.2}" fill="{fg}"/>"##,
                rx = x + dx,
                ry = y + dy,
                w = hw + 0.28,
                h = hh + 0.28
            );
        }
    }
}

fn write_text_el(out: &mut String, x: f64, y: f64, fg: &str, mods: Modifier, text: &str) {
    let mut cls = String::from("t");
    if mods.contains(Modifier::BOLD) {
        cls.push_str(" b");
    }
    if mods.contains(Modifier::ITALIC) {
        cls.push_str(" i");
    }
    let opacity = if mods.contains(Modifier::DIM) {
        r#" opacity="0.72""#
    } else {
        ""
    };
    let _ = writeln!(
        out,
        r##"  <text x="{x:.1}" y="{y:.1}" xml:space="preserve" class="{cls}" fill="{fg}"{opacity}>{}</text>"##,
        escape_xml(text)
    );
}

fn color_hex(c: Color, fallback: &str) -> String {
    match c {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Black => "#0c151e".into(),
        Color::Red => "#ff8995".into(),
        Color::Green => "#79d6ab".into(),
        Color::Yellow => "#f9c477".into(),
        Color::Blue => "#91bffd".into(),
        Color::Magenta => "#c6adf4".into(),
        Color::Cyan => "#7ad8d4".into(),
        Color::White => "#d0dfec".into(),
        _ => fallback.to_string(),
    }
}

fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}
