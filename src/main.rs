#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod chat;
mod config;
mod drag;
mod links;
mod mini;
mod shortcuts;
mod signout;
mod tray;

use chat::{Chat, Portrait, State};
use config::{FRAME_URL, Preferences};
use serde_json::json;
use std::{
    env, fs,
    path::PathBuf,
    process::Command,
    time::{Duration, Instant},
};
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::windows::{WindowBuilderExtWindows, WindowExtWindows},
    window::{Icon, Window, WindowBuilder},
};
use wry::{NewWindowResponse, Rect, WebContext, WebView, WebViewBuilder};

enum Action {
    Command(String),
    Show,
    Quit,
    Mini(tao::window::WindowId, String),
    Loading(u64, bool),
    Ready(u64, State),
    Portrait(u64, String),
    SignedOut(bool),
    Blocked,
}

struct Desktop {
    tray: Option<tray::Tray>,
    mini: mini::Manager,
    chat: Chat,
    pending: Option<Chat>,
    portrait: Option<Portrait>,
    remote: WebContext,
    tx: EventLoopProxy<Action>,
    next_id: u64,
    wake: Instant,
    frame: WebView,
    window: Window,
    hotkey: Option<shortcuts::Hotkey>,
    prefs: Preferences,
    file: PathBuf,
    css: PathBuf,
    settings: bool,
    signed_in: bool,
    signing_out: bool,
    contacts: bool,
}

fn set_border(window: &Window, light: bool) {
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
    };
    // DWM accepts a COLORREF in 0x00BBGGRR order. Older Windows releases
    // that do not support border colour still get the matching HTML frame.
    let color: u32 = if light { 0x00cfcdc9 } else { 0x003e352f };
    for (attribute, value) in [
        (DWMWA_USE_IMMERSIVE_DARK_MODE, u32::from(!light)),
        (DWMWA_BORDER_COLOR, color),
    ] {
        // SAFETY: The window is alive and DWM copies a 32-bit value synchronously.
        unsafe {
            DwmSetWindowAttribute(
                window.hwnd() as _,
                attribute as u32,
                std::ptr::from_ref(&value).cast(),
                4,
            );
        }
    }
}

impl Desktop {
    fn refresh_frame(&self, message: &str) {
        let data = json!({
            "settings":self.settings,
            "mini":self.mini.has_hub(),
            "maximized":self.window.is_maximized(),
            "pinned":self.window.is_always_on_top(),
            "skin":self.prefs.skin,
            "zoom":self.prefs.zoom,
            "hotkey":self.hotkey.as_ref().map(|k|k.label()).unwrap_or_default(),
            "notice":message,
            "loading":self.chat.loading || self.pending.is_some(),
            "retry":!self.chat.ready && !self.chat.loading && self.pending.is_none(),
            "signedIn":self.signed_in,
            "signingOut":self.signing_out,
            "contacts":self.contacts,
            "tray":self.tray.as_ref().is_some_and(tray::Tray::available),
        });
        let _ = self
            .frame
            .evaluate_script(&format!("window.update?.({data})"));
    }
    fn apply_css(&self) -> Result<(), &'static str> {
        let css = chat::read_css(&self.css, self.prefs.skin)?;
        self.chat.style(&css)?;
        if let Some(next) = &self.pending {
            next.style(&css)?;
        }
        let color = chat::backdrop(self.prefs.skin);
        self.window.set_background_color(Some(color));
        let _ = self.frame.set_background_color(color);
        let _ = self.chat.view.set_background_color(color);
        if let Some(next) = &self.pending {
            let _ = next.view.set_background_color(color);
        }
        Ok(())
    }
    fn avatar(&self, src: &str) {
        let _ = self
            .frame
            .evaluate_script(&format!("window.setSelfAvatar?.({})", json!(src)));
    }
    fn reload(&mut self) -> Result<(), &'static str> {
        if self.pending.is_some() || self.chat.loading {
            return Ok(());
        }
        // Keep the current page visible and responsive while its replacement loads.
        self.next_id += 1;
        self.pending = Some(Chat::new(
            &mut self.remote,
            &self.window,
            self.tx.clone(),
            self.next_id,
            self.prefs.skin,
        )?);
        self.wake = Instant::now();
        Ok(())
    }
    fn tick(&mut self) {
        if !self.signing_out {
            let page = self.pending.as_ref().unwrap_or(&self.chat);
            if page.loading && page.since.elapsed() >= Duration::from_secs(24) {
                if self.pending.take().is_some() {
                    self.refresh_frame("刷新超时，已保留原页面");
                } else {
                    self.chat.loading = false;
                    self.refresh_frame("页面加载较慢，可点刷新重试");
                }
            } else {
                page.poll(self.tx.clone());
            }
            if self
                .portrait
                .as_ref()
                .is_some_and(|p| !p.poll(self.tx.clone()))
            {
                self.portrait = None;
            }
        }
        let fast =
            self.chat.loading || self.pending.is_some() || self.portrait.is_some() || self.contacts;
        self.wake = Instant::now()
            + Duration::from_millis(if fast {
                230
            } else if self.signed_in {
                4000
            } else {
                850
            });
    }
    fn ready(&mut self, id: u64, state: State) {
        if self.signing_out {
            return;
        }
        let swap = self.pending.is_some();
        let page = self.pending.as_mut().unwrap_or(&mut self.chat);
        if page.id != id || !page.can_present() {
            return;
        }
        if swap && self.contacts && state != State::Guest {
            page.contacts(true);
        }
        page.present(&self.window, self.settings);
        // Keep the previous view alive until the replacement is in position.
        if let Some(next) = self.pending.take() {
            self.chat = next;
        }
        let signed_in = state != State::Guest;
        let contacts = state == State::Contacts || (swap && signed_in && self.contacts);
        if !self.chat.loading && signed_in == self.signed_in && self.contacts == contacts {
            return;
        }
        if !signed_in {
            self.portrait = None;
            self.avatar("");
        } else if !self.signed_in || self.chat.loading {
            self.portrait = Portrait::new(&mut self.remote, &self.window, id);
        }
        self.signed_in = signed_in;
        self.contacts = contacts;
        self.chat.loading = false;
        self.wake = Instant::now();
        self.refresh_frame(if swap { "刷新完成" } else { "" });
    }
    fn complete_logout(&mut self, ok: bool) -> &'static str {
        self.signing_out = false;
        if !ok {
            return "退出失败，请重试";
        }
        self.mini.close_all();
        self.signed_in = false;
        self.contacts = false;
        self.avatar("");
        self.next_id += 1;
        // Drop the old document, including its JS memory and history.
        match Chat::new(
            &mut self.remote,
            &self.window,
            self.tx.clone(),
            self.next_id,
            self.prefs.skin,
        ) {
            Ok(new) => self.chat = new,
            Err(_) => {
                let _ = self.chat.load(&self.window, true, self.prefs.zoom, "");
                let _ = self.chat.view.load_url(config::CHAT);
            }
        }
        self.panel(false);
        self.wake = Instant::now();
        "已退出本机多闪"
    }
    fn resize(&mut self) {
        let size = self.window.inner_size();
        if self.window.is_minimized() || size.width == 0 || size.height == 0 {
            return;
        }
        let _ = self.frame.set_bounds(Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: size.into(),
        });
        self.chat.resize(&self.window);
        if let Some(next) = &self.pending {
            next.resize(&self.window);
        }
        if !self.window.is_maximized() {
            let size = size.to_logical::<u32>(self.window.scale_factor());
            self.prefs.width = size.width;
            self.prefs.height = size.height;
        }
    }
    fn panel(&mut self, settings: bool) {
        self.settings = settings;
        if !settings && self.contacts {
            self.chat.contacts(false);
            self.contacts = false;
        }
        let _ = self.chat.view.set_visible(!settings || !self.chat.ready);
        let _ = if settings || !self.chat.ready {
            self.frame.focus()
        } else {
            self.chat.view.focus()
        };
    }
    fn show(&mut self) {
        self.window.set_visible(true);
        if self.window.is_minimized() {
            self.window.set_minimized(false)
        }
        self.window.set_focus();
        if !self.settings && self.chat.ready {
            let _ = self.chat.view.focus();
        }
    }
    fn close(&mut self, quit: bool, flow: &mut ControlFlow) {
        let _ = self.prefs.save(&self.file);
        if !quit && self.tray.as_ref().is_some_and(tray::Tray::available) {
            self.window.set_visible(false);
            return;
        }
        // A real exit must remove the shell icon before Tao stops dispatching.
        self.tray.take();
        self.mini.close_all();
        self.pending = None;
        self.portrait = None;
        self.hotkey.take();
        *flow = ControlFlow::Exit;
    }
    fn command(&mut self, cmd: &str) -> Result<&'static str, &'static str> {
        if self.signing_out && !matches!(cmd, "min" | "max" | "drag") {
            return Ok("正在退出登录…");
        }
        let mut msg = "";
        match cmd {
            "ready" => {}
            "pin" => self
                .window
                .set_always_on_top(!self.window.is_always_on_top()),
            "min" => self.window.set_minimized(true),
            "max" => self.window.set_maximized(!self.window.is_maximized()),
            "showChat" => self.panel(false),
            "contacts" => {
                if !self.signed_in {
                    self.panel(false);
                    return Ok("登录抖音后即可查看通讯录");
                }
                self.panel(false);
                self.chat.contacts(true);
                self.contacts = true;
                self.wake = Instant::now() + Duration::from_millis(250);
            }
            "settings" => self.panel(!self.settings),
            "licenses" if self.settings => {
                let notices = concat!(
                    include_str!("../LICENSE"),
                    "\n\n",
                    include_str!("../THIRD-PARTY-NOTICES.txt")
                );
                let _ = self
                    .frame
                    .evaluate_script(&format!("window.showLicenses?.({})", json!(notices)));
            }
            "reload" => self.reload()?,
            "signout" if self.settings && self.signed_in => {
                let tx = self.tx.clone();
                self.pending = None;
                self.portrait = None;
                signout::clear(&self.chat.view, move |ok| {
                    let _ = tx.send_event(Action::SignedOut(ok));
                })?;
                self.signing_out = true;
            }
            "skin" | "apply" => {
                let last = self.prefs.skin;
                self.prefs.skin = cmd == "apply" || !last;
                if let Err(e) = self.apply_css() {
                    self.prefs.skin = last;
                    return Err(e);
                }
                set_border(&self.window, self.prefs.skin);
                self.mini.theme(self.prefs.skin);
                if cmd == "apply" {
                    self.panel(false)
                }
                msg = if self.prefs.skin {
                    "已应用本地样式"
                } else {
                    "已切换到抖音原版样式"
                };
            }
            "edit" => {
                if !self.css.exists() {
                    fs::write(&self.css, config::THEME).map_err(|_| "无法创建 chat.css")?;
                }
                Command::new("notepad.exe")
                    .arg(&self.css)
                    .spawn()
                    .map_err(|_| "无法打开记事本")?;
            }
            "zoomIn" | "zoomOut" | "zoomReset" => {
                let new_zoom = match cmd {
                    "zoomIn" => (self.prefs.zoom + 10).min(150),
                    "zoomOut" => (self.prefs.zoom - 10).max(70),
                    _ => 100,
                };
                self.chat
                    .view
                    .zoom(new_zoom as f64 / 100.0)
                    .map_err(|_| "缩放失败")?;
                if let Some(next) = &self.pending {
                    let _ = next.view.zoom(new_zoom as f64 / 100.0);
                }
                self.prefs.zoom = new_zoom;
            }
            _ => {
                if let Some(hit) = drag::hit_test(cmd) {
                    drag::start(&self.window, hit)?;
                }
            }
        }
        if matches!(cmd, "skin" | "apply" | "zoomIn" | "zoomOut" | "zoomReset") {
            self.prefs
                .save(&self.file)
                .map_err(|_| "无法保存本地偏好")?;
        }
        Ok(msg)
    }
}

fn chat_bounds(win: &Window) -> Rect {
    let size = win.inner_size();
    let scale = win.scale_factor();
    let scaled = |n: f64| (n * scale).round() as u32;
    let (left, top, edge) = (scaled(66.), scaled(34.), scaled(4.));
    Rect {
        position: PhysicalPosition::new(left as i32, top as i32).into(),
        size: PhysicalSize::new(
            size.width.saturating_sub(left + edge).max(1),
            size.height.saturating_sub(top + edge).max(1),
        )
        .into(),
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    if shortcuts::restore_existing() {
        return Ok(());
    }
    let data =
        PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("缺少 LOCALAPPDATA")?).join("DuoshanLite");
    fs::create_dir_all(&data)?;
    let file = data.join("preferences.json");
    let prefs = Preferences::load(&file);
    let css = config::style_path(&data);
    let events = EventLoopBuilder::<Action>::with_user_event().build();
    let screen = events
        .primary_monitor()
        .map(|m| m.size().to_logical::<u32>(m.scale_factor()))
        .unwrap_or(LogicalSize::new(1280, 850));
    let width = prefs.width.min(screen.width.saturating_sub(28)).max(760);
    let height = prefs.height.min(screen.height.saturating_sub(86)).max(530);
    let icon = Icon::from_rgba(include_bytes!("../ui/icon.rgba").to_vec(), 64, 64)?;
    let window = WindowBuilder::new()
        .with_background_color(chat::backdrop(prefs.skin))
        .with_window_classname(shortcuts::CLASS)
        .with_title("多闪桌面版")
        .with_window_icon(Some(icon))
        .with_decorations(false)
        .with_undecorated_shadow(true)
        .with_inner_size(LogicalSize::new(width, height))
        .with_min_inner_size(LogicalSize::new(760, 530))
        .with_visible(false)
        .build(&events)?;

    set_border(&window, prefs.skin);
    let frame_color = chat::backdrop(prefs.skin);
    // Local window controls alone have an IPC handler. The remote page is
    // a separate WebView with a different profile and no application bridge.
    let mut local = WebContext::new(Some(data.join("Frame")));
    let html = include_str!("../ui/frame.html")
        .replace("__FRAME_THEME__", if prefs.skin { "light" } else { "dark" })
        .replace("/*FRAME_CSS*/", include_str!("../ui/frame.css"))
        .replace("<!--APP_ICON-->", include_str!("../ui/icon.svg"));
    let tx = events.create_proxy();
    let frame = WebViewBuilder::new_with_web_context(&mut local)
        .with_background_color(frame_color)
        .with_custom_protocol("dsframe".into(),move |_,_| {
            wry::http::Response::builder()
                .header("Content-Type", "text/html; charset=utf-8")
                .header("Cache-Control", "no-store")
                .header("Content-Security-Policy", "default-src 'none'; img-src data:; script-src 'unsafe-inline'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'")
                .body(std::borrow::Cow::Owned(html.as_bytes().to_vec())).unwrap()
        })
        .with_url("dsframe://localhost/")
        .with_devtools(false)
        .with_hotkeys_zoom(false)
        .with_navigation_handler(|s| s == FRAME_URL)
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_ipc_handler(move |req| {
            if req.uri() == FRAME_URL {
                let _ = tx.send_event(Action::Command(req.into_body()));
            }
        })
        .with_bounds(Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: window.inner_size().into(),
        })
        .build_as_child(&window)?;

    let mut remote = WebContext::new(Some(config::profile(&data)));
    let chat = Chat::new(&mut remote, &window, events.create_proxy(), 0, prefs.skin)?;
    let tx = events.create_proxy();
    let hotkey = shortcuts::Hotkey::register(move || {
        let _ = tx.send_event(Action::Show);
    });
    let mut app = Desktop {
        tray: tray::install(&window, events.create_proxy()),
        mini: mini::Manager::new(events.create_proxy(), data, prefs.skin),
        window,
        frame,
        chat,
        prefs,
        css,
        hotkey,
        file,
        settings: false,
        remote,
        tx: events.create_proxy(),
        next_id: 0,
        pending: None,
        portrait: None,
        wake: Instant::now(),
        signed_in: false,
        signing_out: false,
        contacts: false,
    };
    app.resize();
    app.window.set_visible(true);
    app.window.set_focus();
    events.run(move |event, target, flow| {
        if matches!(event, Event::MainEventsCleared) && Instant::now() >= app.wake {
            app.tick();
        }
        *flow = ControlFlow::WaitUntil(app.wake);
        let msg = match event {
            Event::UserEvent(Action::Command(cmd)) if cmd == "mini" && !app.signing_out => {
                app.mini.hub(target).err().unwrap_or_default()
            }
            Event::UserEvent(Action::Mini(id, cmd)) => {
                app.mini.handle(id, &cmd, target);
                ""
            }
            Event::WindowEvent {
                window_id, event, ..
            } if window_id != app.window.id() => {
                match event {
                    WindowEvent::CloseRequested => app.mini.close(window_id),
                    WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                        app.mini.resize(window_id)
                    }
                    _ => return,
                }
                ""
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                app.close(false, flow);
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                app.resize();
                ""
            }
            Event::UserEvent(Action::Quit) => {
                app.close(true, flow);
                return;
            }
            Event::UserEvent(Action::Command(cmd)) if cmd == "close" || cmd == "quit" => {
                app.close(cmd == "quit", flow);
                return;
            }
            Event::UserEvent(Action::Command(cmd)) => app.command(&cmd).unwrap_or_else(|e| e),
            Event::UserEvent(Action::Loading(id, started)) => {
                let page = if app.chat.id == id {
                    &mut app.chat
                } else if let Some(page) = app.pending.as_mut().filter(|p| p.id == id) {
                    page
                } else {
                    return;
                };
                let css = if started {
                    Ok(String::new())
                } else {
                    chat::read_css(&app.css, app.prefs.skin)
                };
                app.wake = Instant::now();
                let result = page.load(
                    &app.window,
                    started,
                    app.prefs.zoom,
                    css.as_deref().unwrap_or(config::THEME),
                );
                css.err().or(result.err()).unwrap_or_default()
            }
            Event::UserEvent(Action::Ready(id, state)) => {
                app.ready(id, state);
                *flow = ControlFlow::WaitUntil(app.wake);
                return;
            }
            Event::UserEvent(Action::Portrait(id, png)) => {
                if app.portrait.as_ref().is_some_and(|p| p.id == id)
                    && app.signed_in
                    && !app.signing_out
                {
                    app.portrait = None;
                    app.avatar(&png);
                }
                return;
            }
            Event::UserEvent(Action::SignedOut(ok)) => app.complete_logout(ok),
            Event::UserEvent(Action::Blocked) => "仅允许在此窗口打开抖音页面",
            Event::UserEvent(Action::Show) => {
                app.show();
                ""
            }
            _ => return,
        };
        *flow = ControlFlow::WaitUntil(app.wake);
        app.refresh_frame(msg);
    })
}

fn main() {
    if let Err(e) = run() {
        let message: Vec<u16> =
            format!("多闪桌面版启动失败。请检查 WebView2 运行时和本地数据目录。\n{e}\0")
                .encode_utf16()
                .collect();
        // SAFETY: Both strings are NUL-terminated, valid UTF-16 pointers for the call.
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
            MessageBoxW(
                std::ptr::null_mut(),
                message.as_ptr(),
                windows_sys::w!("多闪桌面版"),
                MB_ICONERROR,
            );
        }
    }
}
