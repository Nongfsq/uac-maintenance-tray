//! Drawing: Direct2D + DirectWrite, as in frun. Coordinates are logical pixels; scaling
//! happens here. Text uses the Windows UI font, so the exe carries no font.
use std::collections::HashMap;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::*,
        },
        UI::WindowsAndMessaging::GetClientRect,
    },
    core::*,
};
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(pub f32, pub f32, pub f32, pub f32);

impl Color {
    pub const fn rgb(hex: u32) -> Self {
        Self(((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0, 1.0)
    }
    pub const fn white(a: f32) -> Self {
        Self(1.0, 1.0, 1.0, a)
    }
    pub const fn black(a: f32) -> Self {
        Self(0.0, 0.0, 0.0, a)
    }
    pub fn a(self, alpha: f32) -> Self {
        Self(self.0, self.1, self.2, self.3 * alpha)
    }
    pub fn mix(self, to: Self, t: f32) -> Self {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Self(l(self.0, to.0), l(self.1, to.1), l(self.2, to.2), l(self.3, to.3))
    }
    pub fn rgba8(self) -> [u8; 4] {
        [self.0, self.1, self.2, self.3].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
}

pub struct Gfx {
    d2d: ID2D1Factory,
    dw: IDWriteFactory,
    family: HSTRING,
    params: Option<IDWriteRenderingParams>,
    round: ID2D1StrokeStyle,
    dashed: ID2D1StrokeStyle,
    rt: Option<ID2D1RenderTarget>,
    brush: Option<ID2D1SolidColorBrush>,
    size: (u32, u32),
    target: isize,
    formats: HashMap<(u32, bool), IDWriteTextFormat>,
    /// Logical to physical pixels: the monitor's scale.
    pub k: f32,
    alpha: f32,
    offset: (f32, f32),
}

/// Windows 11's UI face, else Windows 10's. CJK text falls back through DirectWrite.
fn ui_family(dw: &IDWriteFactory) -> HSTRING {
    unsafe {
        let mut coll = None;
        if dw.GetSystemFontCollection(&mut coll, false).is_ok()
            && let Some(c) = coll
        {
            let (mut i, mut found) = (0u32, BOOL(0));
            if c.FindFamilyName(w!("Segoe UI Variable Text"), &mut i, &mut found).is_ok() && found.as_bool() {
                return HSTRING::from("Segoe UI Variable Text");
            }
        }
    }
    HSTRING::from("Segoe UI")
}

impl Gfx {
    pub fn new() -> Result<Self> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let round = d2d.CreateStrokeStyle(
                &D2D1_STROKE_STYLE_PROPERTIES {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    lineJoin: D2D1_LINE_JOIN_ROUND,
                    ..Default::default()
                },
                None,
            )?;
            // The dashed shield of the uninstall glyph: 2.6 on, 2.4 off at a 1.75 stroke.
            let dashed = d2d.CreateStrokeStyle(
                &D2D1_STROKE_STYLE_PROPERTIES {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    dashCap: D2D1_CAP_STYLE_ROUND,
                    lineJoin: D2D1_LINE_JOIN_ROUND,
                    dashStyle: D2D1_DASH_STYLE_CUSTOM,
                    ..Default::default()
                },
                Some(&[2.6 / 1.75, 2.4 / 1.75]),
            )?;
            // Symmetric anti-aliasing without grid fitting keeps stroke weights true to the design.
            let params = dw.CreateCustomRenderingParams(1.8, 0.5, 0.0, DWRITE_PIXEL_GEOMETRY_FLAT, DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC).ok();
            let family = ui_family(&dw);
            Ok(Self {
                d2d,
                dw,
                family,
                params,
                round,
                dashed,
                rt: None,
                brush: None,
                size: (0, 0),
                target: 0,
                formats: HashMap::new(),
                k: 1.0,
                alpha: 1.0,
                offset: (0.0, 0.0),
            })
        }
    }

    /// Starts a frame on `hwnd`, rebuilding the target after a resize or device loss.
    pub fn begin(&mut self, hwnd: HWND) -> Result<()> {
        unsafe {
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let size = (rc.right.max(1) as u32, rc.bottom.max(1) as u32);
            if self.target != hwnd.0 as isize {
                self.release();
                self.target = hwnd.0 as isize;
            }
            if self.rt.is_none() {
                let rt = self.d2d.CreateHwndRenderTarget(
                    &D2D1_RENDER_TARGET_PROPERTIES {
                        // Software rendering: this little content needs no GPU, and a hardware
                        // device would add tens of MB of resident memory.
                        r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                        pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                        dpiX: 96.0,
                        dpiY: 96.0,
                        ..Default::default()
                    },
                    &D2D1_HWND_RENDER_TARGET_PROPERTIES { hwnd, pixelSize: D2D_SIZE_U { width: size.0, height: size.1 }, ..Default::default() },
                )?;
                self.adopt(rt.cast()?)?;
                self.size = size;
            } else if let Some(rt) = &self.rt
                && size != self.size
            {
                rt.cast::<ID2D1HwndRenderTarget>()?.Resize(&D2D_SIZE_U { width: size.0, height: size.1 })?;
                self.size = size;
            }
            self.start(D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 });
            Ok(())
        }
    }

    /// Starts a frame on a WIC bitmap over `backdrop`, for rendering tests.
    #[cfg(test)]
    pub fn begin_bitmap(&mut self, bitmap: &windows::Win32::Graphics::Imaging::IWICBitmap, backdrop: Color) -> Result<()> {
        unsafe {
            self.release();
            let rt = self.d2d.CreateWicBitmapRenderTarget(
                bitmap,
                &D2D1_RENDER_TARGET_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    ..Default::default()
                },
            )?;
            self.adopt(rt)?;
            let [r, g, b, a] = [backdrop.0, backdrop.1, backdrop.2, backdrop.3];
            self.start(D2D1_COLOR_F { r, g, b, a });
            Ok(())
        }
    }

    unsafe fn adopt(&mut self, rt: ID2D1RenderTarget) -> Result<()> {
        unsafe {
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            if let Some(p) = &self.params {
                rt.SetTextRenderingParams(p);
            }
            self.brush = Some(rt.CreateSolidColorBrush(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, None)?);
            self.rt = Some(rt);
        }
        Ok(())
    }

    fn start(&mut self, clear: D2D1_COLOR_F) {
        if let Some(rt) = &self.rt {
            unsafe {
                rt.BeginDraw();
                rt.Clear(Some(&clear));
            }
        }
        self.alpha = 1.0;
        self.offset = (0.0, 0.0);
        self.apply(None);
    }
    pub fn end(&mut self) {
        unsafe {
            if let Some(rt) = &self.rt
                && rt.EndDraw(None, None).is_err()
            {
                self.release();
            }
        }
    }

    /// Drops the render target while nothing is on screen.
    pub fn release(&mut self) {
        self.rt = None;
        self.brush = None;
        self.target = 0;
    }

    /// Later drawing is multiplied by `alpha` and moved by (`dx`, `dy`).
    pub fn layer(&mut self, alpha: f32, dx: f32, dy: f32) {
        self.alpha = alpha.clamp(0.0, 1.0);
        self.offset = (dx, dy);
        self.apply(None);
    }

    fn apply(&self, rotate: Option<(f32, f32, f32)>) {
        let Some(rt) = &self.rt else { return };
        let k = self.k;
        let (ox, oy) = (self.offset.0 * k, self.offset.1 * k);
        let m = match rotate {
            None => Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: ox, M32: oy },
            Some((angle, cx, cy)) => {
                let (s, c) = angle.sin_cos();
                Matrix3x2 { M11: c * k, M12: s * k, M21: -s * k, M22: c * k, M31: (cx - cx * c + cy * s) * k + ox, M32: (cy - cx * s - cy * c) * k + oy }
            }
        };
        unsafe { rt.SetTransform(&m) };
    }

    fn brush(&self, c: Color) -> Option<&ID2D1SolidColorBrush> {
        let b = self.brush.as_ref()?;
        unsafe { b.SetColor(&D2D1_COLOR_F { r: c.0, g: c.1, b: c.2, a: c.3 * self.alpha }) };
        Some(b)
    }

    pub fn fill(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        let (Some(rt), Some(b)) = (&self.rt, self.brush(c)) else { return };
        let rect = D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h };
        unsafe {
            if r > 0.0 {
                rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, b);
            } else {
                rt.FillRectangle(&rect, b);
            }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
    pub fn outline(&self, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, c: Color) {
        let (Some(rt), Some(b)) = (&self.rt, self.brush(c)) else { return };
        let rect = D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h };
        unsafe { rt.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, b, width, &self.round) };
    }

    pub fn circle(&self, cx: f32, cy: f32, r: f32, c: Color) {
        let (Some(rt), Some(b)) = (&self.rt, self.brush(c)) else { return };
        let e = D2D1_ELLIPSE { point: Vector2 { X: cx, Y: cy }, radiusX: r, radiusY: r };
        unsafe { rt.FillEllipse(&e, b) };
    }

    fn geometry(&self, pts: &[(f32, f32)], closed: bool) -> Option<ID2D1PathGeometry> {
        if pts.len() < 2 {
            return None;
        }
        unsafe {
            let geo = self.d2d.CreatePathGeometry().ok()?;
            let sink = geo.Open().ok()?;
            sink.BeginFigure(Vector2 { X: pts[0].0, Y: pts[0].1 }, if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            for p in &pts[1..] {
                sink.AddLine(Vector2 { X: p.0, Y: p.1 });
            }
            sink.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            sink.Close().ok()?;
            Some(geo)
        }
    }

    /// A round-capped polyline.
    pub fn stroke(&self, pts: &[(f32, f32)], width: f32, c: Color, dashed: bool) {
        let (Some(rt), Some(geo)) = (&self.rt, self.geometry(pts, false)) else { return };
        if let Some(b) = self.brush(c) {
            unsafe { rt.DrawGeometry(&geo, b, width, if dashed { &self.dashed } else { &self.round }) };
        }
    }

    /// Fills a closed polygon.
    pub fn fill_poly(&self, pts: &[(f32, f32)], c: Color) {
        let (Some(rt), Some(geo)) = (&self.rt, self.geometry(pts, true)) else { return };
        if let Some(b) = self.brush(c) {
            unsafe { rt.FillGeometry(&geo, b, None) };
        }
    }
    /// Single-line text formats, by size and weight: vertically centred, ellipsis on overflow.
    fn format(&mut self, size: f32, bold: bool) -> Option<IDWriteTextFormat> {
        let key = ((size * 4.0) as u32, bold);
        if let Some(f) = self.formats.get(&key) {
            return Some(f.clone());
        }
        unsafe {
            let f = self
                .dw
                .CreateTextFormat(
                    &self.family,
                    None,
                    if bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_REGULAR },
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    // Picks Simplified Chinese glyphs in fallback; Latin text is unaffected.
                    w!("zh-CN"),
                )
                .ok()?;
            let _ = f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            if let Ok(sign) = self.dw.CreateEllipsisTrimmingSign(&f) {
                let trim = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() };
                let _ = f.SetTrimming(&trim, &sign);
            }
            self.formats.insert(key, f.clone());
            Some(f)
        }
    }

    fn layout(&mut self, s: &str, size: f32, w: f32, h: f32, bold: bool) -> Option<IDWriteTextLayout> {
        let f = self.format(size, bold)?;
        let wide: Vec<u16> = s.encode_utf16().collect();
        unsafe { self.dw.CreateTextLayout(&wide, &f, w.max(0.0), h.max(0.0)).ok() }
    }

    pub fn measure(&mut self, s: &str, size: f32, bold: bool) -> f32 {
        let Some(layout) = self.layout(s, size, 100_000.0, 100.0, bold) else { return 0.0 };
        let mut m = DWRITE_TEXT_METRICS::default();
        unsafe {
            let _ = layout.GetMetrics(&mut m);
        }
        m.widthIncludingTrailingWhitespace
    }

    /// One line in a box, centred vertically, with an ellipsis when it does not fit.
    #[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
    pub fn text(&mut self, s: &str, x: f32, y: f32, w: f32, h: f32, size: f32, c: Color, align: Align) {
        self.label(s, (x, y, w, h), size, c, align, false);
    }

    /// Like `text`, semibold and left-aligned.
    #[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
    pub fn title(&mut self, s: &str, x: f32, y: f32, w: f32, h: f32, size: f32, c: Color) {
        self.label(s, (x, y, w, h), size, c, Align::Left, true);
    }

    /// One line in a box, any weight and alignment.
    pub fn label(&mut self, s: &str, (x, y, w, h): (f32, f32, f32, f32), size: f32, c: Color, align: Align, bold: bool) {
        if w <= 0.0 || s.is_empty() {
            return;
        }
        let Some(layout) = self.layout(s, size, w, h, bold) else { return };
        unsafe {
            let _ = layout.SetTextAlignment(match align {
                Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
            });
            let (Some(rt), Some(b)) = (&self.rt, self.brush(c)) else { return };
            rt.DrawTextLayout(Vector2 { X: x, Y: y }, &layout, b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
        }
    }
}
