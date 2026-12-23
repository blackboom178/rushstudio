//! Motion: springs, momentum and rubber-banding.
//!
//! Everything that moves in the RushStudio layer moves with a [`Spring`]:
//! described by a damping ratio and a response time, always started from the
//! value that is on screen now, and carrying its velocity when the target
//! changes. That is what makes every animation here interruptible: a sheet can
//! be caught while it closes, a tab can be changed mid-switch, and nothing
//! jumps or waits.
//!
//! Follows the principles in Emil Kowalski's "Apple Design" skill (MIT, see
//! CREDITS.md): §3 interruptibility, §4 springs, §5 velocity hand-off, §6
//! momentum projection, §9 rubber-banding, §14 reduced motion.

use std::sync::atomic::{AtomicU8, Ordering};

use egui::{Context, Id};
use serde_json::Value;

/// Damping ratio (1 = no overshoot) and response (seconds to reach the target).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub damping: f32,
    pub response: f32,
}

impl Spring {
    /// Default for interface changes the user didn't throw.
    pub const UI: Spring = Spring { damping: 1.0, response: 0.32 };
    /// Moving or repositioning something.
    pub const MOVE: Spring = Spring { damping: 1.0, response: 0.4 };
    /// Sheets and drawers let go with a flick.
    pub const SHEET: Spring = Spring { damping: 0.8, response: 0.3 };
    /// Press-down feedback: effectively instant.
    pub const PRESS: Spring = Spring { damping: 1.0, response: 0.1 };
    /// Release after a press.
    pub const RELEASE: Spring = Spring { damping: 0.8, response: 0.3 };
}

/// A value with its velocity, integrated exactly (no step-size error, so a
/// dropped frame never makes a spring explode).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Moving {
    pub x: f32,
    pub v: f32,
}

impl Moving {
    pub fn at(x: f32) -> Self {
        Self { x, v: 0.0 }
    }

    /// Advances towards `target` for `dt` seconds.
    pub fn step(&mut self, target: f32, s: Spring, dt: f32) {
        let w = std::f32::consts::TAU / s.response.max(0.01);
        let z = s.damping.clamp(0.05, 1.0);
        let d = self.x - target;
        let (nd, nv);
        if z >= 0.999 {
            let e = (-w * dt).exp();
            let b = self.v + w * d;
            nd = (d + b * dt) * e;
            nv = (b - w * (d + b * dt)) * e;
        } else {
            let wd = w * (1.0 - z * z).sqrt();
            let e = (-z * w * dt).exp();
            let (sn, cs) = (wd * dt).sin_cos();
            let b = (self.v + z * w * d) / wd;
            nd = e * (d * cs + b * sn);
            nv = e * ((b * wd - z * w * d) * cs - (d * wd + z * w * b) * sn);
        }
        self.x = target + nd;
        self.v = nv;
    }

    /// Close enough to the target that nobody can see a difference.
    pub fn settled(&self, target: f32, eps: f32) -> bool {
        (self.x - target).abs() < eps && self.v.abs() < eps * 12.0
    }
}

/// Where a flick is heading: the resting point of an exponential slow-down.
/// `velocity` is in points per second; the result is a distance to add.
pub fn project(velocity: f32) -> f32 {
    project_with(velocity, 0.998)
}

pub fn project_with(velocity: f32, deceleration: f32) -> f32 {
    (velocity / 1000.0) * deceleration / (1.0 - deceleration)
}

/// Resistance past an edge: follows less and less the further it is pulled.
pub fn rubber_band(overshoot: f32, dimension: f32) -> f32 {
    const C: f32 = 0.55;
    if dimension <= 0.0 {
        return 0.0;
    }
    (overshoot * dimension * C) / (dimension + C * overshoot.abs())
}

/// The snap point nearest to `x`.
pub fn nearest(x: f32, points: &[f32]) -> f32 {
    points.iter().copied().min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs())).unwrap_or(x)
}

// ── Reduced motion ───────────────────────────────────────────────────────────

const KEY: &str = "rush_motion";
/// 0 = unread, 1 = full motion, 2 = reduced.
static REDUCED: AtomicU8 = AtomicU8::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionPref {
    System,
    Full,
    Reduced,
}

pub fn preference() -> MotionPref {
    match rustudio_core::rustudio_settings::saved_value(KEY).as_ref().and_then(|v| v.as_str()) {
        Some("full") => MotionPref::Full,
        Some("reduced") => MotionPref::Reduced,
        _ => MotionPref::System,
    }
}

pub fn set_preference(p: MotionPref) {
    let v = match p {
        MotionPref::System => None,
        MotionPref::Full => Some(Value::from("full")),
        MotionPref::Reduced => Some(Value::from("reduced")),
    };
    rustudio_core::rustudio_settings::set(KEY, v);
    REDUCED.store(0, Ordering::Relaxed);
}

/// The phone's own "remove animations" setting.
fn system_reduced() -> bool {
    #[cfg(target_os = "android")]
    return rustudio_core::android_ffi::animations_off();
    #[cfg(not(target_os = "android"))]
    false
}

/// Whether movement should be replaced by cross-fades.
pub fn reduced() -> bool {
    match REDUCED.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let r = match preference() {
                MotionPref::Full => false,
                MotionPref::Reduced => true,
                MotionPref::System => system_reduced(),
            };
            REDUCED.store(if r { 2 } else { 1 }, Ordering::Relaxed);
            r
        }
    }
}

/// Re-reads the phone's setting (called when the app comes back to front).
pub fn refresh() {
    REDUCED.store(0, Ordering::Relaxed);
}

// ── Springs kept by id ───────────────────────────────────────────────────────

fn dt(ctx: &Context) -> f32 {
    ctx.input(|i| i.stable_dt).clamp(0.001, 1.0 / 20.0)
}

/// The spring value for `id`, moving towards `target`. The first call starts
/// at the target: nothing animates merely because it appeared.
pub fn spring(ctx: &Context, id: Id, target: f32, s: Spring) -> f32 {
    spring_from(ctx, id, target, target, s)
}

/// Like [`spring`], but the first call starts at `from`.
pub fn spring_from(ctx: &Context, id: Id, from: f32, target: f32, s: Spring) -> f32 {
    let frame = ctx.cumulative_frame_nr();
    let key = id.with("rush_spring");
    let (mut m, seen) = ctx.data(|d| d.get_temp::<(Moving, u64)>(key)).unwrap_or((Moving::at(from), frame));
    if seen != frame {
        if reduced() {
            m = Moving::at(target);
        } else {
            m.step(target, s, dt(ctx));
        }
    }
    let eps = 0.0006 * (1.0 + target.abs().min(1000.0));
    if m.settled(target, eps.max(0.0006)) {
        m = Moving::at(target);
    } else {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(key, (m, frame)));
    m.x
}

/// Puts the spring for `id` at a value and velocity (a gesture let go here).
pub fn hand_off(ctx: &Context, id: Id, x: f32, v: f32) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(id.with("rush_spring"), (Moving { x, v }, frame)));
    ctx.request_repaint();
}

/// The value now, without advancing it.
pub fn now(ctx: &Context, id: Id) -> Option<Moving> {
    ctx.data(|d| d.get_temp::<(Moving, u64)>(id.with("rush_spring"))).map(|(m, _)| m)
}

/// A cross-fade amount that stays gentle under reduced motion too: opacity is
/// feedback, not movement.
pub fn fade(ctx: &Context, id: Id, on: bool) -> f32 {
    ctx.animate_bool_with_time(id.with("rush_fade"), on, 0.16)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(mut m: Moving, target: f32, s: Spring, secs: f32) -> (Moving, f32) {
        let mut peak = f32::MIN;
        let n = (secs * 120.0) as usize;
        for _ in 0..n {
            m.step(target, s, 1.0 / 120.0);
            peak = peak.max(m.x);
        }
        (m, peak)
    }

    #[test]
    fn default_spring_arrives_without_overshoot() {
        let (m, peak) = run(Moving::at(0.0), 100.0, Spring::UI, 1.0);
        assert!((m.x - 100.0).abs() < 0.05, "{m:?}");
        assert!(peak <= 100.01, "critically damped springs don't bounce: {peak}");
    }

    #[test]
    fn sheet_spring_has_a_small_bounce_and_settles() {
        let (m, peak) = run(Moving::at(0.0), 100.0, Spring::SHEET, 1.2);
        assert!((m.x - 100.0).abs() < 0.1);
        assert!(peak > 100.2 && peak < 104.0, "{peak}");
    }

    #[test]
    fn retargeting_keeps_position_and_velocity() {
        let mut m = Moving::at(0.0);
        for _ in 0..8 {
            m.step(100.0, Spring::UI, 1.0 / 60.0);
        }
        let (x, v) = (m.x, m.v);
        assert!(v > 0.0);
        // Turned round mid-flight: the next frame continues from here.
        m.step(0.0, Spring::UI, 1.0 / 240.0);
        assert!((m.x - x).abs() < v.abs() / 100.0 + 0.5, "no jump: {x} -> {}", m.x);
        assert!(m.v < v && m.v > -v * 2.0, "velocity blends instead of flipping");
    }

    #[test]
    fn step_size_does_not_change_the_result() {
        let mut a = Moving { x: 10.0, v: 300.0 };
        let mut b = a;
        a.step(80.0, Spring::SHEET, 0.1);
        for _ in 0..20 {
            b.step(80.0, Spring::SHEET, 0.005);
        }
        assert!((a.x - b.x).abs() < 0.05 && (a.v - b.v).abs() < 1.0, "{a:?} {b:?}");
    }

    #[test]
    fn a_flick_is_projected_past_the_release_point() {
        // Apple's published function: 1000 pt/s travels 499 pt at 0.998.
        assert!((project(1000.0) - 499.0).abs() < 0.5);
        let snaps = [0.0, 300.0, 700.0];
        assert_eq!(nearest(310.0 + project(900.0), &snaps), 700.0);
        assert_eq!(nearest(310.0, &snaps), 300.0);
    }

    #[test]
    fn rubber_band_resists_more_the_further_you_pull() {
        let (a, b, c) = (rubber_band(20.0, 400.0), rubber_band(100.0, 400.0), rubber_band(1000.0, 400.0));
        assert!(a < 20.0 && b < 100.0 && a < b && b < c);
        assert!(a / 20.0 > b / 100.0 && b / 100.0 > c / 1000.0);
        assert!(c < 400.0, "never leaves the screen");
        assert_eq!(rubber_band(-50.0, 400.0), -rubber_band(50.0, 400.0));
    }
}
