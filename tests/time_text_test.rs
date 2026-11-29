//! Dates and times as text (`std::time`): `format-time`, `format-rfc3339`
//! and `parse-rfc3339`. Every case runs interpreted and compiled; one more
//! runs as an executable. Each decodes at an explicit zone, so no case
//! depends on the machine's.

mod common;
use common::{both, compile_only, output};

const USES: &str = "(use std::time::format-time std::time::format-rfc3339 std::time::parse-rfc3339)";

/// `s` parsed and written back in UTC, or the error's message.
fn reparse(s: &str) -> String {
    format!("(match (parse-rfc3339 {:?}) ((Ok u) (format-rfc3339 (decode-universal-time u 0))) ((Err e) (message e)))", s)
}

#[test]
fn every_directive_writes_its_part() {
    both(
        USES,
        r#"(format-time (decode-universal-time (encode-universal-time 5 4 3 9 2 2026 0) -9) "%Y-%m-%d %H:%M:%S|%j|%a %b|%z|%:z|%%")"#,
        "2026-02-09 12:04:05|040|Mon Feb|+0900|+09:00|%",
    );
}

/// Offset 0 is `Z`; any other is written with its sign, west negative.
#[test]
fn rfc3339_writes_z_or_the_offset() {
    both(
        USES,
        r#"(let ((u (encode-universal-time 0 30 23 31 12 2026 0)))
             (format false "~a ~a ~a" (format-rfc3339 (decode-universal-time u 0)) (format-rfc3339 (decode-universal-time u -9)) (format-rfc3339 (decode-universal-time u 5))))"#,
        "2026-12-31T23:30:00Z 2027-01-01T08:30:00+09:00 2026-12-31T18:30:00-05:00",
    );
}

/// The offset is taken in: what is read is the instant.
#[test]
fn rfc3339_reads_the_instant() {
    let cases = [
        ("2026-11-29T03:04:05Z", "2026-11-29T03:04:05Z"),
        ("2026-11-29t12:04:05+09:00", "2026-11-29T03:04:05Z"),
        ("2026-11-29 03:04:05-00:30", "2026-11-29T03:34:05Z"),
        ("2026-11-29T03:04:05.987z", "2026-11-29T03:04:05Z"),
        ("2024-02-29T00:00:00Z", "2024-02-29T00:00:00Z"),
        ("1900-01-01T00:00:00Z", "1900-01-01T00:00:00Z"),
    ];
    let body = cases.iter().map(|(s, _)| reparse(s)).collect::<Vec<_>>().join(" ");
    let wanted = cases.iter().map(|(_, w)| *w).collect::<Vec<_>>().join("|");
    both(USES, &format!("(format false \"~{{~a~^|~}}\" (list {}))", body), &wanted);
}

/// What is not RFC 3339 is an `Err` naming the column.
#[test]
fn errors_name_the_column() {
    let cases = [
        ("2026-11-29T03:04Z", "expected `:` at column 17"),
        ("2026-11-29T03:04:05", "expected `Z` or an offset at column 20"),
        ("2026-11-29T03:04:05Zx", "unexpected text after the time at column 21"),
        ("2026/11/29T03:04:05Z", "expected `-` at column 5"),
        ("2026-11-29X03:04:05Z", "expected `T` between the date and the time at column 11"),
        ("2026-11-29T03:04:05.Z", "expected a digit of the fraction at column 21"),
        ("2026-11-29T03:04:05+0900", "expected `:` at column 23"),
        ("2023-02-29T00:00:00Z", "a day out of range for its month at column 9"),
        ("2026-13-01T00:00:00Z", "a month out of range at column 6"),
        ("2026-11-29T24:00:00Z", "an hour out of range at column 12"),
        ("2026-11-29T23:59:60Z", "a leap second, which no universal time names at column 18"),
        ("1900-01-01T00:00:00+01:00", "a time before 1900-01-01T00:00:00Z, which no universal time names at column 1"),
    ];
    let body = cases.iter().map(|(s, _)| reparse(s)).collect::<Vec<_>>().join(" ");
    let wanted = cases.iter().map(|(_, w)| *w).collect::<Vec<_>>().join("|");
    both(USES, &format!("(format false \"~{{~a~^|~}}\" (list {}))", body), &wanted);
}

#[test]
fn an_unknown_directive_panics() {
    let e = common::eval_err(&format!("{}\n(format-time (decode-universal-time (get-universal-time) 0) \"%Q\")", USES));
    assert!(e.contains("unknown directive `%Q`"), "{}", e);
}

#[test]
fn an_executable_formats_and_parses() {
    let exe = compile_only(
        "time_text_exe",
        &format!(
            "{}\n{}",
            USES,
            r#"(defun main () int
  (match (parse-rfc3339 "2026-11-29T19:00:00+09:00")
    ((Ok u) (println "~a" (format-rfc3339 (decode-universal-time u 0))) 0)
    ((Err e) (println "~a" (message e)) 1)))"#
        ),
    );
    let (code, stdout, stderr) = output(&mut std::process::Command::new(&exe));
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert_eq!(stdout, "2026-11-29T10:00:00Z\n");
}
