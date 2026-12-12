//! The elevated tray: icon, panel, menu, and the watcher that keeps the policy honest.
use crate::{
    anim, bubble,
    gfx::{Color, Gfx},
    i18n::{self, Strings},
    icon::{self, Mark},
    install,
    platform::*,
    policy::{self, Status, Store},
    reg, task,
    ui::{self, Act, Page, Panel, Theme, View},
};
use std::{cell::RefCell, time::Instant};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::Threading::CreateMutexW,
        UI::{Controls::WM_MOUSELEAVE, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::*,
};

pub const CLASS: PCWSTR = w!("UacMaintenanceTray");
const MENU_CLASS: PCWSTR = w!("UacMaintenanceTray.menu");
const WM_TRAY: u32 = WM_APP + 1;
pub const WM_SUMMON: u32 = WM_APP + 2;
pub const WM_CLOSE_APP: u32 = WM_APP + 3;
const WM_POLICY: u32 = WM_APP + 4;
const TIMER_FRAME: usize = 1;
const TIMER_CLOSE: usize = 2;
const TIMER_TRAY: usize = 3;
const TIMER_QUIT: usize = 4;
const ID_H: u32 = 50;
/// A click on the tray icon right after the panel closed is the click that closed it.
const REOPEN_GUARD_MS: u128 = 250;

/// Asks a running tray to show its panel. True when one was running.
pub fn summon_running() -> bool {
    unsafe {
        match FindWindowW(CLASS, None) {
            Ok(h) if !h.is_invalid() => PostMessageW(Some(h), WM_SUMMON, WPARAM(0), LPARAM(0)).is_ok(),
            _ => false,
        }
    }
}

/// Asks a running tray to quit and waits for it, so an update can replace its exe.
pub fn close_running() {
    unsafe {
        let Ok(h) = FindWindowW(CLASS, None) else { return };
        let _ = PostMessageW(Some(h), WM_CLOSE_APP, WPARAM(0), LPARAM(0));
        for _ in 0..50 {
            if FindWindowW(CLASS, None).is_err() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

struct App {
    hwnd: HWND,
    menu: HWND,
    gfx: Option<Gfx>,
    s: Strings,
    th: Theme,
    view: View,
    status: Status,
    changed: bool,
    error: bool,
    autostart: bool,
    theme: u8,
    lang: u8,
    page: Page,
    confirm: bool,
    /// The bubble on screen: which control and what it says.
    tip: Option<(Act, String)>,
    visible: bool,
    closing: Option<Instant>,
    hidden_at: Option<Instant>,
    menu_open: bool,
    menu_sel: usize,
    k: f32,
    /// Current (animated) panel height, logical pixels.
    panel_h: f32,
    icon: HICON,
    icon_added: bool,
    tray_tries: u32,
    taskbar_created: u32,
    timer_on: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Runs `f` on the app for one message. A re-entrant message (SetWindowPos and friends
/// dispatch synchronously) cannot borrow the app and falls back to DefWindowProcW.
fn dispatch(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, f: impl FnOnce(&mut App) -> Option<LRESULT>) -> LRESULT {
    let r = APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().and_then(f)));
    r.unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, msg, wp, lp) })
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    dispatch(hwnd, msg, wp, lp, |app| app.on_message(msg, wp, lp))
}

unsafe extern "system" fn menuproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    dispatch(hwnd, msg, wp, lp, |app| app.on_menu(msg, wp, lp))
}

pub fn run() -> Result<()> {
    unsafe {
        let _mutex = CreateMutexW(None, true, w!("Local\\UacMaintenanceTray.single"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            summon_running();
            return Ok(());
        }
        dpi_aware();
        let hwnd = popup(CLASS, Some(wndproc), true)?;
        let menu = popup(MENU_CLASS, Some(menuproc), true)?;
        let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
        // The tray runs elevated; Explorer and a hand-started copy do not.
        for m in [WM_SUMMON, taskbar_created, WM_TRAY] {
            allow_message(hwnd, m);
        }
        let theme = reg::get_dword(policy::STATE_KEY, "Theme").unwrap_or(0).min(2) as u8;
        let lang = match reg::get_string(policy::STATE_KEY, "Language").as_deref() {
            Some("en") => 1,
            Some("zh-CN") => 2,
            _ => 0,
        };
        let mut app = App {
            hwnd,
            menu,
            gfx: None,
            s: i18n::load("en"),
            th: Theme::new(true),
            view: View::default(),
            status: Status::Prompting,
            changed: false,
            error: false,
            autostart: true,
            theme,
            lang,
            page: Page::Main,
            confirm: false,
            tip: None,
            visible: false,
            closing: None,
            hidden_at: None,
            menu_open: false,
            menu_sel: 0,
            k: 1.0,
            panel_h: 0.0,
            icon: HICON::default(),
            icon_added: false,
            tray_tries: 0,
            taskbar_created,
            timer_on: false,
        };
        // Bring the policy in line with the owner's choice before anything is shown.
        app.changed = policy::apply(&mut policy::Registry).unwrap_or(false);
        app.reload();
        app.refresh();
        app.add_icon();
        if app.changed {
            app.notify(&app.s.notify_changed.clone());
        }
        reg::watch(policy::POLICY_KEY, hwnd.0 as isize, WM_POLICY);
        APP.with(|a| *a.borrow_mut() = Some(app));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Ok(())
    }
}

impl App {
    fn dark(&self) -> bool {
        match self.theme {
            1 => false,
            2 => true,
            _ => !apps_light(),
        }
    }

    /// Theme and language from the settings; redraws the icon in case either changed.
    fn reload(&mut self) {
        let dark = self.dark();
        self.th = Theme::new(dark);
        set_dark(self.hwnd, dark);
        set_dark(self.menu, dark);
        let setting = ["", "en", "zh-CN"][self.lang as usize];
        self.s = i18n::load(i18n::resolve(setting, system_is_chinese()));
        self.update_icon();
    }

    /// Reads what Windows has now.
    fn refresh(&mut self) {
        let seen = policy::Registry.observe();
        let status = policy::status(seen, self.changed);
        if status != self.status {
            self.status = status;
            self.view.status_changed();
            self.update_icon();
        }
        self.autostart = task::starts_at_logon();
    }

    fn on_policy(&mut self) {
        match policy::apply(&mut policy::Registry) {
            Ok(true) => {
                self.changed = true;
                self.notify(&self.s.notify_changed.clone());
            }
            Ok(false) => {}
            Err(_) => self.error = true,
        }
        self.refresh();
        self.frame();
    }

    // ---------- tray icon ----------

    fn render_icon(&self) -> HICON {
        let size = small_icon_size();
        let light = taskbar_light();
        let fg = if light { Color::black(0.9) } else { Color::white(0.96) };
        let accent = system_accent(!light).unwrap_or(if light { Color::rgb(0x005FB8) } else { Color::rgb(0x4CC2FF) });
        let on_accent = if light { Color::white(1.0) } else { Color::rgb(0x06202E) };
        let danger = if light { Color::rgb(0xC42B1C) } else { Color::rgb(0xFF99A4) };
        let (fill, outline, ink, mark) = match self.status {
            Status::Silent => (Some(accent), accent, on_accent, Mark::Bolt),
            Status::Prompting => (None, fg, fg, Mark::Dot),
            Status::ChangedElsewhere => (None, danger, danger, Mark::Bang),
            Status::UacOff => (None, fg, fg, Mark::Slash),
        };
        let px = icon::render(size, fill.map(Color::rgba8), outline.rgba8(), ink.rgba8(), mark);
        make_icon(size, &px)
    }

    fn tip(&self) -> &str {
        match self.status {
            Status::Silent => &self.s.status_silent,
            Status::Prompting => &self.s.status_prompt,
            Status::ChangedElsewhere => &self.s.status_changed,
            Status::UacOff => &self.s.status_uac_off,
        }
    }

    fn data(&self) -> NOTIFYICONDATAW {
        let mut d = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: self.icon,
            ..Default::default()
        };
        for (dst, src) in d.szTip.iter_mut().take(127).zip(self.tip().encode_utf16()) {
            *dst = src;
        }
        d
    }

    fn update_icon(&mut self) {
        let old = self.icon;
        self.icon = self.render_icon();
        if self.icon_added {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &self.data());
            }
        }
        if !old.is_invalid() {
            unsafe {
                let _ = DestroyIcon(old);
            }
        }
    }

    /// Explorer may not be ready right after sign-in: retry for a minute.
    fn add_icon(&mut self) {
        self.icon_added = unsafe { Shell_NotifyIconW(NIM_ADD, &self.data()).as_bool() };
        unsafe {
            if self.icon_added {
                let _ = KillTimer(Some(self.hwnd), TIMER_TRAY);
            } else if self.tray_tries < 30 {
                self.tray_tries += 1;
                SetTimer(Some(self.hwnd), TIMER_TRAY, 2000, None);
            }
        }
    }

    fn notify(&self, text: &str) {
        let mut d = self.data();
        d.uFlags = NIF_INFO;
        d.dwInfoFlags = NIIF_INFO;
        for (dst, src) in d.szInfoTitle.iter_mut().take(63).zip(self.s.app_name.encode_utf16()) {
            *dst = src;
        }
        for (dst, src) in d.szInfo.iter_mut().take(255).zip(text.encode_utf16()) {
            *dst = src;
        }
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
        }
    }

    fn quit(&mut self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
            PostQuitMessage(0);
        }
    }

    // ---------- panel ----------

    fn panel(&self) -> Panel<'_> {
        Panel {
            s: &self.s,
            status: self.status,
            error: self.error,
            autostart: self.autostart,
            theme: self.theme,
            lang: self.lang,
            page: self.page,
            confirm: self.confirm,
        }
    }

    fn show(&mut self) {
        self.end_fade();
        self.close_menu();
        self.k = screen(false).scale;
        self.reload();
        self.refresh();
        self.page = Page::Main;
        self.confirm = false;
        self.error = false;
        let reduced = reduced_motion();
        self.view.opened(reduced);
        if self.gfx.is_none() {
            self.gfx = Gfx::new().ok();
        }
        let h = self.panel().height();
        self.view.anims.set(ID_H, h);
        self.panel_h = h;
        self.visible = true;
        self.place(true);
        unsafe {
            let _ = SetForegroundWindow(self.hwnd);
        }
        self.frame();
    }

    /// Bottom right above a bottom taskbar; the other edges mirror it.
    fn place(&mut self, show: bool) {
        let scr = screen(false);
        let k = self.k;
        let h = self.panel_h;
        let (w, h) = ((ui::PANEL_W * k).round() as i32, (h * k).round() as i32);
        let m = (12.0 * k) as i32;
        let (work, full) = (scr.work, scr.full);
        let x = if work.left > full.left { work.left + m } else { work.right - w - m };
        let y = if work.top > full.top { work.top + m } else { work.bottom - h - m };
        let flags = if show { SWP_SHOWWINDOW } else { SWP_NOACTIVATE };
        unsafe {
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), x, y, w, h, flags);
        }
    }

    fn hide(&mut self) {
        if !self.visible {
            return;
        }
        self.visible = false;
        self.hidden_at = Some(Instant::now());
        self.confirm = false;
        self.drop_tip();
        unsafe {
            let _ = KillTimer(Some(self.hwnd), TIMER_FRAME);
        }
        self.timer_on = false;
        if self.view.anims.off {
            self.vanish();
            return;
        }
        // Fade the whole window, backdrop included, as a layered window that lets clicks through.
        unsafe {
            let ex = GetWindowLongW(self.hwnd, GWL_EXSTYLE);
            SetWindowLongW(self.hwnd, GWL_EXSTYLE, ex | (WS_EX_LAYERED | WS_EX_TRANSPARENT).0 as i32);
            let _ = SetLayeredWindowAttributes(self.hwnd, COLORREF(0), 255, LWA_ALPHA);
            SetTimer(Some(self.hwnd), TIMER_CLOSE, 8, None);
        }
        self.closing = Some(Instant::now());
    }

    fn fade_step(&mut self) {
        let Some(t) = self.closing else { return };
        let p = t.elapsed().as_secs_f32() * 1000.0 / anim::CLOSE_MS;
        if p >= 1.0 {
            self.vanish();
            return;
        }
        let a = (1.0 - p).powi(3);
        unsafe {
            let _ = SetLayeredWindowAttributes(self.hwnd, COLORREF(0), (a * 255.0).round() as u8, LWA_ALPHA);
        }
    }

    fn end_fade(&mut self) {
        if self.closing.take().is_none() {
            return;
        }
        unsafe {
            let _ = KillTimer(Some(self.hwnd), TIMER_CLOSE);
            let ex = GetWindowLongW(self.hwnd, GWL_EXSTYLE);
            SetWindowLongW(self.hwnd, GWL_EXSTYLE, ex & !(WS_EX_LAYERED | WS_EX_TRANSPARENT).0 as i32);
        }
    }

    fn vanish(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        self.end_fade();
        // Nothing on screen: drop the drawing resources.
        self.gfx = None;
    }

    fn frame(&mut self) {
        if !self.visible {
            unsafe {
                let _ = ValidateRect(Some(self.hwnd), None);
            }
            return;
        }
        let Some(mut g) = self.gfx.take() else { return };
        g.k = self.k;
        self.view.anims.active = false;
        let target = self.panel().height();
        self.panel_h = self.view.anims.get(ID_H, target, anim::HEIGHT);
        self.place(false);
        if g.begin(self.hwnd).is_ok() {
            let panel = Panel {
                s: &self.s,
                status: self.status,
                error: self.error,
                autostart: self.autostart,
                theme: self.theme,
                lang: self.lang,
                page: self.page,
                confirm: self.confirm,
            };
            panel.draw(&mut g, &mut self.view, &self.th);
            g.end();
        }
        self.gfx = Some(g);
        self.update_tip();
        unsafe {
            let _ = ValidateRect(Some(self.hwnd), None);
        }
        let want = self.view.anims.active;
        if want != self.timer_on {
            self.timer_on = want;
            unsafe {
                if want {
                    SetTimer(Some(self.hwnd), TIMER_FRAME, 10, None);
                } else {
                    let _ = KillTimer(Some(self.hwnd), TIMER_FRAME);
                }
            }
        }
    }

    /// Shows the bubble of the control under the pointer or with focus, once it changes.
    fn update_tip(&mut self) {
        let want = self.view.tip().map(|(tip, anchor)| (tip.clone(), anchor));
        let key = want.as_ref().map(|(tip, _)| (self.view.hover.or(self.view.focus).unwrap_or(Act::Info(0)), tip.body.clone()));
        if key == self.tip {
            return;
        }
        self.tip = key;
        match want {
            Some((tip, anchor)) => bubble::show(self.hwnd, anchor, self.k, &tip, self.dark()),
            None => bubble::hide(),
        }
    }

    fn drop_tip(&mut self) {
        self.tip = None;
        bubble::hide();
    }

    fn go(&mut self, page: Page) {
        self.page = page;
        self.confirm = false;
        self.view.page_changed();
        self.drop_tip();
    }

    fn act(&mut self, act: Act) {
        match act {
            Act::Settings => self.go(Page::Settings),
            Act::Back => self.go(Page::Main),
            Act::Silent => {
                let on = self.status != Status::Silent;
                self.error = policy::set_silent(&mut policy::Registry, on).is_err();
                self.changed = false;
                self.refresh();
            }
            Act::Autostart => {
                let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned());
                let ok = match (exe, install::user_sid()) {
                    (Ok(exe), Some(sid)) => task::register(&exe, &sid, !self.autostart).is_ok(),
                    _ => false,
                };
                self.error = !ok;
                if ok {
                    crate::log::event(if self.autostart { "start at sign-in turned off" } else { "start at sign-in turned on" });
                }
                self.refresh();
            }
            Act::Theme(i) => {
                self.theme = i;
                let _ = reg::set_dword(policy::STATE_KEY, "Theme", i as u32);
                self.reload();
            }
            Act::Lang(i) => {
                self.lang = i;
                let _ = reg::set_string(policy::STATE_KEY, "Language", ["", "en", "zh-CN"][i as usize]);
                self.reload();
            }
            Act::AskUninstall => self.confirm = true,
            Act::Cancel => self.confirm = false,
            Act::Uninstall => match install::uninstall() {
                Ok(()) => {
                    self.hide();
                    self.notify(&self.s.notify_removed.clone());
                    // Leave the notification up for a moment; deleting the icon takes it away.
                    unsafe {
                        SetTimer(Some(self.hwnd), TIMER_QUIT, 4000, None);
                    }
                }
                Err(_) => {
                    self.confirm = false;
                    self.error = true;
                }
            },
            Act::Quit => self.quit(),
            _ => {}
        }
        self.frame();
    }

    fn on_message(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let point = || ((lp.0 as i16) as f32 / self.k, ((lp.0 >> 16) as i16) as f32 / self.k);
        match msg {
            WM_TRAY => match lp.0 as u32 & 0xFFFF {
                WM_LBUTTONUP => {
                    let just_closed = self.hidden_at.is_some_and(|t| t.elapsed().as_millis() < REOPEN_GUARD_MS);
                    if self.visible {
                        self.hide();
                    } else if !just_closed {
                        self.show();
                    }
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => self.open_menu(),
                _ => {}
            },
            WM_SUMMON => self.show(),
            WM_CLOSE_APP => self.quit(),
            WM_POLICY => self.on_policy(),
            m if m == self.taskbar_created => {
                self.icon_added = false;
                self.tray_tries = 0;
                self.update_icon();
                self.add_icon();
            }
            WM_TIMER => match wp.0 {
                TIMER_FRAME => self.frame(),
                TIMER_CLOSE => self.fade_step(),
                TIMER_TRAY => self.add_icon(),
                TIMER_QUIT => self.quit(),
                _ => {}
            },
            WM_PAINT => self.frame(),
            WM_ERASEBKGND => return Some(LRESULT(1)),
            WM_ACTIVATE if wp.0 & 0xFFFF == WA_INACTIVE as usize => self.hide(),
            WM_MOUSEMOVE => {
                let (x, y) = point();
                let hover = self.view.hit(x, y);
                if hover != self.view.hover {
                    self.view.hover = hover;
                    self.frame();
                }
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
                unsafe {
                    let _ = TrackMouseEvent(&mut t);
                }
            }
            WM_MOUSELEAVE => {
                self.view.hover = None;
                self.frame();
            }
            WM_LBUTTONUP => {
                let (x, y) = point();
                if let Some(a) = self.view.hit(x, y) {
                    self.view.focus = None;
                    self.act(a);
                }
            }
            WM_KEYDOWN => {
                let vk = VIRTUAL_KEY(wp.0 as u16);
                let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
                if vk == VK_ESCAPE {
                    if self.confirm {
                        self.confirm = false;
                        self.frame();
                    } else if self.page == Page::Settings {
                        self.go(Page::Main);
                        self.frame();
                    } else {
                        self.hide();
                    }
                } else if vk == VK_TAB || vk == VK_DOWN || vk == VK_UP {
                    self.view.tab(shift || vk == VK_UP);
                    self.frame();
                } else if (vk == VK_RETURN || vk == VK_SPACE)
                    && let Some(a) = self.view.focus
                {
                    self.act(a);
                }
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED => {
                self.reload();
                self.frame();
            }
            WM_DPICHANGED => {
                self.k = (wp.0 & 0xFFFF) as f32 / 96.0;
                self.frame();
            }
            _ => return None,
        }
        Some(LRESULT(0))
    }

    // ---------- menu ----------

    fn open_menu(&mut self) {
        self.hide();
        let scr = screen(false);
        let k = scr.scale;
        let mut pt = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut pt);
        }
        let (w, h) = ((ui::MENU_W * k).round() as i32, (ui::menu_height() * k).round() as i32);
        let x = (pt.x - w).clamp(scr.work.left, (scr.work.right - w).max(scr.work.left));
        let y = (pt.y - h).clamp(scr.work.top, (scr.work.bottom - h).max(scr.work.top));
        self.k = k;
        self.reload();
        self.refresh();
        self.menu_open = true;
        self.menu_sel = 0;
        unsafe {
            let _ = SetWindowPos(self.menu, Some(HWND_TOPMOST), x, y, w, h, SWP_SHOWWINDOW);
            let _ = SetForegroundWindow(self.menu);
            let _ = InvalidateRect(Some(self.menu), None, false);
        }
    }

    fn close_menu(&mut self) {
        if !self.menu_open {
            return;
        }
        self.menu_open = false;
        unsafe {
            let _ = ShowWindow(self.menu, SW_HIDE);
        }
    }

    fn run_menu(&mut self, item: usize) {
        self.close_menu();
        match item {
            0 => self.show(),
            1 => self.act(Act::Silent),
            _ => self.quit(),
        }
    }

    fn on_menu(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        match msg {
            WM_PAINT => {
                if self.menu_open {
                    if self.gfx.is_none() {
                        self.gfx = Gfx::new().ok();
                    }
                    if let Some(mut g) = self.gfx.take() {
                        g.k = self.k;
                        if g.begin(self.menu).is_ok() {
                            ui::draw_menu(&mut g, &self.th, &self.s, self.menu_sel, self.status == Status::Silent);
                            g.end();
                        }
                        g.release();
                        self.gfx = Some(g);
                    }
                }
                unsafe {
                    let _ = ValidateRect(Some(self.menu), None);
                }
            }
            WM_ERASEBKGND => return Some(LRESULT(1)),
            WM_MOUSEMOVE | WM_LBUTTONUP => {
                let y = ((lp.0 >> 16) as i16) as f32 / self.k;
                let item = (((y - ui::MENU_PAD) / ui::MENU_ITEM).floor().max(0.0) as usize).min(2);
                if msg == WM_LBUTTONUP {
                    self.run_menu(item);
                } else if item != self.menu_sel {
                    self.menu_sel = item;
                    unsafe {
                        let _ = InvalidateRect(Some(self.menu), None, false);
                    }
                }
            }
            WM_KEYDOWN => {
                let vk = VIRTUAL_KEY(wp.0 as u16);
                if vk == VK_ESCAPE {
                    self.close_menu();
                } else if vk == VK_RETURN || vk == VK_SPACE {
                    self.run_menu(self.menu_sel);
                } else if vk == VK_DOWN || vk == VK_UP {
                    self.menu_sel = (self.menu_sel + if vk == VK_DOWN { 1 } else { 2 }) % 3;
                    unsafe {
                        let _ = InvalidateRect(Some(self.menu), None, false);
                    }
                }
            }
            WM_ACTIVATE if wp.0 & 0xFFFF == WA_INACTIVE as usize => self.close_menu(),
            _ => return None,
        }
        Some(LRESULT(0))
    }
}
