use std::{
    ptr::{null, null_mut},
    sync::mpsc,
    thread,
};
use windows_sys::Win32::{
    System::Threading::GetCurrentThreadId,
    UI::{
        Input::KeyboardAndMouse::{
            MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
        },
        WindowsAndMessaging::{
            FindWindowW, GetMessageW, IsIconic, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
            SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindowAsync, WM_HOTKEY, WM_QUIT,
        },
    },
};

pub const CLASS: &str = "DuoshanClassic.Main.842D3F72";
const HOTKEY_ID: i32 = 1;

pub fn restore_existing() -> bool {
    let class: Vec<u16> = CLASS.encode_utf16().chain([0]).collect();
    // SAFETY: The class is NUL-terminated and alive for the call. The title is optional.
    unsafe {
        let window = FindWindowW(class.as_ptr(), null());
        if window.is_null() {
            return false;
        }
        // Keep an already maximized window maximized.
        let mode = if IsIconic(window) != 0 {
            SW_RESTORE
        } else {
            SW_SHOW
        };
        ShowWindowAsync(window, mode);
        SetForegroundWindow(window);
        true
    }
}

pub struct Hotkey {
    label: &'static str,
    thread_id: u32,
}

impl Hotkey {
    pub fn register(on_show: impl Fn() + Send + 'static) -> Option<Self> {
        let (ready, registration) = mpsc::sync_channel(0);
        thread::Builder::new()
            .name("hotkey".into())
            .spawn(move || {
                let mut message = MSG::default();
                // SAFETY: Create this thread's queue before publishing its ID. All
                // registrations use the current thread (null HWND) and a private ID.
                unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_NOREMOVE) };
                let modifiers = MOD_ALT | MOD_CONTROL | MOD_NOREPEAT;
                for (key, label) in [(b'Z', "Ctrl+Alt+Z"), (b'D', "Ctrl+Alt+D")] {
                    if unsafe { RegisterHotKey(null_mut(), HOTKEY_ID, modifiers, key.into()) } == 0
                    {
                        continue;
                    }
                    // SAFETY: The worker owns this queue and its message buffer.
                    // Keep the queue unfiltered so shutdown is always delivered.
                    let id = unsafe { GetCurrentThreadId() };
                    if ready.send((id, label)).is_ok() {
                        while unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } > 0 {
                            if message.message == WM_HOTKEY && message.wParam == HOTKEY_ID as usize
                            {
                                on_show();
                            }
                        }
                    }
                    // SAFETY: Release on the thread that successfully registered it.
                    unsafe { UnregisterHotKey(null_mut(), HOTKEY_ID) };
                    break;
                }
            })
            .ok()?;
        // Both keys in use closes the channel without sending anything.
        let (thread_id, label) = registration.recv().ok()?;
        Some(Self { label, thread_id })
    }

    pub fn label(&self) -> &'static str {
        self.label
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        // SAFETY: The worker sent us its ID after creating its queue. Never
        // block the UI thread joining a worker which may be posting to Tao.
        unsafe {
            PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0);
        }
    }
}
