//! Tests of the desktop integration files in `data/` (the `.desktop` file, the
//! icons and the AppStream metadata), the screenshots they and the README
//! show, and that both packages install all of them.
//!
//! Desktops match a window to `<app ID>.desktop` by its application ID and
//! take the icon named there from the icon theme, so the file names, the
//! `Icon=` key and `md_timesheet::APP_ID` must all agree; otherwise GNOME shows
//! a generic icon. The validators (`desktop-file-validate`, `appstreamcli`) run
//! only when installed.

use md_timesheet::APP_ID;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where the metainfo's screenshot URLs must point: the files in
/// `screenshots/` on the GitHub mirror (AppStream needs absolute URLs, which
/// the README does not: it uses relative paths).
const SCREENSHOT_URL_PREFIX: &str =
    "https://raw.githubusercontent.com/TheHolm/md_timesheet/master/screenshots/";

/// The repository root.
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The `.desktop` file's path, relative to the repository root.
fn desktop_file() -> String {
    format!("data/{APP_ID}.desktop")
}

/// The AppStream metadata's path, relative to the repository root.
fn metainfo_file() -> String {
    format!("data/{APP_ID}.metainfo.xml")
}

/// The full-colour icon's path, relative to the repository root.
fn scalable_icon() -> String {
    format!("data/icons/hicolor/scalable/apps/{APP_ID}.svg")
}

/// The symbolic icon's path, relative to the repository root.
fn symbolic_icon() -> String {
    format!("data/icons/hicolor/symbolic/apps/{APP_ID}-symbolic.svg")
}

/// Reads a file relative to the repository root.
fn read(relative: &str) -> String {
    fs::read_to_string(root().join(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

/// Parses the `.desktop` file's `[Desktop Entry]` group into key/value
/// pairs, checking that it is the only group and that no key repeats.
fn desktop_entry() -> HashMap<String, String> {
    let text = read(&desktop_file());
    let mut lines = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    assert_eq!(lines.next(), Some("[Desktop Entry]"));
    let mut entry = HashMap::new();
    for line in lines {
        assert!(!line.starts_with('['), "unexpected group {line}");
        let (key, value) = line.split_once('=').expect("key=value line");
        let previous = entry.insert(key.to_string(), value.to_string());
        assert!(previous.is_none(), "duplicate key {key}");
    }
    entry
}

/// Every regular file under `dir` (relative to the repository root), as
/// paths relative to the repository root, sorted.
fn files_under(dir: &str) -> Vec<String> {
    /// Collects the files under `dir` into `files`, recursively.
    fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, files);
            } else {
                files.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(&root().join(dir), &mut files);
    let mut files: Vec<String> = files
        .iter()
        .map(|p| {
            p.strip_prefix(root())
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    files.sort();
    files
}

/// Every non-overlapping text between `open` and `close` in `text`.
fn between<'a>(text: &'a str, open: &str, close: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(open) {
        let after = &rest[start + open.len()..];
        let end = after.find(close).expect("closing text");
        found.push(&after[..end]);
        rest = &after[end + close.len()..];
    }
    found
}

/// The file names (inside `screenshots/`) the metainfo shows, checking that
/// each URL is the expected absolute one.
fn metainfo_screenshots() -> BTreeSet<String> {
    let text = read(&metainfo_file());
    between(&text, "<image type=\"source\">", "</image>")
        .into_iter()
        .map(|url| {
            url.strip_prefix(SCREENSHOT_URL_PREFIX)
                .unwrap_or_else(|| panic!("unexpected screenshot URL {url}"))
                .to_string()
        })
        .collect()
}

/// The file names (inside `screenshots/`) the README shows, checking that
/// each image link is a relative path (so Gitea and GitHub both show the
/// repository's own file, nothing is fetched from elsewhere).
fn readme_screenshots() -> BTreeSet<String> {
    let text = read("README.md");
    let mut names = BTreeSet::new();
    for line in text.lines() {
        let mut rest = line;
        while let Some(start) = rest.find("![") {
            let after = &rest[start..];
            let target_start = after.find("](").expect("image link") + 2;
            let target_end = after[target_start..].find(')').expect("closing )") + target_start;
            let target = &after[target_start..target_end];
            let name = target
                .strip_prefix("screenshots/")
                .unwrap_or_else(|| panic!("README image {target} is not in screenshots/"));
            assert!(!name.contains('/') && !target.contains("://"), "{target}");
            names.insert(name.to_string());
            rest = &after[target_end..];
        }
    }
    names
}

/// The `.desktop` file is named after the application ID and names the
/// application and its icon by it.
#[test]
fn desktop_file_matches_app_id() {
    assert!(root().join(desktop_file()).is_file());
    let entry = desktop_entry();
    assert_eq!(entry["Icon"], APP_ID);
    assert_eq!(entry["Name"], "MD Timesheet");
    assert_eq!(entry["Type"], "Application");
}

/// The entry starts the installed binary with no arguments (the program takes
/// no file; `-c` is only for scripts), and has no terminal.
#[test]
fn desktop_file_launches_binary() {
    let entry = desktop_entry();
    assert_eq!(entry["Exec"], env!("CARGO_PKG_NAME"));
    assert_eq!(entry["Terminal"], "false");
}

/// The entry is listed in the app grid and filed under Office.
#[test]
fn desktop_file_is_visible_in_office() {
    let entry = desktop_entry();
    assert!(!entry.contains_key("NoDisplay"));
    assert!(!entry.contains_key("Hidden"));
    assert!(entry["Categories"].ends_with(';'));
    assert!(entry["Categories"].split(';').any(|c| c == "Office"));
}

/// If `desktop-file-validate` is installed, the `.desktop` file passes it;
/// otherwise the test says it is skipped.
#[test]
fn desktop_file_validates() {
    let path = root().join(desktop_file());
    match Command::new("desktop-file-validate").arg(&path).output() {
        Ok(output) => assert!(
            output.status.success() && output.stdout.is_empty(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
        Err(_) => eprintln!("skipped: desktop-file-validate is not installed"),
    }
}

/// The full-colour icon is a 128 x 128 SVG that draws something.
#[test]
fn scalable_icon_is_a_square_svg() {
    let svg = read(&scalable_icon());
    assert!(svg.starts_with("<?xml"));
    assert!(svg.contains("width=\"128\" height=\"128\" viewBox=\"0 0 128 128\""));
    assert!(svg.trim_end().ends_with("</svg>"));
    assert!(svg.contains("<path") && svg.contains("<circle"));
}

/// The symbolic icon is 16 x 16 and uses fills only: GTK recolours symbolic
/// icons by their fill, so a stroke would keep its own colour.
#[test]
fn symbolic_icon_is_16px_with_fills_only() {
    let svg = read(&symbolic_icon());
    assert!(svg.starts_with("<?xml"));
    assert!(svg.contains("width=\"16\" height=\"16\" viewBox=\"0 0 16 16\""));
    assert!(svg.trim_end().ends_with("</svg>"));
    assert!(svg.contains("<path"));
    assert!(!svg.contains("stroke"), "symbolic icon uses a stroke");
}

/// `data/` holds exactly the `.desktop` file, the metadata and the two icons,
/// so the packaging checks below cover everything there.
#[test]
fn data_holds_desktop_file_metainfo_and_icons() {
    let mut expected = vec![
        desktop_file(),
        metainfo_file(),
        scalable_icon(),
        symbolic_icon(),
    ];
    expected.sort();
    assert_eq!(files_under("data"), expected);
}

/// The metadata describes this application: its ID, the launcher file, the
/// licence and the homepage.
#[test]
fn metainfo_describes_the_application() {
    let text = read(&metainfo_file());
    assert!(text.contains(&format!("<id>{APP_ID}</id>")));
    assert!(text.contains(&format!(
        "<launchable type=\"desktop-id\">{APP_ID}.desktop</launchable>"
    )));
    assert!(text.contains("<project_license>AGPL-3.0-or-later</project_license>"));
    assert!(text.contains("<url type=\"homepage\">https://github.com/TheHolm/md_timesheet</url>"));
    assert!(text.contains("<binary>md_timesheet</binary>"));
}

/// The newest release in the metadata is the version in `Cargo.toml`, so a
/// version bump cannot forget it (and a release always has its entry).
#[test]
fn metainfo_newest_release_is_the_package_version() {
    let text = read(&metainfo_file());
    let versions = between(&text, "<release version=\"", "\"");
    assert_eq!(versions[0], env!("CARGO_PKG_VERSION"));
    let unique: BTreeSet<&&str> = versions.iter().collect();
    assert_eq!(unique.len(), versions.len(), "a release is listed twice");
}

/// If `appstreamcli` is installed, the metadata passes its validation
/// (offline); otherwise the test says it is skipped.
#[test]
fn metainfo_validates() {
    let path = root().join(metainfo_file());
    match Command::new("appstreamcli")
        .args(["validate", "--no-net"])
        .arg(&path)
        .output()
    {
        Ok(output) => assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
        Err(_) => eprintln!("skipped: appstreamcli is not installed"),
    }
}

/// Every screenshot the metadata and the README show exists, is a PNG and is
/// small enough for the repository; the two lists are the same, and nothing
/// in `screenshots/` goes unused.
#[test]
fn screenshots_exist_and_are_shown_everywhere() {
    let in_metainfo = metainfo_screenshots();
    let in_readme = readme_screenshots();
    assert_eq!(in_metainfo, in_readme, "metainfo and README differ");
    assert!(!in_readme.is_empty());
    let on_disk: BTreeSet<String> = files_under("screenshots")
        .into_iter()
        .map(|f| f.strip_prefix("screenshots/").unwrap().to_string())
        .collect();
    assert_eq!(on_disk, in_readme, "screenshots/ and the README differ");
    for name in &on_disk {
        let bytes = fs::read(root().join("screenshots").join(name)).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{name} is not a PNG");
        assert!(bytes.len() < 300_000, "{name} is {} bytes", bytes.len());
    }
}

/// The capture script writes every screenshot there is.
#[test]
fn screenshot_script_makes_every_screenshot() {
    let script = read("scripts/take-screenshots.sh");
    for name in readme_screenshots() {
        let stem = name.strip_suffix(".png").unwrap();
        assert!(
            script.contains(&format!("capture {stem}"))
                || script.contains(&format!("screenshots/{name}")),
            "the script does not write {name}"
        );
    }
}

/// The `.deb` installs every file under `data/` (cargo-deb's `assets` in
/// `Cargo.toml`) into the matching directory under `/usr/share`; the metadata
/// goes to `metainfo/`.
#[test]
fn deb_installs_every_data_file() {
    let cargo_toml = read("Cargo.toml");
    for file in files_under("data") {
        let relative = file.strip_prefix("data/").unwrap();
        let directory = match relative.rsplit_once('/') {
            Some((dir, _)) => format!("usr/share/{dir}/"),
            None if relative.ends_with(".metainfo.xml") => "usr/share/metainfo/".to_string(),
            None => "usr/share/applications/".to_string(),
        };
        let asset = format!("[\"{file}\", \"{directory}\", \"644\"]");
        assert!(cargo_toml.contains(&asset), "Cargo.toml lacks {asset}");
    }
}

/// The FreeBSD package stages every file under `data/` into the matching
/// directory under `/usr/local/share` (`.woodpecker/release.yaml`).
#[test]
fn freebsd_pkg_stages_every_data_file() {
    let release = read(".woodpecker/release.yaml");
    for file in files_under("data") {
        let relative = file.strip_prefix("data/").unwrap();
        let directory = match relative.rsplit_once('/') {
            Some((dir, _)) => format!("stage-root/usr/local/share/{dir}/"),
            None if relative.ends_with(".metainfo.xml") => {
                "stage-root/usr/local/share/metainfo/".to_string()
            }
            None => "stage-root/usr/local/share/applications/".to_string(),
        };
        let step = format!("cp {file} {directory}");
        assert!(release.contains(&step), "release.yaml lacks `{step}`");
    }
}

/// Each package build fails the release when its desktop files are missing
/// (the `grep` checks on the built packages' contents), and the test step
/// installs the validators so the tests above really run them.
#[test]
fn release_pipeline_checks_packaged_desktop_files() {
    let release = read(".woodpecker/release.yaml");
    let desktop = format!("applications/{APP_ID}.desktop");
    let metainfo = format!("metainfo/{APP_ID}.metainfo.xml");
    let icon = format!("icons/hicolor/scalable/apps/{APP_ID}.svg");
    for needle in [desktop, metainfo, icon] {
        assert_eq!(
            release
                .matches(&format!("grep -qF 'usr/share/{needle}'"))
                .count(),
            2,
            "both .deb steps check {needle}"
        );
        assert_eq!(
            release
                .matches(&format!("grep -qF 'usr/local/share/{needle}'"))
                .count(),
            1,
            "the FreeBSD step checks {needle}"
        );
    }
    assert!(release.contains("desktop-file-utils appstream"));
}
