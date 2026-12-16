//! The open volume is drawn in terminal cells. Six cubic paths are shared by
//! the page contours, the progress fronts and the cross-page couriers.

mod emblems;

use std::f32::consts::{PI, TAU};

use ratatui::{Frame, layout::Rect, style::Color};

use crate::{
    collab::atlas::AtlasSnapshot,
    content::atlas::{Motif, Recovery},
    sim::atlas::{DeliveryState, PROJECT_COUNT, TRANSIT_MS},
    theme::ThemePalette,
    ui::loom::{
        StrokeInk, VectorCrtCanvas, eval_cubic_bezier, hash2, mix_rgb, vector_canvas::extract_rgb,
    },
};

type Ink = (u8, u8, u8);
type Point = (f32, f32);
type Page = [Point; 4];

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

pub(super) fn anchor(height: u16, slot: usize) -> u16 {
    (height as f32 * [0.205, 0.46, 0.715][slot % 3]).floor() as u16
}

fn at([a, b, c, d]: Page, t: f32) -> Point {
    eval_cubic_bezier(a, b, c, d, t)
}

fn path(canvas: &mut VectorCrtCanvas, page: Page, ink: Ink, priority: u8) {
    let [a, b, c, d] = page;
    canvas.stroke_bezier(a, b, c, d, 0., 1., |_| {
        Some(StrokeInk::new(ink, 1., priority))
    });
}

fn pixel(canvas: &mut VectorCrtCanvas, (x, y): Point, ink: Ink, priority: u8) {
    canvas.plot_subpixel(x.round() as i32, y.round() as i32, ink, 1., priority);
}

fn line(canvas: &mut VectorCrtCanvas, a: Point, b: Point, ink: Ink, priority: u8) {
    let count = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) * 1.2)
        .ceil()
        .max(1.) as u32;
    for j in 0..=count {
        let t = j as f32 / count as f32;
        pixel(
            canvas,
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t),
            ink,
            priority,
        );
    }
}

fn spark(canvas: &mut VectorCrtCanvas, (x, y): Point, radius: i32, ink: Ink, glow: Ink) {
    canvas.add_glass_glow(x * 0.5, y * 0.25, 2.0 + radius as f32, glow, 0.095);
    for i in -radius..=radius {
        let d = i as f32;
        let col = mix_rgb(ink, glow, (d.abs() / radius as f32).powi(2));
        pixel(canvas, (x + d, y), col, 9);
        pixel(canvas, (x, y + d), col, 9);
    }
}

struct Geometry {
    center: f32,
    height: f32,
    span: f32,
    paths: [Page; PROJECT_COUNT],
}

impl Geometry {
    fn new(canvas: &VectorCrtCanvas) -> Self {
        let center = (canvas.sub_w as f32 - 1.) * 0.5;
        let height = canvas.sub_h as f32 - 1.;
        let span = center * 0.93;
        let paths = std::array::from_fn(|i| {
            let index = (i % 3) as f32;
            let side = if i < 3 { -1. } else { 1. };
            let top = 4. * anchor(canvas.rows as u16, i) as f32 + 1.5;
            let bind = height * (0.515 + 0.157 * index);
            [
                (center + side * span, top),
                (
                    center + side * span * 0.76,
                    top - height * (0.12 - 0.009 * index),
                ),
                (
                    center + side * span * 0.30,
                    bind - height * (0.37 - 0.038 * index),
                ),
                (center, bind),
            ]
        });
        Self {
            center,
            height,
            span,
            paths,
        }
    }

    /// Gold leaf, a stack of receding pages, and a stitched central fold.
    fn binding(&self, canvas: &mut VectorCrtCanvas, inks: &Inks, time: f32, motif: Motif) {
        let (cx, h) = (self.center, self.height);
        let gold = |a| mix_rgb(inks.paper, inks.gold, a);
        for side in [-1., 1.] {
            let x = |u: f32| cx + side * self.span * u;
            let top = self.paths[0][0].1;
            let bottom = self.paths[2][0].1;
            let page_count = if h > 70. { 5 } else { 3 };
            for i in 0..=page_count {
                let d = i as f32 / page_count as f32;
                let outer = i == page_count;
                let edge = [
                    (x(1. + 0.045 * d), bottom + h * (0.048 + d * 0.096)),
                    (x(0.74), bottom - h * (0.11 - d * 0.17)),
                    (x(0.34), h * (0.60 + d * 0.1)),
                    (x(0.), h * (0.87 + d * 0.095)),
                ];
                path(
                    canvas,
                    edge,
                    gold(if outer { 0.93 } else { 0.22 + 0.20 * d }),
                    if outer { 3 } else { 1 },
                );
                if outer {
                    line(canvas, edge[0], (x(1.045), top), gold(0.53), 2);
                }
            }
            // The outer silhouette of the open book.
            path(
                canvas,
                [
                    (x(1.), top - 2.),
                    (x(0.72), top - h * 0.23),
                    (x(0.29), h * 0.047),
                    (cx, h * 0.461),
                ],
                gold(0.91),
                4,
            );
            line(canvas, (x(1.), top), (x(1.), bottom + 3.), gold(0.53), 2);
            for page in &self.paths[..3] {
                let y = page[0].1;
                line(canvas, (x(1.), y), (x(1.07), y), gold(0.86), 4);
            }
            let saddle = [
                (cx, h * 0.47),
                (cx + side * 1., h * 0.57),
                (cx + side * 2., h * 0.92),
                (cx, h * 0.96),
            ];
            path(canvas, saddle, gold(0.85), 5);
            // The glow tapers near the spine. A few filaments lift free of
            // each page, like light caught along the edge of a leaf.
            for k in 0..5 {
                let f = k as f32 / 5.;
                let wind = (time * 0.62 + k as f32).sin() * 0.024;
                let ribbon = [
                    (cx, h * 0.5),
                    (x(0.22 - f * 0.23), h * (0.24 + wind)),
                    (x(0.38 + f * 0.12), h * (0.05 + wind)),
                    (x(0.68 + f * 0.24), h * (0.19 - f * 0.14)),
                ];
                let [a, b, c, d] = ribbon;
                canvas.stroke_bezier(a, b, c, d, 0., 1., |s| {
                    let power = (1. - s.t).powi(2) * (0.60 - 0.25 * f);
                    (s.t < 0.65 || s.idx % 6 == 0).then(|| StrokeInk::new(gold(power), 1., 1))
                });
                let p = (time * 0.13 + f).fract();
                pixel(canvas, at(ribbon, p), gold(1. - p), 4);
            }
        }
        for i in 0..6 {
            let y = h * (0.53 + i as f32 * 0.076);
            canvas.add_glass_glow(cx * 0.5, y * 0.25, 5., inks.gold, 0.09);
        }
        let start = if motif == Motif::Compass { 0.24 } else { 0.415 };
        line(canvas, (cx, h * start), (cx, h * 0.96), gold(0.96), 5);
        spark(canvas, (cx, h * 0.96), 2, inks.light, inks.gold);
    }

    /// A rotating brass dial floats just above the fold. Screen pixels are
    /// already close to square on the terminal's 2 × 4 braille lattice.
    fn dial(&self, canvas: &mut VectorCrtCanvas, inks: &Inks, time: f32, flare: f32) {
        let r = (self.height * 0.166).min(self.span * 0.245);
        let (cx, cy) = (self.center, self.height * 0.226);
        let gold = |a| mix_rgb(inks.paper, inks.gold, a);
        let polar = |a: f32, radius: f32| (cx + a.cos() * radius * r, cy + a.sin() * radius * r);
        canvas.add_glass_glow(cx * 0.5, cy * 0.25, r * 1.4, inks.gold, 0.05 + flare * 0.04);
        canvas.add_glass_glow(cx * 0.5, cy * 0.25, r * 0.54, inks.gold, 0.16);
        // A graduated circular rim with one moving satellite. The dial
        // becomes a simpler compass rose when there are only a few rows.
        let steps = (r * 16.) as u32;
        for i in 0..steps {
            let a = TAU * i as f32 / steps as f32;
            pixel(canvas, polar(a, 0.93), gold(0.88), 4);
            if r > 9. && (a * 4. + time * 0.48).sin() > -0.6 {
                pixel(canvas, polar(a, 1.11), gold(0.55), 4);
            }
            if r > 9. {
                let (dx, dy) = (a.cos() * 1.59, a.sin() * 0.37);
                let orbit = (cx + r * (dx - dy * 0.36), cy + r * (dy + dx * 0.36));
                pixel(canvas, orbit, gold(if dy > 0. { 0.79 } else { 0.46 }), 4);
            }
        }
        if r > 9. {
            for i in 0..24 {
                let a = i as f32 * TAU / 24. + time * 0.085;
                line(
                    canvas,
                    polar(a, 1.13),
                    polar(a, if i % 3 == 0 { 1.31 } else { 1.17 }),
                    gold(0.74),
                    4,
                );
            }
            let a = time * 0.65;
            let (dx, dy) = (a.cos() * 1.59, a.sin() * 0.37);
            spark(
                canvas,
                (cx + r * (dx - dy * 0.36), cy + r * (dy + dx * 0.36)),
                1,
                inks.light,
                inks.gold,
            );
        }
        let angle = time * 0.12;
        for i in 0..4 {
            let tip = i as f32 * PI * 0.5 + angle;
            for sign in [-1., 1.] {
                line(
                    canvas,
                    polar(tip, 0.79),
                    polar(tip + sign * PI * 0.25, 0.20),
                    inks.gold,
                    6,
                );
            }
        }
        spark(
            canvas,
            (cx, cy),
            (r * 0.16).ceil() as i32,
            inks.light,
            inks.gold,
        );
    }

    // The spine is fixed. The free edge travels up and across, while the
    // middle of the leaf trails behind the corners and bows toward the eye.
    fn turn(&self, canvas: &mut VectorCrtCanvas, inks: &Inks, remaining: f32) {
        if remaining == 0. {
            return;
        }
        let (cx, h) = (self.center, self.height);
        let t = 1. - remaining.abs();
        let theta = PI * t * t * (3. - 2. * t);
        let lift = theta.sin();
        let side = remaining.signum() * self.span;
        let count = (h / 6.) as usize;
        let mut prev = None;
        for j in 0..=count {
            let v = j as f32 / count as f32;
            let y0 = (0.48 + v * 0.40) * h;
            let y1 = h * (0.20 + 0.59 * v - lift * (0.13 + v * 0.22));
            let x1 = cx + side * (theta + lift * (v - 0.5) * 0.30).cos();
            let page = [
                (cx, y0),
                (
                    cx + side * (theta - lift * 0.55).cos() * 0.31,
                    y0 - h * (0.29 + lift * 0.09),
                ),
                (
                    cx + side * (theta - lift * 0.23).cos() * 0.76,
                    y1 - h * 0.11,
                ),
                (x1, y1),
            ];
            let ink = if j == 0 || j == count {
                inks.light
            } else {
                mix_rgb(inks.paper, inks.gold, 0.34 + lift * 0.24)
            };
            path(canvas, page, ink, 7);
            if let Some(start) = prev {
                line(canvas, start, page[3], inks.light, 8);
            }
            prev = Some(page[3]);
            canvas.add_glass_glow(x1 * 0.5, y1 * 0.25, 5., inks.gold, 0.09);
        }
    }

    fn pages(
        &self,
        canvas: &mut VectorCrtCanvas,
        inks: &Inks,
        atlas: &AtlasSnapshot<'_>,
        time: f32,
        theme: &ThemePalette,
    ) {
        for (i, &page) in self.paths.iter().enumerate() {
            let project = &atlas.projects[i];
            let focus = atlas.active == i;
            let rgb = inks.tracks[i];
            let tip = project.alert.map_or(rgb, |alert| {
                extract_rgb(crate::ui::alert_color(alert, theme), rgb)
            });
            let reach = project.progress;
            let shade = |a| mix_rgb(inks.paper, rgb, a);
            let [a, b, c, d] = page;

            // A thread brightens as its worker advances. Pool adjacent
            // workers at low resolution so the paper never becomes a solid bar.
            let limit = ((self.height * 0.085) as usize).clamp(2, 12);
            let n = project.total.min(limit);
            for j in 0..n {
                let group =
                    &project.worker_progress[j * project.total / n..(j + 1) * project.total / n];
                let done = group.iter().sum::<f32>() / group.len() as f32;
                let f = (j as f32 + 0.5) / n as f32 * 2. - 1.;
                let seed = (hash2(i as u32, j as u32) % 6400) as f32 * 0.001;
                let phase = time * (0.33 + seed * 0.046) + seed;
                let offset = f * self.height * 0.110;
                let wind = self.height * 0.046;
                let strand = [
                    a,
                    (b.0, b.1 + offset + phase.sin() * wind),
                    (c.0, c.1 + offset * 1.17 + (phase + PI * 0.7).sin() * wind),
                    d,
                ];
                let [s0, s1, s2, s3] = strand;
                canvas.stroke_bezier(s0, s1, s2, s3, 0., 1., |s| {
                    let intensity = if s.t > done {
                        if (s.arc + seed * 2.) % 9. > 6. {
                            return None;
                        }
                        0.31
                    } else {
                        0.59 + 0.14 * (phase - s.t * 12.).cos()
                    };
                    let dy = (PI * s.t).sin() * (phase * 1.6 + s.t * 11.).sin() * 1.26;
                    Some(StrokeInk::new(shade(intensity), 1., 2).offset(0., dy))
                });
                if done > 0. && done < 1. {
                    let t = done * (time * 0.33 + seed).fract();
                    let mut p = at(strand, t);
                    p.1 += (PI * t).sin() * (phase * 1.6 + t * 11.).sin() * 1.26;
                    pixel(canvas, p, rgb, 5);
                }
            }
            let glow = if focus { 0.087 } else { 0.044 };
            for k in 0..16 {
                let t = k as f32 / 16.;
                let (x, y) = at(page, t);
                let level = glow * if t <= reach { 1. } else { 0.39 };
                canvas.add_glass_glow(x * 0.5, y * 0.25, (self.span * 0.086).min(14.), rgb, level);
            }
            // Dashed future, inked past, and a white-hot point at the live frontier.
            canvas.stroke_bezier(a, b, c, d, 0., 1., |s| {
                let future = s.t > reach;
                if future && (s.arc as i32 % 6) > 3 {
                    return None;
                }
                let crest = (time * 1.6 - s.t * 15.).cos().max(0.).powi(6);
                let ink = if future {
                    shade(0.51)
                } else {
                    mix_rgb(
                        shade(if focus { 1. } else { 0.86 }),
                        inks.light,
                        0.41 * crest,
                    )
                };
                Some(StrokeInk::new(ink, 1., if future { 3 } else { 6 }))
            });
            if self.span > 58. {
                for j in 1..=4 {
                    let t = j as f32 * 0.2;
                    let (x, y) = at(page, t);
                    let mark = if reach >= t {
                        mix_rgb(rgb, inks.light, 0.40)
                    } else {
                        shade(0.64)
                    };
                    for (dx, dy) in [(-1., 0.), (1., 0.), (0., 1.), (0., -1.)] {
                        pixel(canvas, (x + dx, y + dy), mark, 7);
                    }
                }
            }
            let (x, y) = at(page, reach);
            canvas.add_glass_glow(x * 0.5, y * 0.25, 6., tip, 0.082 + 0.04 * project.pulse);
            spark(
                canvas,
                (x, y),
                if focus && self.span > 60. { 3 } else { 2 },
                if project.alert.is_some() {
                    tip
                } else {
                    inks.light
                },
                tip,
            );
            spark(canvas, a, if focus { 3 } else { 1 }, rgb, rgb);
            // After a release lands, send a gold wave back to its project tab.
            if project.merge > 0. {
                let wave = project.merge * project.merge * (3. - 2. * project.merge);
                let tail = (wave + 0.23).min(1.);
                canvas.stroke_bezier(a, b, c, d, wave, tail, |s| {
                    let fade = ((s.t - wave) / 0.23).clamp(0., 1.);
                    Some(StrokeInk::new(mix_rgb(inks.gold, rgb, fade), 1., 8))
                });
                let tip = at(page, wave);
                canvas.add_glass_glow(tip.0 * 0.5, tip.1 * 0.25, 8., inks.gold, 0.17);
                spark(canvas, tip, 4, inks.light, inks.gold);
            }
        }
    }

    fn couriers(&self, canvas: &mut VectorCrtCanvas, atlas: &AtlasSnapshot<'_>, inks: &Inks) {
        for link in &atlas.links {
            let (t, returning) = match link.state {
                DeliveryState::InTransit(ms) => (ms as f32 / TRANSIT_MS as f32, false),
                DeliveryState::Repairing(job) if job.resend() && !job.verifying() => {
                    (job.elapsed_ms as f32 * 2. / job.duration_ms as f32, true)
                }
                _ => continue,
            };
            let courier = if returning { inks.tracks[1] } else { inks.gold };
            let from = self.paths[link.from];
            let to = self.paths[link.to];
            // Travel to the fold, follow the spine to the recipient's page,
            // then move out to its project label. Do not jump between arcs.
            let point = |t: f32| {
                let t = if returning { 1. - t } else { t };
                if t < 0.45 {
                    at(from, t / 0.45)
                } else if t < 0.55 {
                    (
                        self.center,
                        from[3].1 + (to[3].1 - from[3].1) * ((t - 0.45) * 10.),
                    )
                } else {
                    at(to, (1. - t) / 0.45)
                }
            };
            let n = (self.span * 0.42) as usize;
            for step in 1..=n {
                let d = step as f32 / n as f32;
                let p = point((t - d * 0.12).max(0.));
                pixel(canvas, p, mix_rgb(inks.light, courier, d), 8);
            }
            let p = point(t);
            canvas.add_glass_glow(p.0 * 0.5, p.1 * 0.25, 7., courier, 0.145);
            spark(
                canvas,
                p,
                if self.span > 60. { 5 } else { 3 },
                inks.light,
                courier,
            );
        }
    }
}

pub(super) fn render(
    frame: &mut Frame,
    area: Rect,
    atlas: &AtlasSnapshot<'_>,
    theme: &ThemePalette,
) {
    if area.width < 14 || area.height < 6 {
        return;
    }
    let motif = atlas.scene.motif;
    let inks = Inks::new(theme, motif);
    let time = (atlas.elapsed_ms % 4_096_000) as f32 * 0.001;
    let mut canvas =
        VectorCrtCanvas::new_void(area.width as usize, area.height as usize, theme, time)
            .on_paper(inks.paper);
    let geo = Geometry::new(&canvas);
    let flare = atlas.projects.iter().map(|p| p.pulse).fold(0., f32::max);
    for i in 0..(canvas.cols / 3) {
        let key = hash2(73, i as u32);
        let x = (key % canvas.sub_w as u32) as f32;
        let y = (key.rotate_left(13) % canvas.sub_h as u32) as f32;
        if y > geo.height * 0.36
            || (motif != Motif::Compass && (x - geo.center).abs() < geo.height * 0.25)
        {
            continue;
        }
        let k = 0.48 + 0.28 * (time + key as u16 as f32).sin();
        let ink = mix_rgb(inks.paper, inks.light, k);
        if i % 5 == 0 {
            spark(&mut canvas, (x, y), 1, ink, inks.gold);
        } else {
            pixel(&mut canvas, (x, y), ink, 1);
        }
    }
    geo.binding(&mut canvas, &inks, time, motif);
    if motif == Motif::Compass {
        geo.dial(&mut canvas, &inks, time, flare);
    } else {
        geo.emblem(&mut canvas, &inks, time, atlas);
    }
    geo.pages(&mut canvas, &inks, atlas, time, theme);
    geo.turn(&mut canvas, &inks, atlas.turn);
    geo.couriers(&mut canvas, atlas, &inks);
    if let Some(ended) = atlas.completed_at
        && atlas.scene.finale.is_some()
    {
        geo.celebrate(
            &mut canvas,
            &inks,
            (atlas.elapsed_ms - ended) as f32 / 1000.,
        );
    }
    canvas.flush_to_buffer(area, frame.buffer_mut());
}
