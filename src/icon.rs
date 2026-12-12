//! The tray icon, drawn at the exact pixel size Windows asks for: a shield, filled when
//! silent elevation is on, with a small mark inside for the state. Pure pixels, so it is
//! tested without a screen.

/// Shield outline on a 24-unit grid, the same path the panel draws.
fn shield() -> Vec<(f32, f32)> {
    let mut pts = vec![(12.0, 3.0), (19.0, 6.0), (19.0, 11.0)];
    let cubic = |p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), out: &mut Vec<(f32, f32)>| {
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let u = 1.0 - t;
            let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
            out.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1)));
        }
    };
    cubic((19.0, 11.0), (19.0, 15.5), (16.0, 19.2), (12.0, 21.0), &mut pts);
    cubic((12.0, 21.0), (8.0, 19.2), (5.0, 15.5), (5.0, 11.0), &mut pts);
    pts.push((5.0, 6.0));
    pts.push((12.0, 3.0));
    pts
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Bolt,
    Dot,
    Bang,
    Slash,
}

pub fn mark_lines(mark: Mark) -> Vec<Vec<(f32, f32)>> {
    match mark {
        Mark::Bolt => vec![vec![(13.0, 7.0), (10.0, 12.0), (14.0, 12.0), (11.0, 17.0)]],
        Mark::Dot => vec![vec![(12.0, 11.0), (12.0, 14.0)]],
        Mark::Bang => vec![vec![(12.0, 8.0), (12.0, 13.0)], vec![(12.0, 16.5), (12.0, 16.5)]],
        Mark::Slash => vec![vec![(7.0, 7.0), (17.0, 17.0)]],
    }
}

pub fn shield_path() -> Vec<(f32, f32)> {
    shield()
}

fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0) };
    let (x, y) = (a.0 + t * dx - p.0, a.1 + t * dy - p.1);
    (x * x + y * y).sqrt()
}

fn inside(p: (f32, f32), poly: &[(f32, f32)]) -> bool {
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
/// `fill` paints the shield's inside; strokes are drawn over it in `ink`.
pub fn render(size: u32, fill: Option<Rgba>, outline: Rgba, ink: Rgba, mark: Mark) -> Vec<u8> {
    let k = size as f32 / 24.0;
    let width = 2.0f32.max(1.25 / k) * 0.5; // half stroke in grid units, at least ~1.25 px
    let poly = shield();
    let marks = mark_lines(mark);
    let mut out = vec![0u8; (size * size * 4) as usize];
    const S: u32 = 4;
    for y in 0..size {
        for x in 0..size {
            let (mut fill_cov, mut line_cov, mut mark_cov) = (0.0f32, 0.0f32, 0.0f32);
            for sy in 0..S {
                for sx in 0..S {
                    let p = ((x as f32 + (sx as f32 + 0.5) / S as f32) / k, (y as f32 + (sy as f32 + 0.5) / S as f32) / k);
                    let on_outline = poly.windows(2).any(|w| seg_dist(p, w[0], w[1]) <= width);
                    let on_mark = marks.iter().any(|l| {
                        if l.len() == 1 || l.windows(2).all(|w| w[0] == w[1]) {
                            seg_dist(p, l[0], l[0]) <= width * 1.1
                        } else {
                            l.windows(2).any(|w| seg_dist(p, w[0], w[1]) <= width)
                        }
                    });
                    if on_mark {
                        mark_cov += 1.0;
                    } else if on_outline {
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
        assert_eq!(px(&filled, 32, 12, 11), [184, 95, 0, 255]);
        let hollow = render(32, None, [255, 255, 255, 255], [255; 4], Mark::Dot);
        assert_eq!(px(&hollow, 32, 12, 11)[3], 0);
        // The outline itself is drawn: left edge at x = 5 units, mid-height.
        assert!(px(&hollow, 32, (5.0 * 32.0 / 24.0) as u32, 12)[3] > 128);
    }

    #[test]
    fn the_mark_is_drawn_in_ink() {
        let img = render(48, Some([0, 0, 255, 255]), [0; 4], [255, 0, 0, 255], Mark::Slash);
        // Centre of the slash, (12, 12) units.
        assert_eq!(px(&img, 48, 24, 24), [0, 0, 255, 255]);
    }
}
