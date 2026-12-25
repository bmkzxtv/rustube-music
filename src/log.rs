//! Optional log for finding problems. Put a file named `debug.txt` with the word
//! `on` in it next to the program to get a `debug.log` there. Otherwise nothing
//! is written, and the page is not measured.

use std::{
    fmt::Arguments,
    fs::File,
    io::Write,
    sync::{Mutex, OnceLock},
    time::Instant,
};

static LOG: OnceLock<Option<(Mutex<File>, Instant)>> = OnceLock::new();

/// Call once, first thing. Times in the log count from here.
pub fn start() {
    let file = std::env::current_exe().ok().and_then(|exe| {
        let folder = exe.parent()?;
        std::fs::read_to_string(folder.join("debug.txt"))
            .is_ok_and(|text| says_on(&text))
            .then(|| File::create(folder.join("debug.log")).ok())?
    });
    let _ = LOG.set(file.map(|f| (Mutex::new(f), Instant::now())));
}

/// Notepad may add a mark in front of the text and a line break after it.
fn says_on(text: &str) -> bool {
    text.trim_start_matches('\u{feff}')
        .trim()
        .eq_ignore_ascii_case("on")
}

pub fn enabled() -> bool {
    matches!(LOG.get(), Some(Some(_)))
}

pub fn log(message: Arguments<'_>) {
    if let Some(Some((file, start))) = LOG.get() {
        if let Ok(mut file) = file.lock() {
            let _ = writeln!(file, "{:9.3} {message}", start.elapsed().as_secs_f64());
        }
    }
    if cfg!(debug_assertions) {
        eprintln!("[rustube] {message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_word_on_turns_it_on() {
        assert!(says_on("on") && says_on("\u{feff}On\r\n"));
        assert!(!says_on("off") && !says_on("") && !says_on("no"));
    }
}
