pub mod palette;

pub use palette::ThemePalette;

pub const ALL_THEMES: &[ThemePalette] = &[
    palette::INK,
    palette::PAPER,
    palette::PLUM,
    palette::MIST,
    palette::GRAPHITE,
    palette::LAGOON,
    palette::EMBER,
    palette::SLATE,
];

pub fn find_theme_index(query: &str) -> Option<usize> {
    let q = query.trim().to_ascii_lowercase();
    // Older theme names are input aliases only. No third-party palette is bundled.
    let q = match q.as_str() {
        "" => return None,
        "daylight" | "paper" | "daylight-paper" | "daylight paper" => "light",
        "tokyo-night" | "tokyo night" => "ink",
        "catppuccin" | "catppuccin mocha" => "plum",
        "latte" | "catppuccin-latte" | "catppuccin latte" => "mist",
        "vercel" | "vercel geist" => "graphite",
        "kanagawa" | "kanagawa wave" => "lagoon",
        "gruvbox" | "gruvbox dark" => "ember",
        "nord" | "nordic" => "slate",
        slug => slug,
    };
    ALL_THEMES.iter().position(|t| {
        t.slug.eq_ignore_ascii_case(q) || t.name.to_ascii_lowercase() == q || t.slug.starts_with(q)
    })
}

/// Returns the index of the first registered theme matching `is_light`.
pub fn first_theme_of_polarity(is_light: bool) -> usize {
    ALL_THEMES
        .iter()
        .position(|t| t.is_light == is_light)
        .unwrap_or(0)
}

/// Finds the next theme index matching `is_light` starting after `current_idx`.
pub fn next_theme_of_polarity(current_idx: usize, is_light: bool) -> usize {
    let n = ALL_THEMES.len();
    for offset in 1..=n {
        let idx = (current_idx + offset) % n;
        if ALL_THEMES[idx].is_light == is_light {
            return idx;
        }
    }
    current_idx % n
}
