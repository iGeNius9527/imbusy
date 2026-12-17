//! Scene colors shared by the canopy, labels and report.

use crate::{
    content::atlas::Motif,
    sim::atlas::PROJECT_COUNT,
    theme::ThemePalette,
    ui::loom::{mix_rgb, vector_canvas::extract_rgb},
};
use ratatui::style::Color;

type Ink = (u8, u8, u8);

pub(super) fn color((r, g, b): Ink) -> Color {
    Color::Rgb(r, g, b)
}

pub(super) struct Inks {
    pub paper: Ink,
    pub gold: Ink,
    pub light: Ink,
    pub tracks: [Ink; PROJECT_COUNT],
}

impl Inks {
    pub fn new(theme: &ThemePalette, motif: Motif) -> Self {
        let (paper, gold, light, colors) = if theme.is_light {
            (
                (244, 239, 224),
                (157, 91, 22),
                (74, 38, 10),
                [
                    (0, 105, 86),
                    (152, 71, 44),
                    (113, 71, 157),
                    (0, 107, 126),
                    (29, 93, 169),
                    (136, 62, 127),
                ],
            )
        } else {
            (
                (5, 12, 20),
                (246, 190, 101),
                (255, 248, 206),
                [
                    (79, 246, 193),
                    (255, 155, 112),
                    (181, 151, 255),
                    (74, 226, 235),
                    (106, 176, 255),
                    (231, 155, 250),
                ],
            )
        };
        let (night, accent, palette) = match motif {
            Motif::Compass => (paper, gold, colors),
            Motif::Eclipse => (
                (14, 10, 24),
                (255, 184, 75),
                [
                    (255, 181, 89),
                    (255, 136, 142),
                    (226, 152, 255),
                    (103, 221, 247),
                    (157, 166, 255),
                    (251, 222, 132),
                ],
            ),
            Motif::Festival => (
                (17, 6, 29),
                (255, 131, 197),
                [
                    (255, 118, 207),
                    (255, 185, 95),
                    (184, 139, 255),
                    (64, 237, 220),
                    (119, 180, 255),
                    (198, 245, 90),
                ],
            ),
            Motif::Cutover => (
                (3, 17, 19),
                (90, 239, 204),
                [
                    (59, 235, 195),
                    (125, 204, 253),
                    (206, 232, 135),
                    (193, 153, 255),
                    (88, 225, 246),
                    (253, 177, 109),
                ],
            ),
            Motif::Rush => (
                (10, 12, 27),
                (255, 169, 91),
                [
                    (255, 184, 96),
                    (89, 231, 194),
                    (174, 158, 255),
                    (111, 200, 255),
                    (252, 145, 169),
                    (204, 236, 125),
                ],
            ),
            Motif::Skyward => (
                (5, 15, 37),
                (136, 205, 255),
                [
                    (138, 225, 251),
                    (121, 254, 171),
                    (255, 209, 121),
                    (173, 164, 255),
                    (245, 146, 210),
                    (109, 231, 218),
                ],
            ),
        };
        let adapt = |rgb| extract_rgb(theme.adapt_accent(color(rgb)), rgb);
        let paper = if theme.is_light { paper } else { night };
        let gold = if motif == Motif::Compass {
            gold
        } else {
            adapt(accent)
        };
        let colors = if motif == Motif::Compass {
            colors
        } else {
            palette.map(adapt)
        };
        let tint = extract_rgb(theme.accent_primary, colors[0]);
        Self {
            paper: mix_rgb(paper, extract_rgb(theme.bg, paper), 0.25),
            gold,
            light,
            tracks: colors.map(|ink| mix_rgb(ink, tint, 0.08)),
        }
    }
}
