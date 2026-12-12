//! The bubble: what a control means, shown above it on hover or keyboard focus, so the
//! surfaces themselves carry no sentences. One small popup per process, drawn like the
//! panel and never activated.
use crate::{
    gfx::{Align, Color, Gfx},
    platform::{popup, set_dark},
};
use std::cell::RefCell;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::{ClientToScreen, GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, ValidateRect},
        UI::WindowsAndMessaging::*,
    },
    core::*,
};

const CLASS: PCWSTR = w!("UacMaintenanceTray.bubble");
const PAD_X: f32 = 10.0;
const PAD_Y: f32 = 6.0;
const LINE: f32 = 16.0;
const GAP: f32 = 8.0;
const MAX_W: f32 = 320.0;

/// What a control explains: an optional bold first line and the explanation.
#[derive(Clone, PartialEq, Debug)]
pub struct Tip {
    pub title: Option<String>,
    pub body: String,
}

impl Tip {
    pub fn body(s: &str) -> Option<Self> {
        Some(Self { title: None, body: s.to_owned() })
    }
    pub fn titled(title: &str, body: &str) -> Option<Self> {
        Some(Self { title: Some(title.to_owned()), body: body.to_owned() })
    }
}

struct Bubble {
    hwnd: HWND,
    gfx: Option<Gfx>,
    tip: Tip,
    dark: bool,
    k: f32,
    size: (f32, f32),
}

thread_local! {
    static BUBBLE: RefCell<Option<Bubble>> = const { RefCell::new(None) };
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        // Never takes the pointer from the window under it.
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let _ = BUBBLE.with(|b| b.try_borrow_mut().map(|mut b| b.as_mut().map(Bubble::paint)));
            unsafe {
                let _ = ValidateRect(Some(hwnd), None);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

impl Bubble {
    fn paint(&mut self) {
        let Some(g) = self.gfx.as_mut() else { return };
        g.k = self.k;
        if g.begin(self.hwnd).is_err() {
            return;
        }
        let (bg, fg) = if self.dark { (Color::rgb(0x2B2B2B).a(0.86), Color::white(0.92)) } else { (Color::white(0.9), Color::black(0.86)) };
        let (w, h) = self.size;
        g.fill(0.0, 0.0, w, h + 2.0, 0.0, bg);
        let mut y = PAD_Y;
        if let Some(t) = &self.tip.title {
            g.label(t, (PAD_X, y, w - 2.0 * PAD_X, LINE), 12.0, fg, Align::Left, true);
            y += LINE;
        }
        g.label(&self.tip.body, (PAD_X, y, w - 2.0 * PAD_X, LINE), 12.0, fg, Align::Left, false);
        g.end();
    }
}

/// Shows `tip` above `anchor` (client logical pixels of `owner`), or below it when the
/// screen ends above.
pub fn show(owner: HWND, anchor: (f32, f32, f32, f32), k: f32, tip: &Tip, dark: bool) {
    let placed = BUBBLE.with(|b| -> Option<(HWND, i32, i32, i32, i32)> {
        let mut b = b.try_borrow_mut().ok()?;
        if b.is_none() {
            let hwnd = popup(CLASS, Some(wndproc), true).ok()?;
            unsafe {
                let ex = GetWindowLongW(hwnd, GWL_EXSTYLE);
                SetWindowLongW(hwnd, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE.0 as i32);
            }
            *b = Some(Bubble { hwnd, gfx: None, tip: tip.clone(), dark, k, size: (0.0, 0.0) });
        }
        let b = b.as_mut()?;
        if b.gfx.is_none() {
            b.gfx = Gfx::new().ok();
        }
        let g = b.gfx.as_mut()?;
        let text_w = tip.title.as_deref().map_or(0.0, |t| g.measure(t, 12.0, true)).max(g.measure(&tip.body, 12.0, false));
        let w = (text_w.ceil() + 2.0 * PAD_X).min(MAX_W);
        let h = 2.0 * PAD_Y + LINE * if tip.title.is_some() { 2.0 } else { 1.0 };
        b.tip = tip.clone();
        b.dark = dark;
        b.k = k;
        b.size = (w, h);
        set_dark(b.hwnd, dark);

        let (ax, ay, aw, ah) = anchor;
        let mut top = POINT { x: ((ax + aw / 2.0) * k).round() as i32, y: (ay * k).round() as i32 };
        let mut bottom = POINT { x: top.x, y: ((ay + ah) * k).round() as i32 };
        unsafe {
            let _ = ClientToScreen(owner, &mut top);
            let _ = ClientToScreen(owner, &mut bottom);
        }
        let (pw, ph, gap) = ((w * k).round() as i32, (h * k).round() as i32, (GAP * k).round() as i32);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe {
            let _ = GetMonitorInfoW(MonitorFromPoint(top, MONITOR_DEFAULTTONEAREST), &mut mi);
        }
        let work = mi.rcWork;
        let x = (top.x - pw / 2).clamp(work.left + gap, (work.right - gap - pw).max(work.left));
        let y = if top.y - gap - ph >= work.top { top.y - gap - ph } else { bottom.y + gap };
        Some((b.hwnd, x, y, pw, ph))
    });
    if let Some((hwnd, x, y, w, h)) = placed {
        unsafe {
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

pub fn hide() {
    let hwnd = BUBBLE.with(|b| {
        let mut b = b.try_borrow_mut().ok()?;
        let b = b.as_mut()?;
        // Nothing on screen: drop the drawing resources.
        b.gfx = None;
        Some(b.hwnd)
    });
    if let Some(hwnd) = hwnd {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
}
