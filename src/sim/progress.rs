/// Zeno / Exponential-Asymptotic variable-speed wire-progression engine.
///
/// Drives the glowing causal filament growing along the wire from an active agent (`0.0`)
/// toward its downstream target (`1.0`):
/// 1. **Strictly Monotonic (`dp/dt > 0`)**: Always creeps or surges forward while the agent works—never stalls or reverses.
/// 2. **Visibly Never Reaches Destination Early**: Asymptotically approaches `WIRE_CEILING = 0.88 < 1.0`
///    via `p_next = WIRE_CEILING - (WIRE_CEILING - p) * exp(-r(t) * dt)`, preserving a clear unlit
///    dotted runway `[p .. 1.0]` ahead of the glowing wire tip until the task actually finishes.
/// 3. **Variable Organic Speed**: Speed fluctuates smoothly between fast code-generation surges
///    and slow contemplative thinking crawls.
/// 4. **Rapid Post-Completion Catch-Up Sprint**: Calling `begin_finish_snap()` upon task completion
///    rapidly accelerates the glowing wire tip across the remaining `[p .. 1.0]` gap (`~420 ms`)
///    straight into the downstream ports, waking downstream agents on contact (`1.0`)!
#[derive(Debug, Clone)]
pub struct AsymptoticProgress {
    pos: f32,
    elapsed_sec: f32,
    phase_seed: f32,
    finishing: bool,
    done: bool,
}

/// Keeps at least a ~15% visible unlit runway ahead of the wire tip on terminal grids
/// until actual task completion triggers the rapid closing sprint to `1.0`.
pub const WIRE_CEILING: f32 = 0.85;

impl AsymptoticProgress {
    pub fn new(phase_seed: f32) -> Self {
        Self {
            pos: 0.0,
            elapsed_sec: 0.0,
            phase_seed,
            finishing: false,
            done: false,
        }
    }

    pub fn with_initial_pos(phase_seed: f32, initial: f32) -> Self {
        let clamped = initial.clamp(0.0, WIRE_CEILING - 0.02);
        Self {
            pos: clamped,
            elapsed_sec: clamped * 5.0,
            phase_seed,
            finishing: false,
            done: false,
        }
    }

    pub fn mark_completed_instantly(&mut self) {
        self.pos = 1.0;
        self.finishing = false;
        self.done = true;
    }

    pub fn reset(&mut self, new_seed: f32) {
        self.pos = 0.0;
        self.elapsed_sec = 0.0;
        self.phase_seed = new_seed;
        self.finishing = false;
        self.done = false;
    }

    /// Triggers the rapid post-completion sprint closing the remaining `(pos .. 1.0]` wire segment!
    pub fn begin_finish_snap(&mut self) {
        if !self.done {
            self.finishing = true;
        }
    }

    #[inline]
    pub fn is_finishing(&self) -> bool {
        self.finishing
    }

    #[inline]
    pub fn is_done(&self) -> bool {
        self.done
    }

    /// Continuous normalized wire reach in `0.0 ..= 1.0` (`< 0.88` while working, `1.0` on arrival).
    #[inline]
    pub fn value(&self) -> f32 {
        self.pos
    }

    /// Integer percentage representation (`0..=87` while working, `88..=99` during finish sprint, `100` when done).
    #[inline]
    pub fn pct_u8(&self) -> u8 {
        if self.done {
            100
        } else if self.finishing {
            (self.pos * 100.0).round().clamp(1.0, 99.0) as u8
        } else {
            (self.pos * 100.0).floor().clamp(0.0, 84.0) as u8
        }
    }

    /// Advances continuous wire reach by `dt_ms`.
    /// Returns `true` on the exact tick that the post-completion sprint touches `1.0`!
    pub fn tick(&mut self, dt_ms: u32, phase_speed_factor: f32, step_hint: f32) -> bool {
        if self.done || dt_ms == 0 {
            return false;
        }

        let dt = (dt_ms as f32) / 1000.0;
        self.elapsed_sec += dt;

        if self.finishing {
            // Rapid catch-up sprint: closes any remaining wire distance (e.g. 0.55 -> 1.0 or 0.86 -> 1.0)
            // smoothly and visibly in ~320ms - 450ms!
            let decay = (-9.5 * dt).exp();
            self.pos = 1.0 - (1.0 - self.pos) * decay + 0.95 * dt;
            if self.pos >= 0.998 {
                self.pos = 1.0;
                self.finishing = false;
                self.done = true;
                return true;
            }
            return false;
        }

        // Organic fast/slow velocity modulation (strictly positive `[0.25, 1.90]`)
        let t = self.elapsed_sec;
        let s = self.phase_seed;
        let w1 = (t * 2.2 + s).sin();
        let w2 = (t * 4.9 + s * 2.13).cos();
        let wave = (1.0 + 0.50 * w1 + 0.32 * w2).clamp(0.25, 1.90);

        let mut rate = 0.22 * phase_speed_factor.clamp(0.22, 2.5) * wave;

        // Soft guidance so wire reach tracks realistic task rhythm without ever crossing WIRE_CEILING
        let soft_target = (step_hint * 0.78).clamp(0.04, WIRE_CEILING - 0.03);
        if soft_target > self.pos + 0.12 {
            rate *= 1.0 + (soft_target - self.pos) * 1.5;
        } else if self.pos > soft_target + 0.14 {
            rate *= 0.40;
        }

        let rate = rate.max(0.032);
        let decay = (-rate * dt).exp();
        let next = WIRE_CEILING - (WIRE_CEILING - self.pos) * decay;

        if next > self.pos {
            self.pos = next.min(WIRE_CEILING - 1e-4);
        }

        false
    }
}
