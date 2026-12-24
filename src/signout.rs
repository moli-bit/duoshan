use webview2_com::{
    ClearBrowsingDataCompletedHandler,
    Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES, ICoreWebView2_13, ICoreWebView2Profile2,
    },
};
use windows_core::Interface;
use wry::WebViewExtWindows;

/// Start clearing cookies for the supplied chat profile. On successful dispatch,
/// WebView2 calls `done` asynchronously. Return dispatch errors to the caller.
pub fn clear(
    view: &wry::WebView,
    done: impl FnOnce(bool) + Send + 'static,
) -> Result<(), &'static str> {
    let web = view
        .webview()
        .cast::<ICoreWebView2_13>()
        .map_err(|_| "当前 WebView2 版本不支持退出登录")?;
    // SAFETY: Use the view's own COM interface on the owning UI thread.
    let profile = unsafe { web.Profile() }
        .and_then(|profile| profile.cast::<ICoreWebView2Profile2>())
        .map_err(|_| "无法访问聊天窗口的登录会话")?;
    let callback = ClearBrowsingDataCompletedHandler::create(Box::new(move |result| {
        done(result.is_ok());
        Ok(())
    }));
    // SAFETY: WebView2 retains the owned COM callback until completion. Restrict
    // the operation to cookies, leaving other site data and browser profiles intact.
    unsafe { profile.ClearBrowsingData(COREWEBVIEW2_BROWSING_DATA_KINDS_COOKIES, &callback) }
        .map_err(|_| "无法启动退出登录操作，请重试")
}
