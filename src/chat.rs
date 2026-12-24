use crate::{
    Action, chat_bounds,
    config::{self, CHAT, is_official},
};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tao::{dpi::PhysicalPosition, event_loop::EventLoopProxy, window::Window};
use wry::{NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const AVATAR_URL: &str = "https://www.douyin.com/user/self";
type Proxy = EventLoopProxy<Action>;
type Result<T> = std::result::Result<T, &'static str>;

pub fn backdrop(light: bool) -> (u8, u8, u8, u8) {
    if light {
        (255, 255, 255, 255)
    } else {
        (37, 38, 50, 255)
    }
}

// Keep the full viewport for layout. The native child is clipped by its parent
// while it paints outside the client area, so no dark frame reaches the user.
fn bounds(window: &Window, ready: bool) -> Rect {
    let mut rect = chat_bounds(window);
    if !ready {
        let width = rect.size.to_physical::<i32>(window.scale_factor()).width;
        rect.position = PhysicalPosition::new(-width, 0).into();
    }
    rect
}

pub struct Chat {
    pub view: WebView,
    pub id: u64,
    pub loading: bool,
    pub ready: bool,
    pub since: Instant,
    prepared: bool,
}
impl Chat {
    pub fn new(
        ctx: &mut WebContext,
        window: &Window,
        tx: Proxy,
        id: u64,
        light: bool,
    ) -> Result<Self> {
        let blocked = tx.clone();
        let view = WebViewBuilder::new_with_web_context(ctx)
            .with_background_color(backdrop(light))
            .with_focused(false)
            .with_url(CHAT)
            .with_hotkeys_zoom(false)
            .with_navigation_handler(move |s| {
                if is_official(&s) {
                    true
                } else {
                    let _ = blocked.send_event(Action::Blocked);
                    false
                }
            })
            .with_new_window_req_handler(|s, _| {
                if is_official(&s) {
                    NewWindowResponse::Allow
                } else {
                    NewWindowResponse::Deny
                }
            })
            .with_on_page_load_handler(move |evt, _| {
                let _ = tx.send_event(Action::Loading(id, matches!(evt, PageLoadEvent::Started)));
            })
            .with_bounds(bounds(window, false))
            .build_as_child(window)
            .map_err(|_| "无法创建抖音聊天页面")?;
        Ok(Self {
            view,
            id,
            loading: true,
            ready: false,
            since: Instant::now(),
            prepared: false,
        })
    }
    pub fn resize(&self, window: &Window) {
        let _ = self.view.set_bounds(bounds(window, self.ready));
    }
    pub fn present(&mut self, window: &Window, settings: bool) {
        if self.ready {
            return;
        }
        self.ready = true;
        if settings {
            let _ = self.view.set_visible(false);
        }
        self.resize(window);
        if !settings && window.is_focused() {
            let _ = self.view.focus();
        }
    }
    pub fn can_present(&self) -> bool {
        self.prepared
    }
    pub fn style(&self, css: &str) -> Result<()> {
        self.view
            .evaluate_script(&config::theme_script(css))
            .map_err(|_| "样式加载失败，请刷新聊天页")
    }
    pub fn load(&mut self, window: &Window, started: bool, zoom: u16, css: &str) -> Result<()> {
        self.loading = true;
        self.prepared = !started;
        if started {
            self.ready = false;
            self.resize(window);
            self.since = Instant::now();
            return Ok(());
        }
        let _ = self.view.zoom(zoom as f64 / 100.);
        self.style(css)?;
        let install = include_str!("../ui/chat.js")
            .replace("/*CONTACTS*/", include_str!("../ui/contacts.js"))
            .replace("/*TOOLS*/", include_str!("../ui/tools.js"))
            .replace("/*TOOLS_CSS*/", include_str!("../ui/tools.css"));
        self.view
            .evaluate_script(&install)
            .map_err(|_| "聊天工具加载失败")
    }
    pub fn poll(&self, tx: Proxy) {
        if !self.prepared {
            return;
        }
        let id = self.id;
        let _ = self
            .view
            .evaluate_script_with_callback("window.duoshanChat?.state() ?? (location.protocol === 'https:' && location.pathname !== '/chat' && document.readyState === 'complete' ? 'guest' : '')", move |r| {
                let state = match r.as_str() {
                    "\"guest\"" => State::Guest,
                    "\"chat\"" => State::Chat,
                    "\"contacts\"" => State::Contacts,
                    _ => return,
                };
                let _ = tx.send_event(Action::Ready(id, state));
            });
    }
    pub fn contacts(&self, open: bool) {
        let _ = self.view.evaluate_script(if open {
            "window.duoshanChat?.open()"
        } else {
            "window.duoshanChat?.close()"
        });
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum State {
    Guest,
    Chat,
    Contacts,
}

fn is_preview_skin(css: &str) -> bool {
    let css = css.trim().replace("\r\n", "\n");
    // The two earlier versions ended immediately before these sections.
    let theme = config::THEME.replace("\r\n", "\n");
    ["/* 表情面板", "/* 群聊的已读名单"].iter().any(|marker| {
        theme
            .split_once(marker)
            .is_some_and(|(old, _)| css == old.trim())
    })
}

pub fn read_css(path: &Path, light: bool) -> Result<String> {
    if !light {
        return Ok(String::new());
    }
    match std::fs::read_to_string(path) {
        // Preview builds wrote their default skin to disk. Upgrade those
        // snapshots in memory only, preserving any user edits on disk.
        Ok(css) if is_preview_skin(&css) => Ok(config::THEME.to_owned()),
        Ok(css) => Ok(css),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(config::THEME.to_owned()),
        Err(_) => Err("无法读取 chat.css，请检查文件和 UTF-8 编码"),
    }
}

// The chat-only page has no self portrait. Fetch just the on-screen portrait
// from the official profile in an ephemeral child, then drop the child.
pub struct Portrait {
    view: WebView,
    pub id: u64,
    until: Instant,
}
impl Portrait {
    pub fn new(ctx: &mut WebContext, window: &Window, id: u64) -> Option<Self> {
        let view = WebViewBuilder::new_with_web_context(ctx)
            .with_visible(false)
            .with_focused(false)
            .with_url(AVATAR_URL)
            .with_initialization_script(include_str!("../ui/avatar.js"))
            .with_navigation_handler(|url| url == AVATAR_URL)
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_bounds(chat_bounds(window))
            .build_as_child(window)
            .ok()?;
        Some(Self {
            view,
            id,
            until: Instant::now() + Duration::from_secs(12),
        })
    }
    pub fn poll(&self, tx: Proxy) -> bool {
        if Instant::now() >= self.until {
            return false;
        }
        let id = self.id;
        let _ = self
            .view
            .evaluate_script_with_callback("window.duoshanPortrait?.()", move |r| {
                if let Some(png) = portrait(&r) {
                    let _ = tx.send_event(Action::Portrait(id, png));
                }
            });
        true
    }
}

fn portrait(value: &str) -> Option<String> {
    if value.len() > 65536 {
        return None;
    }
    let png: String = serde_json::from_str(value).ok()?;
    let tail = png.strip_prefix("data:image/png;base64,iVBORw0KGgo")?;
    (tail.len() > 40
        && tail
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=')))
    .then_some(png)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_file_uses_embedded_skin_without_writing_a_sidecar() {
        let file = std::env::temp_dir().join(format!("ds-skin-{}.css", std::process::id()));
        assert_eq!(read_css(&file, true).unwrap(), config::THEME);
        assert!(!file.exists());
        std::fs::write(&file, "p { color: green }").unwrap();
        assert_eq!(read_css(&file, true).unwrap(), "p { color: green }");
        assert!(read_css(&file, false).unwrap().is_empty());
        std::fs::remove_file(file).unwrap();
    }
    #[test]
    fn upgrade_only_unmodified_preview_styles_without_writing_them() {
        let file = std::env::temp_dir().join(format!("duoshan-legacy-{}.css", std::process::id()));
        for marker in ["/* 表情面板", "/* 群聊的已读名单"] {
            let (old, _) = config::THEME.split_once(marker).unwrap();
            let old = old.lines().collect::<Vec<_>>().join("\r\n");
            std::fs::write(&file, &old).unwrap();
            assert_eq!(read_css(&file, true).unwrap(), config::THEME);
            assert_eq!(std::fs::read_to_string(&file).unwrap(), old);
            assert!(read_css(&file, false).unwrap().is_empty());
            let edited = old.replace("#13af78", "#ff0000");
            std::fs::write(&file, &edited).unwrap();
            assert_eq!(read_css(&file, true).unwrap(), edited);
        }
        std::fs::remove_file(file).unwrap();
    }
    #[test]
    fn frame_only_accepts_bounded_inline_png() {
        let prefix = "data:image/png;base64,iVBORw0KGgo";
        let sample = format!("{prefix}{}", "A".repeat(48));
        for value in [
            "https://www.douyin.com/",
            "data:image/svg+xml;base64,test",
            &format!("{sample}');alert(1)"),
            &"A".repeat(66000),
        ] {
            assert!(portrait(&serde_json::to_string(value).unwrap()).is_none());
        }
        assert_eq!(
            portrait(&serde_json::to_string(&sample).unwrap()).as_deref(),
            Some(sample.as_str())
        );
    }
}
