//! Rubik, the typeface of the Floating look and the side panel. It has Arabic and
//! Latin letters of one design, which Windows' own typefaces do not.

use crate::cover::base64;
use serde_json::{json, Value};

/// The letters that each file is for, and the file.
const FILES: [(&str, &[u8]); 3] = [
    (
        "U+20-7E,U+A0-FF,U+131,U+152-153,U+2C6,U+2DA,U+2DC,U+2013-2014,U+2018-201E,U+2022,U+2026,U+2039-203A,U+2044,U+20AC,U+2122,U+2212,U+2215",
        include_bytes!("../assets/rubik/rubik-latin-wght-normal.woff2"),
    ),
    (
        "U+100-130,U+132-151,U+154-1FF,U+218-21B,U+2BC,U+1E80-1EFF,U+20A8-20AB,U+20AD-20BF",
        include_bytes!("../assets/rubik/rubik-latin-ext-wght-normal.woff2"),
    ),
    (
        "U+600-6FF,U+FB50-FDFF,U+FE70-FEFC",
        include_bytes!("../assets/rubik/rubik-arabic-wght-normal.woff2"),
    ),
];

/// For the player's page, whose rules do not let it load files.
pub fn files() -> Value {
    FILES
        .iter()
        .map(|(range, file)| json!({ "range": range, "data": base64(file) }))
        .collect()
}

/// For our own page.
pub fn css() -> String {
    FILES
        .iter()
        .map(|(range, file)| {
            format!(
                "@font-face{{font-family:Rubik;font-weight:300 900;unicode-range:{range};src:url(data:font/woff2;base64,{}) format('woff2')}}",
                base64(file)
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_are_fonts() {
        for (_, file) in FILES {
            assert_eq!(&file[..4], b"wOF2");
        }
        assert_eq!(files().as_array().map(Vec::len), Some(3));
        assert_eq!(css().matches("@font-face").count(), 3);
    }
}
