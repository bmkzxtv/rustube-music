use crate::layout::Place;
use std::{
    ffi::c_void,
    net::Ipv4Addr,
    os::windows::{ffi::OsStrExt, fs::MetadataExt},
    time::Duration,
};
use tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    platform::windows::WindowExtWindows,
    window::Window,
};
use url::Url;
use webview2_com::{
    ContainsFullScreenElementChangedEventHandler,
    Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
    ProcessFailedEventHandler,
};
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::{
        Foundation::{
            CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_BUFFER_OVERFLOW, ERROR_SUCCESS,
            HANDLE, HWND, WAIT_OBJECT_0,
        },
        Graphics::{
            Dwm::{
                DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
                DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
            },
            Gdi::{
                EnumDisplaySettingsW, GetMonitorInfoW, MonitorFromWindow, DEVMODEW,
                ENUM_CURRENT_SETTINGS, MONITORINFO, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST,
            },
        },
        NetworkManagement::{
            IpHelper::{
                GetAdaptersAddresses, GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST,
                GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, IF_TYPE_ETHERNET_CSMACD,
                IF_TYPE_IEEE80211, IP_ADAPTER_ADDRESSES_LH,
            },
            Ndis::IfOperStatusUp,
        },
        Networking::{
            WinHttp::{
                WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
                WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
                WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
                WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
            },
            WinSock::{AF_INET, SOCKADDR_IN},
        },
        System::{
            Registry::{
                RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ,
                RRF_RT_REG_SZ,
            },
            SystemInformation::GetLocalTime,
            Threading::{
                CreateEventW, OpenEventW, SetEvent, WaitForMultipleObjects, EVENT_MODIFY_STATE,
                INFINITE, SYNCHRONIZATION_SYNCHRONIZE,
            },
        },
        UI::{
            Shell::ShellExecuteW,
            WindowsAndMessaging::{
                AllowSetForegroundWindow, GetSystemMetrics, IsZoomed, MessageBoxW, ASFW_ANY, IDYES,
                MB_ICONERROR, MB_ICONINFORMATION, MB_YESNO, SM_CXICON, SM_CXSMICON, SW_SHOWNORMAL,
            },
        },
    },
};
use wry::{
    MemoryUsageLevel, Rect, ScrollBarStyle, WebView, WebViewBuilder, WebViewBuilderExtWindows,
    WebViewExtWindows,
};

#[path = "windows_frame.rs"]
mod frame;
#[path = "windows_shell.rs"]
mod shell;
pub use frame::Frame;
pub use shell::Shell;

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_NAME: PCWSTR = w!("Rustube Music");
const RUNTIME_PAGE: &str = "https://developer.microsoft.com/microsoft-edge/webview2/";

const SHOW_EVENT: PCWSTR = w!(r"Local\RustubeMusic-Show");
const QUIT_EVENT: PCWSTR = w!(r"Local\RustubeMusic-Quit");

/// Marks this copy as the running one, and lets later launches talk to it.
pub struct Instance {
    show: HANDLE,
    quit: HANDLE,
    /// Its name identifies this build. Kept open for as long as the app runs.
    _build: HANDLE,
}

// The handles are only used with thread-safe Win32 calls.
unsafe impl Send for Instance {}

impl Instance {
    /// `None` means this build is already running. That copy is asked to show
    /// itself, unless this launch was meant to be silent. A different build is
    /// asked to quit instead, so that opening a new version replaces the old one.
    pub fn claim(silent: bool) -> Option<Self> {
        let build = HSTRING::from(format!(r"Local\RustubeMusic-Build-{:x}", build_id()));
        for _ in 0..60 {
            unsafe {
                let show = CreateEventW(None, false, false, SHOW_EVENT);
                let already = GetLastError() == ERROR_ALREADY_EXISTS;
                let show = show.ok()?;
                if !already {
                    let quit = CreateEventW(None, false, false, QUIT_EVENT).ok()?;
                    let _build = CreateEventW(None, false, false, &build).ok()?;
                    return Some(Self { show, quit, _build });
                }
                let same_build = open_event(&build).map(|e| CloseHandle(e)).is_some();
                if same_build || silent {
                    if !silent {
                        // Windows only lets the program the user just started hand over focus.
                        let _ = AllowSetForegroundWindow(ASFW_ANY);
                        let _ = SetEvent(show);
                    }
                    let _ = CloseHandle(show);
                    return None;
                }
                let _ = CloseHandle(show);
                // It may still be starting. Then the next round finds it.
                if let Some(quit) = open_event(&HSTRING::from_wide(QUIT_EVENT.as_wide())) {
                    let _ = SetEvent(quit);
                    let _ = CloseHandle(quit);
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        None
    }

    /// Calls back when the user starts the app again, or starts a newer build.
    pub fn listen(self, on_show: impl Fn() + Send + 'static, on_quit: impl Fn() + Send + 'static) {
        std::thread::spawn(move || {
            let me = self;
            loop {
                let which = unsafe { WaitForMultipleObjects(&[me.show, me.quit], false, INFINITE) };
                match which.0.wrapping_sub(WAIT_OBJECT_0.0) {
                    0 => on_show(),
                    1 => on_quit(),
                    _ => break,
                }
            }
        });
    }
}

fn open_event(name: &HSTRING) -> Option<HANDLE> {
    let access = EVENT_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE;
    unsafe { OpenEventW(access, false, name).ok() }
}

/// Changes whenever the program file is replaced.
fn build_id() -> u64 {
    std::env::current_exe()
        .and_then(std::fs::metadata)
        .map(|m| m.last_write_time() ^ m.file_size())
        .unwrap_or(0)
}

pub fn computer_name() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_default()
}

/// This computer's addresses on local networks, the most likely one first.
/// Left out are VPNs and virtual machines, which a phone cannot reach.
pub fn lan_addresses() -> Vec<(String, Ipv4Addr)> {
    let mut size = 32 * 1024u32;
    let mut buffer: Vec<u64> = Vec::new();
    let flags = GAA_FLAG_INCLUDE_GATEWAYS
        | GAA_FLAG_SKIP_ANYCAST
        | GAA_FLAG_SKIP_MULTICAST
        | GAA_FLAG_SKIP_DNS_SERVER;
    let mut result = ERROR_BUFFER_OVERFLOW.0;
    for _ in 0..3 {
        buffer = vec![0; (size as usize).div_ceil(8)];
        result = unsafe {
            GetAdaptersAddresses(
                AF_INET.0.into(),
                flags,
                None,
                Some(buffer.as_mut_ptr().cast()),
                &mut size,
            )
        };
        if result != ERROR_BUFFER_OVERFLOW.0 {
            break;
        }
    }
    let mut found = Vec::new();
    if result == 0 {
        let mut next = buffer.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        // SAFETY: Windows filled the buffer with a linked list that ends in null.
        while let Some(adapter) = unsafe { next.as_ref() } {
            next = adapter.Next;
            let usual = matches!(adapter.IfType, IF_TYPE_ETHERNET_CSMACD | IF_TYPE_IEEE80211);
            if !usual || adapter.OperStatus != IfOperStatusUp {
                continue;
            }
            let name = unsafe { adapter.Description.to_string() }
                .unwrap_or_default()
                .to_lowercase();
            let network = unsafe { adapter.FriendlyName.to_string() }.unwrap_or_default();
            let made_up = [
                "virtual",
                "hyper-v",
                "vmware",
                "vpn",
                "tap-",
                "wintun",
                "wireguard",
            ];
            let gateway = !adapter.FirstGatewayAddress.is_null();
            let mut unicast = adapter.FirstUnicastAddress;
            while let Some(entry) = unsafe { unicast.as_ref() } {
                unicast = entry.Next;
                let socket = entry.Address.lpSockaddr.cast::<SOCKADDR_IN>();
                let ip = Ipv4Addr::from(unsafe { (*socket).sin_addr.S_un.S_addr }.to_ne_bytes());
                if ip.is_private() && !made_up.iter().any(|m| name.contains(m)) {
                    found.push((!gateway, network.clone(), ip));
                }
            }
        }
    }
    found.sort_by_key(|(no_gateway, ..)| *no_gateway);
    found.into_iter().map(|(_, name, ip)| (name, ip)).collect()
}

/// Gets an https address with Windows' own web client, so the system's proxy
/// and certificates apply. Returns the HTTP status and the body.
pub fn http_get(address: &str, limit: usize) -> Result<(u16, Vec<u8>), String> {
    struct Handle(*mut c_void);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
    let offline = |_| "Could not reach the internet.".to_owned();
    let open = |raw: *mut c_void| {
        if raw.is_null() {
            Err(offline(()))
        } else {
            Ok(Handle(raw))
        }
    };

    let url = Url::parse(address).map_err(|e| e.to_string())?;
    let host = url
        .host_str()
        .filter(|_| url.scheme() == "https")
        .ok_or("Only https is used.")?;
    let path = &url[url::Position::BeforePath..url::Position::AfterQuery];
    let agent = HSTRING::from(concat!("RustubeMusic/", env!("CARGO_PKG_VERSION")));
    unsafe {
        let session = open(WinHttpOpen(
            &agent,
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            None,
            None,
            0,
        ))?;
        let _ = WinHttpSetTimeouts(session.0, 10_000, 10_000, 10_000, 30_000);
        let port = url.port_or_known_default().unwrap_or(443);
        let connection = open(WinHttpConnect(session.0, &HSTRING::from(host), port, 0))?;
        let request = open(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            &HSTRING::from(path),
            None,
            None,
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(|_| offline(()))?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(|_| offline(()))?;

        let (mut code, mut length) = (0u32, 4u32);
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            None,
            Some((&raw mut code).cast()),
            &mut length,
            std::ptr::null_mut(),
        )
        .map_err(|_| offline(()))?;

        let mut body = Vec::new();
        let mut chunk = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0;
            WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut read,
            )
            .map_err(|_| offline(()))?;
            if read == 0 {
                return Ok((code as u16, body));
            }
            body.extend_from_slice(&chunk[..read as usize]);
            if body.len() > limit {
                return Err("The answer was too large.".into());
            }
        }
    }
}

/// WebView2 comes with Windows 11 and most Windows 10 PCs, but not all.
pub fn runtime_ready() -> bool {
    if wry::webview_version().is_ok() {
        return true;
    }
    let answer = unsafe {
        MessageBoxW(
            None,
            w!("Rustube Music needs the Microsoft Edge WebView2 Runtime, which is not installed.\n\nOpen Microsoft's download page?"),
            w!("Rustube Music"),
            MB_YESNO | MB_ICONINFORMATION,
        )
    };
    if answer == IDYES {
        open_external(RUNTIME_PAGE);
    }
    false
}

pub fn show_error(message: &str) {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(message),
            w!("Rustube Music"),
            MB_ICONERROR,
        );
    }
}

/// Opens a web address in the default browser. Callers pass http(s) only, and
/// it is checked again here because ShellExecute can also start programs.
pub fn open_external(url: &str) {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return;
    }
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(url),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

/// Matches the title bar to the player's near-black background (Windows 11).
/// Windows 10 ignores it and keeps the dark theme title bar.
pub fn style_window(window: &Window) {
    let hwnd = HWND(window.hwnd() as *mut c_void);
    let (caption, text): (u32, u32) = (0x0003_0303, 0x00F1_F1F1); // 0x00BBGGRR
    for (attribute, colour) in [(DWMWA_CAPTION_COLOR, caption), (DWMWA_TEXT_COLOR, text)] {
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                attribute,
                (&raw const colour).cast(),
                size_of::<u32>() as u32,
            );
        }
    }
}

pub fn configure(builder: WebViewBuilder<'_>) -> WebViewBuilder<'_> {
    // wry's default list also turns SmartScreen off. This one keeps it on.
    // The autoplay flag lets the tray's Play work before the page is clicked.
    // The rest is for phones, which want music while nobody sees the window:
    // - A page behind other windows counted as hidden. A hidden page may not load
    //   its first song: it says that it plays, but there is no sound.
    // - After some minutes without sound it could only do things once a minute.
    // - It had to wait for programs that need the processor, such as games.
    builder
        .with_additional_browser_args(
            "--disable-features=msWebOOUI,msPdfOOUI,CalculateNativeWinOcclusion,\
             IntensiveWakeUpThrottling \
             --autoplay-policy=no-user-gesture-required \
             --disable-backgrounding-occluded-windows \
             --disable-background-timer-throttling \
             --disable-renderer-backgrounding",
        )
        .with_theme(wry::Theme::Dark)
        .with_scroll_bar_style(ScrollBarStyle::FluentOverlay)
}

/// The mini player has no title bar. Windows 11 still rounds its corners and
/// draws a shadow when asked. tao's own shadow option leaves a white edge.
pub fn style_mini(window: &Window) {
    window.set_undecorated_shadow(false);
    let corners = DWMWCP_ROUND;
    unsafe {
        let _ = DwmSetWindowAttribute(
            HWND(window.hwnd() as *mut c_void),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const corners).cast(),
            size_of_val(&corners) as u32,
        );
    }
}

/// The lower right corner of the window's monitor. Leaves room for the taskbar
/// even when it hides itself, because it would cover the player when it opens.
pub fn corner_position(window: &Window, width: i32, height: i32) -> Option<PhysicalPosition<i32>> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let hwnd = HWND(window.hwnd() as *mut c_void);
    let found = unsafe {
        GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).as_bool()
    };
    let scaled = |n: f64| (n * window.scale_factor()) as i32;
    let bottom = info.rcWork.bottom.min(info.rcMonitor.bottom - scaled(48.0));
    found.then(|| {
        PhysicalPosition::new(
            info.rcWork.right - width - scaled(20.0),
            bottom - height - scaled(20.0),
        )
    })
}

/// The monitor's refresh rate, for the debug log.
pub fn refresh_rate(window: &Window) -> Option<u32> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let mut mode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    let hwnd = HWND(window.hwnd() as *mut c_void);
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(monitor, (&raw mut info).cast()).ok().ok()?;
        let name = PCWSTR(info.szDevice.as_ptr());
        EnumDisplaySettingsW(name, ENUM_CURRENT_SETTINGS, &mut mode)
            .ok()
            .ok()?;
    }
    Some(mode.dmDisplayFrequency)
}

/// tao updates its own flag late: while a window is being maximised it still
/// says no, although the window already has its full size.
pub fn is_maximized(window: &Window) -> bool {
    unsafe { IsZoomed(HWND(window.hwnd() as *mut c_void)).as_bool() }
}

/// The clock time this many minutes from now, such as `23:45`.
pub fn clock_in(minutes: u32) -> Option<String> {
    let now = unsafe { GetLocalTime() };
    let total = u32::from(now.wHour) * 60 + u32::from(now.wMinute) + minutes;
    Some(format!("{:02}:{:02}", total / 60 % 24, total % 60))
}

/// Puts a page into the window. `Frame` looks after its place from then on.
pub fn build_webview(
    builder: WebViewBuilder<'_>,
    window: &Window,
    place: Place,
) -> wry::Result<WebView> {
    let bounds = Rect {
        position: PhysicalPosition::new(place.x, place.y).into(),
        size: PhysicalSize::new(place.width, place.height).into(),
    };
    builder.with_bounds(bounds).build_as_child(window)
}

/// Asks a running Rustune to quit, and waits up to 10 seconds until it has.
pub fn close_rustune() {
    for _ in 0..100 {
        // The event exists for as long as that program runs.
        let Some(quit) = open_event(&HSTRING::from(r"Local\Rustune-Quit")) else {
            return;
        };
        unsafe {
            let _ = SetEvent(quit);
            let _ = CloseHandle(quit);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Reports when a video in the page asks to fill the screen, or stops.
pub fn watch_fullscreen(webview: &WebView, on_change: impl Fn(bool) + 'static) {
    let handler = ContainsFullScreenElementChangedEventHandler::create(Box::new(move |page, _| {
        if let Some(page) = page {
            let mut full = Default::default();
            unsafe { page.ContainsFullScreenElement(&mut full)? };
            on_change(full.as_bool());
        }
        Ok(())
    }));
    let mut token = 0;
    unsafe {
        let _ = webview
            .webview()
            .add_ContainsFullScreenElementChanged(&handler, &mut token);
    }
}

/// Reports when the page's own process ended, for example without memory. An
/// error page then takes its place, and nothing the app sends arrives.
pub fn watch_crash(webview: &WebView, on_crash: impl Fn() + 'static) {
    let handler = ProcessFailedEventHandler::create(Box::new(move |_, failure| {
        if let Some(failure) = failure {
            let mut kind = Default::default();
            unsafe { failure.ProcessFailedKind(&mut kind)? };
            if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                on_crash();
            }
        }
        Ok(())
    }));
    let mut token = 0;
    unsafe {
        let _ = webview.webview().add_ProcessFailed(&handler, &mut token);
    }
}

pub fn save_memory(webview: &WebView, hidden: bool) {
    let _ = webview.set_visible(!hidden);
    let _ = webview.set_memory_usage_level(if hidden {
        MemoryUsageLevel::Low
    } else {
        MemoryUsageLevel::Normal
    });
}

pub fn starts_with_system() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            RUN_NAME,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        ) == ERROR_SUCCESS
    }
}

/// Adds or removes this user's start-up entry. Returns the state afterwards.
pub fn set_starts_with_system(enabled: bool) -> bool {
    unsafe {
        if !enabled {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME);
        } else if let Ok(exe) = std::env::current_exe() {
            let mut command: Vec<u16> = vec![b'"' as u16];
            command.extend(exe.as_os_str().encode_wide());
            command.extend("\" --hidden\0".encode_utf16());
            let _ = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                RUN_NAME,
                REG_SZ.0,
                Some(command.as_ptr().cast()),
                (command.len() * 2) as u32,
            );
        }
    }
    starts_with_system()
}

/// Icon number 1 in the .exe, so Windows picks the sharpest size.
pub fn tray_icon() -> Option<tray_icon::Icon> {
    tray_icon::Icon::from_resource(1, None).ok()
}

/// The small icon for the title bar and the large one for the taskbar and Alt+Tab.
/// With only one of them, Windows would shrink or stretch it for the other place.
pub fn with_icons(builder: tao::window::WindowBuilder) -> Option<tao::window::WindowBuilder> {
    use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
    let load = |metric| {
        let size = unsafe { GetSystemMetrics(metric) } as u32;
        tao::window::Icon::from_resource(1, Some(tao::dpi::PhysicalSize::new(size, size))).ok()
    };
    let (small, large) = (load(SM_CXSMICON)?, load(SM_CXICON)?);
    Some(
        builder
            .with_window_icon(Some(small))
            .with_taskbar_icon(Some(large)),
    )
}
