# AGENTS.md

## Repository visibility

**This repository is pushed to a public GitHub repo.** Before committing,
pushing, or writing anything into a tracked file (code, docs, scripts, test
fixtures, commit messages), make sure it contains no sensitive or identifying
information: no real hostnames/IPs, credentials/passwords/API keys/private
keys, personal file paths, or other details tied to a particular person's or
machine's identity. Genuinely throwaway material (e.g. ad hoc scripts written
for a single session) belongs outside the repo entirely (e.g. under `/tmp`),
never committed - see the "Never commit changes unless the user explicitly
asks to commit" rule below, which exists partly for this reason.

## Project overview

`md_timesheet` is a small GTK4/libadwaita desktop application for keeping a
timesheet formatted as Markdown. The user types a task description, then
presses "Start" (begin tracking) or "Worked for (HH:MM)" (record the
completed task; the bracketed time previews the duration that will be
recorded), and the program updates the timesheet file and exits. The window
title is "MD Timesheet" and the application ID is
`io.github.TheHolm.md_timesheet`. The package, library and
binary are all named `md_timesheet`. Version: declared as `version` in
`Cargo.toml`.

## Stack

- Rust 2021 edition
- `gtk4` (feature `v4_8`) - GUI toolkit
- `adw` / libadwaita (feature `v1_2`) - GNOME application shell
- `jiff` - date/time handling and duration maths (replaced the unmaintained
  `chrono`, RUSTSEC-2026-0543; `jiff::civil::DateTime` is the timestamp type)
- `clap` - command line argument parsing (the `-c`/`--config` option)
- `reqwest` - reserved for the planned Joplin REST API support (currently
  unused); built with `default-features = false` so it pulls in no TLS stack
  (Joplin's API is localhost HTTP)
- `tempfile` (dev-dependency) - temporary directories/files for integration tests
- Docker (Debian `bookworm` base) for building

## Target platforms

Generic Linux desktops with GTK4 and libadwaita. The `docker/` folder holds a
Dockerfile that provides a reproducible GTK4/libadwaita build environment.
Tagged releases also build Debian/Ubuntu `.deb` packages and a FreeBSD `.pkg`;
FreeBSD is best effort (cross-compiled and packaged; v0.5.1 was installed and
run by hand on FreeBSD 15.2, but releases are not tested on FreeBSD
automatically). Install it with `pkg install ./file.pkg`, not `pkg add`: the
manifest records `gtk4` and `libadwaita` as dependencies, which only
`pkg install` fetches.

## Layout

- `src/main.rs` - the GTK4/libadwaita GUI: window, entry field and the
  "Start"/"Worked for" buttons, plus the first-run config creation dialog and
  the settings window (gear button). The `Preview` struct keeps the "Worked
  for (HH:MM)" label current: it peeks at the last timestamp when the window
  is shown and refreshes every 30 seconds (in amend mode it counts from the
  last entry's start). Deliberately thin; it only wires the widgets to the
  library and handles I/O errors and exit codes. All file I/O runs on
  `gio::spawn_blocking` (the I/O thread pool), not the GTK main loop; actions
  that end by exiting (`click_start`, `record_worked`, `record_amend`) need no
  further synchronisation, while actions that then update widgets (the Arrow
  Up amend lookup, the preview reload on window `map`) await that from a
  `glib::spawn_future_local` block so the update happens back on the main
  thread.
- `src/lib.rs` - all non-GUI logic, exposed publicly so the GUI and the
  integration tests share exactly one implementation: the `Destination`,
  `RecordsFormat` and `Config` types, config parsing/serialisation and config
  file discovery (`parse_config`, `serialize_config`, `locate_config`,
  `load_config_from`), file reading/writing (`read_document`,
  `peek_document`, `write_document`), Markdown generation (`new_day`,
  `new_entry`, `round_up_minutes`, `format_hhmm`), the pure state transitions
  (`apply_start`, `apply_worked`, `amend_last_entry`), the duration preview
  (`last_timestamp`, `last_entry_start`, `pending_duration`, `button_label`)
  and the default `RECORD_FORMAT`. `apply_worked`/`amend_last_entry` also
  re-pad the one day's table a row was just added to or amended in (private
  helpers `pad_table_rows`, `pad_last_table`, `table_bounds`, `table_cells`),
  so that table's columns share a common width; no other day's table is ever
  touched.
- `tests/` - integration tests split by topic:
  - `common/mod.rs` - shared helpers: `cells`, `assert_row_eq`,
    `assert_lines_eq` for comparing Markdown table rows cell-by-cell so
    column padding doesn't break assertions written before padding existed,
    and `dt`, the one place tests build a date-time (so a date/time crate swap
    only touches it); included via `mod common;` in every integration test
    file that needs it
  - `datetime_compat.rs` - characterisation tests pinning which timestamp /
    start-time strings are accepted and how headings/timestamps are written
    (recorded against `chrono`, then used to validate the move to `jiff`)
  - `formatting.rs` - `new_day`/`new_entry` column selection and duration
    rounding (these build raw, unpadded rows directly, so padding doesn't
    apply here)
  - `document_io.rs` - creating, reading back, peeking at and overwriting a
    timesheet file
  - `actions.rs` - `apply_start`/`apply_worked` across empty files, same-day
    and previous-day timestamps, midnight rollover and unparsable last lines
  - `amend.rs` - `last_entry_description`/`amend_last_entry`, including
    midnight rollover and the error cases
  - `elapsed.rs` - the "Worked for (HH:MM)" preview: rounding/formatting
    helpers, `last_timestamp`, `last_entry_start`, `pending_duration` (24-hour
    limit, clock skew) and `button_label`, and that the preview matches what
    is then written
  - `table_padding.rs` - exact-string tests for the column padding itself:
    widening/narrowing via `apply_worked`/`amend_last_entry`, that an
    earlier, already-closed day's table is never touched, and that a header
    wider than its data is left unpadded
  - `config.rs` - config parsing/serialisation, column handling and the config
    file search order
  - `desktop.rs` - the desktop integration in `data/`: the `.desktop` file,
    both icons and the AppStream metainfo (file names, `Icon=`/ID agreement,
    the newest `<release>` equals the `Cargo.toml` version), that the
    screenshots in `screenshots/` are the ones the metainfo (absolute
    raw-GitHub URLs) and README (relative paths) show, that the `.deb` assets
    and the FreeBSD staging cover every `data/` file, and the packaged-file
    checks in `release.yaml`; `desktop-file-validate` and `appstreamcli` run
    when installed
  - `ci_scripts.rs` - the advisory check: `scripts/advisory-issue.py`'s
    cargo-deny report handling (against `fixtures/cargo-deny-advisories.json`,
    a real trimmed report; needs `python3`, skipped without it), and checks of
    `.github/workflows/advisories.yml`, `deny.toml` and the `test` step of
    `.woodpecker/release.yaml`
- `Cargo.toml` - package metadata, dependencies, the `tempfile`
  dev-dependency and the `.deb` `assets` list
- `data/` - desktop integration, named after `APP_ID` (in `lib.rs`): the
  `.desktop` file, the AppStream metainfo (needs a `<release>` entry for every
  version, newest first), and the scalable and symbolic icons. Installed by
  both packages; adding a file here means adding it to the `.deb` assets and
  the FreeBSD staging steps (`tests/desktop.rs` checks both)
- `screenshots/` - PNGs shown in `README.md` (relative paths) and the metainfo
  (absolute raw URLs on the GitHub mirror, so they only resolve once pushed);
  regenerate them with `scripts/take-screenshots.sh` (needs `xvfb`, `openbox`,
  `xdotool`, `imagemagick`, a font; uses made-up data in a temp dir)
- `docker/Dockerfile` - build environment
- `deny.toml` - cargo-deny policy: advisories (yanked, unmaintained=all and
  unsound=all included), licences (allow-list incl. AGPL), crates.io only,
  no wildcard dependencies; networking crates are allowed (`reqwest`)
- `.github/workflows/advisories.yml` - weekly (Mondays), manual and
  `Cargo.lock`/`deny.toml`-push `cargo deny check advisories`, run only on the
  GitHub mirror, which keeps one `cargo-deny`-labelled issue in step with the
  findings through `scripts/advisory-issue.py`. Uses no actions (`uses:`), only
  `GITHUB_TOKEN` with `contents: read` and `issues: write`, and must never push
  to the mirror (the Gitea push mirror would overwrite it). Same image and
  cargo-deny version as `release.yaml` (`tests/ci_scripts.rs` checks that);
  change them together. Ported from TheHolm/md_viewer
- `.woodpecker/release.yaml` - the Woodpecker CI workflow: on `v*` tags a
  `test` step (`cargo fmt --check`, `cargo deny check`, `cargo test --locked`;
  `desktop-file-utils` and `appstream` installed so the validators run)
  gates it, then it
  builds a Debian trixie `.deb`, an Ubuntu 26.04 `.deb` and a best-effort
  FreeBSD `.pkg`, then publishes them to the GitHub mirror's Releases (needs a
  `github_token` secret in Woodpecker; the FreeBSD step is `failure: ignore`)
- `scripts/` - `take-screenshots.sh` (see `screenshots/`) and CI helpers:
  `advisory-issue.py` (turns a cargo-deny JSON report
  into one GitHub issue), `build-freebsd-pkg.py` (writes a `.pkg` from a
  staged install tree), `fetch-freebsd-gtk.py` (downloads the GTK4/libadwaita
  FreeBSD cross sysroot from `pkg.freebsd.org`) and `extract-release-notes.sh`
  (renders one release's section as a GitHub Release body)
- `RELEASE_NOTES.md` - per-version release notes; the matching `## vX.Y.Z`
  section is what a release publishes
- `README.md` - user-facing usage, note format and TODO list
- `LICENSE` - AGPL v3
- `timesheet.markdown` - the user's own runtime timesheet (gitignored, not
  checked in)

## Note format

The timesheet is a Markdown document; see `README.md` for a worked example.

- A day begins with a `#  <day> <Month>` heading, a blank line and a table
  header, e.g. `| Description | Start Time | End Time | Duration |`.
- Columns marked as enabled in `RecordsFormat` are included; disabled columns
  are omitted from the header and every row.
- Durations are rounded up to the next multiple of
  `RecordsFormat::duration_rounding` minutes (default 10) and printed as
  `HH:MM`.
- The very last line is the timestamp of the last operation in
  `%d/%m/%Y %H:%M` form. `apply_start`/`apply_worked` parse it to know when the
  previous action happened. **Never remove the timestamp on the last line.**

## Status / known gaps

Work in progress. Current known issues:

- Errors are written to STDERR (and to STDOUT for an unparsable last line on
  "Start"); a popup would be better.
- `apply_*` only inspects the last line; the last *non-empty* line would be
  more robust.
- Joplin note support is stubbed out (`Destination::JoplinNote` returns
  "Joplin support has not been implemented."); `reqwest` is reserved for it.
- Packaging for Debian/Ubuntu and FreeBSD is done only for tagged releases via
  `.woodpecker/release.yaml`; the FreeBSD package is best effort.

## Commands

- Build/check: `cargo build`
- Run: `cargo run` (requires a GTK4/libadwaita desktop session)
- Test: `cargo test`
- Dependency audit: `cargo deny check` (requires the `cargo-deny` subcommand;
  `cargo install cargo-deny --locked`). Run it, and `cargo update -p <crate>`
  for anything it flags, when changing dependencies
- Coverage: `cargo llvm-cov --tests` (requires the `llvm-tools` component and
  the `cargo-llvm-cov` subcommand)
- Debian package: `cargo deb` (requires the `cargo-deb` subcommand)
- FreeBSD package: cross-build with `cargo build --release --target
  x86_64-unknown-freebsd` against a FreeBSD sysroot, then
  `python3 scripts/build-freebsd-pkg.py`
- Release: pushing a `v*` tag runs `.woodpecker/release.yaml`, which builds and
  publishes the packages (the tag needs a matching `## vX.Y.Z` entry in
  `RELEASE_NOTES.md`)

One-time coverage tooling setup:

```
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
```

## Conventions

- `cargo fmt` style, no external formatters
- Every function and every test is documented with a `///` doc comment
  describing its purpose and any non-obvious behavior
- All new code must be covered by tests - integration tests in `tests/` for
  public behaviour and unit tests for private helpers; never add production
  code without accompanying tests
- Keep GUI code in `main.rs` and logic in `lib.rs`; anything testable belongs
  in the library
- Commits include a detailed description of what changed and why
- Add a `## vX.Y.Z` entry to `RELEASE_NOTES.md` for each release (the release
  pipeline fails a tag with no matching entry rather than publish an empty one)
- When starting work on each new branch, ask the user whether to bump the
  version number (and if so, to what value) before writing any code
- Version numbers follow `X.Y.Z`: `X` (major) is bumped only when the user
  explicitly asks for it; `Y` (minor) is bumped when a change adds a new
  feature; `Z` (patch) is bumped for bugfixes and other changes that don't
  add, remove, or change functionality
- Never commit changes unless the user explicitly asks to commit
- Pushing to the upstream remote (`origin`), including tags, is done by the
  user; prepare commits, merges and tags locally but never push
