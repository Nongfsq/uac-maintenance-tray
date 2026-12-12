//! Animated values, the same model as frun: each value has an id and eases toward its
//! target; a new target mid-flight continues from where the value is.
//! Timings are the motion tokens in `docs/ux/tray-experience.md`.
use std::{collections::HashMap, time::Instant};

pub const OPEN: f32 = 120.0;
pub const SWITCH: f32 = 160.0;
pub const PAGE: f32 = 160.0;
pub const STATUS: f32 = 140.0;
pub const HOVER: f32 = 110.0;
pub const HEIGHT: f32 = 140.0;
/// The install rail's shield sliding across.
pub const RAIL: f32 = 220.0;
/// The rail shaking once when Windows says no.
pub const SHAKE: f32 = 320.0;
/// The check drawing itself into the filled shield.
pub const CHECK: f32 = 160.0;
/// Fade-out when the panel closes, driven by its own timer.
pub const CLOSE_MS: f32 = 80.0;
/// Setup's fade-out after it is done.
pub const SETUP_CLOSE_MS: f32 = 160.0;
/// How long setup shows its filled shield before it fades.
pub const DONE_HOLD_MS: u32 = 900;
/// One lap of the tracing shield.
pub const SPIN_MS: f32 = 900.0;

/// cubic-bezier(.2, .8, .2, 1): fast start, calm finish.
pub fn ease(p: f32) -> f32 {
    let (x1, y1, x2, y2) = (0.2f32, 0.8f32, 0.2f32, 1.0f32);
    let bez = |t: f32, a: f32, b: f32| 3.0 * (1.0 - t) * (1.0 - t) * t * a + 3.0 * (1.0 - t) * t * t * b + t * t * t;
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let mid = (lo + hi) / 2.0;
        if bez(mid, x1, x2) < p { lo = mid } else { hi = mid }
    }
    bez((lo + hi) / 2.0, y1, y2)
}

#[derive(Default)]
pub struct Anims {
    map: HashMap<u32, (f32, f32, Instant, f32)>,
    /// Some value has not reached its target this frame.
    pub active: bool,
    /// Reduced motion: every value jumps.
    pub off: bool,
}

impl Anims {
    fn value(e: &(f32, f32, Instant, f32), now: Instant) -> (f32, bool) {
        let p = if e.3 <= 0.0 { 1.0 } else { (now - e.2).as_secs_f32() * 1000.0 / e.3 };
        if p >= 1.0 { (e.1, true) } else { (e.0 + (e.1 - e.0) * ease(p), false) }
    }

    /// Reads value `id`, easing toward `target` over `ms` when the target changes.
    pub fn get(&mut self, id: u32, target: f32, ms: f32) -> f32 {
        let now = Instant::now();
        let e = self.map.entry(id).or_insert((target, target, now, 0.0));
        if self.off {
            *e = (target, target, now, 0.0);
            return target;
        }
        if e.1 != target {
            *e = (Self::value(e, now).0, target, now, ms);
        }
        let (v, done) = Self::value(e, now);
        self.active |= !done;
        v
    }

    /// Sets a value without animating.
    pub fn set(&mut self, id: u32, v: f32) {
        self.map.insert(id, (v, v, Instant::now(), 0.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_starts_fast_and_ends_on_target() {
        assert!(ease(0.0).abs() < 1e-3);
        assert!((ease(1.0) - 1.0).abs() < 1e-3);
        assert!(ease(0.25) > 0.5, "front-loaded");
        let mut last = 0.0;
        for i in 1..=20 {
            let v = ease(i as f32 / 20.0);
            assert!(v >= last);
            last = v;
        }
    }

    #[test]
    fn a_new_value_starts_at_its_target_and_reduced_motion_jumps() {
        let mut a = Anims::default();
        assert_eq!(a.get(1, 5.0, 100.0), 5.0);
        assert!(!a.active);
        a.off = true;
        assert_eq!(a.get(1, 9.0, 100.0), 9.0);
        assert!(!a.active);
    }

    #[test]
    fn a_changed_target_animates_from_where_the_value_is() {
        let mut a = Anims::default();
        a.set(1, 0.0);
        let v = a.get(1, 1.0, 10_000.0);
        assert!(v < 0.1);
        assert!(a.active);
    }
}
