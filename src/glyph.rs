//! The custom glyph family: a notched shield and the marks drawn inside it, kept as the
//! design canvas's own path strings on a 24-unit grid, plus the small geometry the
//! controls need (arc-length slices, convex clipping). Pure, so it is tested without a screen.
use std::f32::consts::{PI, TAU};

pub type P = (f32, f32);

pub const SHIELD: &str = "M4.5 5.6 10.4 3.3 12 4.8 13.6 3.3 19.5 5.6V11c0 4.6-3.1 8.3-7.5 10-4.4-1.7-7.5-5.4-7.5-10Z";
/// The left half of the shield, filled for the theme row.
pub const HALF: &str = "M12 4.8 10.4 3.3 4.5 5.6V11c0 4.6 3.1 8.3 7.5 10Z";
/// A smaller shield set high, for the setup tiles that stand it on something.
pub const SMALL: &str = "M8 4.6 11.3 3.3 12 4 12.7 3.3 16 4.6V8c0 2.7-1.7 4.9-4 5.8-2.3-.9-4-3.1-4-5.8Z";
pub const PLINTH: &str = "M5 17.5h14M7.5 20.5h9";
pub const BOLT: &str = "M13.2 7.8 10.2 12.4h3.6l-3 4.6";
pub const DOT: &str = "M12 11.4a1.2 1.2 0 1 1 0 2.4 1.2 1.2 0 0 1 0-2.4Z";
pub const BANG: &str = "M12 8.6v4.4M12 16.3v.01";
pub const SLASH: &str = "M8.2 8.6l7.6 8";
pub const CHECK: &str = "M8.7 12.6l2.3 2.3 4.4-4.8";
pub const MINUS: &str = "M9.2 12.4h5.6";
pub const CROSS: &str = "M9.9 10.3l4.2 4.2M14.1 10.3l-4.2 4.2";
pub const SUNRISE: &str = "M8.6 15.4a3.4 3.4 0 0 1 6.8 0M7.6 15.4h8.8M12 9v1.6";
pub const WEN: &str = "M9 9.6h6M12 8v1.6M10 9.6c.7 2.6 2.1 4.3 4.2 5.4M14 9.6c-.7 2.6-2.1 4.3-4.2 5.4";
pub const GRID: &str = "M9.8 10.4v.01M14.2 10.4v.01M9.8 14.4v.01M14.2 14.4v.01";
pub const DIAL: &str = "M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16ZM12 12l3.6-3.6M12 4.8v.01M19.2 12v.01M12 19.2v.01M4.8 12v.01";
pub const BACK: &str = "M14.5 6c-2.9 1.6-5 3.6-6.2 6 1.2 2.4 3.3 4.4 6.2 6";
/// The small `!` inside the setup risk chip.
pub const RISK: &str = "M12 6v7M12 18v.01";

/// One subpath, flattened to a polyline. A closed one ends on its first point.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub {
    pub pts: Vec<P>,
    pub closed: bool,
}

struct Tokens<'a> {
    s: &'a [u8],
    i: usize,
}

impl Tokens<'_> {
    fn skip(&mut self) {
        while self.i < self.s.len() && matches!(self.s[self.i], b' ' | b',' | b'\n' | b'\t') {
            self.i += 1;
        }
    }

    fn command(&mut self) -> Option<u8> {
        self.skip();
        let c = *self.s.get(self.i)?;
        c.is_ascii_alphabetic().then(|| {
            self.i += 1;
            c
        })
    }

    fn number(&mut self) -> Option<f32> {
        self.skip();
        let start = self.i;
        if matches!(self.s.get(self.i), Some(b'-' | b'+')) {
            self.i += 1;
        }
        let mut dot = false;
        while let Some(&c) = self.s.get(self.i) {
            match c {
                b'0'..=b'9' => {}
                b'.' if !dot => dot = true,
                _ => break,
            }
            self.i += 1;
        }
        std::str::from_utf8(&self.s[start..self.i]).ok()?.parse().ok()
    }

    fn done(&mut self) -> bool {
        self.skip();
        self.i >= self.s.len()
    }
}

fn cubic(p0: P, p1: P, p2: P, p3: P, out: &mut Vec<P>) {
    for i in 1..=12 {
        let t = i as f32 / 12.0;
        let u = 1.0 - t;
        let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
        out.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1)));
    }
}

/// SVG's elliptical arc, from its endpoint form to points on the curve.
#[expect(clippy::too_many_arguments, reason = "the parameters are SVG's own arc command, in its order")]
fn arc(p0: P, rx: f32, ry: f32, rot: f32, large: bool, sweep: bool, p1: P, out: &mut Vec<P>) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 || p0 == p1 {
        out.push(p1);
        return;
    }
    let (s, c) = rot.to_radians().sin_cos();
    let (dx, dy) = ((p0.0 - p1.0) / 2.0, (p0.1 - p1.1) / 2.0);
    let (x1, y1) = (c * dx + s * dy, -s * dx + c * dy);
    let lam = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry);
    if lam > 1.0 {
        rx *= lam.sqrt();
        ry *= lam.sqrt();
    }
    let num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut k = (num / den).max(0.0).sqrt();
    if large == sweep {
        k = -k;
    }
    let (cx1, cy1) = (k * rx * y1 / ry, -k * ry * x1 / rx);
    let (cx, cy) = (c * cx1 - s * cy1 + (p0.0 + p1.0) / 2.0, s * cx1 + c * cy1 + (p0.1 + p1.1) / 2.0);
    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let (ux, uy) = ((x1 - cx1) / rx, (y1 - cy1) / ry);
    let t1 = angle(1.0, 0.0, ux, uy);
    let mut dt = angle(ux, uy, (-x1 - cx1) / rx, (-y1 - cy1) / ry);
    if !sweep && dt > 0.0 {
        dt -= TAU;
    } else if sweep && dt < 0.0 {
        dt += TAU;
    }
    let n = ((dt.abs() / (PI / 16.0)).ceil() as usize).max(2);
    for i in 1..=n {
        let (st, ct) = (t1 + dt * i as f32 / n as f32).sin_cos();
        out.push((cx + c * rx * ct - s * ry * st, cy + s * rx * ct + c * ry * st));
    }
    // Land exactly on the endpoint, so a closing Z meets it.
    if let Some(last) = out.last_mut() {
        *last = p1;
    }
}

/// Flattens the subset of SVG path data the glyphs use: M L H V C A Z, absolute and relative,
/// with implicit repeats.
pub fn parse(d: &str) -> Vec<Sub> {
    let mut t = Tokens { s: d.as_bytes(), i: 0 };
    let (mut subs, mut cur): (Vec<Sub>, Vec<P>) = (Vec::new(), Vec::new());
    let (mut at, mut start) = ((0.0f32, 0.0f32), (0.0f32, 0.0f32));
    let mut cmd = b'M';
    let flush = |cur: &mut Vec<P>, subs: &mut Vec<Sub>, closed: bool| {
        if cur.len() > 1 {
            subs.push(Sub { pts: std::mem::take(cur), closed });
        }
        cur.clear();
    };
    while !t.done() {
        if let Some(c) = t.command() {
            cmd = c;
        } else {
            // A number after a moveto continues as a lineto.
            cmd = match cmd {
                b'M' => b'L',
                b'm' => b'l',
                c => c,
            };
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { at } else { (0.0, 0.0) };
        let xy = |t: &mut Tokens| -> Option<P> { Some((t.number()? + base.0, t.number()? + base.1)) };
        match cmd.to_ascii_uppercase() {
            b'M' => {
                let Some(p) = xy(&mut t) else { break };
                flush(&mut cur, &mut subs, false);
                at = p;
                start = p;
                cur.push(p);
            }
            b'L' => {
                let Some(p) = xy(&mut t) else { break };
                at = p;
                cur.push(p);
            }
            b'H' => {
                let Some(x) = t.number() else { break };
                at = (x + base.0, at.1);
                cur.push(at);
            }
            b'V' => {
                let Some(y) = t.number() else { break };
                at = (at.0, y + base.1);
                cur.push(at);
            }
            b'C' => {
                let (Some(a), Some(b), Some(p)) = (xy(&mut t), xy(&mut t), xy(&mut t)) else { break };
                cubic(at, a, b, p, &mut cur);
                at = p;
            }
            b'A' => {
                let (Some(rx), Some(ry), Some(rot), Some(large), Some(sweep)) = (t.number(), t.number(), t.number(), t.number(), t.number()) else { break };
                let Some(p) = xy(&mut t) else { break };
                arc(at, rx, ry, rot, large != 0.0, sweep != 0.0, p, &mut cur);
                at = p;
            }
            b'Z' => {
                if cur.last() != Some(&start) {
                    cur.push(start);
                }
                flush(&mut cur, &mut subs, true);
                at = start;
                cur.push(start);
            }
            _ => break,
        }
    }
    flush(&mut cur, &mut subs, false);
    subs
}

pub fn length(pts: &[P]) -> f32 {
    pts.windows(2).map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt()).sum()
}

/// The stretch of `pts` from arc length `from`, `len` long. On a closed path the stretch
/// wraps past the end, so a moving window traces the outline (the setup spinner).
pub fn slice(pts: &[P], closed: bool, from: f32, len: f32) -> Vec<Vec<P>> {
    let total = length(pts);
    if total <= 0.0 || len <= 0.0 {
        return Vec::new();
    }
    let (from, len) = if closed { (from.rem_euclid(total), len.min(total)) } else { (from.clamp(0.0, total), len.min(total - from.clamp(0.0, total))) };
    let window = |a: f32, b: f32| -> Vec<P> {
        let (mut out, mut walked) = (Vec::new(), 0.0f32);
        for w in pts.windows(2) {
            let seg = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
            let (s0, s1) = (walked, walked + seg);
            walked = s1;
            if s1 < a || s0 > b || seg == 0.0 {
                continue;
            }
            let at = |s: f32| {
                let t = ((s - s0) / seg).clamp(0.0, 1.0);
                (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t)
            };
            if out.is_empty() {
                out.push(at(a.max(s0)));
            }
            out.push(at(b.min(s1)));
        }
        out
    };
    if from + len <= total { vec![window(from, from + len)] } else { vec![window(from, total), window(0.0, from + len - total)] }
}

/// A rounded rectangle as a polygon, clockwise on screen.
pub fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<P> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let corners = [(x + w - r, y + r, -PI / 2.0), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, PI / 2.0), (x + r, y + r, PI)];
    let mut pts = Vec::with_capacity(28);
    for (cx, cy, a0) in corners {
        for i in 0..=6 {
            let (s, c) = (a0 + i as f32 / 6.0 * PI / 2.0).sin_cos();
            pts.push((cx + r * c, cy + r * s));
        }
    }
    pts
}

/// The part of `subject` inside the convex polygon `clip` (Sutherland–Hodgman).
pub fn clip(subject: &[P], clip: &[P]) -> Vec<P> {
    let area: f32 = clip.iter().zip(clip.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    let side = area.signum();
    let mut out = subject.to_vec();
    for (i, &a) in clip.iter().enumerate() {
        let b = clip[(i + 1) % clip.len()];
        let inside = |p: P| ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)) * side >= 0.0;
        let cross = |p: P, q: P| {
            let (d1, d2) = ((b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0), (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0));
            let t = d1 / (d1 - d2);
            (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)
        };
        let input = std::mem::take(&mut out);
        for (j, &p) in input.iter().enumerate() {
            let q = input[(j + 1) % input.len()];
            match (inside(p), inside(q)) {
                (true, true) => out.push(q),
                (true, false) => out.push(cross(p, q)),
                (false, true) => {
                    out.push(cross(p, q));
                    out.push(q);
                }
                (false, false) => {}
            }
        }
        if out.is_empty() {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(subs: &[Sub]) -> (f32, f32, f32, f32) {
        let pts = subs.iter().flat_map(|s| s.pts.iter());
        pts.fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)))
    }

    #[test]
    fn the_shield_is_one_closed_outline_on_the_grid() {
        let s = parse(SHIELD);
        assert_eq!(s.len(), 1);
        assert!(s[0].closed);
        assert_eq!(s[0].pts.first(), s[0].pts.last());
        let (x0, y0, x1, y1) = bounds(&s);
        assert!((x0 - 4.5).abs() < 1e-3 && (x1 - 19.5).abs() < 1e-3);
        assert!((y0 - 3.3).abs() < 1e-3 && (y1 - 21.0).abs() < 1e-3);
    }

    #[test]
    fn relative_arcs_close_into_a_circle() {
        let s = parse(DOT);
        assert_eq!(s.len(), 1);
        for p in &s[0].pts {
            let r = ((p.0 - 12.0).powi(2) + (p.1 - 12.6).powi(2)).sqrt();
            assert!((r - 1.2).abs() < 0.02, "{p:?} is {r} from the centre");
        }
        let dial = parse(DIAL);
        assert_eq!(dial.len(), 6, "ring, hand and four ticks");
    }

    #[test]
    fn numbers_without_separators_and_dot_marks_parse() {
        let s = parse(BANG);
        assert_eq!(s.len(), 2);
        assert_eq!(s[1].pts.len(), 2);
        assert!((s[1].pts[1].1 - s[1].pts[0].1 - 0.01).abs() < 1e-4, "v.01 is a dot");
        let cross = parse(CROSS);
        let end = cross[1].pts[1];
        assert!((end.0 - 9.9).abs() < 1e-4 && (end.1 - 14.5).abs() < 1e-4, "relative l from 14.1,10.3 lands on 9.9,14.5");
    }

    #[test]
    fn every_glyph_parses_into_the_grid() {
        for d in [SHIELD, HALF, SMALL, PLINTH, BOLT, DOT, BANG, SLASH, CHECK, MINUS, CROSS, SUNRISE, WEN, GRID, DIAL, BACK, RISK] {
            let s = parse(d);
            assert!(!s.is_empty(), "{d}");
            let (x0, y0, x1, y1) = bounds(&s);
            assert!(x0 >= 3.0 && y0 >= 3.0 && x1 <= 21.0 && y1 <= 21.0, "{d} leaves the grid");
        }
    }

    #[test]
    fn a_slice_wraps_around_a_closed_outline() {
        let sq = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)];
        let one = slice(&sq, true, 5.0, 10.0);
        assert_eq!(one, vec![vec![(5.0, 0.0), (10.0, 0.0), (10.0, 5.0)]]);
        let two = slice(&sq, true, 35.0, 10.0);
        assert_eq!(two.len(), 2);
        assert!((length(&two[0]) + length(&two[1]) - 10.0).abs() < 1e-4);
        assert_eq!(two[1].last(), Some(&(5.0, 0.0)));
    }

    #[test]
    fn clipping_keeps_the_inside_of_a_convex_shape() {
        let rr = rounded_rect(0.0, 0.0, 36.0, 24.0, 6.0);
        // Everything right of x = 18.
        let half = clip(&rr, &[(18.0, -10.0), (100.0, -10.0), (100.0, 50.0), (18.0, 50.0)]);
        assert!(half.iter().all(|p| p.0 >= 18.0 - 1e-3));
        assert!(half.iter().any(|p| (p.0 - 36.0).abs() < 1e-3));
        assert!(clip(&rr, &[(50.0, 0.0), (60.0, 0.0), (60.0, 10.0)]).is_empty());
    }
}
