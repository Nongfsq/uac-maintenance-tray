//! What the panel, the menu and setup look like. Layout follows the design canvas
//! (`docs/ux/tray-experience.md`); all sizes are logical pixels.
use crate::{
    anim::{self, Anims},
    gfx::{Align, Color, Gfx},
    i18n::Strings,
    icon::{self, Mark},
    platform::system_accent,
    policy::Status,
};

pub const PANEL_W: f32 = 360.0;
pub const SETUP_W: f32 = 440.0;
pub const MENU_W: f32 = 208.0;
pub const MENU_ITEM: f32 = 36.0;
const BAR: f32 = 56.0;
const PAD: f32 = 6.0;
const ROW: f32 = 48.0;
const SEG_W: f32 = 204.0;

const ID_OPEN: u32 = 1;
const ID_STATUS: u32 = 2;
const ID_SILENT: u32 = 3;
const ID_AUTO: u32 = 4;
const ID_THEME: u32 = 5;
const ID_LANG: u32 = 6;
const ID_SETUP_SWITCH: u32 = 7;
const ID_HOVER: u32 = 100;

pub struct Theme {
    pub tint: Color,
    pub t1: Color,
    pub t2: Color,
    pub t3: Color,
    pub sel: Color,
    pub well: Color,
    pub well2: Color,
    pub raise: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub on_danger: Color,
}

impl Theme {
    /// frun's tokens, with the system accent when Windows has one.
    pub fn new(dark: bool) -> Self {
        let accent = system_accent(dark);
        if dark {
            Self {
                tint: Color::rgb(0x202020).a(0.50),
                t1: Color::white(0.96),
                t2: Color::white(0.66),
                t3: Color::white(0.58),
                sel: Color::white(0.09),
                well: Color::white(0.08),
                well2: Color::white(0.15),
                raise: Color::white(0.17),
                accent: accent.unwrap_or(Color::rgb(0x4CC2FF)),
                on_accent: Color::rgb(0x06202E),
                danger: Color::rgb(0xFF99A4),
                on_danger: Color::rgb(0x3A0A10),
            }
        } else {
            Self {
                tint: Color::rgb(0xF6F6F6).a(0.55),
                t1: Color::black(0.90),
                t2: Color::black(0.64),
                t3: Color::black(0.60),
                sel: Color::black(0.06),
                well: Color::black(0.055),
                well2: Color::black(0.13),
                raise: Color::white(1.0),
                accent: accent.unwrap_or(Color::rgb(0x005FB8)),
                on_accent: Color::white(1.0),
                danger: Color::rgb(0xC42B1C),
                on_danger: Color::white(1.0),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Silent,
    Autostart,
    Theme(u8),
    Lang(u8),
    AskUninstall,
    Cancel,
    Uninstall,
    Quit,
    Install,
    SetupSwitch,
    SetupCancel,
    SetupDone,
}

pub struct Hot {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub act: Act,
}

/// Interaction state shared by the screens: clickable areas of the last frame, the one
/// under the pointer, and the one with keyboard focus.
#[derive(Default)]
pub struct View {
    pub hots: Vec<Hot>,
    pub hover: Option<Act>,
    pub focus: Option<Act>,
    pub anims: Anims,
}

impl View {
    pub fn hit(&self, x: f32, y: f32) -> Option<Act> {
        self.hots.iter().find(|h| x >= h.x && x < h.x + h.w && y >= h.y && y < h.y + h.h).map(|h| h.act)
    }

    /// Moves keyboard focus to the next (or previous) clickable area.
    pub fn tab(&mut self, back: bool) {
        let n = self.hots.len();
        if n == 0 {
            return;
        }
        let at = self.focus.and_then(|f| self.hots.iter().position(|h| h.act == f));
        let next = match at {
            None if back => n - 1,
            None => 0,
            Some(i) if back => (i + n - 1) % n,
            Some(i) => (i + 1) % n,
        };
        self.focus = Some(self.hots[next].act);
    }

    pub fn opened(&mut self, reduced: bool) {
        self.anims.off = reduced;
        self.anims.set(ID_OPEN, 0.0);
        self.focus = None;
        self.hover = None;
    }

    pub fn status_changed(&mut self) {
        self.anims.set(ID_STATUS, 0.0);
    }

    #[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
    fn hot(&mut self, x: f32, y: f32, w: f32, h: f32, act: Act, g: &Gfx, th: &Theme) {
        self.hots.push(Hot { x, y, w, h, act });
        if self.focus == Some(act) {
            g.outline(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 6.0, 2.0, th.accent);
        }
    }

    #[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
    fn hover_fill(&mut self, i: u32, x: f32, y: f32, w: f32, h: f32, act: Act, g: &Gfx, th: &Theme) {
        let t = self.anims.get(ID_HOVER + i, (self.hover == Some(act)) as u32 as f32, anim::HOVER);
        if t > 0.0 {
            g.fill(x, y, w, h, 6.0, th.sel.a(t));
        }
    }
}

/// The shield glyph at (`x`, `y`), `size` wide.
#[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
pub fn glyph(g: &Gfx, x: f32, y: f32, size: f32, fill: Option<Color>, stroke: Color, ink: Color, mark: Option<Mark>) {
    let k = size / 24.0;
    let tr = |pts: Vec<(f32, f32)>| -> Vec<(f32, f32)> { pts.into_iter().map(|(a, b)| (x + a * k, y + b * k)).collect() };
    g.path(&tr(icon::shield_path()), fill, 1.8 * k, fill.unwrap_or(stroke));
    if let Some(m) = mark {
        for line in icon::mark_lines(m) {
            let mut pts = tr(line);
            if pts.len() == 2 && pts[0] == pts[1] {
                pts[1].1 += 0.01;
            }
            g.path(&pts, None, 1.8 * k, ink);
        }
    }
}

fn check(g: &Gfx, x: f32, y: f32, c: Color) {
    g.path(&[(x, y + 5.5), (x + 4.5, y + 10.0), (x + 14.0, y)], None, 2.0, c);
}

fn switch(g: &mut Gfx, view: &mut View, th: &Theme, id: u32, right: f32, cy: f32, on: bool) {
    let t = view.anims.get(id, on as u32 as f32, anim::SWITCH);
    let x = right - 40.0;
    g.fill(x, cy - 12.0, 40.0, 24.0, 12.0, th.well2.mix(th.accent, t));
    g.circle(x + 12.0 + 16.0 * t, cy, 9.0, th.t2.mix(th.on_accent, t));
}

#[expect(clippy::too_many_arguments, reason = "a segmented control takes its place, options and action; bundling them only moves the list")]
fn seg(g: &mut Gfx, view: &mut View, th: &Theme, id: u32, x: f32, y: f32, labels: [&str; 3], current: u8, act: fn(u8) -> Act) {
    let each = (SEG_W - 6.0) / 3.0;
    let at = view.anims.get(id, current as f32, anim::SEGMENT);
    g.fill(x, y, SEG_W, 34.0, 10.0, th.well);
    g.fill(x + 3.0 + at * each, y + 3.0, each, 28.0, 7.0, th.raise);
    for (i, label) in labels.iter().enumerate() {
        let lx = x + 3.0 + i as f32 * each;
        g.text(label, lx + 2.0, y, each - 4.0, 34.0, 13.0, if i as u8 == current { th.t1 } else { th.t2 }, Align::Center);
        view.hot(lx, y + 3.0, each, 28.0, act(i as u8), g, th);
    }
}

#[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
fn button(g: &mut Gfx, view: &mut View, th: &Theme, right: f32, y: f32, label: &str, bg: Color, fg: Color, act: Act) -> f32 {
    let w = g.measure(label, 13.0) + 28.0;
    let x = right - w;
    g.fill(x, y, w, 32.0, 6.0, bg);
    g.text(label, x, y, w, 32.0, 13.0, fg, Align::Center);
    view.hot(x, y, w, 32.0, act, g, th);
    x
}

const CARD: f32 = 64.0;
const CONFIRM: f32 = 88.0;
const FOOTER: f32 = 48.0;

/// Everything the panel shows. Words are kept to labels: the state is read from the glyph,
/// its colour and one short line.
pub struct Panel<'a> {
    pub s: &'a Strings,
    pub status: Status,
    pub error: bool,
    pub silent: bool,
    pub autostart: bool,
    pub theme: u8,
    pub lang: u8,
    pub confirm: bool,
}

impl Panel<'_> {
    pub fn height(&self) -> f32 {
        BAR + CARD + PAD + 4.0 * ROW + PAD + 1.0 + if self.confirm { CONFIRM } else { FOOTER }
    }

    pub fn draw(&self, g: &mut Gfx, view: &mut View, th: &Theme) {
        let s = self.s;
        let w = PANEL_W;
        view.hots.clear();
        let open = view.anims.get(ID_OPEN, 1.0, anim::OPEN);
        g.fill(0.0, 0.0, w, self.height() + 2.0, 0.0, th.tint);
        g.layer(open, 0.0, 8.0 * (1.0 - open));

        glyph(g, 16.0, 17.0, 22.0, None, th.accent, th.accent, None);
        g.title(&s.app_name, 48.0, 0.0, w - 64.0, BAR, 14.0, th.t1);

        // Status card: glyph and one line; cross-fades with a short slide on change.
        g.fill(PAD, BAR, w - 2.0 * PAD, CARD, 8.0, th.well);
        let t = view.anims.get(ID_STATUS, 1.0, anim::STATUS);
        g.layer(open * t, 8.0 * (1.0 - t), 8.0 * (1.0 - open));
        let (label, mark) = match self.status {
            Status::Silent => (&s.status_silent, Mark::Bolt),
            Status::Prompting => (&s.status_prompt, Mark::Dot),
            Status::ChangedElsewhere => (&s.status_changed, Mark::Bang),
            Status::UacOff => (&s.status_uac_off, Mark::Slash),
        };
        let (badge, stroke, ink, text) = match self.status {
            _ if self.error => (th.well2, th.danger, th.danger, th.danger),
            Status::Silent => (th.accent, th.on_accent, th.on_accent, th.t1),
            Status::ChangedElsewhere => (th.well2, th.danger, th.danger, th.danger),
            _ => (th.well2, th.t2, th.t2, th.t1),
        };
        let (bx, cy) = (PAD + 14.0, BAR + CARD / 2.0);
        g.circle(bx + 18.0, cy, 18.0, badge);
        glyph(g, bx + 8.0, cy - 10.0, 20.0, None, stroke, ink, Some(if self.error { Mark::Bang } else { mark }));
        let label = if self.error { &s.status_error } else { label };
        g.title(label, bx + 50.0, BAR, w - bx - 50.0 - PAD - 14.0, CARD, 15.0, text);
        g.layer(open, 0.0, 8.0 * (1.0 - open));

        let mut y = BAR + CARD + PAD;
        let rows = [(Act::Silent, &s.row_silent, self.silent, ID_SILENT), (Act::Autostart, &s.row_autostart, self.autostart, ID_AUTO)];
        for (i, (act, label, on, id)) in rows.into_iter().enumerate() {
            let enabled = act != Act::Silent || self.status != Status::UacOff;
            view.hover_fill(i as u32, PAD, y, w - 2.0 * PAD, ROW, act, g, th);
            g.text(label, 16.0, y, w - 90.0, ROW, 14.0, if enabled { th.t1 } else { th.t3 }, Align::Left);
            switch(g, view, th, id, w - 16.0, y + ROW / 2.0, on);
            if enabled {
                view.hot(PAD, y, w - 2.0 * PAD, ROW, act, g, th);
            }
            y += ROW;
        }
        g.text(&s.row_theme, 16.0, y, 120.0, ROW, 14.0, th.t1, Align::Left);
        seg(g, view, th, ID_THEME, w - 16.0 - SEG_W, y + 7.0, [&s.theme_system, &s.theme_light, &s.theme_dark], self.theme, Act::Theme);
        y += ROW;
        g.text(&s.row_language, 16.0, y, 120.0, ROW, 14.0, th.t1, Align::Left);
        seg(g, view, th, ID_LANG, w - 16.0 - SEG_W, y + 7.0, [&s.lang_auto, &s.lang_en, &s.lang_zh], self.lang, Act::Lang);
        y += ROW + PAD;
        g.fill(16.0, y, w - 32.0, 1.0, 0.0, th.well2);
        y += 1.0;

        if self.confirm {
            g.text(&s.uninstall_confirm, 16.0, y + 10.0, w - 32.0, 24.0, 13.0, th.danger, Align::Left);
            let x = button(g, view, th, w - 16.0, y + 44.0, &s.uninstall, th.danger, th.on_danger, Act::Uninstall);
            button(g, view, th, x - 8.0, y + 44.0, &s.cancel, th.well2, th.t1, Act::Cancel);
        } else {
            let uw = g.measure(&s.uninstall_dots, 13.0) + 20.0;
            view.hover_fill(10, 8.0, y + 8.0, uw, 32.0, Act::AskUninstall, g, th);
            g.text(&s.uninstall_dots, 8.0, y + 8.0, uw, 32.0, 13.0, th.danger, Align::Center);
            view.hot(8.0, y + 8.0, uw, 32.0, Act::AskUninstall, g, th);
            let qw = g.measure(&s.quit, 13.0) + 20.0;
            view.hover_fill(11, w - 8.0 - qw, y + 8.0, qw, 32.0, Act::Quit, g, th);
            g.text(&s.quit, w - 8.0 - qw, y + 8.0, qw, 32.0, 13.0, th.t2, Align::Center);
            view.hot(w - 8.0 - qw, y + 8.0, qw, 32.0, Act::Quit, g, th);
        }
        g.layer(1.0, 0.0, 0.0);
    }
}

/// The right-click menu: open, the silent switch as a check item, quit.
pub fn draw_menu(g: &mut Gfx, th: &Theme, s: &Strings, sel: usize, silent: bool) {
    let items = [&s.menu_open, &s.row_silent, &s.quit];
    g.fill(0.0, 0.0, MENU_W, items.len() as f32 * MENU_ITEM + 14.0, 0.0, th.tint);
    for (i, label) in items.iter().enumerate() {
        let y = 6.0 + i as f32 * MENU_ITEM;
        if i == sel {
            g.fill(6.0, y, MENU_W - 12.0, MENU_ITEM, 6.0, th.sel);
        }
        g.text(label, 16.0, y, MENU_W - 56.0, MENU_ITEM, 14.0, th.t1, Align::Left);
        if i == 1 && silent {
            check(g, MENU_W - 32.0, y + 13.0, th.accent);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Form,
    Waiting,
    Done,
}

/// Everything setup shows.
pub struct Setup<'a> {
    pub s: &'a Strings,
    pub update: bool,
    pub phase: Phase,
    pub silent: bool,
    pub can_install: bool,
    /// One line in danger colour: declined, failed, or not an administrator.
    pub message: Option<String>,
    /// Spinner turn, 0..1.
    pub spin: f32,
}

const ITEM: f32 = 36.0;

impl Setup<'_> {
    pub fn height(&self) -> f32 {
        match self.phase {
            Phase::Form => {
                let warn = if self.silent { 24.0 } else { 0.0 };
                let msg = if self.message.is_some() { 26.0 } else { 0.0 };
                BAR + 2.0 * ITEM + 8.0 + ROW + warn + msg + 16.0 + 34.0 + 20.0
            }
            Phase::Waiting => BAR + 60.0,
            Phase::Done => BAR + 60.0 + 34.0 + 20.0,
        }
    }

    pub fn draw(&self, g: &mut Gfx, view: &mut View, th: &Theme) {
        let s = self.s;
        let w = SETUP_W;
        view.hots.clear();
        let open = view.anims.get(ID_OPEN, 1.0, anim::OPEN);
        let h = self.height();
        g.fill(0.0, 0.0, w, h + 2.0, 0.0, th.tint);
        g.layer(open, 0.0, 8.0 * (1.0 - open));
        glyph(g, 20.0, 17.0, 22.0, None, th.accent, th.accent, None);
        g.title(if self.update { &s.update_title } else { &s.setup_title }, 52.0, 0.0, w - 72.0, BAR, 15.0, th.t1);
        let mut y = BAR;
        match self.phase {
            Phase::Form => {
                let ix = 22.0;
                // Folder.
                g.path(&[(ix + 1.0, y + 12.0), (ix + 15.0, y + 12.0), (ix + 15.0, y + 25.0), (ix + 1.0, y + 25.0), (ix + 1.0, y + 12.0)], None, 1.6, th.t2);
                g.path(&[(ix + 1.0, y + 12.0), (ix + 1.0, y + 10.0), (ix + 6.0, y + 10.0), (ix + 8.0, y + 12.0)], None, 1.6, th.t2);
                g.text(&s.setup_item_folder, 52.0, y, w - 72.0, ITEM, 14.0, th.t1, Align::Left);
                y += ITEM;
                // Power: a ring open at the top.
                let ring: Vec<(f32, f32)> =
                    (0..=20).map(|k| (40.0 + k as f32 * 14.0f32).to_radians()).map(|a| (ix + 8.0 + 6.5 * a.sin(), y + 19.0 - 6.5 * a.cos())).collect();
                g.path(&ring, None, 1.6, th.t2);
                g.path(&[(ix + 8.0, y + 10.0), (ix + 8.0, y + 17.0)], None, 1.6, th.t2);
                g.text(&s.setup_item_logon, 52.0, y, w - 72.0, ITEM, 14.0, th.t1, Align::Left);
                y += ITEM + 8.0;

                view.hover_fill(0, 20.0, y, w - 40.0, ROW, Act::SetupSwitch, g, th);
                g.fill(20.0, y, w - 40.0, ROW, 6.0, th.well);
                glyph(g, 32.0, y + 15.0, 18.0, None, th.t2, th.t2, Some(Mark::Bolt));
                g.text(&s.setup_switch, 60.0, y, w - 140.0, ROW, 14.0, th.t1, Align::Left);
                switch(g, view, th, ID_SETUP_SWITCH, w - 32.0, y + ROW / 2.0, self.silent);
                view.hot(20.0, y, w - 40.0, ROW, Act::SetupSwitch, g, th);
                y += ROW;
                if self.silent {
                    g.text(&s.setup_warning, 22.0, y + 4.0, w - 44.0, 20.0, 12.0, th.t3, Align::Left);
                    y += 24.0;
                }
                if let Some(m) = &self.message {
                    g.text(m, 22.0, y + 6.0, w - 44.0, 20.0, 12.0, th.danger, Align::Left);
                    y += 26.0;
                }
                y += 16.0;
                let install = if self.update { &s.setup_update } else { &s.setup_install };
                let bw = g.measure(install, 13.0) + 50.0;
                let bx = w - 20.0 - bw;
                g.fill(bx, y, bw, 34.0, 6.0, if self.can_install { th.accent } else { th.accent.a(0.35) });
                glyph(g, bx + 14.0, y + 10.0, 14.0, None, th.on_accent, th.on_accent, None);
                g.text(install, bx + 34.0, y, bw - 44.0, 34.0, 13.0, th.on_accent, Align::Left);
                if self.can_install {
                    view.hot(bx, y, bw, 34.0, Act::Install, g, th);
                }
                button(g, view, th, bx - 8.0, y + 1.0, &s.cancel, th.well2, th.t1, Act::SetupCancel);
            }
            Phase::Waiting => {
                let (cx, cy) = (32.0, y + 26.0);
                g.rotated(self.spin * std::f32::consts::TAU, cx, cy, |g| g.arc(cx, cy, 9.0, 2.0, th.accent));
                g.text(&s.setup_waiting, 56.0, y + 6.0, w - 76.0, 40.0, 14.0, th.t1, Align::Left);
            }
            Phase::Done => {
                g.circle(38.0, y + 26.0, 18.0, th.accent);
                check(g, 31.0, y + 21.0, th.on_accent);
                g.title(&s.setup_done, 68.0, y + 6.0, w - 88.0, 40.0, 15.0, th.t1);
                let by = h - 54.0;
                let bw = g.measure(&s.setup_done_button, 13.0) + 32.0;
                g.fill(w - 20.0 - bw, by, bw, 34.0, 6.0, th.accent);
                g.text(&s.setup_done_button, w - 20.0 - bw, by, bw, 34.0, 13.0, th.on_accent, Align::Center);
                view.hot(w - 20.0 - bw, by, bw, 34.0, Act::SetupDone, g, th);
            }
        }
        g.layer(1.0, 0.0, 0.0);
    }
}

#[cfg(test)]
mod tests {
    //! Renders every surface offscreen, in both themes and languages, to
    //! `target/ui-shots/*.png`, so layout can be checked without a screen.
    use super::*;
    use crate::i18n;
    use windows::Win32::{Graphics::Imaging::*, System::Com::*};
    use windows::core::*;

    struct Shot {
        wic: IWICImagingFactory,
        g: Gfx,
    }

    impl Shot {
        fn new() -> Self {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                Self { wic: CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap(), g: Gfx::new().unwrap() }
            }
        }

        /// Draws at 2x into a bitmap over an opaque stand-in for the backdrop and saves it.
        /// Returns how many pixels differ from the backdrop.
        fn save(&mut self, name: &str, w: f32, h: f32, dark: bool, draw: impl FnOnce(&mut Gfx)) -> usize {
            const K: f32 = 2.0;
            let (pw, ph) = ((w * K) as u32, (h * K) as u32);
            unsafe {
                let bmp = self.wic.CreateBitmap(pw, ph, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad).unwrap();
                self.g.k = K;
                let back = if dark { Color::rgb(0x1C1C1C) } else { Color::rgb(0xEEEEEE) };
                self.g.begin_bitmap(&bmp, back).unwrap();
                draw(&mut self.g);
                self.g.end();
                self.g.release();

                let mut px = vec![0u8; (pw * ph * 4) as usize];
                bmp.CopyPixels(std::ptr::null(), pw * 4, &mut px).unwrap();
                let b = back.rgba8();
                let changed = px.chunks(4).filter(|p| (p[2], p[1], p[0]) != (b[0], b[1], b[2])).count();

                let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/ui-shots");
                std::fs::create_dir_all(&dir).unwrap();
                let path = HSTRING::from(dir.join(format!("{name}.png")).as_os_str());
                let stream = self.wic.CreateStream().unwrap();
                stream.InitializeFromFilename(&path, 0x4000_0000).unwrap(); // GENERIC_WRITE
                let enc = self.wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).unwrap();
                enc.Initialize(&stream, WICBitmapEncoderNoCache).unwrap();
                let mut frame = None;
                enc.CreateNewFrame(&mut frame, std::ptr::null_mut()).unwrap();
                let frame = frame.unwrap();
                frame.Initialize(None).unwrap();
                frame.WriteSource(&bmp, std::ptr::null()).unwrap();
                frame.Commit().unwrap();
                enc.Commit().unwrap();
                changed
            }
        }
    }

    fn view() -> View {
        let mut v = View::default();
        v.opened(true);
        v
    }

    #[test]
    fn every_surface_renders_in_both_themes_and_languages() {
        let mut shot = Shot::new();
        for lang in ["en", "zh-CN"] {
            let s = i18n::load(lang);
            for dark in [true, false] {
                let th = Theme::new(dark);
                let tag = format!("{lang}-{}", if dark { "dark" } else { "light" });
                let cases = [
                    ("silent", Status::Silent, false, true, false),
                    ("prompt", Status::Prompting, false, false, false),
                    ("changed", Status::ChangedElsewhere, false, false, false),
                    ("uac-off", Status::UacOff, false, false, false),
                    ("error", Status::Prompting, true, false, false),
                    ("confirm", Status::Silent, false, true, true),
                ];
                for (name, status, error, silent, confirm) in cases {
                    let p = Panel { s: &s, status, error, silent, autostart: true, theme: 0, lang: 0, confirm };
                    let mut v = view();
                    let n = shot.save(&format!("panel-{name}-{tag}"), PANEL_W, p.height(), dark, |g| p.draw(g, &mut v, &th));
                    assert!(n > 1000, "panel {name} {tag} drew almost nothing");
                    assert!(!v.hots.is_empty());
                }
                let n = shot.save(&format!("menu-{tag}"), MENU_W, 3.0 * MENU_ITEM + 14.0, dark, |g| draw_menu(g, &th, &s, 0, true));
                assert!(n > 500, "menu {tag} drew almost nothing");
                for (name, phase, silent, message) in [
                    ("form", Phase::Form, true, None),
                    ("form-off", Phase::Form, false, Some(s.setup_declined.clone())),
                    ("waiting", Phase::Waiting, true, None),
                    ("done", Phase::Done, true, None),
                ] {
                    let m = Setup { s: &s, update: false, phase, silent, can_install: true, message, spin: 0.3 };
                    let mut v = view();
                    let n = shot.save(&format!("setup-{name}-{tag}"), SETUP_W, m.height(), dark, |g| m.draw(g, &mut v, &th));
                    assert!(n > 1000, "setup {name} {tag} drew almost nothing");
                }
            }
        }
    }
}
