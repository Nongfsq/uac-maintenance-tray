//! The tray icon, drawn at the exact pixel size Windows asks for: the notched shield,
//! filled when silent elevation is on, with the state's mark inside. Pure pixels, so it is
//! tested without a screen.
use crate::glyph::{self, P};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Bolt,
    Dot,
    Bang,
    Slash,
}

impl Mark {
    pub fn path(self) -> &'static str {
        match self {
            Mark::Bolt => glyph::BOLT,
            Mark::Dot => glyph::DOT,
            Mark::Bang => glyph::BANG,
            Mark::Slash => glyph::SLASH,
        }
    }
}

fn seg_dist(p: P, a: P, b: P) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0) };
    let (x, y) = (a.0 + t * dx - p.0, a.1 + t * dy - p.1);
    (x * x + y * y).sqrt()
}

fn inside(p: P, poly: &[P]) -> bool {
    let mut c = false;
    for w in poly.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) {
            c = !c;
        }
    }
    c
}

/// Straight RGBA colour.
pub type Rgba = [u8; 4];

/// Draws the icon into `size`×`size` BGRA pixels with straight alpha, top row first.
/// `fill` paints the shield's inside; the mark is drawn over it in `ink`.
pub fn render(size: u32, fill: Option<Rgba>, outline: Rgba, ink: Rgba, mark: Mark) -> Vec<u8> {
    let k = size as f32 / 24.0;
    let width = 2.0f32.max(1.25 / k) * 0.5; // half stroke in grid units, at least ~1.25 px
    let poly = glyph::parse(glyph::SHIELD).remove(0).pts;
    let marks: Vec<Vec<P>> = glyph::parse(mark.path()).into_iter().map(|s| s.pts).collect();
    let mut out = vec![0u8; (size * size * 4) as usize];
    const S: u32 = 4;
    for y in 0..size {
        for x in 0..size {
            let (mut fill_cov, mut line_cov, mut mark_cov) = (0.0f32, 0.0f32, 0.0f32);
            for sy in 0..S {
                for sx in 0..S {
                    let p = ((x as f32 + (sx as f32 + 0.5) / S as f32) / k, (y as f32 + (sy as f32 + 0.5) / S as f32) / k);
                    if marks.iter().any(|l| l.windows(2).any(|w| seg_dist(p, w[0], w[1]) <= width)) {
                        mark_cov += 1.0;
                    } else if poly.windows(2).any(|w| seg_dist(p, w[0], w[1]) <= width) {
                        line_cov += 1.0;
                    } else if fill.is_some() && inside(p, &poly) {
                        fill_cov += 1.0;
                    }
                }
            }
            let n = (S * S) as f32;
            let layers: [(Rgba, f32); 3] = [(fill.unwrap_or([0; 4]), fill_cov / n), (fill.unwrap_or(outline), line_cov / n), (ink, mark_cov / n)];
            // Coverage-weighted colour; layers never overlap within one sample.
            let (mut r, mut g, mut b, mut a) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for (c, cov) in layers {
                let w = cov * c[3] as f32 / 255.0;
                r += c[0] as f32 * w;
                g += c[1] as f32 * w;
                b += c[2] as f32 * w;
                a += w;
            }
            let i = ((y * size + x) * 4) as usize;
            if a > 0.0 {
                out[i] = (b / a).round() as u8;
                out[i + 1] = (g / a).round() as u8;
                out[i + 2] = (r / a).round() as u8;
                out[i + 3] = (a.min(1.0) * 255.0).round() as u8;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(img: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * size + x) * 4) as usize;
        [img[i], img[i + 1], img[i + 2], img[i + 3]]
    }

    #[test]
    fn corners_stay_transparent() {
        let img = render(16, Some([0, 95, 184, 255]), [255; 4], [255; 4], Mark::Bolt);
        assert_eq!(img.len(), 16 * 16 * 4);
        for (x, y) in [(0, 0), (15, 0), (0, 15), (15, 15)] {
            assert_eq!(px(&img, 16, x, y)[3], 0, "corner {x},{y}");
        }
    }

    #[test]
    fn a_filled_shield_is_opaque_inside_and_an_outline_is_hollow() {
        let filled = render(32, Some([0, 95, 184, 255]), [0; 4], [255; 4], Mark::Dot);
        // Upper left of the mark, well inside the shield: fill colour, stored as BGRA.
        assert_eq!(px(&filled, 32, 11, 11), [184, 95, 0, 255]);
        let hollow = render(32, None, [255, 255, 255, 255], [255; 4], Mark::Dot);
        assert_eq!(px(&hollow, 32, 11, 11)[3], 0);
        // The outline itself is drawn: left edge at x = 4.5 units, mid-height.
        assert!(px(&hollow, 32, (4.5 * 32.0 / 24.0) as u32, 12)[3] > 128);
    }

    #[test]
    fn the_mark_is_drawn_in_ink() {
        let img = render(48, Some([0, 0, 255, 255]), [0; 4], [255, 0, 0, 255], Mark::Slash);
        // Middle of the slash, (12, 12.6) units.
        assert_eq!(px(&img, 48, 23, 24), [0, 0, 255, 255]);
    }
}
