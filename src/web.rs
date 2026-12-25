//! Creates the web view and decides what its pages may do.

use crate::{
    bridge, layout,
    log::{self, log},
    nav::{self, Decision},
    page, platform, UserEvent,
};
use std::{cell::Cell, rc::Rc, time::Duration};
use tao::{event_loop::EventLoopProxy, window::Window};
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder};

/// The player's address and host. Debug builds can point at a local test page.
pub fn player_address() -> (String, String) {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("RUSTUBE_TEST_URL") {
        let host = nav::host_of(&url).expect("RUSTUBE_TEST_URL is not an address");
        return (url, host);
    }
    let host = nav::host_of(nav::HOME).expect("HOME is a valid address");
    (nav::HOME.to_owned(), host)
}

pub fn is_player_page(url: &str, home: &str) -> bool {
    nav::is_player(url) || (cfg!(debug_assertions) && home != nav::HOME && url.starts_with(home))
}

/// WebView2 refuses to start while a copy that just quit is still letting go
/// of the profile folder, so try for a few seconds before giving up.
pub fn build(
    window: &Window,
    context: &mut WebContext,
    proxy: &EventLoopProxy<UserEvent>,
) -> wry::Result<WebView> {
    let mut tries = 0;
    loop {
        match build_once(window, context, proxy) {
            Err(error) if tries < 12 => {
                log(format_args!("web view not ready, trying again: {error}"));
                tries += 1;
                std::thread::sleep(Duration::from_millis(400));
            }
            result => return result,
        }
    }
}

fn build_once(
    window: &Window,
    context: &mut WebContext,
    proxy: &EventLoopProxy<UserEvent>,
) -> wry::Result<WebView> {
    let (home, host) = player_address();
    // Whether the page on screen is part of signing in.
    let signing_in = Rc::new(Cell::new(false));

    let on_navigate = {
        let (proxy, home) = (proxy.clone(), home.clone());
        move |url: String| {
            let decision = if is_player_page(&url, &home) {
                Decision::InApp
            } else {
                nav::decide(&url, signing_in.get())
            };
            match decision {
                Decision::InApp => {
                    if url != "about:blank" {
                        signing_in.set(!is_player_page(&url, &home));
                        let _ = proxy.send_event(UserEvent::Page(url));
                    }
                    true
                }
                Decision::External => {
                    platform::open_external(&url);
                    false
                }
                Decision::Block => false,
            }
        }
    };

    let on_new_window = {
        let (proxy, home) = (proxy.clone(), home.clone());
        move |url: String, _| {
            // Pop-ups never inherit the sign-in exception.
            let decision = if is_player_page(&url, &home) {
                Decision::InApp
            } else {
                nav::decide(&url, false)
            };
            match decision {
                Decision::InApp if url != "about:blank" => {
                    let _ = proxy.send_event(UserEvent::Open(url));
                }
                Decision::External => platform::open_external(&url),
                _ => {}
            }
            NewWindowResponse::Deny
        }
    };

    let on_message = {
        let (proxy, home) = (proxy.clone(), home.clone());
        move |request: wry::http::Request<String>| {
            // Only the player page may talk to the app.
            if !is_player_page(&request.uri().to_string(), &home) {
                return;
            }
            if let Some(message) = bridge::parse(request.body()) {
                let _ = proxy.send_event(UserEvent::Player(message));
            }
        }
    };

    let mut builder = WebViewBuilder::new_with_web_context(context)
        .with_url(&home)
        .with_background_color((3, 3, 3, 255))
        .with_autoplay(true)
        .with_clipboard(true)
        .with_hotkeys_zoom(true)
        .with_navigation_handler(on_navigate)
        .with_new_window_req_handler(on_new_window)
        .with_download_started_handler(|_, _| false)
        .with_ipc_handler(on_message);
    for script in page::scripts_for(&host, log::enabled()) {
        builder = builder.with_initialization_script_for_main_only(script, true);
    }
    let size = window.inner_size().cast::<i32>();
    let (place, _) = layout::places((size.width, size.height), 1.0, false);
    platform::build_webview(platform::configure(builder), window, place)
}
