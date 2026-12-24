# 第三方组件

学习分享和 Claude 使用声明仅针对本项目的原创部分。第三方组件沿用各自的许可。

- 桌面窗口由 [Tao](https://github.com/tauri-apps/tao) 管理，网页容器使用 [Wry](https://github.com/tauri-apps/wry) 和 [webview2-rs](https://github.com/wravery/webview2-rs)。
- Windows x64 发行版静态链接 [Microsoft.Web.WebView2 1.0.3650.58](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3650.58) 的 WebView2Loader。WebView2 浏览器运行时由系统提供。
- 二维码由 [qrcode](https://crates.io/crates/qrcode) 在本机生成。Rust 依赖的具体版本和来源见 [Cargo.lock](Cargo.lock)。
- 组件许可和声明见 [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt)，也可在应用设置中查看。

抖音网页、账号头像、聊天内容、分享链接及其对应服务归各自权利人所有。仓库不包含抖音的线上网页代码、账号资料或聊天记录。
