//! Looks for a newer version among the releases of a GitHub repository, and
//! downloads its installer. The file is only used if its SHA-256 matches the one
//! GitHub lists for it.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const LARGEST: usize = 100 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// No repository has been chosen.
    NoSource,
    Checking,
    UpToDate,
    Downloading(String),
    /// The version and its installer.
    Ready(String, PathBuf),
    Failed(String),
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

/// Fetches an address: the HTTP status and the body.
pub type Get<'a> = &'a dyn Fn(&str, usize) -> Result<(u16, Vec<u8>), String>;

/// `on_status` hears each step. The last one is also returned.
pub fn run(source: &str, folder: &Path, get: Get, on_status: &dyn Fn(Status)) -> Status {
    let result = check(source, folder, get, on_status).unwrap_or_else(Status::Failed);
    on_status(result.clone());
    result
}

fn check(
    source: &str,
    folder: &Path,
    get: Get,
    on_status: &dyn Fn(Status),
) -> Result<Status, String> {
    if !is_source(source) {
        return Ok(Status::NoSource);
    }
    on_status(Status::Checking);
    let address = format!("{}/repos/{source}/releases/latest", api());
    let (code, body) = get(&address, 4 * 1024 * 1024)?;
    match code {
        200 => {}
        404 => return Err(format!("{source} has no releases, or does not exist.")),
        403 | 429 => return Err("GitHub is limiting requests. Try again in an hour.".into()),
        other => return Err(format!("GitHub answered with error {other}.")),
    }
    let release: Release = serde_json::from_slice(&body)
        .map_err(|_| "GitHub sent something unexpected.".to_owned())?;
    let version = release.tag_name.trim_start_matches('v').to_owned();
    if !is_newer(&version, CURRENT) {
        let _ = fs::remove_dir_all(folder); // the installer of this version
        return Ok(Status::UpToDate);
    }
    let name = format!("Rustube-Music-Setup-{version}.exe");
    let asset = release
        .assets
        .iter()
        .find(|a| a.name == name)
        .ok_or_else(|| format!("Version {version} is out, but has no {name} attached."))?;
    let expected = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .ok_or("GitHub lists no checksum for the installer, so it was not used.")?;

    let file = folder.join(&name);
    if fs::read(&file).is_ok_and(|bytes| hash(&bytes).eq_ignore_ascii_case(expected)) {
        return Ok(Status::Ready(version, file));
    }
    on_status(Status::Downloading(version.clone()));
    let (code, bytes) = get(&asset.browser_download_url, LARGEST)?;
    if code != 200 {
        return Err(format!("The download failed with error {code}."));
    }
    if !hash(&bytes).eq_ignore_ascii_case(expected) {
        return Err(
            "The downloaded installer does not match its checksum, so it was not used.".into(),
        );
    }
    save(folder, &file, &bytes).map_err(|e| format!("Could not save the installer: {e}"))?;
    Ok(Status::Ready(version, file))
}

fn api() -> String {
    #[cfg(debug_assertions)]
    if let Ok(address) = std::env::var("RUSTUBE_TEST_UPDATES") {
        return address;
    }
    "https://api.github.com".to_owned()
}

fn save(folder: &Path, file: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    fs::write(file, bytes)?;
    // Older installers go only once the new one is safe on disk.
    for old in fs::read_dir(folder)?.flatten() {
        if old.path() != file {
            let _ = fs::remove_file(old.path());
        }
    }
    Ok(())
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|p| p.parse().ok());
    let three = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(three)
}

fn is_newer(version: &str, than: &str) -> bool {
    matches!((numbers(version), numbers(than)), (Some(a), Some(b)) if a > b)
}

/// `owner/name`, using only the characters GitHub allows.
pub fn is_source(source: &str) -> bool {
    let ok = |part: &str, more: &str| {
        !part.is_empty()
            && part.len() <= 100
            && !part.starts_with('.')
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || more.contains(c))
    };
    source
        .split_once('/')
        .is_some_and(|(owner, name)| ok(owner, "-") && ok(name, "-_."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn answer(version: &str, digest: &str) -> String {
        format!(
            r#"{{"tag_name":"v{version}","assets":[{{"name":"notes.txt","browser_download_url":"https://x/n"}},
            {{"name":"Rustube-Music-Setup-{version}.exe","browser_download_url":"https://x/setup","digest":"sha256:{digest}"}}]}}"#
        )
    }

    fn attempt(
        name: &str,
        version: &str,
        digest: &str,
        file: &[u8],
    ) -> (Status, Vec<Status>, PathBuf) {
        let folder =
            std::env::temp_dir().join(format!("rustube-update-{}-{name}", std::process::id()));
        let steps = RefCell::new(Vec::new());
        let release = answer(version, digest);
        let get = |url: &str, _: usize| {
            Ok((
                200,
                if url.ends_with("/setup") {
                    file.to_vec()
                } else {
                    release.clone().into_bytes()
                },
            ))
        };
        let last = run("someone/rustube", &folder, &get, &|s| {
            steps.borrow_mut().push(s)
        });
        (last, steps.into_inner(), folder)
    }

    #[test]
    fn downloads_and_checks_a_newer_version() {
        let (last, steps, folder) = attempt("ok", "99.0.1", &hash(b"installer"), b"installer");
        let Status::Ready(version, file) = &last else {
            panic!("{last:?}")
        };
        assert_eq!(
            (version.as_str(), fs::read(file).unwrap().as_slice()),
            ("99.0.1", b"installer".as_slice())
        );
        assert_eq!(
            steps[..2],
            [Status::Checking, Status::Downloading("99.0.1".into())]
        );
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn refuses_a_file_that_was_changed() {
        let (last, _, folder) = attempt("bad", "99.0.1", &hash(b"installer"), b"something else");
        assert!(matches!(last, Status::Failed(why) if why.contains("checksum")));
        assert!(!folder.exists());
    }

    #[test]
    fn a_good_installer_is_kept_until_a_newer_one_is_safe() {
        let (last, _, folder) = attempt("kept", "99.0.1", &hash(b"first"), b"first");
        let Status::Ready(_, first) = last else {
            panic!("{last:?}")
        };
        // The next version arrives damaged.
        attempt("kept", "99.0.2", &hash(b"second"), b"damaged");
        assert_eq!(fs::read(&first).unwrap(), b"first");
        // Then it arrives whole.
        let (last, ..) = attempt("kept", "99.0.2", &hash(b"second"), b"second");
        assert!(matches!(last, Status::Ready(version, _) if version == "99.0.2"));
        assert!(!first.exists());
        // After installing it, nothing is newer, so it can go.
        attempt("kept", CURRENT, "", b"");
        assert!(!folder.exists());
    }

    #[test]
    fn stays_put_when_nothing_is_newer() {
        assert_eq!(attempt("same", CURRENT, "", b"").0, Status::UpToDate);
        assert_eq!(attempt("old", "0.0.9", "", b"").0, Status::UpToDate);
        assert!(
            is_newer("0.10.0", "0.9.9")
                && !is_newer("1.0", "0.9.9")
                && !is_newer("1.0.0-beta", "0.9.9")
        );
    }

    #[test]
    fn explains_errors() {
        let run_with = |code| {
            run(
                "a/b",
                Path::new("/nowhere"),
                &move |_, _| Ok((code, Vec::new())),
                &|_| {},
            )
        };
        assert!(matches!(run_with(404), Status::Failed(why) if why.contains("no releases")));
        assert!(matches!(run_with(403), Status::Failed(why) if why.contains("limiting")));
        assert_eq!(
            run("", Path::new("/nowhere"), &|_, _| unreachable!(), &|_| {}),
            Status::NoSource
        );
    }

    #[test]
    fn only_real_repository_names_are_used() {
        assert!(is_source("someone/rustube") && is_source("a-b/c_d.e"));
        for bad in [
            "",
            "someone",
            "a/b/c",
            "a/../b",
            "a/b?x=1",
            "a b/c",
            "https://github.com/a/b",
            "a/..",
        ] {
            assert!(!is_source(bad), "{bad}");
        }
    }
}
