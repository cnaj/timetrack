extern crate timetrack;

use chrono::{FixedOffset, TimeZone};
use std::fs;
use std::path::PathBuf;
use timetrack::clock::Clock;
use timetrack::cmd::{Cmd, SummaryScope};

#[test]
fn test_summaries() {
    let d: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "resources",
        "timetrack.csv",
    ]
    .iter()
    .collect();
    let file = d.to_str().unwrap();

    let expected_path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "resources",
        "expected",
        "day_4_summary.txt",
    ]
    .iter()
    .collect();
    let expected = fs::read_to_string(expected_path).unwrap();

    let mut w: Vec<u8> = Vec::new();
    let cmd = Cmd::new();
    cmd.summaries(&mut w, file, SummaryScope::Last(1)).unwrap();

    let result = String::from_utf8(w).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn test_summary_today() {
    let d: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "resources",
        "timetrack.csv",
    ]
    .iter()
    .collect();
    let file = d.to_str().unwrap();

    let expected_path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "resources",
        "expected",
        "today_summary.txt",
    ]
    .iter()
    .collect();
    let expected = fs::read_to_string(expected_path).unwrap();

    let mut w: Vec<u8> = Vec::new();

    let time = FixedOffset::east_opt(1 * 3600)
        .unwrap()
        .with_ymd_and_hms(2019, 11, 29, 12, 05, 0)
        .unwrap();
    let cmd = Cmd::with_clock(Clock::fixed(time));
    cmd.summaries(&mut w, file, SummaryScope::Today).unwrap();

    let result = String::from_utf8(w).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn test_summary_today_invalid() {
    let d: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "resources",
        "timetrack-invalid.csv",
    ]
        .iter()
        .collect();
    let file = d.to_str().unwrap();

    let time = FixedOffset::east_opt(1 * 3600)
        .unwrap()
        .with_ymd_and_hms(2019, 11, 29, 12, 05, 0)
        .unwrap();
    let cmd = Cmd::with_clock(Clock::fixed(time));

    let mut w: Vec<u8> = Vec::new();
    cmd.summaries(&mut w, file, SummaryScope::Today)
        .expect_err("Invalid time log should fail");
}

#[test]
fn test_worklog() {
    let d: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "resources",
        "timetrack.csv",
    ]
    .iter()
    .collect();
    let file = d.to_str().unwrap();

    let expected_path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "resources",
        "expected",
        "day_3-4_worklog.txt",
    ]
    .iter()
    .collect();
    let expected = fs::read_to_string(expected_path).unwrap();

    let mut w: Vec<u8> = Vec::new();
    let cmd = Cmd::new();
    cmd.worklog(&mut w, file, SummaryScope::Last(2)).unwrap();

    let result = String::from_utf8(w).unwrap();

    assert_eq!(result, expected);
}
