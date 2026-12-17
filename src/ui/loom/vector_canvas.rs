//! Reusable High-PPI `2x4` Subpixel Vector-CRT (Dark) & Technical Plotter (Light) Graphics Engine.
//!
//! Exposed publicly so any custom [`crate::collab::CollabView`] can draw `1-subpixel` glowing
//! Bézier curves, calibration graticules, and technical plotter filaments.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
};

use crate::{content::PipelineStage, theme::ThemePalette};

/// Physical subpixel aspect ratio in `2x4` Braille space (`(cell_h / 4) / (cell_w / 2) ≈ 1.02`):
/// every `2x4` subpixel is ~1:1 square, giving isotropic High-PPI vector curves.
const BRAILLE_ASPECT_Y: f32 = 1.02;

/// Distinct stage RGB accent adapted automatically for Dark (CRT phosphor) or Light (Plotter ink) themes.
#[inline]
pub fn stage_rgb_themed(stage: PipelineStage, is_light: bool) -> (u8, u8, u8) {
    if is_light {
        match stage {
            PipelineStage::SpecArch => (118, 44, 184), // Royal Plum Ink
            PipelineStage::CoreEngine => (16, 134, 84), // Viridian Emerald Ink
            PipelineStage::ApiSdk => (14, 108, 174),   // Cobalt Blueprint Ink
            PipelineStage::UiDocs => (186, 98, 10),    // Burnt Amber Ink
            PipelineStage::QaInfra => (178, 34, 98),   // Crimson Rose Ink
        }
    } else {
        match stage {
            PipelineStage::SpecArch => (198, 136, 255), // Vector Violet
            PipelineStage::CoreEngine => (52, 232, 156), // P1 Phosphor Emerald
            PipelineStage::ApiSdk => (56, 218, 255),    // Tektronix Vector Cyan
            PipelineStage::UiDocs => (255, 194, 56),    // TVA Amber-Gold
            PipelineStage::QaInfra => (252, 108, 178),  // Oscilloscope Rose
        }
    }
}

#[inline]
pub fn stage_color_themed(stage: PipelineStage, theme: &ThemePalette) -> Color {
    let (r, g, b) = stage_rgb_themed(stage, theme.is_light);
    Color::Rgb(r, g, b)
}

/// 4-step quantized vector-beam palette (glowing CRT phosphor in Dark mode; crisp drafting ink in Light mode).
#[derive(Clone, Copy)]
pub struct VectorBeamPalette {
    pub glass_glow: (u8, u8, u8),
    pub band0: (u8, u8, u8),
    pub band1: (u8, u8, u8),
    pub band2: (u8, u8, u8),
    pub crest: (u8, u8, u8),
    pub needle_tip: (u8, u8, u8),
}

pub fn key_gate_beam_palette(is_light: bool) -> VectorBeamPalette {
    if is_light {
        VectorBeamPalette {
            glass_glow: (242, 212, 148),
            band0: (206, 118, 18),
            band1: (184, 88, 8),
            band2: (224, 134, 16),
            crest: (146, 52, 4),
            needle_tip: (118, 24, 8),
        }
    } else {
        VectorBeamPalette {
            glass_glow: (148, 88, 16),
            band0: (218, 134, 24),
            band1: (252, 188, 44),
            band2: (255, 224, 98),
            crest: (255, 250, 218),
            needle_tip: (255, 255, 248),
        }
    }
}

pub fn stage_vector_palette(stage: PipelineStage, is_light: bool) -> VectorBeamPalette {
    if is_light {
        match stage {
            PipelineStage::SpecArch => VectorBeamPalette {
                glass_glow: (224, 206, 244),
                band0: (144, 72, 204),
                band1: (118, 44, 184),
                band2: (158, 88, 216),
                crest: (86, 24, 142),
                needle_tip: (64, 14, 112),
            },
            PipelineStage::CoreEngine => VectorBeamPalette {
                glass_glow: (196, 236, 216),
                band0: (26, 156, 98),
                band1: (16, 134, 84),
                band2: (36, 172, 112),
                crest: (10, 98, 58),
                needle_tip: (6, 74, 42),
            },
            PipelineStage::ApiSdk => VectorBeamPalette {
                glass_glow: (198, 226, 246),
                band0: (24, 128, 196),
                band1: (14, 108, 174),
                band2: (38, 144, 212),
                crest: (8, 78, 134),
                needle_tip: (6, 56, 102),
            },
            PipelineStage::UiDocs => key_gate_beam_palette(true),
            PipelineStage::QaInfra => VectorBeamPalette {
                glass_glow: (246, 208, 224),
                band0: (198, 54, 116),
                band1: (178, 34, 98),
                band2: (214, 72, 134),
                crest: (136, 18, 72),
                needle_tip: (104, 10, 52),
            },
        }
    } else {
        match stage {
            PipelineStage::SpecArch => VectorBeamPalette {
                glass_glow: (88, 42, 146),
                band0: (158, 88, 228),
                band1: (198, 136, 255),
                band2: (226, 186, 255),
                crest: (248, 236, 255),
                needle_tip: (255, 255, 248),
            },
            PipelineStage::CoreEngine => VectorBeamPalette {
                glass_glow: (16, 102, 66),
                band0: (34, 178, 114),
                band1: (52, 232, 156),
                band2: (132, 250, 198),
                crest: (228, 255, 242),
                needle_tip: (255, 255, 248),
            },
            PipelineStage::ApiSdk => VectorBeamPalette {
                glass_glow: (14, 92, 138),
                band0: (28, 166, 222),
                band1: (56, 218, 255),
                band2: (142, 238, 255),
                crest: (230, 252, 255),
                needle_tip: (255, 255, 248),
            },
            PipelineStage::UiDocs => key_gate_beam_palette(false),
            PipelineStage::QaInfra => VectorBeamPalette {
                glass_glow: (128, 28, 78),
                band0: (208, 64, 134),
                band1: (252, 108, 178),
                band2: (255, 172, 212),
                crest: (255, 234, 245),
                needle_tip: (255, 255, 248),
            },
        }
    }
}

#[derive(Clone, Copy, Default)]
struct VectorCell {
    bits: u8,
    fg_prio: u8,
    fg_r: f32,
    fg_g: f32,
    fg_b: f32,
    fg_weight: f32,
    bg_r: f32,
    bg_g: f32,
    bg_b: f32,
}

/// High-PPI `2x4` Sub-Pixel Vector Canvas:
/// - **Dark Themes**: Tektronix / TVA Vector-CRT Oscilloscope on dark Trinitron glass.
/// - **Light Themes**: Dieter Rams / Technical Blueprint Vector Plotter on recessed warm drafting vellum.
pub struct VectorCrtCanvas {
    pub cols: usize,
    pub rows: usize,
    pub sub_w: usize,
    pub sub_h: usize,
    pub is_light: bool,
    separate_layers: bool,
    cells: Vec<VectorCell>,
}

impl VectorCrtCanvas {
    pub fn new(cols: usize, rows: usize, theme: &ThemePalette, phase: f32) -> Self {
        let mut canvas = Self {
            cols,
            rows,
            sub_w: cols * 2,
            sub_h: rows * 4,
            is_light: theme.is_light,
            separate_layers: false,
            cells: vec![VectorCell::default(); cols * rows],
        };
        canvas.init_substrate(theme, phase);
        canvas
    }

    pub fn init_substrate(&mut self, theme: &ThemePalette, phase: f32) {
        let half_w = (self.cols.max(2) as f32) * 0.5;
        let half_h = (self.rows.max(2) as f32) * 0.5;
        let refresh_row = ((phase / std::f32::consts::TAU).fract() * self.rows as f32) as usize;

        if self.is_light {
            // Recessed warm technical drafting vellum / E-ink plotter glass
            let t_rgb = extract_rgb(theme.bg, (242, 239, 232));
            let base_r = (f32::from(t_rgb.0) - 8.0).max(210.0);
            let base_g = (f32::from(t_rgb.1) - 8.0).max(208.0);
            let base_b = (f32::from(t_rgb.2) - 9.0).max(202.0);

            for r in 0..self.rows {
                let ny = (r as f32 - half_h) / half_h;
                let scan_delta = if r.is_multiple_of(2) { 1.6 } else { -1.6 };
                for c in 0..self.cols {
                    let nx = (c as f32 - half_w) / half_w;
                    let edge_shade = 4.5 * (nx * nx + ny * ny).min(1.2);
                    let cell = &mut self.cells[r * self.cols + c];
                    cell.bg_r = (base_r + scan_delta - edge_shade).clamp(180.0, 252.0);
                    cell.bg_g = (base_g + scan_delta - edge_shade).clamp(180.0, 252.0);
                    cell.bg_b = (base_b + scan_delta - edge_shade).clamp(176.0, 252.0);
                }
            }

            let graticule_rgb = (182, 178, 168);
            for r in (2..self.rows.saturating_sub(1)).step_by(4) {
                for c in (4..self.cols.saturating_sub(2)).step_by(8) {
                    self.plot_subpixel((c * 2) as i32, (r * 4 + 2) as i32, graticule_rgb, 0.70, 0);
                }
            }
        } else {
            let t_rgb = extract_rgb(theme.bg, (16, 20, 28));
            let base_r = 5.5 * 0.80 + f32::from(t_rgb.0) * 0.20;
            let base_g = 10.0 * 0.80 + f32::from(t_rgb.1) * 0.20;
            let base_b = 14.5 * 0.80 + f32::from(t_rgb.2) * 0.20;

            for r in 0..self.rows {
                let ny = (r as f32 - half_h) / half_h;
                let scan_mult = if r.is_multiple_of(2) { 1.10 } else { 0.90 };
                let refresh = if r == refresh_row { 1.0 } else { 0.0 };

                for c in 0..self.cols {
                    let nx = (c as f32 - half_w) / half_w;
                    let vig = (1.0 - 0.20 * (nx * nx + ny * ny)).clamp(0.72, 1.0);
                    let cell = &mut self.cells[r * self.cols + c];
                    cell.bg_r = (base_r * scan_mult + refresh * 1.2) * vig;
                    cell.bg_g = (base_g * scan_mult + refresh * 2.4) * vig;
                    cell.bg_b = (base_b * scan_mult + refresh * 3.0) * vig;
                }
            }

            let graticule_rgb = (26, 52, 66);
            for r in (2..self.rows.saturating_sub(1)).step_by(4) {
                for c in (4..self.cols.saturating_sub(2)).step_by(8) {
                    self.plot_subpixel((c * 2) as i32, (r * 4 + 2) as i32, graticule_rgb, 0.70, 0);
                }
            }
        }
    }

    /// Creates a canvas over the **"Void at the End of Time"** substrate: a deep indigo → teal
    /// gradient sprinkled with twinkling stars (Dark), or a warm star-chart vellum (Light).
    /// Unlike [`Self::new`] it draws no calibration graticule, leaving a cinematic empty stage.
    pub fn new_void(cols: usize, rows: usize, theme: &ThemePalette, phase: f32) -> Self {
        let mut canvas = Self {
            cols,
            rows,
            sub_w: cols * 2,
            sub_h: rows * 4,
            is_light: theme.is_light,
            separate_layers: false,
            cells: vec![VectorCell::default(); cols * rows],
        };
        canvas.init_void_substrate(theme, phase);
        canvas
    }

    /// On dense drawings a bright line would otherwise light every dot of
    /// the underlying texture in the same cell. Keep just the top ink layer.
    pub fn on_paper(mut self, rgb: (u8, u8, u8)) -> Self {
        self.separate_layers = true;
        for cell in &mut self.cells {
            cell.bg_r = f32::from(rgb.0);
            cell.bg_g = f32::from(rgb.1);
            cell.bg_b = f32::from(rgb.2);
        }
        self
    }

    fn init_void_substrate(&mut self, theme: &ThemePalette, phase: f32) {
        let half_w = (self.cols.max(2) as f32) * 0.5;
        let half_h = (self.rows.max(2) as f32) * 0.5;
        let t_rgb = extract_rgb(
            theme.bg,
            if self.is_light {
                (242, 239, 232)
            } else {
                (16, 20, 28)
            },
        );

        for r in 0..self.rows {
            let ny = (r as f32 - half_h) / half_h;
            let v = r as f32 / (self.rows.max(2) - 1) as f32;
            for c in 0..self.cols {
                let nx = (c as f32 - half_w) / half_w;
                let d2 = (nx * nx + ny * ny).min(1.4);
                let cell = &mut self.cells[r * self.cols + c];
                if self.is_light {
                    let shade = 6.0 * d2;
                    let warm = 3.0 * v;
                    cell.bg_r = (f32::from(t_rgb.0) - 5.0 - shade + warm).clamp(196.0, 252.0);
                    cell.bg_g = (f32::from(t_rgb.1) - 6.0 - shade).clamp(194.0, 252.0);
                    cell.bg_b = (f32::from(t_rgb.2) - 9.0 - shade - warm).clamp(184.0, 252.0);
                } else {
                    // Deep indigo zenith fading into a faint teal horizon glow near the Throne.
                    let (top, bot) = ((4.0, 5.0, 13.0), (5.0, 15.0, 17.0));
                    let vig = (1.0 - 0.28 * d2).clamp(0.62, 1.0);
                    cell.bg_r =
                        ((top.0 + (bot.0 - top.0) * v) * 0.85 + f32::from(t_rgb.0) * 0.12) * vig;
                    cell.bg_g =
                        ((top.1 + (bot.1 - top.1) * v) * 0.85 + f32::from(t_rgb.1) * 0.12) * vig;
                    cell.bg_b =
                        ((top.2 + (bot.2 - top.2) * v) * 0.85 + f32::from(t_rgb.2) * 0.12) * vig;
                }
            }
        }

        // Deterministic twinkling starfield (hash per cell, twinkle driven by `phase`).
        for r in 0..self.rows {
            for c in 0..self.cols {
                let h = hash2(c as u32, r as u32);
                if h % 100 >= 5 {
                    continue;
                }
                let sx = (c * 2) as i32 + ((h >> 8) & 1) as i32;
                let sy = (r * 4) as i32 + ((h >> 9) & 3) as i32;
                let speed = 0.55 + ((h >> 12) & 7) as f32 * 0.18;
                let offset = ((h >> 16) & 255) as f32 * 0.07;
                let tw = 0.35 + 0.65 * (0.5 + 0.5 * (phase * speed + offset).sin());
                let rgb = if self.is_light {
                    let k = 0.55 + 0.25 * tw;
                    (
                        (196.0 * k + 60.0) as u8,
                        (186.0 * k + 58.0) as u8,
                        (166.0 * k + 54.0) as u8,
                    )
                } else {
                    let base = if (h >> 20) & 3 == 0 {
                        (230.0, 214.0, 170.0) // warm amber dwarf
                    } else {
                        (170.0, 196.0, 236.0) // cold blue-white
                    };
                    (
                        (base.0 * tw * 0.62) as u8,
                        (base.1 * tw * 0.62) as u8,
                        (base.2 * tw * 0.62) as u8,
                    )
                };
                self.plot_subpixel(sx, sy, rgb, 0.6, 0);
            }
        }
    }

    /// Generic per-sample styled cubic Bézier stroke: `style` receives each arc-length sample and
    /// returns the ink (colour / weight / priority / jitter offset) to plot, or `None` to skip it.
    #[allow(clippy::too_many_arguments)]
    pub fn stroke_bezier<F>(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        t_from: f32,
        t_to: f32,
        mut style: F,
    ) where
        F: FnMut(StrokeSample) -> Option<StrokeInk>,
    {
        let total = estimate_bezier_len(p0, p1, p2, p3);
        let steps = ((total * 2.5) as usize).clamp(40, 420);
        let (t_from, t_to) = (t_from.clamp(0.0, 1.0), t_to.clamp(0.0, 1.0));
        let mut prev = p0;
        let mut arc = 0.0_f32;
        for i in 0..=steps {
            let t = (i as f32) / (steps as f32);
            let cur = eval_cubic_bezier(p0, p1, p2, p3, t);
            let dx = cur.0 - prev.0;
            let dy = (cur.1 - prev.1) * BRAILLE_ASPECT_Y;
            arc += (dx * dx + dy * dy).sqrt();
            prev = cur;
            if t < t_from || t > t_to {
                continue;
            }
            if let Some(ink) = style(StrokeSample {
                t,
                arc,
                total,
                idx: i,
                x: cur.0,
                y: cur.1,
            }) {
                self.plot_subpixel(
                    (cur.0 + ink.dx).round() as i32,
                    (cur.1 + ink.dy).round() as i32,
                    ink.rgb,
                    ink.weight,
                    ink.prio,
                );
            }
        }
    }

    #[inline]
    pub fn plot_subpixel(&mut self, sx: i32, sy: i32, rgb: (u8, u8, u8), weight: f32, prio: u8) {
        if sx < 0 || sy < 0 {
            return;
        }
        let (ux, uy) = (sx as usize, sy as usize);
        if ux >= self.sub_w || uy >= self.sub_h {
            return;
        }
        let cx = ux / 2;
        let cy = uy / 4;
        let bit = match (ux % 2, uy % 4) {
            (0, 0) => 0x01,
            (0, 1) => 0x02,
            (0, 2) => 0x04,
            (0, 3) => 0x40,
            (1, 0) => 0x08,
            (1, 1) => 0x10,
            (1, 2) => 0x20,
            _ => 0x80,
        };

        let cell = &mut self.cells[cy * self.cols + cx];
        if prio > cell.fg_prio {
            if cell.fg_prio == 0 || self.separate_layers {
                cell.bits = bit;
            } else {
                cell.bits |= bit;
            }
            cell.fg_prio = prio;
            let w = weight.clamp(0.1, 3.0);
            cell.fg_r = f32::from(rgb.0) * w;
            cell.fg_g = f32::from(rgb.1) * w;
            cell.fg_b = f32::from(rgb.2) * w;
            cell.fg_weight = w;
        } else if prio == cell.fg_prio {
            cell.bits |= bit;
            let w = weight.clamp(0.1, 3.0);
            cell.fg_r += f32::from(rgb.0) * w;
            cell.fg_g += f32::from(rgb.1) * w;
            cell.fg_b += f32::from(rgb.2) * w;
            cell.fg_weight += w;
        }
    }

    /// Tints `cell.bg` around active vector beams (additive phosphor bloom on Dark CRT;
    /// soft translucent watercolor/highlighter wash on Light Vellum!).
    pub fn add_glass_glow(
        &mut self,
        cx_col: f32,
        cy_row: f32,
        radius_cols: f32,
        rgb: (u8, u8, u8),
        strength: f32,
    ) {
        let min_x = (cx_col - radius_cols).floor().max(0.0) as usize;
        let max_x = ((cx_col + radius_cols).ceil() as usize).min(self.cols.saturating_sub(1));
        let ry_rad = (radius_cols * 0.52).max(0.55);
        let min_y = (cy_row - ry_rad).floor().max(0.0) as usize;
        let max_y = ((cy_row + ry_rad).ceil() as usize).min(self.rows.saturating_sub(1));

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = (x as f32 + 0.5 - cx_col) / radius_cols.max(0.5);
                let dy = (y as f32 + 0.5 - cy_row) / ry_rad;
                let d2 = dx * dx + dy * dy;
                if d2 < 1.0 {
                    let falloff = (1.0 - d2) * (1.0 - d2) * strength;
                    let cell = &mut self.cells[y * self.cols + x];
                    if self.is_light {
                        let alpha = (falloff * 0.85).clamp(0.0, 0.45);
                        cell.bg_r = cell.bg_r * (1.0 - alpha) + f32::from(rgb.0) * alpha;
                        cell.bg_g = cell.bg_g * (1.0 - alpha) + f32::from(rgb.1) * alpha;
                        cell.bg_b = cell.bg_b * (1.0 - alpha) + f32::from(rgb.2) * alpha;
                    } else {
                        cell.bg_r = (cell.bg_r + f32::from(rgb.0) * falloff).min(255.0);
                        cell.bg_g = (cell.bg_g + f32::from(rgb.1) * falloff).min(255.0);
                        cell.bg_b = (cell.bg_b + f32::from(rgb.2) * falloff).min(255.0);
                    }
                }
            }
        }
    }

    pub fn draw_vector_loom_reticle(&mut self, cx_sx: f32, cy_sy: f32, flare: f32, phase: f32) {
        let (outer_glow, inner_glow) = if self.is_light {
            ((196, 232, 212), (244, 214, 152))
        } else {
            ((32, 112, 82), (214, 148, 36))
        };
        self.add_glass_glow(
            cx_sx * 0.5,
            cy_sy * 0.25,
            4.2,
            outer_glow,
            0.22 + flare * 0.22,
        );
        self.add_glass_glow(
            cx_sx * 0.5,
            cy_sy * 0.25,
            2.2,
            inner_glow,
            0.20 + flare * 0.24,
        );

        let ring_r = 9.5_f32;
        let samples = 72usize;
        let ring_rgb = if self.is_light {
            if flare > 0.45 {
                (18, 136, 86)
            } else {
                (118, 152, 134)
            }
        } else if flare > 0.45 {
            (116, 244, 186)
        } else {
            (48, 142, 108)
        };
        for i in 0..samples {
            let theta = (i as f32 / samples as f32) * std::f32::consts::TAU + phase * 0.35;
            if ((i * 8) / samples).is_multiple_of(2) {
                let sx = cx_sx + ring_r * theta.cos();
                let sy = cy_sy + (ring_r / BRAILLE_ASPECT_Y) * theta.sin();
                self.plot_subpixel(sx.round() as i32, sy.round() as i32, ring_rgb, 0.85, 1);
            }
        }
    }

    pub fn draw_micro_dotted_track(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        t_start: f32,
        is_active_runway: bool,
    ) {
        let t_start = t_start.clamp(0.0, 1.0);
        if t_start >= 0.992 {
            return;
        }
        let arc_est = estimate_bezier_len(p0, p1, p2, p3);
        let steps = ((arc_est * 2.2) as usize).clamp(64, 320);
        let i_start = ((t_start * steps as f32).floor() as usize).min(steps);

        let rgb = if self.is_light {
            if is_active_runway {
                (166, 122, 56) // Warm bronze drafting dots ahead of active ink beam
            } else {
                (148, 158, 174) // Blueprint slate micro-dots
            }
        } else if is_active_runway {
            (138, 102, 46)
        } else {
            (50, 90, 114)
        };

        let mut prev = eval_cubic_bezier(p0, p1, p2, p3, (i_start as f32) / (steps as f32));
        let mut arc_s = 0.0_f32;
        let mut next_dot_s = 0.0_f32;

        for i in i_start..=steps {
            let t = (i as f32) / (steps as f32);
            let cur = eval_cubic_bezier(p0, p1, p2, p3, t);
            let dx = cur.0 - prev.0;
            let dy = (cur.1 - prev.1) * BRAILLE_ASPECT_Y;
            arc_s += (dx * dx + dy * dy).sqrt();
            prev = cur;

            if arc_s >= next_dot_s {
                self.plot_subpixel(cur.0.round() as i32, cur.1.round() as i32, rgb, 0.80, 1);
                next_dot_s = arc_s + 3.3;
            }
        }
    }

    pub fn draw_hairline_locked_wire(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        phase: f32,
    ) {
        let arc_est = estimate_bezier_len(p0, p1, p2, p3);
        let steps = ((arc_est * 2.4) as usize).clamp(72, 360);
        let mut prev = p0;
        let mut arc_s = 0.0_f32;

        for i in 0..=steps {
            let t = (i as f32) / (steps as f32);
            let cur = eval_cubic_bezier(p0, p1, p2, p3, t);
            let dx = cur.0 - prev.0;
            let dy = (cur.1 - prev.1) * BRAILLE_ASPECT_Y;
            arc_s += (dx * dx + dy * dy).sqrt();
            prev = cur;

            let carrier = (arc_s * 0.24 - phase * 1.8).sin() > 0.90;
            let rgb = if self.is_light {
                if carrier { (8, 92, 54) } else { (24, 148, 94) }
            } else if carrier {
                (126, 246, 186)
            } else {
                (44, 182, 126)
            };
            self.plot_subpixel(cur.0.round() as i32, cur.1.round() as i32, rgb, 0.90, 2);
        }
    }

    pub fn draw_hairline_energized_wire(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        phase: f32,
        pal: VectorBeamPalette,
    ) {
        self.rasterize_hairline_beam(p0, p1, p2, p3, 1.0, false, false, phase, pal);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_hairline_progressive_wire(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        reach: f32,
        is_sprinting: bool,
        phase: f32,
        pal: VectorBeamPalette,
    ) -> (f32, f32) {
        let reach = reach.clamp(0.0, 1.0);

        if reach < 0.988 {
            self.draw_micro_dotted_track(p0, p1, p2, p3, (reach + 0.025).min(1.0), true);
        }

        self.rasterize_hairline_beam(p0, p1, p2, p3, reach, is_sprinting, true, phase, pal);

        let (tip_x, tip_y) = eval_cubic_bezier(p0, p1, p2, p3, reach);
        self.plot_subpixel(
            tip_x.round() as i32,
            tip_y.round() as i32,
            pal.needle_tip,
            2.4,
            4,
        );
        let back_t = (reach - 0.018).max(0.0);
        let (bx, by) = eval_cubic_bezier(p0, p1, p2, p3, back_t);
        self.plot_subpixel(bx.round() as i32, by.round() as i32, pal.crest, 1.9, 4);

        self.add_glass_glow(
            tip_x * 0.5,
            tip_y * 0.25,
            if is_sprinting { 1.75 } else { 1.25 },
            pal.glass_glow,
            if is_sprinting { 0.34 } else { 0.22 },
        );

        (tip_x, tip_y)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn rasterize_hairline_beam(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        reach: f32,
        is_sprinting: bool,
        has_frontier_neck: bool,
        phase: f32,
        pal: VectorBeamPalette,
    ) {
        let arc_est = estimate_bezier_len(p0, p1, p2, p3);
        let steps = ((arc_est * 2.5) as usize).clamp(80, 380);
        let i_end = ((reach * steps as f32).round() as usize).min(steps);
        let wave_speed = if is_sprinting { 10.5 } else { 4.2 };

        let mut prev = p0;
        let mut arc_s = 0.0_f32;

        for i in 0..=i_end {
            let t = (i as f32) / (steps as f32);
            let cur = eval_cubic_bezier(p0, p1, p2, p3, t);
            let dx = cur.0 - prev.0;
            let dy = (cur.1 - prev.1) * BRAILLE_ASPECT_Y;
            arc_s += (dx * dx + dy * dy).sqrt();
            prev = cur;

            if i.is_multiple_of(10) {
                self.add_glass_glow(cur.0 * 0.5, cur.1 * 0.25, 1.05, pal.glass_glow, 0.10);
            }

            let wave = (arc_s * 0.28 - phase * wave_speed).sin() * 0.5 + 0.5;
            let neck = if has_frontier_neck && reach > 0.01 {
                ((t - (reach - 0.14)) / 0.14).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let step = ((wave * 2.5 + neck * 1.9).floor() as usize).min(4);
            let rgb = match step {
                0 => pal.band0,
                1 => pal.band1,
                2 => pal.band2,
                3 => pal.crest,
                _ => pal.needle_tip,
            };

            self.plot_subpixel(cur.0.round() as i32, cur.1.round() as i32, rgb, 1.35, 3);
        }
    }

    pub fn flush_to_buffer(&self, area: Rect, buf: &mut Buffer) {
        for r in 0..self.rows {
            for c in 0..self.cols {
                let sc = &self.cells[r * self.cols + c];
                let bg = Color::Rgb(
                    sc.bg_r.round().clamp(0.0, 255.0) as u8,
                    sc.bg_g.round().clamp(0.0, 255.0) as u8,
                    sc.bg_b.round().clamp(0.0, 255.0) as u8,
                );

                let cell = &mut buf[(area.x + c as u16, area.y + r as u16)];
                cell.set_bg(bg);

                if sc.bits != 0 && sc.fg_weight > 0.001 {
                    let inv = 1.0 / sc.fg_weight;
                    let fr = (sc.fg_r * inv).round().clamp(0.0, 255.0) as u8;
                    let fg = (sc.fg_g * inv).round().clamp(0.0, 255.0) as u8;
                    let fb = (sc.fg_b * inv).round().clamp(0.0, 255.0) as u8;

                    let ch = char::from_u32(0x2800 + u32::from(sc.bits)).unwrap_or(' ');
                    let mut sym_buf = [0u8; 4];
                    cell.set_symbol(ch.encode_utf8(&mut sym_buf));
                    cell.set_fg(Color::Rgb(fr, fg, fb));
                } else {
                    cell.set_symbol(" ");
                }
            }
        }
    }
}

/// One arc-length sample handed to a [`VectorCrtCanvas::stroke_bezier`] style closure.
#[derive(Debug, Clone, Copy)]
pub struct StrokeSample {
    /// Bézier parameter `0.0 ..= 1.0`.
    pub t: f32,
    /// Accumulated isotropic arc length (subpixels) from `p0`.
    pub arc: f32,
    /// Estimated total curve length (subpixels).
    pub total: f32,
    pub idx: usize,
    pub x: f32,
    pub y: f32,
}

/// Ink returned by a [`VectorCrtCanvas::stroke_bezier`] style closure.
#[derive(Debug, Clone, Copy)]
pub struct StrokeInk {
    pub rgb: (u8, u8, u8),
    pub weight: f32,
    pub prio: u8,
    /// Subpixel jitter offset applied to the plotted point.
    pub dx: f32,
    pub dy: f32,
}

impl StrokeInk {
    #[inline]
    pub fn new(rgb: (u8, u8, u8), weight: f32, prio: u8) -> Self {
        Self {
            rgb,
            weight,
            prio,
            dx: 0.0,
            dy: 0.0,
        }
    }

    #[inline]
    pub fn offset(mut self, dx: f32, dy: f32) -> Self {
        self.dx = dx;
        self.dy = dy;
        self
    }
}

/// Cheap deterministic 2D integer hash (stars, ash motes, jitter).
#[inline]
pub fn hash2(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x8DA6_B343) ^ y.wrapping_mul(0xD816_3841) ^ 0x9E37_79B9;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// Linear RGB interpolation helper.
#[inline]
pub fn mix_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    (l(a.0, b.0), l(a.1, b.1), l(a.2, b.2))
}

#[inline]
pub fn extract_rgb(c: Color, fallback: (u8, u8, u8)) -> (u8, u8, u8) {
    match c {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => fallback,
    }
}

#[inline]
pub fn eval_cubic_bezier(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    t: f32,
) -> (f32, f32) {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;
    let x = uuu * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + ttt * p3.0;
    let y = uuu * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + ttt * p3.1;
    (x, y)
}

#[inline]
pub fn estimate_bezier_len(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32)) -> f32 {
    let chord = ((p3.0 - p0.0).powi(2) + ((p3.1 - p0.1) * BRAILLE_ASPECT_Y).powi(2)).sqrt();
    let poly = ((p1.0 - p0.0).powi(2) + ((p1.1 - p0.1) * BRAILLE_ASPECT_Y).powi(2)).sqrt()
        + ((p2.0 - p1.0).powi(2) + ((p2.1 - p1.1) * BRAILLE_ASPECT_Y).powi(2)).sqrt()
        + ((p3.0 - p2.0).powi(2) + ((p3.1 - p2.1) * BRAILLE_ASPECT_Y).powi(2)).sqrt();
    (chord + poly) * 0.5
}

pub fn stem_only(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

pub fn put_str_styled(buf: &mut Buffer, x: u16, y: u16, bounds: Rect, text: &str, style: Style) {
    if y < bounds.y || y >= bounds.y + bounds.height {
        return;
    }
    let mut cx = x;
    let max_x = bounds.x + bounds.width;
    for ch in text.chars() {
        let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(1) as u16;
        if w == 0 {
            continue;
        }
        if cx >= bounds.x && cx + w <= max_x {
            let cell = &mut buf[(cx, y)];
            let mut s = [0u8; 4];
            cell.set_symbol(ch.encode_utf8(&mut s));
            cell.set_style(style);
            // A wide label covers the old canvas glyph in both cells.
            for hidden in cx + 1..cx + w {
                buf[(hidden, y)].reset();
            }
        }
        cx = cx.saturating_add(w);
    }
}
