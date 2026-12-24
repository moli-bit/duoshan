use crate::config::is_official;
use qrcode::{Color, QrCode};
use std::ptr::{null, null_mut};
use url::Url;
use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

pub const GAMES: &str = "https://www.douyin.com/microgame";
const MAX_LINK: usize = 2048;

// Url::parse normalizes tabs, newlines and backslashes. Reject ambiguous input
// before parsing so that the WebView and Windows receive the same destination.
fn https(raw: &str) -> Option<Url> {
    if raw.len() > 8192
        || !raw.get(..8)?.eq_ignore_ascii_case("https://")
        || raw
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return None;
    }
    let authority = raw[8..].split(['/', '?', '#']).next()?;
    if authority.is_empty() || !authority.is_ascii() || authority.contains(['@', '%']) {
        return None;
    }
    let url = Url::parse(raw).ok()?;
    (url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(url)
}

fn shared_page(url: &Url) -> bool {
    match url.host_str() {
        Some("z.douyin.com" | "v.douyin.com") => !url.path().trim_matches('/').is_empty(),
        Some("m.zjbyte.net") => {
            url.path().trim_end_matches('/') == "/share/douyin"
                && url
                    .query_pairs()
                    .any(|(key, value)| key == "token" && !value.trim().is_empty())
        }
        Some("www.douyin.com" | "douyin.com") => matches!(
            url.path_segments().and_then(|mut s| s.next()),
            Some("microgame" | "miniapp" | "microapp" | "miniprogram" | "minigame")
        ),
        Some("game.douyin.com" | "miniapp.douyin.com" | "microapp.douyin.com") => true,
        _ => false,
    }
}

/// Extract a link without resolving short URLs or transmitting the share text.
pub fn share(raw: &str) -> Option<String> {
    if raw.len() > 8192 || raw.chars().any(char::is_control) {
        return None;
    }
    let lowercase = raw.to_ascii_lowercase();
    for (start, _) in lowercase.match_indices("https://") {
        if raw[..start].ends_with(|c: char| c.is_ascii_alphanumeric() || "/@=?&".contains(c)) {
            continue;
        }
        let candidate = raw[start..]
            .split(|c: char| c.is_whitespace() || "。，！？、；：“”‘’（）【】《》…<>\"".contains(c))
            .next()?
            .trim_end_matches(['.', ',', '!', ';', ')', ']', '}', '\'']);
        if let Some(url) = https(candidate).filter(shared_page)
            && url.as_str().len() <= MAX_LINK
        {
            return Some(url.into());
        }
    }
    None
}

pub fn search(term: &str) -> Option<String> {
    if term.chars().any(char::is_control) {
        return None;
    }
    let term = term.trim();
    if matches!(term, "" | "." | "..") || term.chars().count() > 100 {
        return None;
    }
    let mut url = Url::parse("https://www.douyin.com/search").ok()?;
    url.path_segments_mut().ok()?.push(term);
    Some(url.into())
}

fn destination(raw: &str) -> Option<Url> {
    https(raw).filter(|url| is_official(url.as_str()) || shared_page(url))
}

pub fn allowed(raw: &str) -> bool {
    destination(raw).is_some()
}

/// Dark modules are '1'. The caller adds a four-module quiet zone when drawing.
pub fn qr(text: &str) -> Option<Vec<String>> {
    if text.len() > MAX_LINK || text.trim().is_empty() || text.chars().any(char::is_control) {
        return None;
    }
    let code = QrCode::new(text.as_bytes()).ok()?;
    let size = code.width();
    Some(
        code.into_colors()
            .chunks(size)
            .map(|row| {
                row.iter()
                    .map(|&color| if color == Color::Dark { '1' } else { '0' })
                    .collect()
            })
            .collect(),
    )
}

fn open(target: &str) -> bool {
    let wide: Vec<u16> = target.encode_utf16().chain([0]).collect();
    // SAFETY: Only a validated HTTPS URL or our fixed registered URI can reach
    // this function. Both strings are valid for the call. No command arguments.
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            windows_sys::w!("open"),
            wide.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    result as isize > 32
}

pub fn open_browser(raw: &str) -> Result<(), &'static str> {
    let url = destination(raw).ok_or("仅允许打开抖音官方 HTTPS 链接")?;
    open(url.as_str()).then_some(()).ok_or("无法打开默认浏览器")
}

pub fn open_pc() -> Result<(), &'static str> {
    open("douyin-pc://")
        .then_some(())
        .ok_or("无法唤起抖音，请检查电脑版是否已安装并关联")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_official_links_from_share_text() {
        for link in [
            "https://z.douyin.com/abc_8/",
            "https://v.douyin.com/abc?from=share",
            "https://m.zjbyte.net/share/douyin/?token=ab%2Bcd&x=2",
            "https://www.douyin.com/miniapp/tt123",
            GAMES,
        ] {
            assert_eq!(
                share(&format!("复制这条链接【{link}】，打开抖音。")).as_deref(),
                Some(link)
            );
            assert!(allowed(link));
        }
    }

    #[test]
    fn rejects_ambiguous_or_unrelated_urls() {
        for bad in [
            "http://v.douyin.com/abc",
            "https://v.douyin.com.evil.invalid/abc",
            "https://user:password@z.douyin.com/abc",
            "https://@z.douyin.com/abc",
            "https://z.douyin.com:8080/abc",
            "https://z.douyin.com/abc\nxyz",
            "https://z.douyin.com\\@evil.invalid/abc",
            "https://m.zjbyte.net/share/douyin/?token=",
            "https://m.zjbyte.net/other?token=abc",
            "https://invalid.example/?link=https://z.douyin.com/abc",
            "douyin-pc://",
        ] {
            assert!(share(bad).is_none(), "{bad}");
            assert!(!allowed(bad), "{bad}");
        }
        assert!(share("https://www.douyin.com/chat").is_none());
        assert!(allowed(crate::config::CHAT));
    }

    #[test]
    fn search_encodes_a_single_segment() {
        let url = search("  /测试?x#y%  ").unwrap();
        assert!(allowed(&url));
        assert!(url.starts_with("https://www.douyin.com/search/%2F"));
        assert!(url.ends_with("%3Fx%23y%25"));
        for term in ["", "  ", "..", "a\0b", &"字".repeat(101)] {
            assert!(search(term).is_none());
        }
    }

    #[test]
    fn qr_is_square_and_bounded() {
        let rows = qr(GAMES).unwrap();
        assert!(rows[0].starts_with("1111111"));
        assert!(
            rows.iter()
                .all(|r| r.len() == rows.len() && r.bytes().all(|c| matches!(c, b'0' | b'1')))
        );
        assert!(qr("").is_none());
        assert!(qr(&"x".repeat(MAX_LINK + 1)).is_none());
    }
}
