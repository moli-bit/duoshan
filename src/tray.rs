use crate::Action;
use std::{
    cell::{Cell, RefCell},
    ptr::null,
    rc::{Rc, Weak},
};
use tao::{event_loop::EventLoopProxy, platform::windows::WindowExtWindows, window::Window};
use windows_sys::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        UI::{
            Shell::{
                DefSubclassProc, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
                NOTIFYICONDATAW, RemoveWindowSubclass, SetWindowSubclass, Shell_NotifyIconW,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreatePopupMenu, DestroyMenu, GWLP_HINSTANCE, GetCursorPos,
                GetWindowLongPtrW, HICON, ICON_SMALL, LoadIconW, MF_STRING, PostMessageW,
                RegisterWindowMessageW, SendMessageW, SetForegroundWindow, TPM_NONOTIFY,
                TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP, WM_GETICON, WM_LBUTTONUP,
                WM_NCDESTROY, WM_NULL, WM_RBUTTONUP,
            },
        },
    },
    w,
};

const CALLBACK: u32 = WM_APP + 0x4d5;
const ID: u32 = 1;

// One main window per UI thread. The subclass never holds a raw Rust pointer.
// Clone a strong reference before any Win32 call that can re-enter this callback.
thread_local! {
    static CURRENT: RefCell<Weak<State>> = const { RefCell::new(Weak::new()) };
}

struct State {
    icon: NOTIFYICONDATAW,
    proxy: EventLoopProxy<Action>,
    taskbar_created: u32,
    attached: Cell<bool>,
    available: Cell<bool>,
    in_menu: Cell<bool>,
}

pub struct Tray(Rc<State>);

pub fn install(window: &Window, proxy: EventLoopProxy<Action>) -> Option<Tray> {
    if CURRENT.with(|slot| slot.borrow().upgrade().is_some()) {
        return None;
    }
    let hwnd = window.hwnd() as HWND;
    // SAFETY: The caller owns this top-level window on the UI thread. Resource
    // 1 and WM_GETICON both yield shared handles, never owned by the tray.
    let (taskbar_created, icon) = unsafe {
        let message = RegisterWindowMessageW(w!("TaskbarCreated"));
        let module = GetWindowLongPtrW(hwnd, GWLP_HINSTANCE);
        let mut icon = LoadIconW(module as _, 1usize as *const u16);
        if icon.is_null() {
            icon = SendMessageW(hwnd, WM_GETICON, ICON_SMALL as _, 0) as HICON;
        }
        (message, icon)
    };
    if taskbar_created == 0 || icon.is_null() {
        return None;
    }
    let mut tip = [0; 128];
    for (dst, src) in tip.iter_mut().zip("多闪桌面版".encode_utf16()) {
        *dst = src;
    }
    let tray = Tray(Rc::new(State {
        icon: NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: ID,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: CALLBACK,
            hIcon: icon,
            szTip: tip,
            ..Default::default()
        },
        proxy,
        taskbar_created,
        attached: Cell::new(false),
        available: Cell::new(false),
        in_menu: Cell::new(false),
    }));
    CURRENT.with(|slot| slot.replace(Rc::downgrade(&tray.0)));
    // SAFETY: Only the static callback is registered. No borrowed state crosses FFI.
    if unsafe { SetWindowSubclass(hwnd, Some(subclass), ID as usize, 0) } == 0 {
        return None;
    }
    tray.0.attached.set(true);
    tray.0.publish();
    tray.available().then_some(tray)
}

impl Tray {
    pub fn available(&self) -> bool {
        self.0.available.get()
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        self.0.detach();
    }
}

impl State {
    fn publish(&self) {
        // SAFETY: Explorer copies the icon data synchronously. TaskbarCreated also
        // fires on some DPI changes, when the old entry can still exist.
        let ok = unsafe {
            Shell_NotifyIconW(NIM_ADD, &self.icon) != 0
                || Shell_NotifyIconW(NIM_MODIFY, &self.icon) != 0
        };
        self.available.set(ok && self.attached.get());
    }

    fn detach(&self) {
        if !self.attached.replace(false) {
            return;
        }
        self.available.set(false);
        // SAFETY: The callback and ID match install. WM_NCDESTROY and Drop
        // share the same idempotent cleanup on the owning UI thread.
        unsafe {
            RemoveWindowSubclass(self.icon.hWnd, Some(subclass), ID as usize);
            Shell_NotifyIconW(NIM_DELETE, &self.icon);
        }
    }

    fn menu(&self) -> Option<Action> {
        let hwnd = self.icon.hWnd;
        let mut point = POINT::default();
        // SAFETY: The menu is owned only during this call. TrackPopupMenu runs
        // a nested message loop, so no mutable Rust borrow is held across it.
        unsafe {
            if GetCursorPos(&mut point) == 0 {
                return Some(Action::Show);
            }
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return Some(Action::Show);
            }
            let choice = if AppendMenuW(menu, MF_STRING, 1, w!("打开多闪")) != 0
                && AppendMenuW(menu, MF_STRING, 2, w!("退出多闪")) != 0
            {
                SetForegroundWindow(hwnd);
                let command = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                    point.x,
                    point.y,
                    0,
                    hwnd,
                    null(),
                );
                PostMessageW(hwnd, WM_NULL, 0, 0);
                command
            } else {
                1
            };
            DestroyMenu(menu);
            match choice {
                1 => Some(Action::Show),
                2 => Some(Action::Quit),
                _ => None,
            }
        }
    }
}

unsafe extern "system" fn subclass(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    let state = CURRENT
        .try_with(|slot| slot.borrow().upgrade())
        .ok()
        .flatten();
    if let Some(s) = state.filter(|s| s.attached.get() && s.icon.hWnd == hwnd) {
        if msg == CALLBACK && w == ID as usize {
            let action = match l as u32 {
                WM_LBUTTONUP => Some(Action::Show),
                WM_RBUTTONUP if !s.in_menu.replace(true) => {
                    let command = s.menu();
                    s.in_menu.set(false);
                    command
                }
                _ => None,
            };
            if let Some(action) = action.filter(|_| s.attached.get()) {
                let _ = s.proxy.send_event(action);
            }
            return 0;
        }
        if msg == s.taskbar_created {
            s.publish();
            if !s.available.get() && s.attached.get() {
                // Do not leave a hidden app inaccessible after Explorer restarts.
                let _ = s.proxy.send_event(Action::Show);
            }
        } else if msg == WM_NCDESTROY {
            s.detach();
        }
    }
    // SAFETY: Forward the original callback parameters to the subclass chain.
    unsafe { DefSubclassProc(hwnd, msg, w, l) }
}
