//! File paths only. An arc joins the exact two branch tips that own a
//! delivery. Retracted files travel backwards until their retry starts.
use super::*;
use crate::{collab::world::Crossing, content::atlas::Recovery};

impl Brush<'_> {
    fn bridge(&self, points: &[Point], path: &Crossing) -> Curve {
        let d = path.delivery;
        let a = points[d.from];
        let b = points[d.to];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        if (a.0 < self.w / 2.) == (b.0 < self.w / 2.) {
            let sign = if a.0 < self.w / 2. { 1. } else { -1. };
            let sweep = sign
                * self.w
                * if d.from.abs_diff(d.to) > 1 {
                    0.17
                } else {
                    0.068
                };
            return [
                a,
                (a.0 + sweep, a.1 + dy * 0.4),
                (b.0 + sweep * 0.4, b.1 + dy * 0.7),
                b,
            ];
        }
        let rise = self.h
            * if a.1.min(b.1) < self.h * 0.2 {
                0.12
            } else {
                -0.19
            };
        [
            a,
            (a.0 + dx * 0.33, a.1 + rise),
            (b.0 - dx * 0.33, b.1 + rise),
            b,
        ]
    }

    pub(super) fn crossings(&mut self, tree: &Tree<'_>, points: &[Point]) {
        use DeliveryState::*;
        for (i, path) in tree.world.paths.iter().enumerate() {
            let d = path.delivery;
            let focused = tree.world.spotlight == Some(i);
            let related = [d.from, d.to].contains(&tree.atlas.active);
            let curve = self.bridge(points, path);
            let [a, b, c, end] = curve;
            let ink = if d.repair().is_some() {
                self.warning
            } else if path.cross_org {
                self.amber
            } else {
                self.ink.tracks[d.from]
            };
            let (lit, depth) = match d.state {
                Waiting if focused => (0.86, 8),
                Waiting if related => (0.6, 7),
                Waiting => (0.30, 3),
                InTransit(_) | Repairing(_) => (0.95, 9),
                Received | Integrated if related => (0.82, 8),
                Received | Integrated => (0.43, 5),
            };
            let base = self.shade(
                mix_rgb(ink, self.ink.light, if focused { 0.29 } else { 0. }),
                lit,
            );
            if focused || matches!(d.state, InTransit(_) | Repairing(_)) {
                let samples = (self.w * 0.1).ceil() as usize;
                let strength = if matches!(d.state, InTransit(_) | Repairing(_)) {
                    0.068
                } else {
                    0.03
                };
                for k in 1..samples {
                    let t = k as f32 / samples as f32;
                    self.glow(at(curve, t), 8., ink, strength * (t * PI).sin());
                }
            }
            let paper = self.ink.paper;
            let light = self.ink.light;
            let clock = self.clock;
            self.canvas.stroke_bezier(a, b, c, end, 0., 1., |s| {
                let color = match d.state {
                    Waiting if s.arc % 5. > 1.6 => return None,
                    InTransit(ms) => {
                        let delta = ms as f32 / TRANSIT_MS as f32 - s.t;
                        if delta < 0. && s.arc % 4.5 > 1.8 {
                            return None;
                        }
                        if delta < 0. {
                            mix_rgb(paper, base, 0.82)
                        } else {
                            mix_rgb(base, light, (1. - delta * 4.).max(0.))
                        }
                    }
                    Repairing(_) if (s.arc + clock * 8.) % 7. > 4. => return None,
                    _ => base,
                };
                Some(StrokeInk::new(color, 1., depth))
            });
            // A chevron on the path disambiguates direction even for
            // paused frames and terminals without color.
            if related || matches!(d.state, InTransit(_) | Repairing(_)) {
                let p = at(curve, 0.65);
                let q = at(curve, 0.62);
                let a = (q.1 - p.1).atan2(q.0 - p.0);
                let length = (self.h * 0.026).clamp(2., 5.) as usize;
                for side in [-0.62, 0.62] {
                    for k in 0..=length {
                        self.dot(orbit(p, a + side, k as f32), base, depth);
                    }
                }
            }
            match d.state {
                InTransit(ms) => {
                    let t = (ms as f32 / TRANSIT_MS as f32).clamp(0., 1.);
                    for (step, (offset, bright)) in [(0.035, 0.78), (0.07, 0.50), (0.105, 0.28)]
                        .into_iter()
                        .enumerate()
                    {
                        if t > offset {
                            let wake = at(curve, (t - offset).max(0.0));
                            let wake_ink = self.shade(
                                mix_rgb(ink, self.ink.light, 0.35 - 0.10 * step as f32),
                                bright,
                            );
                            self.dot(wake, wake_ink, 13 - step as u8);
                            if step == 0 {
                                self.glow(wake, 6., ink, 0.07);
                            }
                        }
                    }
                    let front = at(curve, t);
                    self.star(front, (self.h * 0.024).clamp(1.7, 4.5), ink, 14);
                    self.glow(front, 12., ink, 0.12);
                }
                Repairing(job) => {
                    let t = if job.incident.kind == Recovery::Rebuild {
                        0.12
                    } else {
                        0.88
                    };
                    self.star(at(curve, t), 2.8, ink, 14);
                }
                _ => {}
            }
            if let Some(age) = path.arrival_ms.filter(|&ms| ms < 1_800) {
                let t = age as f32 / 1800.;
                let r = self.h * (0.04 + 0.15 * t.sqrt());
                self.glow(
                    end,
                    r * 1.5,
                    ink,
                    0.14 * (1. - t) / tree.world.branches[d.to].incoming as f32,
                );
                for k in 0..96 {
                    let p = orbit(end, k as f32 * TAU / 96., r);
                    self.dot(p, self.shade(ink, 1. - t), 9);
                }
            }
        }
    }
}
