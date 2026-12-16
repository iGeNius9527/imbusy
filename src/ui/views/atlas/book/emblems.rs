//! Small animated emblems above the spine. Draw at Braille resolution so
//! a compact terminal still has room for the handoff list below the book.

use super::*;

struct Emblem<'a> {
    center: Point,
    r: f32,
    time: f32,
    inks: &'a Inks,
}

impl Geometry {
    pub(super) fn emblem(
        &self,
        canvas: &mut VectorCrtCanvas,
        inks: &Inks,
        time: f32,
        atlas: &AtlasSnapshot<'_>,
    ) {
        let icon = Emblem {
            center: (self.center, self.height * 0.215),
            r: (self.height * 0.165).min(self.span * 0.205),
            time,
            inks,
        };
        let (cx, cy) = icon.center;
        let repair = atlas.recovery.map(|r| r.job.incident.kind);
        canvas.add_glass_glow(cx * 0.5, cy * 0.25, icon.r, inks.gold, 0.07);
        match atlas.scene.motif {
            Motif::Eclipse => icon.eclipse(canvas, atlas.completed_at.is_some()),
            Motif::Festival => icon.equalizer(canvas, repair == Some(Recovery::Resync)),
            Motif::Cutover => icon.transfer(canvas, repair == Some(Recovery::Rollback)),
            Motif::Skyward => icon.islands(canvas),
            Motif::Compass => {}
        }
    }

    /// One burst per team, staggered to leave the release receipt legible.
    pub(super) fn celebrate(&self, canvas: &mut VectorCrtCanvas, inks: &Inks, seconds: f32) {
        for (i, &ink) in inks.tracks.iter().enumerate() {
            let t = (seconds - (i % 3) as f32 * 0.85 - (i / 3) as f32 * 0.32) / 2.25;
            if !(0.0..1.0).contains(&t) {
                continue;
            }
            let side = if i < 3 { -1. } else { 1. };
            let x = self.center + side * self.span * [0.52, 0.8, 0.33][i % 3];
            let y = self.height * (0.15 + 0.065 * (i % 2) as f32 + t * t * 0.145);
            let flash = mix_rgb(inks.light, ink, (t * 4.).min(1.));
            canvas.add_glass_glow(x * 0.5, y * 0.25, 8., flash, 0.19 * (1. - t));
            for ray in 0..14 {
                let a = ray as f32 * TAU / 14. + i as f32;
                let radius = self.height * (0.09 + (ray % 2) as f32 * 0.045);
                for k in 0..3 {
                    let d = (t.sqrt() - k as f32 * 0.06).max(0.) * radius;
                    let color = mix_rgb(flash, inks.paper, (t + k as f32 * 0.12).min(1.));
                    pixel(canvas, (x + d * a.cos(), y + d * a.sin()), color, 4);
                }
            }
        }
    }
}

impl Emblem<'_> {
    fn p(&self, x: f32, y: f32) -> Point {
        (self.center.0 + x * self.r, self.center.1 + y * self.r)
    }

    fn eclipse(&self, canvas: &mut VectorCrtCanvas, total: bool) {
        let inks = self.inks;
        let r = self.r;
        let phase = if total {
            0.
        } else {
            (self.time * 0.25).cos() * 0.43
        };
        let point = |a: f32, d: f32| self.p(d * a.cos(), d * a.sin());
        let sun = mix_rgb(inks.tracks[0], inks.light, 0.52);
        let steps = (r * 10.) as usize;
        for i in 0..steps {
            let a = TAU * i as f32 / steps as f32;
            let ray = 0.5 + 0.5 * (a * 7. + self.time * 0.7).sin();
            let power = if total { 1. } else { 0.75 + 0.25 * ray };
            let d = 0.88 + 0.36 * ray * power;
            if i % 3 == 0 {
                line(
                    canvas,
                    point(a, 0.84),
                    point(a, d),
                    mix_rgb(inks.paper, inks.gold, 0.42 + 0.45 * ray),
                    5,
                );
            }
            let rim = point(a, 0.76);
            pixel(canvas, rim, sun, 7);
            if i % 8 == 0 {
                canvas.add_glass_glow(rim.0 * 0.5, rim.1 * 0.25, r * 0.42, inks.gold, 0.11);
            }
        }
        // The lit crescent is the difference between two moving discs.
        let n = r.ceil() as i32;
        for y in -n..=n {
            for x in -n..=n {
                let (u, v) = (x as f32 / r, y as f32 / r);
                if u * u + v * v < 0.75 * 0.75 && (u - phase).powi(2) + v * v > 0.76 * 0.76 {
                    pixel(canvas, self.p(u, v), inks.gold, 6);
                }
            }
        }
        let side = if phase < 0. { 0. } else { PI };
        spark(
            canvas,
            point(side + self.time.sin() * 0.3, 0.78),
            if r > 10. { 3 } else { 2 },
            inks.light,
            inks.gold,
        );
    }

    fn equalizer(&self, canvas: &mut VectorCrtCanvas, syncing: bool) {
        let inks = self.inks;
        let beat = (self.time * 2.).fract();
        let kick = (1. - beat).powi(3);
        let bars = (self.r * 0.84).round().clamp(3., 19.) as i32;
        for j in -bars..=bars {
            let u = j as f32 / bars as f32;
            let drift = if u > 0. && syncing { 1.9 } else { 0. };
            let modulator = (self.time * 5. - 7. * u.abs() + drift).sin();
            let value = 0.12 + (1. - u.abs() * 0.75) * (0.42 + 0.23 * modulator + 0.37 * kick);
            let x = u * 1.82;
            let col = mix_rgb(inks.tracks[0], inks.tracks[3], 0.5 + 0.5 * u);
            let tip = self.p(x, -value);
            line(canvas, tip, self.p(x, value * 0.83), col, 6);
            pixel(canvas, self.p(x, -value - 0.12), inks.light, 7);
            if j % 3 == 0 {
                canvas.add_glass_glow(tip.0 * 0.5, tip.1 * 0.25, 4., col, 0.09 + kick * 0.08);
            }
        }
        for side in [-1., 1.] {
            for n in 0..2 {
                let t = (beat + n as f32 * 0.5).fract();
                let col = mix_rgb(inks.gold, inks.paper, 0.15 + t * 0.72);
                for k in -12..=12 {
                    let a = k as f32 / 14.;
                    pixel(
                        canvas,
                        self.p(side * (1.43 + (0.6 + t * 0.45) * a.cos()), a.sin() * 0.58),
                        col,
                        5,
                    );
                }
            }
        }
    }

    fn transfer(&self, canvas: &mut VectorCrtCanvas, rollback: bool) {
        let inks = self.inks;
        let rows = if self.r > 9. { 3 } else { 2 };
        let width = 0.56;
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let color = inks.tracks[i * 4];
            let x = side * 1.32;
            for edge in [-width, width] {
                line(
                    canvas,
                    self.p(x + edge, -0.73),
                    self.p(x + edge, 0.62),
                    color,
                    6,
                );
            }
            for j in 0..=rows {
                let y = -0.73 + 1.35 * j as f32 / rows as f32;
                let count = (self.r * 4.) as i32;
                for k in 0..=count {
                    let a = k as f32 * PI / count as f32;
                    let u = x + a.cos() * width;
                    let dy = 0.22 * a.sin();
                    pixel(canvas, self.p(u, y + dy), color, 6);
                    if j == 0 {
                        pixel(canvas, self.p(u, y - dy), color, 6);
                    }
                }
                if j > 0 {
                    pixel(canvas, self.p(x - 0.34, y - 0.08), inks.light, 7);
                }
            }
        }
        let direction = if rollback { -1. } else { 1. };
        let color = if rollback { inks.tracks[5] } else { inks.gold };
        for k in 0..3 {
            let phase = (self.time * 0.81 + k as f32 / 3.).fract();
            let x = (phase * 1.08 - 0.4) * direction;
            let ink = mix_rgb(inks.paper, color, 0.38 + (phase * PI).sin() * 0.62);
            for y in [-0.32, 0.32] {
                line(
                    canvas,
                    self.p(x, 0.),
                    self.p(x - direction * 0.25, y),
                    ink,
                    7,
                );
            }
        }
    }

    fn islands(&self, canvas: &mut VectorCrtCanvas) {
        let inks = self.inks;
        for (i, (x, scale)) in [(0., 1.), (-1.57, 0.48), (1.59, 0.42)]
            .into_iter()
            .enumerate()
        {
            if i > 0 && self.r < 6. {
                continue;
            }
            let y = (self.time * 1.35 + i as f32 * 4.).sin() * 0.092 + [0., -0.21, 0.18][i];
            let p = |u: f32, v: f32| self.p(x + u * scale, y + v * scale);
            let top = [p(-0.85, 0.), p(0., -0.32), p(0.85, 0.), p(0., 0.32)];
            let bottom = p(0.08, 0.93);
            for j in 0..4 {
                line(canvas, top[j], top[(j + 1) % 4], inks.tracks[1], 6);
                if j != 1 {
                    line(
                        canvas,
                        top[j],
                        bottom,
                        if j == 0 { inks.tracks[3] } else { inks.gold },
                        5,
                    );
                }
            }
            if i == 0 {
                let crown = p(0., -0.99);
                for side in [-1., 1.] {
                    line(canvas, crown, p(side * 0.23, -0.5), inks.light, 7);
                    line(
                        canvas,
                        p(side * 0.23, -0.5),
                        p(0., -0.08),
                        inks.tracks[2],
                        7,
                    );
                }
                spark(canvas, crown, 1, inks.light, inks.gold);
                let t = (self.time * 0.57).fract();
                pixel(canvas, p(-0.50, 0.26 + 0.64 * t), inks.tracks[0], 6);
            }
        }
        let t = (self.time * 0.16).fract();
        let wind = [
            self.p(-2., -0.72),
            self.p(-0.9, -1.23),
            self.p(1.12, 1.1),
            self.p(2., -0.44),
        ];
        for i in 0..22 {
            let u = (t + 1. - i as f32 * 0.012).fract();
            pixel(
                canvas,
                at(wind, u),
                mix_rgb(inks.light, inks.paper, i as f32 / 23.),
                4,
            );
        }
    }
}
