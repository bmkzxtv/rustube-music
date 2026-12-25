//! The script that runs inside the YouTube Music page. It reports the track to
//! the app, carries out commands, and draws the mini player, the lyrics and two
//! buttons. For the phone it also reads Home, Library, search and so on. It does
//! not touch ads and never changes the account.
//!
//! The files share one scope: they are joined in this order inside a function.

use crate::settings::MINI;

const PARTS: [&str; 13] = [
    include_str!("controls.js"),
    include_str!("track.js"),
    include_str!("styles.js"),
    include_str!("floating.js"),
    include_str!("topbar.js"),
    include_str!("mini.js"),
    include_str!("lyrics.js"),
    include_str!("equaliser.js"),
    include_str!("remote.js"),
    include_str!("browse.js"),
    include_str!("playlists.js"),
    include_str!("health.js"),
    include_str!("start.js"),
];
const PROBE: &str = include_str!("probe.js");

/// The scripts to add to every page. They do nothing on any other site.
pub fn scripts_for(host: &str, debug: bool) -> Vec<String> {
    let page = format!(
        "(() => {{\n'use strict';\nif (location.hostname !== '{host}' || window.__rustube) return;\n{}}})();",
        PARTS.concat()
    )
    .replace("__MINI_WIDTH__", &MINI.0.to_string())
    .replace("__MINI_HEIGHT__", &MINI.1.to_string());
    let mut scripts = vec![page];
    if debug {
        scripts.push(PROBE.replace("__PLAYER_HOST__", host));
    }
    scripts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_filled_and_the_probe_is_optional() {
        let normal = scripts_for("music.youtube.com", false);
        assert_eq!(normal.len(), 1);
        assert!(normal[0].contains("!== 'music.youtube.com'"));
        assert!(!normal[0].contains("__MINI_"));
        assert_eq!(scripts_for("music.youtube.com", true).len(), 2);
    }
}
