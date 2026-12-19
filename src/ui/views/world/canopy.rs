//! One unit is a Braille dot. All geometry is tied to the terminal or to
//! a branch index. Only light, wind and the simulated transfers move.
mod paths;
mod sky;

use std::f32::consts::{PI, TAU};

use super::*;
use crate::content::atlas::Motif;
use crate::{
    collab::atlas::WorkerState,
    ui::loom::{
        StrokeInk, VectorCrtCanvas, eval_cubic_bezier, hash2, mix_rgb, vector_canvas::extract_rgb,
    },
};

type Ink = (u8, u8, u8);
type Point = (f32, f32);
type Curve = [Point; 4];

fn at([a, b, c, d]: Curve, t: f32) -> Point {
    eval_cubic_bezier(a, b, c, d, t)
}

fn noise(seed: usize, index: usize) -> f32 {
    (hash2(seed as u32, index as u32) & 0xffff) as f32 / 65535.
}

fn orbit(center: Point, angle: f32, radius: f32) -> Point {
    (
        center.0 + radius * angle.cos(),
        center.1 + radius * angle.sin(),
    )
}

struct Brush<'a> {
    canvas: VectorCrtCanvas,
    ink: &'a Inks,
    amber: Ink,
    warning: Ink,
    w: f32,
    h: f32,
    clock: f32,
}

impl Tree<'_> {
    pub(super) fn paint(&self, frame: &mut Frame, area: Rect, theme: &ThemePalette, tips: &[Tip]) {
        let clock = self.atlas.elapsed_ms as f32 * 0.001;
        let w = 2. * area.width as f32 - 1.;
        let h = 4. * area.height as f32 - 1.;
        let mut b = Brush {
            canvas: VectorCrtCanvas::new_void(
                area.width as usize,
                area.height as usize,
                theme,
                clock,
            )
            .on_paper(self.inks.paper),
            ink: &self.inks,
            amber: if theme.is_light {
                (157, 86, 12)
            } else {
                (255, 188, 84)
            },
            warning: extract_rgb(theme.err, (255, 100, 84)),
            w,
            h,
            clock,
        };
        let points: Vec<_> = tips
            .iter()
            .map(|tip| {
                (
                    2. * (tip.x - area.x) as f32 + 0.5,
                    4. * (tip.y - area.y) as f32 + 1.5,
                )
            })
            .collect();
        let release = self.atlas.completed_at.map(|start| {
            (self.atlas.elapsed_ms - start) as f32 / crate::sim::atlas::OUTCOME_MS as f32
        });
        b.sky(release, self.atlas.scene.motif);
        for (order, root) in self.roots().enumerate() {
            let x = self.root_x(area, order);
            b.root((x - area.x) as f32 * 2. + 0.5, root);
        }
        b.trunk();
        for (i, &tip) in points.iter().enumerate() {
            b.bough(
                i,
                tip,
                self.atlas.projects[i].progress,
                i == self.atlas.active,
            );
        }
        b.crossings(self, &points);
        for (i, &tip) in points.iter().enumerate() {
            b.orb(tip, i, self, release);
        }
        b.canvas.flush_to_buffer(area, frame.buffer_mut());
    }
}

impl Brush<'_> {
    fn dot(&mut self, p: Point, rgb: Ink, prio: u8) {
        self.canvas
            .plot_subpixel(p.0.round() as i32, p.1.round() as i32, rgb, 1., prio);
    }

    fn glow(&mut self, p: Point, radius: f32, ink: Ink, power: f32) {
        self.canvas
            .add_glass_glow(p.0 / 2., p.1 / 4., radius * 0.5, ink, power);
    }

    fn shade(&self, ink: Ink, t: f32) -> Ink {
        mix_rgb(self.ink.paper, ink, t.clamp(0., 1.))
    }

    fn star(&mut self, p: Point, size: f32, color: Ink, z: u8) {
        for i in 0..4 {
            let angle = i as f32 * PI * 0.5;
            let extent = if i % 2 == 0 { size } else { size * 1.33 };
            for k in 0..=extent as usize {
                let t = k as f32 / extent;
                self.dot(
                    orbit(p, angle, k as f32),
                    mix_rgb(self.ink.light, color, t),
                    z,
                );
            }
        }
        self.glow(p, 3.5 * size, color, 0.14);
    }

    fn sky(&mut self, release: Option<f32>, motif: Motif) {
        let center = (self.w * 0.5, self.h * 0.36);
        let radius = (self.h * 0.325).min(self.w * 0.20);
        self.glow(center, radius * 1.7, self.ink.gold, 0.046);
        for i in 0..3 {
            let r = radius * [0.58, 0.96, 1.][i];
            let n = (r * TAU).ceil() as usize;
            for j in 0..n {
                let a = TAU * j as f32 / n as f32;
                let angle = self.clock * 0.12 + a * 4.;
                if i == 1 && j % 3 != 0 || i == 0 && j % 5 > 1 {
                    continue;
                }
                let light = 0.16 + 0.08 * angle.sin() + 0.06 * (a * 12.).cos();
                self.dot(orbit(center, a, r), self.shade(self.amber, light), 2);
            }
        }
        for j in 0..12 {
            let a = TAU * j as f32 / 12. + self.clock * 0.023;
            let p = orbit(center, a, radius);
            self.dot(p, self.shade(self.amber, 0.63), 3);
            if j % 3 == 0 {
                self.glow(p, 6., self.amber, 0.1);
            }
        }
        self.crown(radius, center, motif);
        if let Some(t) = release {
            for i in 0..120 {
                let a = noise(i, 1) * TAU;
                let r = radius * 2.7 * (t * 1.5 - noise(i, 2) * 0.55).max(0.).sqrt();
                let p = orbit(center, a, r);
                let color = self.ink.tracks[i % PROJECT_COUNT];
                self.dot(p, self.shade(color, 1. - 0.8 * t), 6);
            }
        }
    }

    fn root(&mut self, x: f32, slot: usize) {
        let ink = self.ink.tracks[slot];
        let soil = self.h - 4.;
        let end = (self.w * 0.5, self.h * 0.74);
        let bend = x - end.0;
        self.glow((x, soil), 15., ink, 0.19);
        for i in 0..13 {
            let u = (i as f32 - 6.) / 6.;
            let strand = (1. - u.abs()).powi(2);
            let reach = self.w * (0.014 + 0.08 * noise(i, slot + 15));
            let curve = [
                (x + reach * u, soil + 3. * u.abs()),
                (x - bend * 0.18 + reach * u, self.h * (0.86 + 0.13 * u)),
                (end.0 + bend * 0.21, self.h * (0.91 - 0.055 * u)),
                (end.0 + self.w * u * 0.022, end.1),
            ];
            let [a, b, c, d] = curve;
            let base = self.ink.paper;
            let clock = self.clock;
            let gold = self.amber;
            self.canvas.stroke_bezier(a, b, c, d, 0., 1., |s| {
                let ripple = 1.5 * (s.t * 17. + u * 5.).sin();
                let bloom = 0.22 * (s.t * 10. - clock * 1.5 + u).cos().max(0.);
                let tint = mix_rgb(ink, gold, s.t * s.t);
                let rgb = mix_rgb(base, tint, (0.25 + strand * 0.62 + bloom).min(1.));
                Some(StrokeInk::new(rgb, 1., if i == 6 { 5 } else { 3 }).offset(0., ripple * u))
            });
            if i != 6 {
                for j in 0..12 {
                    let t = noise(i * 57 + j, slot);
                    let p = at(curve, t);
                    let y = p.1 + (noise(j, i * 24 + slot) - 0.5) * 0.1 * self.h;
                    self.dot((p.0, y), self.shade(ink, 0.46), 2);
                }
            }
        }
    }

    fn trunk(&mut self) {
        // Groups of strands turn in front of each other. Keeping narrow
        // dark gaps between the lit bundles preserves the spiral at 80 cols.
        let w = self.w;
        let h = self.h;
        let width = (w * 0.053).min(h * 0.102);
        let steps = h.ceil() as usize;
        for j in 0..21 {
            let group = j / 7;
            let offset = (j % 7) as f32 - 3.;
            let hue = [
                self.amber,
                self.ink.gold,
                mix_rgb(self.amber, self.ink.light, 0.58),
            ][group];
            let seed = noise(j, 15);
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let angle =
                    group as f32 * TAU / 3. + 7.5 * t + offset * 0.09 + 0.44 * (t * 7.1).sin();
                let breadth = 0.42 + 3.4 * (t - 0.46).abs().powf(1.9);
                let center = (t * 7.6 - 0.8).sin() * 0.48;
                let drift = offset * 0.066 + 0.06 * (t * 20. + seed * TAU).sin();
                let arc = (angle.sin() * breadth + center + drift) * width;
                let p = (w * 0.5 + arc, h * (0.86 - 0.50 * t));
                let front = angle.cos() > 0.15;
                let flash = (t * 12. - self.clock * 2.1 + group as f32)
                    .sin()
                    .max(0.)
                    .powi(6);
                let strength = if front {
                    0.95 - 0.15 * offset.abs() + 0.14 * flash
                } else {
                    0.23 + seed * 0.13
                };
                let color = mix_rgb(hue, self.ink.light, flash * 0.78);
                self.dot(p, self.shade(color, strength), if front { 6 } else { 3 });
            }
        }
        for i in 0..6 {
            self.glow(
                (0.5 * w, (0.42 + 0.079 * i as f32) * h),
                width * 1.65,
                self.amber,
                0.075,
            );
        }
        let knot = (0.50 * w, 0.45 * h);
        self.star(knot, (h * 0.03).clamp(1.5, 5.), self.ink.gold, 7);
    }

    fn crown(&mut self, radius: f32, center: Point, motif: Motif) {
        let w = self.w;
        let h = self.h;
        let amber = self.amber;
        // Keep the emblem above the file paths so its meaning stays distinct.
        let sun = (0.5 * w, center.1 - radius * 0.45);
        let r = 0.34 * radius;
        let n = (r * 9.) as usize;
        self.glow(sun, r * 2.8, self.ink.gold, 0.11);
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let corona = if motif == Motif::Studio { 0.88 } else { 0.26 };
            let size = r * (1. + noise(i, 79).powi(4) * corona);
            for k in r.ceil() as usize..=size.ceil() as usize {
                let light = 1. - (k as f32 - r) / (r * 0.48);
                self.dot(orbit(sun, a, k as f32), self.shade(amber, light), 3);
            }
            self.dot(orbit(sun, a, r), mix_rgb(amber, self.ink.light, 0.45), 4);
        }
        self.emblem(motif, sun, r);
        let glint = orbit(sun, self.clock * 0.22 - 1.2, r);
        self.star(glint, (r * 0.24).clamp(1.5, 4.), amber, 5);
        for dir in [-1., 1.] {
            for j in 0..7 {
                let frac = j as f32 / 6.;
                let start = (w * (0.5 + dir * 0.028 * frac), h * (0.445 - 0.055 * frac));
                let end = (
                    w * (0.50 + dir * (0.024 + 0.124 * frac)),
                    h * (0.025 + 0.09 * frac * frac),
                );
                let curve = [
                    start,
                    (start.0 + dir * w * 0.012, h * (0.28 - frac * 0.05)),
                    (end.0 - dir * w * (0.035 + 0.06 * frac), h * 0.29),
                    end,
                ];
                self.sprig(
                    curve,
                    90 + j + 10 * usize::from(dir > 0.),
                    amber,
                    0.38 + 0.19 * frac,
                    dir,
                );
            }
        }
        let apex = (0.50 * w, h * 0.042);
        self.star(apex, (h * 0.015).clamp(1.1, 3.), self.ink.gold, 5);
    }

    fn bough(&mut self, slot: usize, tip: Point, progress: f32, active: bool) {
        let ink = self.ink.tracks[slot];
        let rank = slot % 3;
        let h = self.h;
        let w = self.w;
        let dir = if tip.0 < self.w / 2. { -1. } else { 1. };
        let origin = (w * 0.5, h * [0.68, 0.59, 0.5][rank]);
        let dx = tip.0 - origin.0;
        let spine = [
            origin,
            (origin.0 + dx * 0.18, h * [0.5, 0.36, 0.25][rank]),
            (origin.0 + dx * 0.72, h * [0.69, 0.55, 0.39][rank]),
            tip,
        ];
        // Secondary forks emerge at stable positions along the same limb.
        for j in 0..12 {
            let t = 0.24 + 0.068 * j as f32 + 0.018 * noise(slot, j);
            let start = at(spine, t);
            let length = 0.049 + 0.069 * noise(slot + 31, j);
            let up = if j % 4 == 1 { 0.55 } else { -1. };
            let rise = h * up * (0.08 + 0.08 * noise(slot, j + 55));
            let x = start.0 + dir * w * length;
            let end = (x, start.1 + rise);
            let branch = [
                start,
                (start.0 + dir * 0.02 * w, start.1 + rise * 0.1),
                (x - dir * 0.034 * w, end.1 - rise * 0.16),
                end,
            ];
            let lit = if t <= progress { 0.68 } else { 0.35 };
            self.sprig(branch, slot * 12 + j, ink, lit, dir);
        }

        for j in 0..9 {
            let u = (j as f32 - 4.) * 0.25;
            let bend = noise(slot + 155, j) - 0.5;
            let [a, b, c, d] = spine;
            let shift = (h * 0.055).min(10.) * u;
            let clock = self.clock;
            let base = self.ink.paper;
            let amber = self.amber;
            let highlight = self.ink.light;
            self.canvas.stroke_bezier(
                a,
                (b.0 + 1.8 * shift, b.1 + shift),
                (c.0 + bend * 0.05 * w, c.1 - shift * 1.4),
                d,
                0.,
                1.,
                |s| {
                    let taper = (PI * s.t).sin();
                    let row = (s.t * 13. + bend * 6.).sin() * shift * 0.36 * taper;
                    let glint = (s.t * 16. - clock * 1.9 + u * 0.7).cos().max(0.).powi(8);
                    let front = ((s.t - progress).abs() * 18.).min(1.);
                    let lit = if s.t < progress { 0.32 } else { 0.03 };
                    let f = 0.25
                        + 0.23 * (1. - u.abs())
                        + (if active { 0.14 } else { 0. })
                        + lit
                        + glint * 0.10;
                    let rgb = mix_rgb(amber, ink, (s.t * 2.5).min(1.));
                    let rgb = mix_rgb(base, rgb, f.min(1.));
                    let rgb = mix_rgb(rgb, highlight, (1. - front) * 0.75);
                    Some(StrokeInk::new(rgb, 1., if j == 4 { 6 } else { 4 }).offset(0., row))
                },
            );
        }
        let front = at(spine, progress);
        if (0.02..0.98).contains(&progress) {
            self.glow(front, 10., ink, 0.24);
            self.star(front, if active { 2. } else { 1. }, ink, 7);
        }
    }

    fn sprig(&mut self, curve: Curve, seed: usize, ink: Ink, light: f32, dir: f32) {
        let [a, b, c, d] = curve;
        let rgb = self.shade(ink, light);
        self.canvas
            .stroke_bezier(a, b, c, d, 0., 1., |_| Some(StrokeInk::new(rgb, 1., 3)));
        for j in 0..5 {
            let k = seed * 5 + j;
            let p = at(curve, 0.4 + j as f32 * 0.115);
            let dx = dir * (noise(k, 12) - 0.23) * self.w * 0.046;
            let dy = (-0.01 - noise(k, 34) * 0.058) * self.h;
            let q = (p.0 + dx, p.1 + dy);
            let bend = (p.0 + dx * 0.27, q.1);
            let rgb = self.shade(ink, light * 0.58);
            self.canvas.stroke_bezier(p, p, bend, q, 0., 1., |s| {
                (s.idx % 3 == 0).then_some(StrokeInk::new(rgb, 1., 2))
            });
            // A scatter of leaves at each twig, gently scintillating.
            for m in 0..6 {
                let wind = (self.clock * 0.8 + k as f32 * 0.37 + m as f32).sin();
                let leaf = (
                    q.0 + (noise(k, m) - 0.5) * 0.045 * self.w,
                    q.1 + (noise(k, m + 7) - 0.5) * self.h * 0.065,
                );
                let lum = (0.43 + noise(k + 9, m) * 0.74 + 0.24 * wind) * light;
                self.dot(leaf, self.shade(ink, lum), 2);
            }
        }
    }

    fn orb(&mut self, center: Point, i: usize, tree: &Tree<'_>, release: Option<f32>) {
        let project = &tree.atlas.projects[i];
        let active = tree.atlas.active == i;
        let ink = self.ink.tracks[i];
        let radius = (self.h * 0.054).clamp(3.4, 10.5);
        let phase = self.clock * 2.3 + i as f32;
        let flash = 0.5 + 0.5 * phase.sin();
        let warn_active = project.repair.is_some() || project.alert.is_some();
        self.glow(
            center,
            3.5 * radius,
            ink,
            if active { 0.165 } else { 0.085 },
        );
        if warn_active {
            self.glow(center, 3.0 * radius, self.warning, 0.12 + 0.06 * flash);
        }
        let pulse = project
            .pulse
            .max(project.merge)
            .max(if active { flash * 0.48 } else { 0. });
        let n = (radius * 10.) as usize;
        for j in 0..n {
            let t = j as f32 / n as f32;
            let a = t * TAU - PI * 0.5;
            let p = orbit(center, a, radius * 0.8);
            let lit = if t < project.progress { 0.92 } else { 0.24 };
            self.dot(p, self.shade(ink, lit), 10);
            if warn_active {
                self.dot(
                    orbit(center, a, radius * (1.38 + 0.14 * flash)),
                    self.shade(self.warning, 0.72),
                    11,
                );
            }
            if active && j % 5 < 3 {
                self.dot(
                    orbit(center, a + phase * 0.13, radius * 1.54),
                    self.shade(ink, 0.62),
                    11,
                );
            }
            if let Some(t) = release {
                let p = orbit(center, a, radius * (1.5 + 4. * t.sqrt()));
                self.dot(p, self.shade(self.amber, 1. - t), 7);
            }
        }
        for j in 0..project.total {
            let angle = j as f32 / project.total as f32 * TAU - PI * 0.5;
            let p = orbit(center, angle, radius * 1.18);
            let color = match project.workers[j] {
                WorkerState::Done => ink,
                WorkerState::Running => mix_rgb(ink, self.ink.light, 0.66 + 0.3 * flash),
                WorkerState::Attention => self.warning,
                WorkerState::Queued => self.shade(ink, 0.26),
            };
            self.dot(p, color, 12);
        }
        let color = if project.repair.is_some() {
            self.warning
        } else {
            ink
        };
        // The equatorial band is separate from the circular progress arc.
        if self.h > 92. {
            let tilt = if i < 3 { -0.47 } else { 0.47 };
            for k in 0..120 {
                let t = TAU * k as f32 / 120.;
                let dx = t.cos() * radius * 1.57;
                let dy = t.sin() * radius * 0.27;
                let p = (center.0 + dx - tilt * dy, center.1 + tilt * dx + dy);
                self.dot(
                    p,
                    self.shade(ink, if dy > 0. { 0.83 } else { 0.34 }),
                    if dy > 0. { 11 } else { 6 },
                );
            }
        }
        self.star(center, radius * (0.25 + 0.13 * pulse), color, 13);
    }
}
