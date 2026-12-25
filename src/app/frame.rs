//! The window's looks: title bar or not, the side panel, and the cover's colours.

use super::App;
use crate::{
    bridge::{Act, Command},
    cover::{self, Colours},
    font, layout,
    log::log,
    panel::Panel,
    platform,
    settings::Look,
    UserEvent,
};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tao::window::ResizeDirection;
use wry::WebContext;

/// A closed panel stays ready this long, so that opening it again is instant.
const KEEP_PANEL: Duration = Duration::from_secs(90);

/// The colours of the covers seen last.
#[derive(Default)]
pub struct Covers {
    known: Vec<(String, Option<Colours>)>,
    /// The cover whose colours are shown or on their way.
    wanted: String,
    now: Colours,
}

impl App {
    /// Whether the pages can do the work of a title bar right now. It takes a
    /// player page that has loaded and has a bar for the buttons. Google's sign-in
    /// needs the real title bar, because that shows whose page it is.
    fn wants_frameless(&self) -> bool {
        self.loaded
            && self.bar_ready
            && self.foreign_host.is_none()
            && !self.mini
            && !self.fullscreen
    }

    /// Brings the title bar in line and tells both pages how to look.
    pub(super) fn refresh_frame(&mut self) {
        let frameless = self.wants_frameless();
        if frameless != self.frameless {
            log(format_args!("title bar: {}", !frameless));
            self.frameless = frameless;
            self.frame.set_frameless(frameless);
        }
        let docked = self.panel_open && !self.mini && !self.fullscreen;
        let floating = self.floating();
        let look = (self.settings.look, self.settings.blur, floating);
        if self.painted.as_ref() != Some(&(look, self.covers.now.clone())) {
            self.picture = floating.then(|| self.covers.now.backdrop(self.settings.blur).address());
            self.painted = Some((look, self.covers.now.clone()));
        }
        self.frame.set_docked(docked);

        let scale = self.window.scale_factor();
        let size = self.window.inner_size().to_logical::<f64>(scale);
        let shared = json!({
            "frameless": frameless,
            "maximized": platform::is_maximized(&self.window),
            "look": if floating { Look::Floating } else { Look::Black },
            "scale": scale,
            "accent": cover::hex(self.covers.now.accent),
            "tint": cover::hex(self.covers.now.tint),
            "picture": self.picture,
        });
        let with = |more: Value| {
            let mut data = shared.clone();
            for (key, value) in more.as_object().into_iter().flatten() {
                data[key] = value.clone();
            }
            data
        };
        let page = with(json!({
            "buttons": !docked,
            "panel": docked,
            // How much of the window lies beside this page. The picture goes on there.
            "beside": if docked { layout::PANEL } else { 0.0 },
        }));
        if self.told_page != page {
            if floating && self.loaded && !self.font_sent {
                self.font_sent = true;
                self.send(Command::Font(font::files()));
            }
            self.send(Command::Frame(page.clone()));
            self.told_page = page;
        }
        if let Some(panel) = &self.panel {
            let data = with(json!({
                "beside": (size.width - layout::PANEL).max(0.0),
            }));
            if self.told_panel != data {
                panel.show_frame(&data);
                self.told_panel = data;
            }
            // It appears last and goes last, with everything around it in place.
            let drawn = docked && self.webview_visible();
            if drawn != self.panel_drawn {
                self.panel_drawn = drawn;
                panel.set_visible(drawn);
            }
        }
    }

    /// Full-screen videos have the window to themselves. Behind the mini player the
    /// page stays as it is, so that it is ready when the window grows back.
    fn floating(&self) -> bool {
        self.settings.look == Look::Floating && !self.fullscreen && self.foreign_host.is_none()
    }

    /// Returns true when the app should quit.
    pub(super) fn on_act(&mut self, act: Act) -> bool {
        match act {
            Act::Minimize => self.window.set_minimized(true),
            Act::Maximize => {
                let maximized = platform::is_maximized(&self.window);
                self.window.set_maximized(!maximized);
            }
            Act::Close => return self.on_close(),
            Act::Menu => self.frame.open_system_menu(),
            Act::SizeTop => {
                let _ = self.window.drag_resize_window(ResizeDirection::North);
            }
        }
        false
    }

    // ------------------------------------------------------------ side panel

    /// Opens the panel at this page, or goes there if it is open.
    pub(super) fn open_panel(&mut self, page: &'static str, context: &mut WebContext) {
        if self.mini {
            self.set_mini(false);
        }
        if !self.webview_visible() {
            self.set_shown(true);
        }
        if let Some(panel) = &self.panel {
            panel.go(page);
            return self.reveal_panel();
        }
        let scale = self.window.scale_factor();
        let size = self.window.inner_size().cast::<i32>();
        let (_, place) = layout::places((size.width, size.height), scale, true);
        // `Ask::Ready` shows it.
        match Panel::open(&self.window, context, &self.proxy, page, place) {
            Ok(panel) => {
                self.frame.set_panel(Some(panel.webview()));
                self.panel = Some(panel);
                self.told_panel = Value::Null;
            }
            Err(error) => {
                platform::show_error(&format!("The settings could not be opened.\n\n{error}"));
            }
        }
    }

    /// Shows a panel whose page is ready.
    pub(super) fn reveal_panel(&mut self) {
        log(format_args!("panel open"));
        self.panel_open = true;
        self.panel_drop_at = None;
        self.refresh_panel(); // the network may have changed
        self.refresh_frame();
    }

    pub(super) fn close_panel(&mut self) {
        if !self.panel_open {
            return;
        }
        log(format_args!("panel closed"));
        self.panel_open = false;
        self.panel_drop_at = Some(Instant::now() + KEEP_PANEL);
        self.save_settings();
        self.refresh_frame();
        if let Some(panel) = &self.panel {
            panel.go("controls"); // the phone's code must not stay on it
        }
        let _ = self.webview.focus();
    }

    /// Lets go of a panel that nobody opened again. Its web view takes memory.
    pub(super) fn drop_idle_panel(&mut self) {
        if self.panel_drop_at.is_some_and(|at| Instant::now() >= at) {
            self.panel_drop_at = None;
            self.frame.set_panel(None);
            self.panel = None;
            self.panel_drawn = false;
        }
    }

    // -------------------------------------------------------- cover's colours

    /// Finds out the colours of the cover that is shown now.
    pub(super) fn look_up_colours(&mut self) {
        let art = &self.player.art;
        if *art == self.covers.wanted {
            return;
        }
        self.covers.wanted = art.clone();
        if art.is_empty() {
            // Between two songs there can be none for a moment. Keep the old ones.
            if self.player.title.is_empty() {
                self.covers.now = Colours::default();
                self.refresh_frame();
            }
            return;
        }
        if let Some((_, known)) = self.covers.known.iter().find(|(a, _)| a == art) {
            self.covers.now = known.clone().unwrap_or_default();
            return self.refresh_frame();
        }
        let (proxy, art) = (self.proxy.clone(), art.clone());
        std::thread::spawn(move || {
            let found = match platform::http_get(&cover::thumbnail(&art), 2 * 1024 * 1024) {
                Ok((200, picture)) => Colours::of_jpeg(&picture),
                _ => None,
            };
            let _ = proxy.send_event(UserEvent::Cover(art, found));
        });
    }

    pub(super) fn on_colours(&mut self, art: String, found: Option<Colours>) {
        log(format_args!("cover colours found: {}", found.is_some()));
        if self.covers.wanted == art {
            self.covers.now = found.clone().unwrap_or_default();
            self.refresh_frame();
        }
        if self.covers.known.len() >= 60 {
            self.covers.known.remove(0);
        }
        self.covers.known.push((art, found));
    }
}
