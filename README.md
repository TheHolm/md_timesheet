# md_timesheet

**!!! WORK IN PROGRESS !!!** ( but usable )

This is a simple GTK4 program for creating timesheets formatted in Markdown. At present, only file storage is supported, and the timesheet file is configured via a config file (see [Configuration](#configuration)). Support for Joplin is in the pipeline.

# Screenshots

![The main window](screenshots/main-window.png)

![Amending the last entry](screenshots/amend.png)

![The settings window](screenshots/settings.png)

The packages install a menu entry, an icon and AppStream metadata (so the app
shows up in GNOME Software and similar). The screenshots are made by
`scripts/take-screenshots.sh`.

# Configuration

The program reads its settings from a small `key = value` config file. It looks
for the file in this order and uses the first one it finds:

1. the path passed with `-c` / `--config` (must exist);
2. `./md_timesheet.config` in the current folder;
3. `$XDG_CONFIG_HOME/md_timesheet/config`, falling back to
   `$HOME/.config/md_timesheet/config`.

If no config file is found, the program shows a dialog offering to create one:
in the XDG config directory, in the current folder, or at a path you choose.
When the current folder or a custom path is used, a small pointer to that file
is written to `$XDG_CONFIG_HOME/md_timesheet/config` so it is found again on the
next launch.

The file has the following keys, all of which are required:

```ini
# Path to the timesheet markdown file (~/ expands to your home directory).
file_path = ~/Documents/timesheet.markdown

# Which table columns to include.
start_time = true
end_time = true
duration = true

# Round durations up to the next multiple of this many minutes.
duration_rounding = 10
```

Lines starting with `#` and blank lines are ignored. A copy of the above is
provided as `md_timesheet.config.example`; copy it to one of the locations
above and adjust the values.

The settings can also be edited in the GUI: the gear button next to the
Start/Worked for buttons opens a settings window where the path, columns and
rounding can be changed and saved back to the config file. A timesheet path
inside your home directory is saved back using `~/`.

# How to use

* On the first launch, let the program create a config file (or create one yourself, see above), then configure the desktop environment to start the program on a keystroke.
* Launch it for the first time and press the "Start" button. The program will create the timesheet file configured via *file_path*, add a day header to it, and then terminate. (The program always terminates after any button is clicked; this is not a bug but a feature! :-) )
* When you **finish** working on a task, enter the task description into the entry field and press "Worked for" (or Enter). This will add an entry to the existing table and terminate. The button shows the time that will be recorded, e.g. "Worked for (01:20)". If you worked past midnight, the entry will be added to the previous day, and a new table for the current day will be created.
* When you begin your day or return from a break, click "start" to begin.

Important: **Never remove the timestamp on the last line**

All errors are sent to STDERR at the moment; better error handling is in the plan.

# Note format

```text
#   2 January

| Description | Start Time | End Time | Duration |
| ---         | ---        | ---      | ---      |
| Doing Stuff | 12:00      | 13:02    | 01:10    |
24/12/2024 15:41
```

Columns are padded so each one has a common width across the header,
separator and every entry in that day's table; adding a wider entry (or
amending one to be wider or narrower) re-pads the whole table it belongs to,
but never any other day's table.

last line contains timestamp of last operation formated as  %d/%m/%Y %H:%M (example 24/12/2024 15:41)


# GUI Buttons  
"Start" - Begin time tracking; the text field is ignored.  
"Worked for (HH:MM)" - The task you completed. The text field is added to the description column.  

The time in brackets is the duration that would be recorded if you pressed the
button now: the time since the last timestamp, rounded up the same way as the
Duration column. It refreshes every 30 seconds while the window is open. It
shows `(--:--)` when the last timestamp is more than 24 hours ago, is in the
future, or there is no usable timestamp yet (empty file or unparsable last
line).

# Keyboard shortcuts

* Enter - same as "Worked for".
* Arrow Up - load the last entry for amendment. Enter then replaces it (it
  keeps its start time and ends now) and Escape cancels. While amending, the
  button shows the amended entry's new duration, from its start time until now
  (`--:--` if the Start Time column is disabled).

# button actions

* start - if last timestamp was yesterday, start new day and update last timestamp, else just update timestamp
* worked for - get last timestamp calculate duration add line to table add current timestamp to the end of document
if last timestamp was yesterday, add "worked for" to last day and start new day.

# Target platforms

Generic Linux desktops with GTK4 and libadwaita are the supported target.
Tagged releases also ship Debian/Ubuntu `.deb` packages and a FreeBSD `.pkg`.
FreeBSD is **best effort**: the binary is cross-compiled and packaged against
FreeBSD 15 packages, and that pipeline step is allowed to fail without
blocking a release. The v0.5.1 package was installed and run by hand on
FreeBSD 15.2 (under a virtual display), but releases are not tested on
FreeBSD automatically.

# Installing a release package

Download the package from the GitHub Releases page, then:

```
# Debian / Ubuntu (apt installs GTK4 and libadwaita as dependencies)
sudo apt install ./md-timesheet_<version>-1.<trixie|ubuntu2604>_amd64.deb

# FreeBSD (pkg installs gtk4 and libadwaita as dependencies)
doas pkg install ./md_timesheet-<version>-freebsd-amd64.pkg
```

On FreeBSD use `pkg install`, not `pkg add`: the package records `gtk4` and
`libadwaita` as dependencies, but `pkg add` refuses to install it
("Missing dependency 'gtk4'") unless they are already installed, while
`pkg install` fetches them from the configured repository. The path must
contain a `/` (`./file.pkg` or an absolute path). A desktop with a display
server and fonts is assumed; neither is pulled in.

# Compiling

Needs Rust 1.78 or newer (the committed `Cargo.lock` uses lockfile format v4). The *docker* folder contains a *Dockerfile* that can be used to compile the project.

```
git clone git@github.com:TheHolm/md_timesheet.git
cd docker
sudo docker build -t md_timesheet_build .
sudo docker run -ti --name rust-joplin -v "../":/code md_timesheet_build
cd /code
cargo build --release
```
Compiled executable will be in target/release/md_timesheet

# Testing

The non-GUI logic lives in a library crate (`src/lib.rs`) so it can be tested
without a display. Run the test suite with:

```
cargo test
```

Line coverage is generated with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov):

```
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov --locked
cargo llvm-cov --tests
```

The GUI in `src/main.rs` is a thin wrapper and is not covered by the tests.

# TODO

* Proper error handling; a popup window needs to be displayed instead of writing to STDERR.
* Check the last non-empty line for the timestamp instead of just the last line.
* Joplin note support

# Notes:
* API DOC https://joplinapp.org/help/api/references/rest_api/
* curl 'http://localhost:41184/notes/{note-id}?token={API-KEY}&fields=body'
    returning: {"body":"23 Dec\n\nDoing things 23/12/2024 10:00\\n\n\n","type_":1}
