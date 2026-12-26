//! The side panel with all settings. It is a page of our own in its own web view
//! beside the player, so the YouTube Music page can neither read it, for example
//! the phone's key, nor press anything in it.

use crate::{
    bridge::Act,
    font,
    layout::Place,
    platform,
    settings::{Blur, Look, Mini, Settings},
    UserEvent,
};
use serde::Deserialize;
use serde_json::Value;
use tao::{event_loop::EventLoopProxy, window::Window};
use wry::{WebContext, WebView, WebViewBuilder};

const PAGE: &str = include_str!("panel.html");

/// The panel's switches that the tray's menu has too.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Switch {
    CloseToTray,
    Shortcuts,
    Start,
}

/// What the panel may ask for.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Ask {
    Ready,
    /// Away with the panel.
    Close,
    Window {
        act: Act,
    },
    /// The window is dragged by the panel's upper end.
    Drag,
    /// `off`, `end`, or a number of minutes.
    Sleep {
        choice: String,
    },
    Mini,
    Lyrics,
    Reload,
    Quit,
    Set {
        switch: Switch,
        on: bool,
    },
    Look {
        look: Look,
        blur: Blur,
    },
    /// Whether songs have their Arabic names.
    ArabicNames {
        on: bool,
    },
    /// What the mini player looks like from now on.
    MiniShape {
        shape: Mini,
    },
    Equaliser {
        on: bool,
        gains: [f32; 10],
    },
    /// Keep the sliders as they are now under this name.
    PresetSave {
        name: String,
    },
    PresetDelete {
        name: String,
    },
    Phone {
        on: bool,
    },
    /// Show the code for this number address, or for the name if it is empty.
    PhoneAddress {
        ip: String,
    },
    /// Make a new key, which locks out every phone paired so far.
    PhoneReset,
    Discord {
        on: bool,
        id: String,
    },
    AutoUpdate {
        on: bool,
    },
    UpdateCheck,
    UpdateInstall,
    /// Opens Discord's page for making an application.
    OpenDiscordSite,
    /// Opens the author's GitHub profile.
    OpenAuthorSite,
    /// Opens the list of releases.
    OpenReleases,
}

pub struct Panel {
    webview: WebView,
}

impl Panel {
    pub fn open(
        window: &Window,
        context: &mut WebContext,
        proxy: &EventLoopProxy<UserEvent>,
        page: &str,
        place: Place,
    ) -> wry::Result<Self> {
        let proxy = proxy.clone();
        let builder = WebViewBuilder::new_with_web_context(context)
            .with_html(
                PAGE.replace("__START__", page)
                    .replace("/*__FONT__*/", &font::css()),
            )
            .with_background_color((0, 0, 0, 255))
            // It appears when its page is ready, not white before that.
            .with_visible(false)
            .with_focused(false)
            // Nothing here leads anywhere else.
            .with_navigation_handler(|url| url.starts_with("about:") || url.starts_with("data:"))
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_ipc_handler(move |request| {
                if let Ok(ask) = serde_json::from_str(request.body()) {
                    let _ = proxy.send_event(UserEvent::Panel(ask));
                }
            });
        let webview = platform::build_webview(platform::configure(builder), window, place)?;
        Ok(Self { webview })
    }

    pub fn webview(&self) -> &WebView {
        &self.webview
    }

    pub fn show(&self, status: &Value) {
        self.call("show", status);
    }

    /// The window's looks: the same data that the player's page gets.
    pub fn show_frame(&self, frame: &Value) {
        self.call("frame", frame);
    }

    pub fn go(&self, page: &str) {
        self.call("go", &Value::from(page));
    }

    pub fn set_visible(&self, visible: bool) {
        let _ = self.webview.set_visible(visible);
    }

    fn call(&self, function: &str, argument: &Value) {
        // JSON is also valid JavaScript, so nothing in it can run as code.
        let _ = self
            .webview
            .evaluate_script(&format!("window.panel && panel.{function}({argument})"));
    }
}

/// The part of the status that comes straight from the settings.
pub fn settings_status(settings: &Settings) -> Value {
    let equaliser = &settings.equaliser;
    let presets: Vec<Value> = equaliser
        .presets()
        .enumerate()
        .map(|(i, (name, gains))| {
            let own = i >= crate::settings::PRESETS.len();
            serde_json::json!({ "name": name, "gains": gains, "own": own })
        })
        .collect();
    serde_json::json!({
        "equaliser": { "on": equaliser.on, "gains": equaliser.gains, "presets": presets },
        "discord": { "on": settings.discord.on, "id": settings.discord.id },
        "look": { "look": settings.look, "blur": settings.blur, "mini": settings.mini, "arabic": settings.arabic_names },
        "phone": { "on": settings.phone.on },
        "updates": { "on": settings.auto_update, "version": crate::update::CURRENT },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_the_page() {
        let read = |s: &str| serde_json::from_str::<Ask>(s).ok();
        assert_eq!(
            read(r#"{"type":"phone","on":true}"#),
            Some(Ask::Phone { on: true })
        );
        assert_eq!(
            read(r#"{"type":"open-discord-site"}"#),
            Some(Ask::OpenDiscordSite)
        );
        assert_eq!(read(r#"{"type":"open","url":"https://x"}"#), None);
        assert_eq!(
            read(r#"{"type":"arabic-names","on":true}"#),
            Some(Ask::ArabicNames { on: true })
        );
        assert_eq!(
            read(r#"{"type":"mini-shape","shape":"square"}"#),
            Some(Ask::MiniShape {
                shape: Mini::Square
            })
        );
        assert_eq!(
            read(r#"{"type":"look","look":"floating","blur":"reduced"}"#),
            Some(Ask::Look {
                look: Look::Floating,
                blur: Blur::Reduced
            })
        );
        assert_eq!(
            read(r#"{"type":"set","switch":"close-to-tray","on":false}"#),
            Some(Ask::Set {
                switch: Switch::CloseToTray,
                on: false
            })
        );
        assert!(
            read(r#"{"type":"equaliser","on":true,"gains":[0,0,0,0,0,0,0,0,0,3.5]}"#).is_some()
        );
        assert_eq!(read(r#"{"type":"equaliser","on":true,"gains":[0]}"#), None);
    }

    #[test]
    fn the_phone_key_is_not_in_the_plain_status() {
        let mut settings = Settings::default();
        settings.phone.key = "secret".into();
        assert!(!settings_status(&settings).to_string().contains("secret"));
    }
}
