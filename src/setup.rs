//! First run (or a newer download): the setup window. Install asks Windows once, through
//! `runas`, and the elevated `--install` does the rest.
use crate::{
    anim,
    gfx::Gfx,
    i18n::{self, Strings},
    install::{self, Token},
    platform::*,
    ui::{self, Act, Phase, Theme, View},
};
use std::{cell::RefCell, time::Instant};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::ValidateRect,
        System::{Com::*, Threading::*},
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::*,
};

const CLASS: PCWSTR = w!("UacMaintenanceTray.setup");
/// wParam: 0 declined, 1 finished with exit code lParam, 2 failed to start with HRESULT lParam.
const WM_RESULT: u32 = WM_APP + 10;
const TIMER_FRAME: usize = 1;
const ID_H: u32 = 51;
const BAR_PX: f32 = 56.0;

struct Setup {
    hwnd: HWND,
    gfx: Option<Gfx>,
    s: Strings,
    th: Theme,
    view: View,
    update: bool,
    phase: Phase,
    silent: bool,
    can_install: bool,
    message: Option<String>,
    started: Instant,
    k: f32,
    h: f32,
    timer_on: bool,
}

thread_local! {
    static SETUP: RefCell<Option<Setup>> = const { RefCell::new(None) };
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let r = SETUP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().and_then(|s| s.on_message(msg, wp, lp))));
    r.unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, msg, wp, lp) })
}

/// `update`: an older copy is installed and this one differs.
pub fn run(update: bool) -> Result<()> {
    dpi_aware();
    let hwnd = popup(CLASS, Some(wndproc), false)?;
    let dark = !apps_light();
    set_dark(hwnd, dark);
    let s = i18n::load(i18n::resolve("", system_is_chinese()));
    let can_install = install::token_kind() != Token::Standard;
    let message = (!can_install).then(|| s.setup_not_admin.clone());
    let scr = screen(true);
    let mut setup = Setup {
        hwnd,
        gfx: Gfx::new().ok(),
        s,
        th: Theme::new(dark),
        view: View::default(),
        update,
        phase: Phase::Form,
        silent: true,
        can_install,
        message,
        started: Instant::now(),
        k: scr.scale,
        h: 0.0,
        timer_on: false,
    };
    setup.view.opened(reduced_motion());
    let h = setup.model().height();
    setup.view.anims.set(ID_H, h);
    setup.h = h;
    // Centred on the primary screen.
    let (w, hp) = ((ui::SETUP_W * setup.k).round() as i32, (h * setup.k).round() as i32);
    let x = (scr.work.left + scr.work.right - w) / 2;
    let y = scr.work.top + ((scr.work.bottom - scr.work.top) as f32 * 0.28) as i32;
    unsafe {
        let _ = SetWindowPos(hwnd, None, x, y, w, hp, SWP_SHOWWINDOW);
        let _ = SetForegroundWindow(hwnd);
    }
    SETUP.with(|a| *a.borrow_mut() = Some(setup));
    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

impl Setup {
    fn model(&self) -> ui::Setup<'_> {
        let spin = if self.view.anims.off { 0.0 } else { (self.started.elapsed().as_secs_f32() * 1000.0 / anim::SPIN_MS).fract() };
        ui::Setup {
            s: &self.s,
            update: self.update,
            phase: self.phase,
            silent: self.silent,
            can_install: self.can_install && self.phase == Phase::Form,
            message: self.message.clone(),
            spin,
        }
    }

    fn frame(&mut self) {
        let Some(mut g) = self.gfx.take() else { return };
        g.k = self.k;
        self.view.anims.active = false;
        let target = self.model().height();
        let h = self.view.anims.get(ID_H, target, anim::HEIGHT);
        if (h - self.h).abs() > 0.01 {
            self.h = h;
            unsafe {
                let _ = SetWindowPos(
                    self.hwnd,
                    None,
                    0,
                    0,
                    (ui::SETUP_W * self.k).round() as i32,
                    (h * self.k).round() as i32,
                    SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
        if g.begin(self.hwnd).is_ok() {
            let model = ui::Setup {
                s: &self.s,
                update: self.update,
                phase: self.phase,
                silent: self.silent,
                can_install: self.can_install && self.phase == Phase::Form,
                message: self.message.clone(),
                spin: if self.view.anims.off { 0.0 } else { (self.started.elapsed().as_secs_f32() * 1000.0 / anim::SPIN_MS).fract() },
            };
            model.draw(&mut g, &mut self.view, &self.th);
            g.end();
        }
        self.gfx = Some(g);
        unsafe {
            let _ = ValidateRect(Some(self.hwnd), None);
        }
        let want = self.view.anims.active || (self.phase == Phase::Waiting && !self.view.anims.off);
        if want != self.timer_on {
            self.timer_on = want;
            unsafe {
                if want {
                    SetTimer(Some(self.hwnd), TIMER_FRAME, 16, None);
                } else {
                    let _ = KillTimer(Some(self.hwnd), TIMER_FRAME);
                }
            }
        }
    }

    /// Runs the UAC prompt on a worker, so this window keeps drawing while Windows asks.
    fn install(&mut self) {
        self.phase = Phase::Waiting;
        self.message = None;
        self.started = Instant::now();
        let (hwnd, silent) = (self.hwnd.0 as isize, self.silent);
        std::thread::spawn(move || unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
            let (kind, code) = match install::elevate_install(silent) {
                Ok(None) => (0, 0),
                Ok(Some(process)) => {
                    WaitForSingleObject(process, INFINITE);
                    let mut code = 1u32;
                    let _ = GetExitCodeProcess(process, &mut code);
                    let _ = CloseHandle(process);
                    (1, code as isize)
                }
                Err(e) => (2, e.code().0 as isize),
            };
            let _ = PostMessageW(Some(HWND(hwnd as _)), WM_RESULT, WPARAM(kind), LPARAM(code));
        });
    }

    fn act(&mut self, act: Act) {
        match act {
            Act::SetupSwitch => self.silent = !self.silent,
            Act::Install => self.install(),
            Act::SetupCancel | Act::SetupDone => unsafe { PostQuitMessage(0) },
            _ => {}
        }
        self.frame();
    }

    fn on_message(&mut self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        let point = || ((lp.0 as i16) as f32 / self.k, ((lp.0 >> 16) as i16) as f32 / self.k);
        match msg {
            WM_RESULT => {
                match (wp.0, lp.0) {
                    (1, 0) => self.phase = Phase::Done,
                    (0, _) => {
                        self.phase = Phase::Form;
                        self.message = Some(self.s.setup_declined.clone());
                    }
                    (_, code) => {
                        self.phase = Phase::Form;
                        self.message = Some(self.s.setup_failed.replace("{code}", &format!("{:#x}", code as u32)));
                    }
                }
                self.frame();
            }
            WM_TIMER if wp.0 == TIMER_FRAME => self.frame(),
            WM_PAINT => self.frame(),
            WM_ERASEBKGND => return Some(LRESULT(1)),
            WM_NCHITTEST => {
                // The header drags the window.
                let mut pt = POINT { x: (lp.0 as i16) as i32, y: ((lp.0 >> 16) as i16) as i32 };
                unsafe {
                    let _ = windows::Win32::Graphics::Gdi::ScreenToClient(self.hwnd, &mut pt);
                }
                let (x, y) = (pt.x as f32 / self.k, pt.y as f32 / self.k);
                return Some(LRESULT(if y < BAR_PX && self.view.hit(x, y).is_none() { HTCAPTION } else { HTCLIENT } as isize));
            }
            WM_MOUSEMOVE => {
                let (x, y) = point();
                let hover = self.view.hit(x, y);
                if hover != self.view.hover {
                    self.view.hover = hover;
                    self.frame();
                }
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
                if vk == VK_ESCAPE && self.phase != Phase::Waiting {
                    unsafe { PostQuitMessage(0) };
                } else if vk == VK_TAB {
                    self.view.tab(shift);
                    self.frame();
                } else if (vk == VK_RETURN || vk == VK_SPACE)
                    && let Some(a) = self.view.focus
                {
                    self.act(a);
                }
            }
            WM_DPICHANGED => {
                self.k = (wp.0 & 0xFFFF) as f32 / 96.0;
                let r = unsafe { &*(lp.0 as *const RECT) };
                unsafe {
                    let _ = SetWindowPos(self.hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                }
                self.frame();
            }
            WM_CLOSE => {
                if self.phase != Phase::Waiting {
                    unsafe { PostQuitMessage(0) };
                }
            }
            _ => return None,
        }
        Some(LRESULT(0))
    }
}
