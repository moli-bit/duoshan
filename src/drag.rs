use tao::{platform::windows::WindowExtWindows, window::Window};
use windows_sys::Win32::{
    Foundation::POINT,
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, VK_LBUTTON},
        WindowsAndMessaging::*,
    },
};

pub fn hit_test(command: &str) -> Option<u32> {
    Some(match command {
        "drag" => HTCAPTION,
        "resize:n" => HTTOP,
        "resize:s" => HTBOTTOM,
        "resize:e" => HTRIGHT,
        "resize:w" => HTLEFT,
        "resize:ne" => HTTOPRIGHT,
        "resize:se" => HTBOTTOMRIGHT,
        "resize:sw" => HTBOTTOMLEFT,
        "resize:nw" => HTTOPLEFT,
        _ => return None,
    })
}

// WM_NCLBUTTONDOWN carries two signed, 16-bit screen coordinates in LPARAM.
// Negative coordinates are normal on monitors left of the primary display.
fn packed(p: POINT) -> isize {
    ((p.x as u16 as u32) | ((p.y as u16 as u32) << 16)) as isize
}

pub fn start(window: &Window, hit: u32) -> Result<(), &'static str> {
    if hit != HTCAPTION && window.is_maximized() {
        return Ok(());
    }
    let mut p = POINT::default();
    // SAFETY: Runs on the event loop thread with a live window. No pointers
    // are posted. Ignore a delayed IPC event after the button was released.
    unsafe {
        if GetAsyncKeyState(VK_LBUTTON.into()) >= 0 {
            return Ok(());
        }
        if GetCursorPos(&mut p) == 0 {
            return Err("暂时无法定位鼠标");
        }
        // The embedded browser may own capture instead of this window.
        ReleaseCapture();
        if PostMessageW(
            window.hwnd() as _,
            WM_NCLBUTTONDOWN,
            hit as usize,
            packed(p),
        ) == 0
        {
            return Err("无法开始拖动窗口");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caption_and_edges() {
        assert_eq!(hit_test("drag"), Some(HTCAPTION));
        assert_eq!(hit_test("resize:se"), Some(HTBOTTOMRIGHT));
        assert_eq!(hit_test("resize:sw"), Some(HTBOTTOMLEFT));
        assert_eq!(hit_test("resize:garbage"), None);
    }
    #[test]
    fn multi_monitor_coordinates() {
        assert_eq!(packed(POINT { x: -100, y: -200 }) as u32, 0xff38ff9c);
        assert_eq!(packed(POINT { x: 150, y: 50 }), 0x00320096);
    }
}
