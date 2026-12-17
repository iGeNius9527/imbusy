//! A small moving silhouette inside the crown identifies the scene.
//! These marks never connect two project branches.

use super::*;

impl Brush<'_> {
    pub(super) fn emblem(&mut self, motif: Motif, p: Point, r: f32) {
        let gold = self.ink.gold;
        let light = self.ink.light;
        match motif {
            Motif::Compass => {
                let heading = -1.15 + 0.37 * (self.clock * 0.3).sin();
                for i in 0..8 {
                    let a = PI * i as f32 / 4.;
                    self.dot(orbit(p, a, r * 0.78), gold, 5);
                }
                for side in [0., PI] {
                    let a = heading + side;
                    let tip = orbit(p, a, r * 0.83);
                    for tilt in [-1., 1.] {
                        let start = orbit(p, a + tilt * PI * 0.5, r * 0.2);
                        let rgb = if side == 0. { light } else { gold };
                        self.canvas
                            .stroke_bezier(start, start, tip, tip, 0., 1., |_| {
                                Some(StrokeInk::new(rgb, 1., 5))
                            });
                    }
                }
            }
            Motif::Eclipse => {
                // Shade the branches behind the moon without deleting the halo.
                for y in -(r as i32)..=r as i32 {
                    for x in -(r as i32)..=r as i32 {
                        let d = (x as f32).hypot(y as f32) / r;
                        if d < 0.81 {
                            self.dot(
                                (p.0 + x as f32, p.1 + y as f32),
                                self.shade(gold, 0.12 * d.powi(6)),
                                4,
                            );
                        }
                    }
                }
            }
            Motif::Festival => {
                let n = (r * 0.4).round() as i32;
                for i in -n..=n {
                    let x = i as f32 * 2.;
                    let beat = 0.5 + 0.5 * (self.clock * TAU * 2. - x * 0.73).sin();
                    let level = r * (0.18 + 0.54 * beat) * (1. - (x / r).powi(2));
                    for dy in 0..=level as usize {
                        let color = mix_rgb(gold, light, dy as f32 / r);
                        self.dot((p.0 + x, p.1 + dy as f32), color, 5);
                        self.dot((p.0 + x, p.1 - dy as f32), color, 5);
                    }
                }
            }
            Motif::Cutover => {
                // Two data streams exchange sides at the center.
                for i in 0..100 {
                    let t = i as f32 / 100.;
                    let a = t * TAU;
                    let q = (p.0 + r * 0.76 * a.cos(), p.1 + r * 0.42 * (a * 2.).sin());
                    let wave = (a * 2. - self.clock * 2.2).cos().max(0.).powi(6);
                    let ink = if a < PI { gold } else { self.amber };
                    self.dot(q, mix_rgb(ink, light, wave), 5);
                }
            }
            Motif::Rush => {
                // An isometric parcel with a travelling highlight along its tape.
                let at = |x: f32, y: f32| (p.0 + r * x, p.1 + r * y);
                let top = at(0., -0.83);
                let mid = at(0., -0.09);
                let bottom = at(0., 0.78);
                for side in [-1., 1.] {
                    let a = at(side * 0.68, -0.46);
                    let b = at(side * 0.68, 0.41);
                    for (start, end) in [(top, a), (mid, a), (a, b), (b, bottom)] {
                        self.canvas
                            .stroke_bezier(start, start, end, end, 0., 1., |_| {
                                Some(StrokeInk::new(gold, 1., 5))
                            });
                    }
                }
                let a = at(-0.34, -0.645);
                let b = at(0.34, -0.275);
                let pos = (self.clock * 0.55).fract();
                for (start, end) in [(mid, bottom), (a, b), (b, at(0.34, 0.11))] {
                    self.canvas
                        .stroke_bezier(start, start, end, end, 0., 1., |t| {
                            Some(StrokeInk::new(
                                mix_rgb(gold, light, 1. - (t.t - pos).abs()),
                                1.,
                                5,
                            ))
                        });
                }
            }
            Motif::Skyward => {
                let hover = 0.07 * (self.clock * 1.6).sin();
                for (x, y, width) in [(-0.38, 0.02, 0.31), (0.14, -0.33, 0.43), (0.38, 0.27, 0.25)]
                {
                    let a = (p.0 + r * x, p.1 + (y + hover) * r);
                    let n = (width * r).round() as i32;
                    for dx in -n..=n {
                        self.dot((a.0 + dx as f32, a.1), light, 5);
                        let drop = (n - dx.abs()) as f32 * 0.78;
                        self.dot((a.0 + dx as f32, a.1 + drop), gold, 5);
                    }
                }
            }
        }
    }
}
