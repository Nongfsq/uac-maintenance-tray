//! What the panel, the menu and setup look like: the shield-controls design on the canvas
//! (`docs/ux/tray-experience.md`). Every state is a control, not a sentence; what a control
//! means is in its bubble. All sizes are logical pixels.
use crate::{
    anim::{self, Anims},
    bubble::Tip,
    gfx::{Align, Color, Gfx},
    glyph::{self, P},
    i18n::Strings,
    platform::system_accent,
    policy::Status,
};
use std::f32::consts::{SQRT_2, TAU};

pub const PANEL_W: f32 = 360.0;
pub const SETUP_W: f32 = 440.0;
pub const SETUP_H: f32 = 264.0;
pub const MENU_W: f32 = 208.0;
pub const MENU_ITEM: f32 = 36.0;
pub const MENU_PAD: f32 = 4.0;

/// The panel grid: 16 inset, the icon column centred at 28, text from 52, rows of 48.
const INSET: f32 = 16.0;
const TEXT_X: f32 = 52.0;
const ROW: f32 = 48.0;
const HEADER: f32 = 56.0;
const RIGHT: f32 = PANEL_W - INSET;
const MAIN_H: f32 = 96.0;
const SETTINGS_H: f32 = HEADER + 4.0 * ROW + 8.0 + 1.0 + 56.0;

const ID_OPEN: u32 = 1;
const ID_STATUS: u32 = 2;
const ID_KNOB: u32 = 3;
const ID_AUTO: u32 = 4;
const ID_PAGE: u32 = 5;
const ID_RAIL: u32 = 6;
const ID_SHAKE: u32 = 7;
const ID_CHECK: u32 = 8;
const ID_TILE: u32 = 9;
const ID_NUDGE: u32 = 10;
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
    pub accent_soft: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub on_danger: Color,
}

impl Theme {
    /// frun's tokens, with the system accent when Windows has one.
    pub fn new(dark: bool) -> Self {
        let accent = system_accent(dark);
        if dark {
            let accent = accent.unwrap_or(Color::rgb(0x4CC2FF));
            Self {
                tint: Color::rgb(0x202020).a(0.50),
                t1: Color::white(0.96),
                t2: Color::white(0.66),
                t3: Color::white(0.46),
                sel: Color::white(0.09),
                well: Color::white(0.08),
                well2: Color::white(0.15),
                raise: Color::white(0.17),
                accent,
                accent_soft: accent.a(0.16),
                on_accent: Color::rgb(0x06202E),
                danger: Color::rgb(0xFF99A4),
                on_danger: Color::rgb(0x3A0A10),
            }
        } else {
            let accent = accent.unwrap_or(Color::rgb(0x005FB8));
            Self {
                tint: Color::rgb(0xF6F6F6).a(0.55),
                t1: Color::black(0.90),
                t2: Color::black(0.64),
                t3: Color::black(0.42),
                sel: Color::black(0.06),
                well: Color::black(0.055),
                well2: Color::black(0.13),
                raise: Color::white(1.0),
                accent,
                accent_soft: accent.a(0.12),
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
    Settings,
    Back,
    Autostart,
    Theme(u8),
    Lang(u8),
    /// Explains itself in a bubble and does nothing when pressed.
    Info(u8),
    AskUninstall,
    Cancel,
    Uninstall,
    Quit,
    SetupSwitch,
    Install,
}

type Rect = (f32, f32, f32, f32);

pub struct Hot {
    pub rect: Rect,
    pub act: Act,
    pub tip: Option<Tip>,
    /// Where the bubble points.
    pub anchor: Rect,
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
        self.hots.iter().find(|h| x >= h.rect.0 && x < h.rect.0 + h.rect.2 && y >= h.rect.1 && y < h.rect.1 + h.rect.3).map(|h| h.act)
    }

    /// Moves keyboard focus to the next (or previous) control.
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

    /// The bubble to show: the control under the pointer, else the focused one.
    pub fn tip(&self) -> Option<(&Tip, Rect)> {
        let find = |a: Option<Act>| self.hots.iter().find(|h| Some(h.act) == a).and_then(|h| h.tip.as_ref().map(|t| (t, h.anchor)));
        find(self.hover).or_else(|| find(self.focus))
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

    pub fn page_changed(&mut self) {
        self.anims.set(ID_PAGE, 0.0);
        self.focus = None;
        self.hover = None;
    }

    /// The install rail shakes once: Windows said no.
    pub fn shake(&mut self) {
        self.anims.set(ID_SHAKE, 0.0);
    }

    #[expect(clippy::too_many_arguments, reason = "a control takes its box, corner, action and bubble; bundling them only moves the list to every call site")]
    fn add(&mut self, g: &Gfx, th: &Theme, rect: Rect, r: f32, act: Act, tip: Option<Tip>, anchor: Rect) {
        if self.focus == Some(act) {
            let (x, y, w, h) = rect;
            g.outline(x - 3.0, y - 3.0, w + 6.0, h + 6.0, r + 3.0, 2.0, th.accent);
        }
        self.hots.push(Hot { rect, act, tip, anchor });
    }

    fn hovered(&mut self, i: u32, act: Act) -> f32 {
        self.anims.get(ID_HOVER + i, (self.hover == Some(act)) as u32 as f32, anim::HOVER)
    }
}

// ---------- drawing helpers ----------

/// Path data `d` from the glyph family at (`x`, `y`), `size` wide, stroked `width` grid units.
#[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
fn draw(g: &Gfx, d: &str, x: f32, y: f32, size: f32, width: f32, c: Color, dashed: bool) {
    let k = size / 24.0;
    for s in glyph::parse(d) {
        let pts: Vec<P> = s.pts.iter().map(|p| (x + p.0 * k, y + p.1 * k)).collect();
        g.stroke(&pts, width * k, c, dashed);
    }
}

fn fill_glyph(g: &Gfx, d: &str, x: f32, y: f32, size: f32, c: Color) {
    let k = size / 24.0;
    for s in glyph::parse(d).into_iter().filter(|s| s.closed) {
        let pts: Vec<P> = s.pts.iter().map(|p| (x + p.0 * k, y + p.1 * k)).collect();
        g.fill_poly(&pts, c);
    }
}

/// The shield with an optional mark: the unit every glyph in the product is built from.
#[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
fn shield(g: &Gfx, x: f32, y: f32, size: f32, width: f32, c: Color, fill: Option<Color>, mark: Option<&str>, ink: Color) {
    if let Some(f) = fill {
        fill_glyph(g, glyph::SHIELD, x, y, size, f);
    }
    draw(g, glyph::SHIELD, x, y, size, width, c, false);
    if let Some(m) = mark {
        draw(g, m, x, y, size, width, ink, false);
    }
}

/// A ring drawn inside the edge of a rounded box, as CSS's inset box-shadow.
#[expect(clippy::too_many_arguments, reason = "a drawing call takes its box, style and colour; bundling them only moves the list to every call site")]
fn inset(g: &Gfx, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, c: Color) {
    g.outline(x + width / 2.0, y + width / 2.0, w - width, h - width, (r - width / 2.0).max(0.0), width, c);
}

/// Diagonal bands, 6 on and 6 off, inside a rounded box: a control that cannot act.
fn hatch(g: &Gfx, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let outline = glyph::rounded_rect(x, y, w, h, r);
    let (y0, y1) = (y - 1.0, y + h + 1.0);
    let mut u = ((x + y) / SQRT_2 / 12.0).floor() * 12.0;
    while u < (x + w + y + h) / SQRT_2 {
        let (c1, c2) = (u * SQRT_2, (u + 6.0) * SQRT_2);
        let band = glyph::clip(&[(c1 - y0, y0), (c2 - y0, y0), (c2 - y1, y1), (c1 - y1, y1)], &outline);
        if band.len() > 2 {
            g.fill_poly(&band, c);
        }
        u += 12.0;
    }
}

/// A 32 square icon button with a hover fill.
#[expect(clippy::too_many_arguments, reason = "a control takes its box, glyph, colour and bubble; bundling them only moves the list to every call site")]
fn icon_button(g: &mut Gfx, view: &mut View, th: &Theme, hover_id: u32, x: f32, y: f32, act: Act, paint: impl FnOnce(&Gfx, f32, f32), tip: Option<Tip>) {
    let hv = view.hovered(hover_id, act);
    if hv > 0.0 {
        g.fill(x, y, 32.0, 32.0, 8.0, th.sel.a(hv));
    }
    paint(g, x + 6.0, y + 6.0);
    view.add(g, th, (x, y, 32.0, 32.0), 8.0, act, tip, (x, y, 32.0, 32.0));
}

/// The selection ring of a chip: an accent ring 2 outside its edge, or a quiet inset line.
fn chip_ring(g: &Gfx, th: &Theme, x: f32, y: f32, on: bool) {
    if on {
        g.outline(x - 3.0, y - 3.0, 42.0, 30.0, 9.0, 2.0, th.accent);
    } else {
        inset(g, x, y, 36.0, 24.0, 6.0, 1.0, th.t3);
    }
}

// ---------- panel ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Main,
    Settings,
}

/// Everything the panel shows.
pub struct Panel<'a> {
    pub s: &'a Strings,
    pub status: Status,
    pub error: bool,
    pub autostart: bool,
    pub theme: u8,
    pub lang: u8,
    pub page: Page,
    pub confirm: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    On,
    Off,
    Danger,
    Inert,
}

impl Panel<'_> {
    pub fn height(&self) -> f32 {
        match self.page {
            Page::Main => MAIN_H,
            Page::Settings => SETTINGS_H,
        }
    }

    pub fn draw(&self, g: &mut Gfx, view: &mut View, th: &Theme) {
        view.hots.clear();
        let open = view.anims.get(ID_OPEN, 1.0, anim::OPEN);
        let page = view.anims.get(ID_PAGE, 1.0, anim::PAGE);
        g.fill(0.0, 0.0, PANEL_W, self.height() + 2.0, 0.0, th.tint);
        let base = (open * page, 12.0 * (1.0 - page), 8.0 * (1.0 - open));
        g.layer(base.0, base.1, base.2);
        match self.page {
            Page::Main => self.main(g, view, th, base),
            Page::Settings => self.settings(g, view, th),
        }
        g.layer(1.0, 0.0, 0.0);
    }

    /// The main page: one shield switch and the way to settings.
    fn main(&self, g: &mut Gfx, view: &mut View, th: &Theme, base: (f32, f32, f32)) {
        let s = self.s;
        let (x, y, w, h) = (INSET, INSET, 280.0, 64.0);
        let (look, word, about, mark) = match self.status {
            _ if self.error => (Look::Danger, &s.state_error, &s.about_error, glyph::BANG),
            Status::Silent => (Look::On, &s.state_silent, &s.about_silent, glyph::BOLT),
            Status::Prompting => (Look::Off, &s.state_ask, &s.about_ask, glyph::DOT),
            Status::ChangedElsewhere => (Look::Danger, &s.state_changed, &s.about_changed, glyph::BANG),
            Status::UacOff => (Look::Inert, &s.state_uac_off, &s.about_uac_off, glyph::SLASH),
        };
        let t = view.anims.get(ID_KNOB, (look == Look::On) as u32 as f32, anim::SWITCH);
        let fade = view.anims.get(ID_STATUS, 1.0, anim::STATUS);

        // Track.
        if look == Look::Inert {
            hatch(g, x, y, w, h, 16.0, th.well);
            inset(g, x, y, w, h, 16.0, 1.0, th.well2);
        } else {
            g.fill(x, y, w, h, 16.0, th.well.mix(th.accent_soft, t));
            let ring = if look == Look::Danger { th.danger } else { th.accent.a(t) };
            inset(g, x, y, w, h, 16.0, 1.0, ring);
        }

        // Knob: a 56 tile carrying the shield, 216 of travel.
        let (kx, ky) = (x + 4.0 + 216.0 * t, y + 4.0);
        let (knob, ink) = match look {
            Look::Inert => (th.well, th.t3),
            Look::Danger => (th.raise, th.danger),
            _ => (th.raise.mix(th.accent, t), th.t1.mix(th.on_accent, t)),
        };
        g.fill(kx, ky, 56.0, 56.0, 12.0, knob);
        if look == Look::Danger {
            inset(g, kx, ky, 56.0, 56.0, 12.0, 2.0, th.danger);
        }
        shield(g, kx + 14.0, ky + 14.0, 28.0, 1.75, ink, None, Some(mark), ink);

        // The one word, in the free side of the track; it fades in on a change.
        let text = match look {
            Look::Inert => th.t3,
            Look::Danger => th.danger,
            _ => th.t2.mix(th.accent, t),
        };
        g.layer(base.0 * fade, base.1, base.2);
        g.label(word, (x + 64.0 - 60.0 * t, y, w - 68.0, h), 16.0, text, Align::Center, true);
        g.layer(base.0, base.1, base.2);
        let act = if look == Look::Inert { Act::Info(0) } else { Act::Silent };
        view.add(g, th, (x, y, w, h), 16.0, act, Tip::body(about), (kx, ky, 56.0, 56.0));

        // Settings: a tile as tall as the switch.
        let sx = RIGHT - 40.0;
        g.fill(sx, y, 40.0, h, 16.0, th.well);
        let hv = view.hovered(0, Act::Settings);
        if hv > 0.0 {
            g.fill(sx, y, 40.0, h, 16.0, th.sel.a(hv));
        }
        draw(g, glyph::DIAL, sx + 10.0, y + 22.0, 20.0, 1.75, th.t2, false);
        view.add(g, th, (sx, y, 40.0, h), 16.0, Act::Settings, Tip::body(&s.settings), (sx, y, 40.0, h));
    }

    fn settings(&self, g: &mut Gfx, view: &mut View, th: &Theme) {
        let s = self.s;
        icon_button(g, view, th, 1, 10.0, 12.0, Act::Back, |g, x, y| draw(g, glyph::BACK, x, y, 20.0, 1.75, th.t1, false), Tip::body(&s.back));
        g.title(&s.settings, TEXT_X, 0.0, RIGHT - TEXT_X, HEADER, 14.0, th.t1);

        let row = |g: &mut Gfx, y: f32, label: &str, icon: &dyn Fn(&Gfx, f32, f32)| {
            icon(g, INSET + 2.0, y + 14.0);
            g.text(label, TEXT_X, y, 160.0, ROW, 14.0, th.t1, Align::Left);
        };
        let mark = |d: &'static str| move |g: &Gfx, x: f32, y: f32| shield(g, x, y, 20.0, 1.75, th.t2, None, Some(d), th.t2);
        let chips = [RIGHT - 124.0, RIGHT - 80.0, RIGHT - 36.0];
        let mut y = HEADER;

        // Start with Windows: the whole row is the switch.
        let hv = view.hovered(2, Act::Autostart);
        if hv > 0.0 {
            g.fill(8.0, y, PANEL_W - 16.0, ROW, 8.0, th.sel.a(hv));
        }
        row(g, y, &s.row_autostart, &mark(glyph::SUNRISE));
        let t = view.anims.get(ID_AUTO, self.autostart as u32 as f32, anim::SWITCH);
        let sx = RIGHT - 40.0;
        g.fill(sx, y + 12.0, 40.0, 24.0, 12.0, th.well2.mix(th.accent, t));
        g.circle(sx + 12.0 + 16.0 * t, y + 24.0, 8.0, th.t2.mix(th.on_accent, t));
        view.add(g, th, (8.0, y, PANEL_W - 16.0, ROW), 8.0, Act::Autostart, None, (sx, y + 12.0, 40.0, 24.0));
        y += ROW;

        // Theme: three swatches.
        row(g, y, &s.row_theme, &|g, x, y| {
            fill_glyph(g, glyph::HALF, x, y, 20.0, th.t2);
            draw(g, glyph::SHIELD, x, y, 20.0, 1.75, th.t2, false);
        });
        let (light, dark) = (Color::rgb(0xF3F3F3), Color::rgb(0x141414));
        let names = [&s.theme_system, &s.theme_light, &s.theme_dark];
        for (i, cx) in chips.into_iter().enumerate() {
            let cy = y + 12.0;
            g.fill(cx, cy, 36.0, 24.0, 6.0, if i == 2 { dark } else { light });
            if i == 0 {
                // Split on the diagonal through the centre: light above, dark below.
                let (mx, my) = (cx + 18.0, cy + 12.0);
                let (y0, y1) = (cy - 1.0, cy + 25.0);
                let half =
                    glyph::clip(&glyph::rounded_rect(cx, cy, 36.0, 24.0, 6.0), &[(mx + my - y0, y0), (cx + 80.0, y0), (cx + 80.0, y1), (mx + my - y1, y1)]);
                g.fill_poly(&half, dark);
            }
            chip_ring(g, th, cx, cy, self.theme == i as u8);
            view.add(g, th, (cx, cy, 36.0, 24.0), 6.0, Act::Theme(i as u8), Tip::body(names[i]), (cx, cy, 36.0, 24.0));
        }
        y += ROW;

        // Language: three letter chips.
        row(g, y, &s.row_language, &mark(glyph::WEN));
        let langs = [(&s.chip_auto, &s.lang_auto), (&s.chip_en, &s.lang_en), (&s.chip_zh, &s.lang_zh)];
        for (i, (cx, (chip, name))) in chips.into_iter().zip(langs).enumerate() {
            let (cy, on) = (y + 12.0, self.lang == i as u8);
            g.fill(cx, cy, 36.0, 24.0, 6.0, th.well);
            g.label(chip, (cx, cy, 36.0, 24.0), 12.0, if on { th.t1 } else { th.t2 }, Align::Center, true);
            chip_ring(g, th, cx, cy, on);
            view.add(g, th, (cx, cy, 36.0, 24.0), 6.0, Act::Lang(i as u8), Tip::body(name), (cx, cy, 36.0, 24.0));
        }
        y += ROW;

        // States: the legend. Each badge names its state in a bubble.
        row(g, y, &s.row_states, &mark(glyph::GRID));
        let legend = [
            (&s.status_silent, &s.about_silent, glyph::BOLT, th.accent, th.on_accent, false),
            (&s.status_prompt, &s.about_ask, glyph::DOT, th.well, th.t1, false),
            (&s.status_changed, &s.about_changed, glyph::BANG, th.well, th.danger, true),
            (&s.status_uac_off, &s.about_uac_off, glyph::SLASH, th.well, th.t3, false),
        ];
        for (i, (title, about, m, bg, ink, ring)) in legend.into_iter().enumerate() {
            let bx = RIGHT - 120.0 + i as f32 * 32.0;
            g.circle(bx + 12.0, y + 24.0, 12.0, bg);
            if ring {
                inset(g, bx, y + 12.0, 24.0, 24.0, 12.0, 1.5, th.danger);
            }
            shield(g, bx + 4.0, y + 16.0, 16.0, 2.0, ink, None, Some(m), ink);
            let r = (bx, y + 12.0, 24.0, 24.0);
            view.add(g, th, r, 12.0, Act::Info(1 + i as u8), Tip::titled(title, about), r);
        }
        y += ROW + 8.0;
        g.fill(INSET, y, RIGHT - INSET, 1.0, 0.0, th.well2);
        y += 1.0;

        let by = y + 12.0;
        if self.confirm {
            let pad = |g: &mut Gfx, t: &str| g.measure(t, 14.0, false) + 24.0;
            let (uw, cw) = (pad(g, &s.uninstall), pad(g, &s.cancel));
            let ux = RIGHT - uw;
            let cx = ux - 8.0 - cw;
            g.text(&s.uninstall_confirm, INSET, y, cx - 8.0 - INSET, 56.0, 14.0, th.danger, Align::Left);
            g.fill(cx, by, cw, 32.0, 8.0, th.well2);
            g.text(&s.cancel, cx, by, cw, 32.0, 14.0, th.t1, Align::Center);
            view.add(g, th, (cx, by, cw, 32.0), 8.0, Act::Cancel, None, (cx, by, cw, 32.0));
            g.fill(ux, by, uw, 32.0, 8.0, th.danger);
            g.text(&s.uninstall, ux, by, uw, 32.0, 14.0, th.on_danger, Align::Center);
            view.add(g, th, (ux, by, uw, 32.0), 8.0, Act::Uninstall, None, (ux, by, uw, 32.0));
        } else {
            icon_button(
                g,
                view,
                th,
                3,
                10.0,
                by,
                Act::AskUninstall,
                |g, x, y| {
                    draw(g, glyph::SHIELD, x, y, 20.0, 1.75, th.danger, true);
                    draw(g, glyph::MINUS, x, y, 20.0, 1.75, th.danger, false);
                },
                Tip::body(&s.uninstall),
            );
            icon_button(
                g,
                view,
                th,
                4,
                PANEL_W - 42.0,
                by,
                Act::Quit,
                |g, x, y| shield(g, x, y, 20.0, 1.75, th.t2, None, Some(glyph::CROSS), th.t2),
                Tip::body(&s.quit),
            );
        }
    }
}

// ---------- menu ----------

pub fn menu_height() -> f32 {
    3.0 * MENU_ITEM + 2.0 * MENU_PAD
}

/// The right-click menu: open, the silent switch as a checked item, quit; each with its shield.
pub fn draw_menu(g: &mut Gfx, th: &Theme, s: &Strings, sel: usize, silent: bool) {
    let items = [(&s.menu_open, None, th.accent), (&s.row_silent, Some(glyph::BOLT), th.t2), (&s.quit, Some(glyph::CROSS), th.t2)];
    g.fill(0.0, 0.0, MENU_W, menu_height() + 2.0, 0.0, th.tint);
    for (i, (label, mark, c)) in items.into_iter().enumerate() {
        let y = MENU_PAD + i as f32 * MENU_ITEM;
        if i == sel {
            g.fill(MENU_PAD, y, MENU_W - 2.0 * MENU_PAD, MENU_ITEM, 6.0, th.sel);
        }
        shield(g, 16.0, y + 10.0, 16.0, 2.0, c, None, mark, c);
        g.text(label, 44.0, y, MENU_W - 84.0, MENU_ITEM, 14.0, th.t1, Align::Left);
        if i == 1 && silent {
            draw(g, glyph::CHECK, MENU_W - 40.0, y + 6.0, 24.0, 2.0, th.accent, false);
        }
    }
}

// ---------- setup ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Form,
    Waiting,
    Done,
}

/// Everything setup shows: three tiles and the install rail. There is no Cancel: Esc or
/// closing the window is the cancel.
pub struct Setup<'a> {
    pub s: &'a Strings,
    pub update: bool,
    pub phase: Phase,
    pub silent: bool,
    pub can_install: bool,
    /// Why the last attempt changed nothing; shown in the rail's bubble.
    pub refusal: Option<String>,
    /// Tracing position around the shield while Windows asks, 0..1.
    pub spin: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rail {
    Idle,
    Refused,
    NotAdmin,
    Waiting,
    Done,
}

impl Setup<'_> {
    pub fn draw(&self, g: &mut Gfx, view: &mut View, th: &Theme) {
        let s = self.s;
        view.hots.clear();
        let open = view.anims.get(ID_OPEN, 1.0, anim::OPEN);
        g.fill(0.0, 0.0, SETUP_W, SETUP_H + 2.0, 0.0, th.tint);
        g.layer(open, 0.0, 8.0 * (1.0 - open));

        draw(g, glyph::SHIELD, 24.0, 20.0, 24.0, 1.75, th.accent, false);
        g.title(if self.update { &s.update_title } else { &s.setup_title }, 60.0, 0.0, SETUP_W - 84.0, 64.0, 16.0, th.t1);

        // Two fixed tiles: what install does.
        let ty = 64.0;
        let soft = th.t2.mix(th.t1, 0.5);
        let fixed = [
            (&s.setup_tile_folder, &s.setup_item_folder, glyph::SMALL, glyph::PLINTH),
            (&s.setup_tile_logon, &s.setup_item_logon, glyph::SHIELD, glyph::SUNRISE),
        ];
        for (i, (word, name, a, b)) in fixed.into_iter().enumerate() {
            let tx = 24.0 + i as f32 * 136.0;
            g.fill(tx, ty, 120.0, 104.0, 12.0, th.well);
            draw(g, a, tx + 44.0, ty + 20.0, 32.0, 1.5, soft, false);
            draw(g, b, tx + 44.0, ty + 20.0, 32.0, 1.5, soft, false);
            g.text(word, tx, ty + 64.0, 120.0, 20.0, 14.0, soft, Align::Center);
            let r = (tx, ty, 120.0, 104.0);
            view.add(g, th, r, 12.0, Act::Info(10 + i as u8), Tip::body(name), r);
        }

        // The third tile is the choice: silent or ask.
        let busy = self.phase != Phase::Form;
        let tx = 296.0;
        let t = view.anims.get(ID_TILE, self.silent as u32 as f32, anim::SWITCH);
        g.fill(tx, ty, 120.0, 104.0, 12.0, th.well.mix(th.accent_soft, t));
        inset(g, tx, ty, 120.0, 104.0, 12.0, 1.0, th.accent.a(t));
        let ink = soft.mix(th.accent, t);
        if t > 0.0 {
            fill_glyph(g, glyph::SHIELD, tx + 44.0, ty + 20.0, 32.0, th.accent.a(t));
        }
        draw(g, glyph::SHIELD, tx + 44.0, ty + 20.0, 32.0, 1.5, ink, false);
        let (m, mink) = if self.silent { (glyph::BOLT, th.on_accent) } else { (glyph::DOT, soft) };
        draw(g, m, tx + 44.0, ty + 20.0, 32.0, 1.5, mink, false);
        g.text(if self.silent { &s.state_silent } else { &s.state_ask }, tx, ty + 64.0, 120.0, 20.0, 14.0, ink, Align::Center);
        g.fill(tx + 90.0, ty + 10.0, 20.0, 12.0, 6.0, th.well2.mix(th.accent, t));
        g.circle(tx + 96.0 + 8.0 * t, ty + 16.0, 4.0, th.t2.mix(th.on_accent, t));
        if self.silent {
            // The risk, as a chip; its words are in the bubble.
            g.circle(tx + 16.0, ty + 16.0, 8.0, th.danger.a(0.18));
            draw(g, glyph::RISK, tx + 8.0, ty + 8.0, 16.0, 3.0, th.danger, false);
            let r = (tx + 8.0, ty + 8.0, 16.0, 16.0);
            view.add(g, th, r, 8.0, Act::Info(12), Tip::body(&s.setup_warning), r);
        }
        if !busy {
            let r = (tx, ty, 120.0, 104.0);
            view.add(g, th, r, 12.0, Act::SetupSwitch, Tip::body(&s.setup_switch), r);
        }

        self.rail(g, view, th);
        g.layer(1.0, 0.0, 0.0);
    }

    /// The install rail, the window's only action: the shield slides across, traces itself
    /// while Windows asks, and fills with a check when it is done.
    fn rail(&self, g: &mut Gfx, view: &mut View, th: &Theme) {
        let s = self.s;
        let state = match self.phase {
            Phase::Waiting => Rail::Waiting,
            Phase::Done => Rail::Done,
            Phase::Form if !self.can_install => Rail::NotAdmin,
            Phase::Form if self.refusal.is_some() => Rail::Refused,
            Phase::Form => Rail::Idle,
        };
        let moved = view.anims.get(ID_RAIL, matches!(state, Rail::Waiting | Rail::Done) as u32 as f32, anim::RAIL);
        let ready = matches!(state, Rail::Idle | Rail::Refused);
        let nudge = 4.0 * view.anims.get(ID_NUDGE, (ready && view.hover == Some(Act::Install)) as u32 as f32, anim::HOVER);
        let p = view.anims.get(ID_SHAKE, 1.0, anim::SHAKE);
        let dx = if p < 1.0 { -4.0 * (p * 2.0 * TAU).sin() * (1.0 - p) } else { 0.0 };
        let (x, y, w, h) = (24.0 + dx, 184.0, 392.0, 56.0);

        match state {
            Rail::NotAdmin => {
                hatch(g, x, y, w, h, 16.0, th.well);
                inset(g, x, y, w, h, 16.0, 1.0, th.well2);
            }
            Rail::Refused => {
                g.fill(x, y, w, h, 16.0, th.well);
                inset(g, x, y, w, h, 16.0, 1.0, th.danger);
            }
            Rail::Idle => g.fill(x, y, w, h, 16.0, th.well),
            Rail::Waiting | Rail::Done => {
                g.fill(x, y, w, h, 16.0, th.accent_soft);
                inset(g, x, y, w, h, 16.0, 1.0, th.accent);
            }
        }

        let (kx, ky) = (x + 4.0 + 336.0 * moved + nudge, y + 4.0);
        let (gx, gy, size) = (kx + 10.0, ky + 10.0, 28.0);
        match state {
            Rail::NotAdmin => {
                g.fill(kx, ky, 48.0, 48.0, 12.0, th.well);
                shield(g, gx, gy, size, 1.75, th.t3, None, Some(glyph::BANG), th.t3);
            }
            Rail::Refused => {
                inset(g, kx, ky, 48.0, 48.0, 12.0, 2.0, th.danger);
                shield(g, gx, gy, size, 1.75, th.danger, None, Some(glyph::BANG), th.danger);
            }
            Rail::Idle => {
                g.fill(kx, ky, 48.0, 48.0, 12.0, th.accent);
                shield(g, gx, gy, size, 1.75, th.on_accent, None, None, th.on_accent);
            }
            Rail::Waiting => {
                g.fill(kx, ky, 48.0, 48.0, 12.0, th.accent);
                draw(g, glyph::SHIELD, gx, gy, size, 1.75, th.on_accent.a(0.3), false);
                // A quarter of the outline runs around the shield.
                let k = size / 24.0;
                let outline = glyph::parse(glyph::SHIELD).remove(0).pts;
                let total = glyph::length(&outline);
                for part in glyph::slice(&outline, true, self.spin * total, total / 4.0) {
                    let pts: Vec<P> = part.iter().map(|p| (gx + p.0 * k, gy + p.1 * k)).collect();
                    g.stroke(&pts, 1.75 * k, th.on_accent, false);
                }
            }
            Rail::Done => {
                g.fill(kx, ky, 48.0, 48.0, 12.0, th.accent);
                shield(g, gx, gy, size, 1.75, th.on_accent, Some(th.on_accent), None, th.on_accent);
                let drawn = view.anims.get(ID_CHECK, 1.0, anim::CHECK);
                let k = size / 24.0;
                let check = glyph::parse(glyph::CHECK).remove(0).pts;
                for part in glyph::slice(&check, false, 0.0, drawn * glyph::length(&check)) {
                    let pts: Vec<P> = part.iter().map(|p| (gx + p.0 * k, gy + p.1 * k)).collect();
                    g.stroke(&pts, 2.0 * k, th.accent, false);
                }
            }
        }

        let install = if self.update { &s.setup_update } else { &s.setup_install };
        match state {
            Rail::Idle | Rail::Refused => g.label(install, (x + 56.0, y, w - 60.0, h), 16.0, th.t1, Align::Center, true),
            Rail::Done => g.label(&s.setup_done, (x + 4.0, y, w - 60.0, h), 16.0, th.accent, Align::Center, true),
            Rail::NotAdmin | Rail::Waiting => {}
        }

        let knob = (kx, ky, 48.0, 48.0);
        match state {
            Rail::Idle => view.add(g, th, (x, y, w, h), 16.0, Act::Install, None, knob),
            Rail::Refused => view.add(g, th, (x, y, w, h), 16.0, Act::Install, self.refusal.as_deref().and_then(Tip::body), knob),
            Rail::NotAdmin => view.add(g, th, (x, y, w, h), 16.0, Act::Info(13), Tip::body(&s.setup_not_admin), knob),
            Rail::Waiting | Rail::Done => {}
        }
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
                    ("silent", Status::Silent, false, Page::Main, false),
                    ("ask", Status::Prompting, false, Page::Main, false),
                    ("changed", Status::ChangedElsewhere, false, Page::Main, false),
                    ("uac-off", Status::UacOff, false, Page::Main, false),
                    ("error", Status::Prompting, true, Page::Main, false),
                    ("settings", Status::Silent, false, Page::Settings, false),
                    ("confirm", Status::Silent, false, Page::Settings, true),
                ];
                for (name, status, error, page, confirm) in cases {
                    let p = Panel { s: &s, status, error, autostart: true, theme: 0, lang: 2, page, confirm };
                    let mut v = view();
                    let n = shot.save(&format!("panel-{name}-{tag}"), PANEL_W, p.height(), dark, |g| p.draw(g, &mut v, &th));
                    assert!(n > 1000, "panel {name} {tag} drew almost nothing");
                    assert!(!v.hots.is_empty());
                    assert!(
                        v.hots.iter().all(|h| h.rect.0 >= 0.0 && h.rect.0 + h.rect.2 <= PANEL_W && h.rect.1 + h.rect.3 <= p.height()),
                        "{name} has a control outside the panel"
                    );
                }
                let n = shot.save(&format!("menu-{tag}"), MENU_W, menu_height(), dark, |g| draw_menu(g, &th, &s, 0, true));
                assert!(n > 500, "menu {tag} drew almost nothing");
                for (name, phase, silent, can_install, refusal) in [
                    ("form", Phase::Form, true, true, None),
                    ("ask", Phase::Form, false, true, None),
                    ("refused", Phase::Form, true, true, Some(s.setup_declined.clone())),
                    ("not-admin", Phase::Form, true, false, None),
                    ("waiting", Phase::Waiting, true, true, None),
                    ("done", Phase::Done, true, true, None),
                ] {
                    let m = Setup { s: &s, update: false, phase, silent, can_install, refusal, spin: 0.3 };
                    let mut v = view();
                    let n = shot.save(&format!("setup-{name}-{tag}"), SETUP_W, SETUP_H, dark, |g| m.draw(g, &mut v, &th));
                    assert!(n > 1000, "setup {name} {tag} drew almost nothing");
                    let installs = v.hots.iter().any(|h| h.act == Act::Install);
                    assert_eq!(installs, phase == Phase::Form && can_install, "setup {name}: the rail acts only when it can");
                }
            }
        }
    }

    #[test]
    fn every_control_explains_itself_or_says_what_it_does() {
        let s = i18n::load("en");
        let th = Theme::new(true);
        let mut shot = Shot::new();
        for page in [Page::Main, Page::Settings] {
            let p = Panel { s: &s, status: Status::Prompting, error: false, autostart: false, theme: 1, lang: 0, page, confirm: false };
            let mut v = view();
            shot.save("panel-tips", PANEL_W, p.height(), true, |g| p.draw(g, &mut v, &th));
            for h in &v.hots {
                assert!(h.tip.is_some() || matches!(h.act, Act::Autostart), "{:?} has no bubble", h.act);
            }
            v.focus = Some(v.hots[0].act);
            assert!(v.tip().is_some(), "a focused control shows its bubble");
        }
    }
}
