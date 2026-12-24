use crate::{Action, drag, links, set_border};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{collections::HashMap, path::PathBuf};
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event_loop::{EventLoopProxy, EventLoopWindowTarget},
    window::{Icon, Window, WindowBuilder, WindowId},
};
use wry::{NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const LOCAL: &str = "http://dsmini.localhost/";
type Target = EventLoopWindowTarget<Action>;
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Link,
    Game,
    Center,
    Search,
}

#[derive(Serialize, Deserialize, Clone)]
struct Item {
    kind: Kind,
    title: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    art: String,
}
impl Item {
    fn normalize(mut self) -> Result<Self> {
        self.title = self.title.trim().to_string();
        if self.title.is_empty()
            || self.title.chars().count() > 60
            || self.title.chars().any(char::is_control)
        {
            return Err("名称请填写 1 到 60 个字符");
        }
        self.url = match self.kind {
            Kind::Center | Kind::Game => links::GAMES.to_owned(),
            Kind::Link => links::share(&self.url).ok_or("请使用抖音小程序的 HTTPS 分享链接")?,
            Kind::Search => links::search(&self.title).ok_or("请检查搜索词")?,
        };
        Ok(self)
    }
}
struct Popup {
    page: Option<WebView>,
    bar: WebView,
    window: Window,
    item: Option<Item>,
    top: u32,
}
impl Popup {
    fn focus(&self) {
        if self.window.is_minimized() {
            self.window.set_minimized(false)
        }
        self.window.set_visible(true);
        self.window.set_focus();
    }
    fn emit(&self, event: &str, value: serde_json::Value) {
        let data = json!({"event":event,"value":value});
        let _ = self
            .bar
            .evaluate_script(&format!("window.receive?.({data})"));
    }
    fn resize(&self) {
        if self.window.is_minimized() {
            return;
        }
        let size = self.window.inner_size();
        let _ = self.bar.set_bounds(Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: size.into(),
        });
        if let Some(web) = &self.page {
            let _ = web.set_bounds(page_rect(&self.window, self.top));
        }
    }
    fn on_load(&self) {
        let (Some(web), Some(item)) = (&self.page, &self.item) else {
            return;
        };
        if item.kind == Kind::Game || item.kind == Kind::Center {
            let needle = if item.kind == Kind::Game {
                &item.title[..]
            } else {
                ""
            };
            let _ = web.evaluate_script(&format!(
                "({})({})",
                include_str!("../ui/games.js"),
                json!(needle)
            ));
        }
    }
}
fn page_rect(win: &Window, bar: u32) -> Rect {
    let size = win.inner_size();
    let top = (bar as f64 * win.scale_factor()).round() as u32;
    let edge = (4. * win.scale_factor()).round() as u32;
    Rect {
        position: PhysicalPosition::new(edge as i32, top as i32).into(),
        size: PhysicalSize::new(
            size.width.saturating_sub(2 * edge).max(1),
            size.height.saturating_sub(top + edge).max(1),
        )
        .into(),
    }
}

pub struct Manager {
    windows: HashMap<WindowId, Popup>,
    proxy: EventLoopProxy<Action>,
    local: WebContext,
    remote: WebContext,
    light: bool,
}
impl Manager {
    pub fn new(proxy: EventLoopProxy<Action>, data: PathBuf, light: bool) -> Self {
        Self {
            windows: HashMap::new(),
            proxy,
            local: WebContext::new(Some(data.join("MiniPanel"))),
            remote: WebContext::new(Some(crate::config::profile(&data))),
            light,
        }
    }
    pub fn has_hub(&self) -> bool {
        self.windows.values().any(|w| w.item.is_none())
    }
    pub fn hub(&mut self, target: &Target) -> Result<()> {
        self.open(None, target)
    }
    pub fn close(&mut self, id: WindowId) {
        self.windows.remove(&id);
    }
    pub fn close_all(&mut self) {
        self.windows.clear();
    }
    pub fn resize(&self, id: WindowId) {
        if let Some(w) = self.windows.get(&id) {
            w.resize()
        }
    }
    pub fn theme(&mut self, light: bool) {
        self.light = light;
        for w in self.windows.values() {
            set_border(&w.window, light);
            w.emit("theme", json!(light));
        }
    }
    fn open(&mut self, item: Option<Item>, target: &Target) -> Result<()> {
        let key = |i: &Item| {
            (
                i.url.clone(),
                if i.kind == Kind::Game {
                    i.title.clone()
                } else {
                    String::new()
                },
            )
        };
        if let Some(existing) = self
            .windows
            .values()
            .find(|p| p.item.as_ref().map(key) == item.as_ref().map(key))
        {
            existing.focus();
            return Ok(());
        }
        let hub = item.is_none();
        let compact = item.as_ref().is_some_and(|i| i.kind == Kind::Link);
        let label = item.as_ref().map(|i| i.title.as_str()).unwrap_or("小程序");
        let screen = target
            .primary_monitor()
            .map(|m| m.size().to_logical::<u32>(m.scale_factor()))
            .unwrap_or(LogicalSize::new(1280, 900));
        let width = if hub {
            636
        } else if compact {
            430
        } else {
            1090
        };
        let height = if hub { 780 } else { 810 };
        let min = if hub {
            460
        } else if compact {
            360
        } else {
            680
        };
        let icon = Icon::from_rgba(include_bytes!("../ui/icon.rgba").to_vec(), 64, 64).ok();
        let win = WindowBuilder::new()
            .with_title(format!("{label} · 多闪"))
            .with_window_icon(icon)
            .with_decorations(false)
            .with_visible(false)
            .with_inner_size(LogicalSize::new(
                width.min(screen.width.saturating_sub(60)),
                height.min(screen.height.saturating_sub(90)),
            ))
            .with_min_inner_size(LogicalSize::new(min, 420))
            .build(target)
            .map_err(|_| "无法创建小程序窗口")?;
        set_border(&win, self.light);
        let id = win.id();
        let proxy = self.proxy.clone();
        let html = include_str!("../ui/mini.html")
            .replace("/*STYLE*/", include_str!("../ui/mini.css"))
            .replace("/*SCRIPT*/", include_str!("../ui/mini.js"))
            .replace(
                "<!--COVERS-->",
                if hub {
                    include_str!("../ui/covers.svg")
                } else {
                    ""
                },
            )
            .replace("__THEME__", if self.light { "light" } else { "dark" })
            .replace("__MODE__", if hub { "hub" } else { "viewer" });
        // No link, title or other user-provided data is interpolated into this document.
        let bar=WebViewBuilder::new_with_web_context(&mut self.local)
            .with_custom_protocol("dsmini".into(), move |_,_|wry::http::Response::builder()
                .header("Content-Type","text/html; charset=utf-8").header("Cache-Control","no-store")
                .header("Content-Security-Policy","default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'")
                .body(std::borrow::Cow::Owned(html.as_bytes().to_vec())).unwrap())
            .with_url("dsmini://localhost/").with_navigation_handler(|s|s==LOCAL)
            .with_new_window_req_handler(|_,_|NewWindowResponse::Deny)
            .with_devtools(false).with_hotkeys_zoom(false)
            .with_ipc_handler(move |req|{if req.uri()==LOCAL && req.body().len()<=16384{let _=proxy.send_event(Action::Mini(id,req.into_body()));}})
            .with_bounds(Rect{position:PhysicalPosition::new(0,0).into(),size:win.inner_size().into()})
            .build_as_child(&win).map_err(|_|"无法打开小程序面板")?;
        let top = 52;
        let page = if let Some(i) = &item {
            let tx = self.proxy.clone();
            let tx2 = self.proxy.clone();
            let tx3 = self.proxy.clone();
            let view = WebViewBuilder::new_with_web_context(&mut self.remote)
                .with_url(i.url.clone())
                .with_navigation_handler(move |url| {
                    if links::allowed(&url) {
                        true
                    } else {
                        let _ = tx.send_event(Action::Mini(id, "blocked".into()));
                        false
                    }
                })
                .with_new_window_req_handler(move |url, _| {
                    if links::allowed(&url) {
                        NewWindowResponse::Allow
                    } else {
                        let _ = tx2.send_event(Action::Mini(id, "blocked".into()));
                        NewWindowResponse::Deny
                    }
                })
                .with_on_page_load_handler(move |e, _| {
                    if matches!(e, PageLoadEvent::Finished) {
                        let _ = tx3.send_event(Action::Mini(id, "loaded".into()));
                    }
                })
                .with_bounds(page_rect(&win, top))
                .build_as_child(&win)
                .map_err(|_| "无法加载小程序页面")?;
            Some(view)
        } else {
            None
        };
        let popup = Popup {
            bar,
            page,
            window: win,
            item,
            top,
        };
        popup.resize();
        popup.focus();
        self.windows.insert(id, popup);
        Ok(())
    }
    pub fn handle(&mut self, id: WindowId, cmd: &str, target: &Target) {
        if let Err(e) = self.dispatch(id, cmd, target) {
            if let Some(w) = self.windows.get(&id) {
                w.emit("error", json!(e))
            }
        }
    }
    fn dispatch(&mut self, id: WindowId, cmd: &str, target: &Target) -> Result<()> {
        let Some(w) = self.windows.get_mut(&id) else {
            return Ok(());
        };
        match cmd {
            "close" => self.close(id),
            "min" => w.window.set_minimized(true),
            "max" => w.window.set_maximized(!w.window.is_maximized()),
            "ready" => w.emit("ready", json!({"item":w.item,"light":self.light})),
            "loaded" => w.on_load(),
            "blocked" => return Err("当前页面需要抖音客户端，请使用更多菜单"),
            "pc" => links::open_pc()?,
            "hub" => self.hub(target)?,
            "refresh" => {
                if let Some(view) = &w.page {
                    view.reload().map_err(|_| "刷新失败")?
                }
            }
            "external" => {
                if let Some(item) = &w.item {
                    links::open_browser(&item.url)?
                }
            }
            "menu" | "collapse" | "scan" => {
                w.top = match cmd {
                    "menu" => 119,
                    "scan" => 335,
                    _ => 52,
                };
                w.resize();
                if cmd == "scan"
                    && let Some(item) = &w.item
                {
                    let matrix =
                        links::qr(&item.url).ok_or("链接太长，请在抖音内重新复制短链接")?;
                    w.emit("qr", json!(matrix));
                }
            }
            _ if cmd.starts_with("link:") => {
                let url = links::share(&cmd[5..]).ok_or("没有找到有效的抖音分享链接")?;
                w.emit("link", json!(url));
            }
            _ if cmd.starts_with("open:") => {
                let item = serde_json::from_str::<Item>(&cmd[5..])
                    .map_err(|_| "无法识别小程序")?
                    .normalize()?;
                self.open(Some(item.clone()), target)?;
                if let Some(prev) = self.windows.get(&id) {
                    prev.emit("opened", json!(item));
                }
            }
            _ => {
                if let Some(hit) = drag::hit_test(cmd) {
                    drag::start(&w.window, hit)?;
                }
            }
        };
        Ok(())
    }
}
