use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

// Wry serves the embedded document through this virtual host on Windows.
pub const FRAME_URL: &str = "http://dsframe.localhost/";
pub const CHAT: &str = "https://www.douyin.com/chat?isPopup=1";
pub const THEME: &str = include_str!("../ui/chat.css");

#[derive(Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct Preferences {
    pub width: u32,
    pub height: u32,
    pub zoom: u16,
    pub skin: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            width: 1090,
            height: 758,
            zoom: 100,
            skin: true,
        }
    }
}

impl Preferences {
    pub fn load(path: &Path) -> Self {
        let mut p: Self = fs::read(path)
            .ok()
            .and_then(|s| serde_json::from_slice(&s).ok())
            .unwrap_or_default();
        p.width = p.width.clamp(760, 7680);
        p.height = p.height.clamp(530, 4320);
        p.zoom = p.zoom.clamp(70, 150);
        p
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        fs::write(path, serde_json::to_vec_pretty(self)?)
    }
}

pub fn profile(data: &Path) -> PathBuf {
    // The first preview already has its own WebView2 session. Reopen it in
    // place on that machine only. Never read, export, or copy browser cookies.
    let preview = env::temp_dir().join("DuoShanDesktop-UI-check");
    let current = data.join("WebView2");
    if preview.is_dir() && !current.exists() {
        preview
    } else {
        current
    }
}

pub fn style_path(data: &Path) -> PathBuf {
    let local = env::current_exe().unwrap().with_file_name("chat.css");
    if local.is_file() {
        return local;
    }
    data.join("chat.css")
}

pub fn is_official(s: &str) -> bool {
    url::Url::parse(s).is_ok_and(|u| {
        u.scheme() == "https"
            && u.port().is_none()
            && u.username().is_empty()
            && u.password().is_none()
            && matches!(
                u.host_str(),
                Some("www.douyin.com" | "douyin.com" | "passport.douyin.com" | "sso.douyin.com")
            )
    })
}

pub fn theme_script(css: &str) -> String {
    let json = serde_json::to_string(css).unwrap();
    format!("({})({json})", include_str!("../ui/theme.js"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restrict_top_level_urls() {
        assert!(is_official(CHAT));
        for bad in [
            "http://www.douyin.com/",
            "https://www.douyin.com.evil.invalid",
            "file:///tmp",
            "https://bad.invalid@www.douyin.com",
            "https://www.douyin.com:8888",
            "javascript:void(0)",
        ] {
            assert!(!is_official(bad));
        }
    }
    #[test]
    fn custom_css_is_passed_as_data() {
        let css = "a{content:'\n\";alert(1)//'}";
        let script = theme_script(css);
        assert!(script.ends_with(&format!("({})", serde_json::to_string(css).unwrap())));
    }
    #[test]
    fn settings_recover_and_clamp() {
        let file = env::temp_dir().join(format!("duoshan-test-prefs-{}.json", std::process::id()));
        fs::write(&file, "{bad").unwrap();
        assert_eq!(Preferences::load(&file).zoom, 100);
        let pref = Preferences {
            width: 1,
            height: 0,
            zoom: 999,
            skin: false,
        };
        pref.save(&file).unwrap();
        let restored = Preferences::load(&file);
        assert_eq!(
            (
                restored.width,
                restored.height,
                restored.zoom,
                restored.skin
            ),
            (760, 530, 150, false)
        );
        fs::remove_file(file).unwrap();
    }
}
