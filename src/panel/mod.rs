//! The settings window. It is a page of our own in a separate window, so the
//! YouTube Music page cannot reach it.

use crate::{platform, settings::Settings, UserEvent};
use serde::Deserialize;
use serde_json::Value;
use tao::{
    dpi::LogicalSize,
    event_loop::{EventLoopProxy, EventLoopWindowTarget},
    window::{Theme, Window, WindowBuilder, WindowId},
};
use wry::{WebContext, WebView, WebViewBuilder};

const PAGE: &str = include_str!("panel.html");

/// What the settings page may ask for.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Ask {
    Ready,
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
    // The web view must go before its window.
    webview: WebView,
    window: Window,
}

impl Panel {
    pub fn open(
        target: &EventLoopWindowTarget<UserEvent>,
        context: &mut WebContext,
        proxy: &EventLoopProxy<UserEvent>,
        page: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let window = WindowBuilder::new()
            .with_title("Rustube Music settings")
            .with_window_icon(platform::window_icon())
            .with_theme(Some(Theme::Dark))
            .with_background_color((32, 32, 32, 255))
            .with_inner_size(LogicalSize::new(800.0, 660.0))
            .with_min_inner_size(LogicalSize::new(620.0, 480.0))
            .build(target)?;
        let proxy = proxy.clone();
        let builder = WebViewBuilder::new_with_web_context(context)
            .with_html(PAGE.replace("__START__", page))
            .with_background_color((32, 32, 32, 255))
            // Nothing here leads anywhere else.
            .with_navigation_handler(|url| url.starts_with("about:") || url.starts_with("data:"))
            .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
            .with_ipc_handler(move |request| {
                if let Ok(ask) = serde_json::from_str(request.body()) {
                    let _ = proxy.send_event(UserEvent::Panel(ask));
                }
            });
        let webview = platform::build_webview(platform::configure(builder), &window)?;
        Ok(Self { webview, window })
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    pub fn show(&self, status: &Value) {
        let _ = self.webview.evaluate_script(&format!("show({status})"));
    }

    pub fn focus(&self, page: &str) {
        self.window.set_minimized(false);
        self.window.set_focus();
        let _ = self
            .webview
            .evaluate_script(&format!("go({})", Value::from(page)));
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
