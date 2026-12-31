//! Characterisation tests for date/time parsing and formatting quirks.
//!
//! These pin down exactly which timestamp / start-time strings are accepted,
//! and how day headings are printed, so that the behaviour is identical no
//! matter which date/time library backs `md_timesheet` (they were first
//! recorded against `chrono`, then used to validate the port to `jiff`).
//! Only type-agnostic observations are made (accepted or not, produced
//! strings), apart from the small `dt` helper.

use md_timesheet::{
    amend_last_entry, apply_start, apply_worked, last_entry_start, last_timestamp, new_day,
    pending_duration, RECORD_FORMAT,
};

mod common;
use common::dt;

/// Asserts that every `(input, accepted)` pair matches what
/// [`last_timestamp`] reports, listing all mismatches at once.
fn check_timestamps(cases: &[(&str, bool)]) {
    let mut bad = Vec::new();
    for (input, expected) in cases {
        let got = last_timestamp(&[input.to_string()]).is_some();
        if got != *expected {
            bad.push(format!(
                "{input:?}: expected accepted={expected}, got {got}"
            ));
        }
    }
    assert!(bad.is_empty(), "timestamp mismatches:\n{}", bad.join("\n"));
}

/// Well-formed timestamps are accepted and the calendar is validated.
#[test]
fn timestamp_valid_and_calendar_checks() {
    check_timestamps(&[
        ("02/01/2025 09:30", true),
        ("31/12/2025 23:59", true),
        ("01/01/2025 00:00", true),
        ("29/02/2024 12:00", true),
        ("29/02/2025 12:00", false),
        ("31/04/2025 12:00", false),
        ("00/01/2025 12:00", false),
        ("32/01/2025 12:00", false),
        ("01/13/2025 12:00", false),
        ("01/00/2025 12:00", false),
        ("01/01/2025 24:00", false),
        ("01/01/2025 12:60", false),
    ]);
}

/// Unpadded numbers in a timestamp.
#[test]
fn timestamp_unpadded_fields() {
    check_timestamps(&[
        ("2/1/2025 09:30", true),
        ("02/01/2025 9:30", true),
        ("02/01/2025 09:3", true),
        ("2/1/2025 9:3", true),
    ]);
}

/// Whitespace and trailing/leading junk around a timestamp.
#[test]
fn timestamp_whitespace_and_junk() {
    check_timestamps(&[
        ("02/01/2025 09:30 ", false),
        // chrono skips leading whitespace.
        (" 02/01/2025 09:30", true),
        ("02/01/2025  09:30", true),
        ("02/01/2025\t09:30", true),
        ("02/01/2025 09:30\r", false),
        ("02/01/2025 09:30\n", false),
        ("02/01/2025 09:30:15", false),
        ("02/01/2025 09:30 PM", false),
        ("02/01/2025", false),
        ("09:30", false),
        ("", false),
        ("not a timestamp", false),
    ]);
}

/// Unusual year and sign forms.
#[test]
fn timestamp_year_forms() {
    check_timestamps(&[
        // chrono's `%Y` takes any number of digits (year 25 AD, not 2025).
        ("02/01/25 09:30", true),
        ("02/01/925 09:30", true),
        ("02/01/12025 09:30", false),
        ("02/01/0001 09:30", true),
        ("02/01/9999 09:30", true),
        ("+02/01/2025 09:30", false),
        ("002/01/2025 09:30", false),
        // ... and an explicit sign.
        ("02/01/+2025 09:30", true),
        ("2025-01-02 09:30", false),
        ("02.01.2025 09:30", false),
    ]);
}

/// Asserts that every `(start_cell, accepted)` pair matches what
/// [`last_entry_start`] reports for an entry row using that start cell.
fn check_start_cells(cases: &[(&str, bool)]) {
    let mut bad = Vec::new();
    for (cell, expected) in cases {
        let lines = vec![
            "#   2 January".to_string(),
            "".to_string(),
            "| Description | Start Time | End Time | Duration |".to_string(),
            "| --- | --- | --- | --- |".to_string(),
            format!("| Task | {cell} | 09:30 | 00:30 |"),
            "02/01/2025 09:30".to_string(),
        ];
        let got = last_entry_start(&lines, dt(2025, 1, 2, 10, 0), &RECORD_FORMAT).is_ok();
        if got != *expected {
            bad.push(format!("{cell:?}: expected accepted={expected}, got {got}"));
        }
    }
    assert!(bad.is_empty(), "start-cell mismatches:\n{}", bad.join("\n"));
}

/// Which "Start Time" cells can be read back when amending.
#[test]
fn start_time_cell_forms() {
    check_start_cells(&[
        ("09:00", true),
        ("00:00", true),
        ("23:59", true),
        ("9:00", true),
        ("09:0", true),
        ("9:0", true),
        ("24:00", false),
        ("09:60", false),
        ("09:00:30", false),
        ("0900", false),
        ("09.00", false),
        ("9 am", false),
        ("", false),
        ("--:--", false),
        ("09:00 PM", false),
    ]);
}

/// `new_day` prints the day-of-month space-padded and the English month name
/// for every month and for single- and double-digit days.
#[test]
fn new_day_heading_all_months_and_days() {
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    for (i, name) in months.iter().enumerate() {
        for day in [1u32, 9, 10, 28] {
            let heading = new_day(&dt(2025, i as u32 + 1, day, 8, 0), &RECORD_FORMAT).remove(0);
            assert_eq!(heading, format!("#  {day:>2} {name}"));
        }
    }
    assert_eq!(
        new_day(&dt(2024, 2, 29, 8, 0), &RECORD_FORMAT)[0],
        "#  29 February"
    );
    assert_eq!(
        new_day(&dt(2025, 1, 31, 8, 0), &RECORD_FORMAT)[0],
        "#  31 January"
    );
}

/// The trailing timestamp is always written zero-padded in `%d/%m/%Y %H:%M`
/// form, including for early years and midnight.
#[test]
fn written_timestamp_is_zero_padded() {
    let mut lines = Vec::new();
    apply_start(&mut lines, dt(2025, 3, 4, 0, 5), &RECORD_FORMAT).unwrap();
    assert_eq!(lines.last().unwrap(), "04/03/2025 00:05");

    let mut lines = Vec::new();
    apply_start(&mut lines, dt(987, 3, 4, 1, 2), &RECORD_FORMAT).unwrap();
    assert_eq!(lines.last().unwrap(), "04/03/0987 01:02");
}

/// An unpadded stored timestamp is still understood and is rewritten padded.
#[test]
fn unpadded_previous_timestamp_is_understood() {
    let mut lines = vec![
        "#  2 January".to_string(),
        "".to_string(),
        "| Description | Start Time | End Time | Duration |".to_string(),
        "| --- | --- | --- | --- |".to_string(),
        "2/1/2025 9:00".to_string(),
    ];
    apply_worked(
        &mut lines,
        "Task".to_string(),
        dt(2025, 1, 2, 9, 25),
        &RECORD_FORMAT,
    )
    .unwrap();
    assert_eq!(lines.last().unwrap(), "02/01/2025 09:25");
    let row = &lines[lines.len() - 2];
    assert!(row.contains("09:00") && row.contains("09:25") && row.contains("00:30"));
}

/// Durations across month, year and leap-day boundaries.
#[test]
fn durations_across_calendar_boundaries() {
    let cases = [
        (dt(2024, 2, 29, 23, 50), dt(2024, 3, 1, 0, 10), "00:20"),
        (dt(2025, 2, 28, 23, 50), dt(2025, 3, 1, 0, 10), "00:20"),
        (dt(2025, 12, 31, 23, 55), dt(2026, 1, 1, 0, 5), "00:10"),
        (dt(2025, 1, 1, 0, 0), dt(2025, 1, 2, 0, 0), "24:00"),
    ];
    for (since, now, expected) in cases {
        assert_eq!(
            pending_duration(Some(since), now, &RECORD_FORMAT).as_deref(),
            Some(expected)
        );
    }
    assert_eq!(
        pending_duration(
            Some(dt(2025, 1, 1, 0, 0)),
            dt(2025, 1, 2, 0, 1),
            &RECORD_FORMAT
        ),
        None
    );
}

/// Amending an entry that started before midnight moves the start back a
/// day across a month and a year boundary and over a leap day: the start is
/// kept and the recomputed duration is the true 20 minutes, not a huge or
/// negative value.
#[test]
fn amend_start_rolls_back_across_boundaries() {
    for (now, last_ts) in [
        (dt(2025, 1, 1, 0, 10), "01/01/2025 00:05"),
        (dt(2025, 3, 1, 0, 10), "01/03/2025 00:05"),
        (dt(2024, 3, 1, 0, 10), "01/03/2024 00:05"),
    ] {
        let mut lines = vec![
            "#  1 Day".to_string(),
            "".to_string(),
            "| Description | Start Time | End Time | Duration |".to_string(),
            "| --- | --- | --- | --- |".to_string(),
            "| Task | 23:50 | 00:05 | 00:20 |".to_string(),
            last_ts.to_string(),
        ];
        assert!(last_entry_start(&lines, now, &RECORD_FORMAT).is_ok());
        amend_last_entry(&mut lines, "Fixed".to_string(), now, &RECORD_FORMAT).unwrap();
        let row = &lines[lines.len() - 2];
        assert!(row.contains("Fixed"), "{row}");
        assert!(row.contains("23:50"), "{row}");
        assert!(row.contains("00:10"), "{row}");
        assert!(row.contains("00:20"), "{row}");
    }
}
