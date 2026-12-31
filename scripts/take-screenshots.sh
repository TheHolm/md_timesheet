#!/usr/bin/env bash
# Regenerates the PNGs in screenshots/ (used by README.md and the AppStream
# metainfo) by driving the real binary on a virtual X display.
#
# Needs: Xvfb, openbox, xdotool, ImageMagick (`import`, `convert`) and a font
# (Debian: xvfb openbox xdotool imagemagick fonts-dejavu-core).
#
# Usage: scripts/take-screenshots.sh [path-to-md_timesheet]
#
# Everything the program touches lives in a temporary directory (config and a
# made-up timesheet), so no real timesheet or config is read or changed. The
# sample day is built backwards from the current time (the last entry ended 25
# minutes ago, so the "Worked for" button reads 00:30), which needs about three
# hours of the day behind it: run it after 04:00 local time. The window frame
# is openbox's, not the desktop's.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
bin=${1:-}
if [ -z "$bin" ]; then
    # The most recently built of the two cargo profiles.
    for candidate in "$root/target/release/md_timesheet" "$root/target/debug/md_timesheet"; do
        if [ -x "$candidate" ] && { [ -z "$bin" ] || [ "$candidate" -nt "$bin" ]; }; then
            bin=$candidate
        fi
    done
fi
[ -x "$bin" ] || { echo "error: no md_timesheet binary (build it, or pass its path)" >&2; exit 1; }
for tool in Xvfb openbox xdotool import convert; do
    command -v "$tool" >/dev/null || { echo "error: $tool is not installed" >&2; exit 1; }
done

export LC_ALL=C
now=$(date +%s)
midnight=$(date -d 'today 00:00' +%s)
if [ $((now - midnight)) -lt $((4 * 3600)) ]; then
    echo "error: run this after 04:00 local time (see the header)" >&2
    exit 1
fi

work=$(mktemp -d)
pids=()
cleanup() {
    for pid in "${pids[@]:-}"; do kill "$pid" 2>/dev/null || true; done
    rm -rf "$work"
}
trap cleanup EXIT

# --- the sample timesheet and config ---------------------------------------
stamp() { date -d "@$1" "+$2"; }
last=$(( (now - 25 * 60) / 60 * 60 ))
# Three contiguous entries ending at $last, as the program records them.
bounds=( $((last - 170 * 60)) $((last - 110 * 60)) $((last - 50 * 60)) "$last" )
descriptions=("Plan sprint tasks" "Review pull requests" "Fix report export bug")
durations=("01:00" "01:00" "00:50")
row() { printf '| %-21s | %-10s | %-8s | %-8s |\n' "$@"; }
{
    printf '#  %s\n\n' "$(date -d "@$last" '+%e %B')"
    row "Description" "Start Time" "End Time" "Duration"
    row "---" "---" "---" "---"
    for i in 0 1 2; do
        row "${descriptions[$i]}" "$(stamp "${bounds[$i]}" %H:%M)" \
            "$(stamp "${bounds[$((i + 1))]}" %H:%M)" "${durations[$i]}"
    done
    stamp "$last" '%d/%m/%Y %H:%M'
} > "$work/timesheet.markdown"
cat > "$work/md_timesheet.config" <<EOF
file_path = ~/timesheet.markdown
start_time = true
end_time = true
duration = true
duration_rounding = 10
EOF

# --- the virtual display ----------------------------------------------------
display=:$((90 + RANDOM % 9))
Xvfb "$display" -screen 0 1280x800x24 >/dev/null 2>&1 &
pids+=($!)
# HOME is the temporary directory, so nothing real is read or written.
export HOME=$work DISPLAY=$display GDK_BACKEND=x11 GSK_RENDERER=cairo GTK_A11Y=none
for _ in $(seq 1 50); do xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.1; done
openbox >/dev/null 2>&1 &
pids+=($!)
sleep 1

# Waits for a visible window with exactly this title and prints its id.
wait_window() {
    for _ in $(seq 1 100); do
        id=$(xdotool search --onlyvisible --name "^$1\$" 2>/dev/null | head -n 1 || true)
        if [ -n "$id" ]; then echo "$id"; return 0; fi
        sleep 0.1
    done
    echo "error: window '$1' did not appear" >&2
    cat "$work/app.log" >&2
    return 1
}

# Saves what is on the display (one window, black background) as $1.png,
# trimmed to the window and framed with a light margin.
capture() {
    sleep 1
    import -window root "$work/full.png"
    convert "$work/full.png" -trim +repage -bordercolor '#f6f5f4' -border 24 \
        "$root/screenshots/$1.png"
    echo "wrote screenshots/$1.png"
}

mkdir -p "$root/screenshots"
# The config is found in the working directory (the -c option is not used).
(cd "$work" && exec "$bin") >"$work/app.log" 2>&1 &
pids+=($!)
main=$(wait_window "MD Timesheet")
xdotool windowmove "$main" 300 200
sleep 1

# 1. the main window with a task typed in
xdotool type --delay 40 "Write the weekly report"
capture main-window

# 2. amend mode: Arrow Up in an empty entry loads the last entry
xdotool key ctrl+a BackSpace
sleep 0.3
xdotool key Up
sleep 1
capture amend
xdotool key Escape
sleep 0.5

# 3. the settings window: Tab moves from the entry to the gear button (left of
# "Start"). The window draws its own title bar, so it is cropped by its
# geometry (taller than the default, so every setting is visible) with the
# main window moved out of the way.
xdotool key Tab
sleep 0.3
xdotool key space
settings=$(wait_window "Settings")
# The file field is focused with its text selected: replace the temporary path
# with a typical one (the settings are never saved, so this changes nothing).
xdotool type --delay 20 "~/Documents/timesheet.markdown"
xdotool windowmove "$main" 700 20
xdotool windowsize "$settings" 400 640
xdotool windowmove "$settings" 100 60
sleep 1
eval "$(xdotool getwindowgeometry --shell "$settings")"
import -window root "$work/full.png"
convert "$work/full.png" -crop "${WIDTH}x${HEIGHT}+${X}+${Y}" +repage \
    -bordercolor '#f6f5f4' -border 24 "$root/screenshots/settings.png"
echo "wrote screenshots/settings.png"
