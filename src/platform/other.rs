use crate::{bridge::Command, layout::Place};
use tao::{dpi::PhysicalPosition, window::Window};
use wry::{WebView, WebViewBuilder};

pub struct Instance;

impl Instance {
    pub fn claim(_silent: bool) -> Option<Self> {
        Some(Self)
    }
    pub fn listen(self, _: impl Fn() + Send + 'static, _: impl Fn() + Send + 'static) {}
}

pub struct Shell;

impl Shell {
    pub fn new(_: &Window, _: impl Fn(Command) + 'static, _: impl Fn() + 'static) -> Self {
        Self
    }
    pub fn hold_page_size(&self, _hold: bool) {}
    pub fn set_playing(&self, _playing: bool) {}
    pub fn set_shortcuts(&self, _on: bool) -> Vec<&'static str> {
        Vec::new()
    }
}

/// There is always a title bar here, and the panel lies below the player.
pub struct Frame;

impl Frame {
    pub fn new(_: &Window, _: &WebView) -> Self {
        Self
    }
    pub fn set_frameless(&self, _on: bool) {}
    pub fn gained_rows(&self) -> u32 {
        0
    }
    pub fn set_panel(&self, _panel: Option<&WebView>) {}
    pub fn hold(&self, _hold: bool) {}
    pub fn set_docked(&self, _docked: bool) {}
    pub fn open_system_menu(&self) {}
}

pub fn style_mini(_window: &Window) {}

pub fn refresh_rate(_window: &Window) -> Option<u32> {
    None
}

pub fn corner_position(_: &Window, _: i32, _: i32) -> Option<PhysicalPosition<i32>> {
    None
}

pub fn is_maximized(window: &Window) -> bool {
    window.is_maximized()
}

pub fn clock_in(_minutes: u32) -> Option<String> {
    None
}

pub fn runtime_ready() -> bool {
    true
}

pub fn show_error(message: &str) {
    eprintln!("Rustube Music: {message}");
}

pub fn open_external(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

pub fn style_window(_window: &Window) {}

pub fn configure(builder: WebViewBuilder<'_>) -> WebViewBuilder<'_> {
    builder
}

pub fn build_webview(
    builder: WebViewBuilder<'_>,
    window: &Window,
    _place: Place,
) -> wry::Result<WebView> {
    use tao::platform::unix::WindowExtUnix;
    use wry::WebViewBuilderExtUnix;
    builder.build_gtk(window.default_vbox().expect("window has a container"))
}

pub fn watch_fullscreen(_: &WebView, _: impl Fn(bool) + 'static) {}

pub fn close_rustune() {}

pub fn watch_crash(_: &WebView, _: impl Fn() + 'static) {}

pub fn save_memory(_: &WebView, _hidden: bool) {}

pub fn starts_with_system() -> bool {
    false
}

pub fn set_starts_with_system(_enabled: bool) -> bool {
    false
}

pub fn tray_icon() -> Option<tray_icon::Icon> {
    None
}

pub fn with_icons(_builder: tao::window::WindowBuilder) -> Option<tao::window::WindowBuilder> {
    None
}

pub fn computer_name() -> String {
    std::env::var("HOSTNAME").unwrap_or_default()
}

pub fn lan_addresses() -> Vec<(String, std::net::Ipv4Addr)> {
    vec![("This PC".into(), std::net::Ipv4Addr::LOCALHOST)]
}

/// Uses curl, which is enough for development.
pub fn http_get(address: &str, _limit: usize) -> Result<(u16, Vec<u8>), String> {
    let output = std::process::Command::new("curl")
        .args([
            "-sSL",
            "--max-time",
            "20",
            "-w",
            "%{http_code}",
            "--",
            address,
        ])
        .output()
        .map_err(|e| e.to_string())?;
    let mut body = output.stdout;
    let code = body.split_off(body.len().saturating_sub(3));
    let code = String::from_utf8_lossy(&code).parse().unwrap_or(0);
    if code == 0 {
        return Err("Could not reach the internet.".into());
    }
    Ok((code, body))
}
