//! Which pages may open inside the app, and which go to the normal browser.

use url::Url;

pub const HOME: &str = "https://music.youtube.com/";
const PLAYER_HOST: &str = "music.youtube.com";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    InApp,
    External,
    Block,
}

/// Google's own sign-in and consent pages, including country versions such as
/// `accounts.google.com.kw`, which set the sign-in cookie for that domain.
fn is_google_sign_in(host: &str) -> bool {
    matches!(
        host,
        "accounts.google.com"
            | "accounts.youtube.com"
            | "consent.google.com"
            | "consent.youtube.com"
            | "gds.google.com"
            | "myaccount.google.com"
    ) || is_country_accounts_host(host)
}

fn is_country_accounts_host(host: &str) -> bool {
    let Some(suffix) = host.strip_prefix("accounts.google.") else {
        return false;
    };
    let two_letters = |s: &str| s.len() == 2 && s.bytes().all(|b| b.is_ascii_lowercase());
    match suffix.split_once('.') {
        None => two_letters(suffix),
        Some((second, country)) => matches!(second, "com" | "co") && two_letters(country),
    }
}

/// youtube.com itself is only needed for the hop that finishes sign-in or sign-out.
fn is_youtube_session_hop(url: &Url) -> bool {
    url.host_str() == Some("www.youtube.com")
        && matches!(url.path(), "/signin" | "/logout" | "/signin_prompt")
}

/// `signing_in` is true while the app is showing a sign-in page. School and
/// work accounts jump from Google to their own login site and back, so any
/// https page is allowed during that time. The title bar shows its address.
pub fn decide(target: &str, signing_in: bool) -> Decision {
    let Ok(url) = Url::parse(target) else {
        return Decision::Block;
    };
    match url.scheme() {
        "https" => {}
        "http" => return Decision::External,
        "about" if target == "about:blank" => return Decision::InApp,
        _ => return Decision::Block,
    }
    let host = url.host_str().unwrap_or_default();
    let always = host == PLAYER_HOST || is_google_sign_in(host) || is_youtube_session_hop(&url);
    if always || (signing_in && !is_youtube(host)) {
        Decision::InApp
    } else {
        Decision::External
    }
}

fn is_youtube(host: &str) -> bool {
    host == "youtube.com" || host.ends_with(".youtube.com")
}

pub fn is_player(url: &str) -> bool {
    Url::parse(url).is_ok_and(|u| {
        u.scheme() == "https" && u.host_str() == Some(PLAYER_HOST) && u.port().is_none()
    })
}

pub fn host_of(url: &str) -> Option<String> {
    Url::parse(url).ok()?.host_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_and_real_sign_in_route_stay_in_the_app() {
        for url in [
            HOME,
            "https://music.youtube.com/watch?v=abc",
            // The link behind "Sign in" on the live site.
            "https://accounts.google.com/ServiceLogin?ltmpl=music&service=youtube",
            "https://accounts.youtube.com/accounts/SetSID?x=1",
            "https://accounts.google.com.kw/accounts/SetSID?x=1",
            "https://accounts.google.co.uk/accounts/SetSID",
            "https://accounts.google.de/accounts/SetSID",
            "https://www.youtube.com/signin?action_handle_signin=true&app=desktop",
            "https://consent.youtube.com/m?continue=x",
        ] {
            assert_eq!(decide(url, false), Decision::InApp, "{url}");
        }
    }

    #[test]
    fn other_sites_open_in_the_browser() {
        for url in [
            "https://www.youtube.com/watch?v=abc",
            "https://www.youtube.com/premium",
            "https://support.google.com/youtubemusic",
            "http://music.youtube.com/",
            "https://example.com/",
        ] {
            assert_eq!(decide(url, false), Decision::External, "{url}");
        }
    }

    #[test]
    fn lookalike_hosts_are_not_trusted() {
        for url in [
            "https://music.youtube.com.evil.test/",
            "https://accounts.google.com.evil.test/",
            "https://accounts.google.evil/",
            "https://accounts.google.co.evil/",
            "https://evil.test/https://music.youtube.com/",
            "https://music.youtube.com@evil.test/",
        ] {
            assert_eq!(decide(url, false), Decision::External, "{url}");
            assert!(!is_player(url), "{url}");
        }
    }

    #[test]
    fn local_and_script_addresses_are_blocked() {
        for url in [
            "file:///C:/x",
            "javascript:alert(1)",
            "data:text/html,x",
            "ms-settings:",
            "",
        ] {
            assert_eq!(decide(url, true), Decision::Block, "{url}");
        }
    }

    #[test]
    fn school_login_is_allowed_only_while_signing_in() {
        let sso = "https://login.microsoftonline.com/x/saml2";
        assert_eq!(decide(sso, true), Decision::InApp);
        assert_eq!(decide(sso, false), Decision::External);
        assert_eq!(decide("https://www.youtube.com/", true), Decision::External);
    }
}
