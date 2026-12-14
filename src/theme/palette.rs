use ratatui::style::Color;

/// Semantic color palette driving global chrome, pane surfaces, collaboration views, diffs, and syntax tokens.
#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub name: &'static str,
    pub slug: &'static str,
    pub is_light: bool,

    // Surfaces
    pub bg: Color,
    pub panel_bg: Color,
    pub header_bg: Color,
    pub footer_bg: Color,
    pub composer_bg: Color,
    pub modal_bg: Color,

    // Borders & dividers
    pub border_muted: Color,
    pub border_focus: Color,
    pub border_pulse: Color,

    // Typography
    pub fg: Color,
    pub fg_muted: Color,
    pub fg_dim: Color,
    pub fg_bright: Color,

    // Workspace accents
    pub accent_primary: Color,
    pub accent_secondary: Color,
    pub ok: Color,
    pub warn: Color,
    pub err: Color,

    // Diff tinting
    pub diff_add_bg: Color,
    pub diff_add_fg: Color,
    pub diff_del_bg: Color,
    pub diff_del_fg: Color,

    // Lexical syntax colors
    pub syn_keyword: Color,
    pub syn_type: Color,
    pub syn_fn: Color,
    pub syn_string: Color,
    pub syn_number: Color,
    pub syn_comment: Color,
    pub syn_macro: Color,
    pub syn_operator: Color,
}

impl ThemePalette {
    /// Darken the activity accents on light backgrounds.
    #[inline]
    pub fn adapt_accent(&self, c: Color) -> Color {
        if !self.is_light {
            return c;
        }
        let Color::Rgb(r, g, b) = c else {
            return c;
        };
        let (rf, gf, bf) = (f32::from(r), f32::from(g), f32::from(b));
        let lum = 0.2126 * rf + 0.7152 * gf + 0.0722 * bf;
        let target_max_lum = 106.0_f32;
        if lum <= target_max_lum {
            return c;
        }
        let scale = target_max_lum / lum.max(1.0);
        let min_c = rf.min(gf).min(bf);
        let nr = ((rf - min_c * 0.35) * scale * 1.06).clamp(0.0, 215.0) as u8;
        let ng = ((gf - min_c * 0.35) * scale * 0.96).clamp(0.0, 175.0) as u8;
        let nb = ((bf - min_c * 0.35) * scale * 1.04).clamp(0.0, 215.0) as u8;
        Color::Rgb(nr, ng, nb)
    }

    /// Selects crisp dark or paper-white foreground text for an inverted badge of color `badge_bg`.
    #[inline]
    pub fn pill_fg_on(&self, badge_bg: Color) -> Color {
        if let Color::Rgb(r, g, b) = badge_bg {
            let lum = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
            if lum > 138.0 {
                Color::Rgb(16, 18, 26)
            } else {
                Color::Rgb(252, 251, 248)
            }
        } else if self.is_light {
            Color::Rgb(252, 251, 248)
        } else {
            Color::Rgb(16, 18, 26)
        }
    }

    /// Key-Gate highlight foreground ink (`★ KEY G2`).
    #[inline]
    pub fn key_gate_fg(&self) -> Color {
        if self.is_light {
            Color::Rgb(176, 94, 6)
        } else {
            Color::Rgb(252, 210, 88)
        }
    }

    /// Key-Gate pill background (`★ KEY G2`).
    #[inline]
    pub fn key_gate_pill_bg(&self, is_sprinting: bool) -> Color {
        if is_sprinting {
            if self.is_light {
                Color::Rgb(16, 146, 96)
            } else {
                Color::Rgb(110, 244, 188)
            }
        } else if self.is_light {
            Color::Rgb(234, 158, 24)
        } else {
            Color::Rgb(250, 204, 78)
        }
    }

    /// High-contrast cyan-emerald handoff / unlocking ink (`↯ SYNC` / `↯ TRIGGERED`).
    #[inline]
    pub fn sync_fg(&self) -> Color {
        if self.is_light {
            Color::Rgb(12, 134, 96)
        } else {
            Color::Rgb(86, 236, 182)
        }
    }

    /// Upstream-blocked standby ink (`◷ WAIT`).
    #[inline]
    pub fn wait_fg(&self) -> Color {
        if self.is_light {
            Color::Rgb(168, 102, 18)
        } else {
            Color::Rgb(224, 174, 82)
        }
    }
}

// Keep all surfaces in the same tonal family. Colors are specified as
// 0xRRGGBB and mixed at compile time, including the diff backgrounds.
const fn rgb(hex: u32) -> Color {
    Color::Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

const fn tint(base: u32, ink: u32, percent: u32) -> Color {
    const fn component(a: u32, b: u32, p: u32) -> u8 {
        (((a & 255) * (100 - p) + (b & 255) * p) / 100) as u8
    }
    Color::Rgb(
        component(base >> 16, ink >> 16, percent),
        component(base >> 8, ink >> 8, percent),
        component(base, ink, percent),
    )
}

const fn palette(
    name: &'static str,
    slug: &'static str,
    is_light: bool,
    surfaces: [u32; 3],
    accents: [u32; 3],
) -> ThemePalette {
    let [base, paper, text] = surfaces;
    let [primary, secondary, special] = accents;
    let (good, warning, bad) = if is_light {
        (0x126348, 0x8b4c0b, 0xa8334e)
    } else {
        (0x79d6ab, 0xf9c477, 0xff8995)
    };
    ThemePalette {
        name,
        slug,
        is_light,
        bg: rgb(base),
        panel_bg: rgb(paper),
        header_bg: tint(paper, primary, 9),
        footer_bg: tint(base, primary, 7),
        composer_bg: tint(paper, text, 6),
        modal_bg: tint(paper, primary, 4),
        border_muted: tint(paper, text, 24),
        border_focus: tint(paper, primary, 60),
        border_pulse: rgb(secondary),
        fg: rgb(text),
        fg_muted: tint(paper, text, 74),
        fg_dim: tint(paper, text, 55),
        fg_bright: tint(text, if is_light { 0x060a12 } else { 0xffffff }, 78),
        accent_primary: rgb(primary),
        accent_secondary: rgb(secondary),
        ok: rgb(good),
        warn: rgb(warning),
        err: rgb(bad),
        diff_add_bg: tint(paper, good, 13),
        diff_add_fg: rgb(good),
        diff_del_bg: tint(paper, bad, 14),
        diff_del_fg: rgb(bad),
        syn_keyword: rgb(secondary),
        syn_type: rgb(special),
        syn_fn: rgb(primary),
        syn_string: rgb(good),
        syn_number: rgb(warning),
        syn_comment: tint(paper, text, 66),
        syn_macro: tint(secondary, text, 24),
        syn_operator: tint(primary, text, 46),
    }
}

pub const INK: ThemePalette = palette(
    "Ink",
    "ink",
    false,
    [0x0c151e, 0x111e2b, 0xd0dfec],
    [0x7ad8d4, 0xc6adf4, 0x91bffd],
);
pub const PAPER: ThemePalette = palette(
    "Paper",
    "light",
    true,
    [0xe8e6dc, 0xfffdf6, 0x2f3738],
    [0x135f68, 0x85485a, 0x3c539b],
);
pub const PLUM: ThemePalette = palette(
    "Plum",
    "plum",
    false,
    [0x18111e, 0x241c2d, 0xe8dbec],
    [0xf0aedc, 0xbdb4ff, 0x86d6da],
);
pub const MIST: ThemePalette = palette(
    "Mist",
    "mist",
    true,
    [0xe1e9ec, 0xf4f9fa, 0x1d3541],
    [0x1e5887, 0x6941a1, 0x15705c],
);
pub const GRAPHITE: ThemePalette = palette(
    "Graphite",
    "graphite",
    false,
    [0x0c0f10, 0x171a1a, 0xe1e7e6],
    [0xbbd0d0, 0xd7c5a7, 0x9cc8e0],
);
pub const LAGOON: ThemePalette = palette(
    "Lagoon",
    "lagoon",
    false,
    [0x071b1d, 0x0e282b, 0xd3ebe8],
    [0x94e2bb, 0x94c7f7, 0xe3c99b],
);
pub const EMBER: ThemePalette = palette(
    "Ember",
    "ember",
    false,
    [0x201717, 0x30211d, 0xf4ded2],
    [0xffac7b, 0xf9d789, 0x9ed2ce],
);
pub const SLATE: ThemePalette = palette(
    "Slate",
    "slate",
    false,
    [0x161c2c, 0x212940, 0xe0e5ef],
    [0x9bc9ff, 0xf5b5a7, 0xb0deca],
);
