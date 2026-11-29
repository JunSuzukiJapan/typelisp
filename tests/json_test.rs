//! `std::json`: reading and writing JSON, and the `ToJson`/`FromJson`
//! conversions. Every case runs interpreted and compiled; one more runs as an
//! executable.

mod common;
use common::{both, compile_only, output};

const USES: &str = "(use std::json::Json std::json::JsonError std::json::ToJson std::json::FromJson std::json::read-json)";

/// `text` read and written back, compactly.
fn round(text: &str) -> String {
    format!("(match (Json::parse {:?}) ((Ok j) (to-string j)) ((Err e) (message e)))", text)
}

#[test]
fn values_read_and_write_back() {
    both(USES, &round(r#" {"a": [1, -2.5, true, false, null], "b": {}, "c": [], "d": "x"} "#), r#"{"a":[1,-2.5,true,false,null],"b":{},"c":[],"d":"x"}"#);
}

/// An integer stays an `int` however long; a fraction or an exponent makes
/// an `f64`.
#[test]
fn integers_are_ints_and_the_rest_floats() {
    both(
        USES,
        r#"(match (Json::parse "[123456789012345678901234567890, 1e3, 0.5, -0]")
             ((Ok j) (format false "~s ~s ~s ~s" (as-int (unwrap (at j 0))) (as-int (unwrap (at j 1))) (as-f64 (unwrap (at j 1))) (as-int (unwrap (at j 3)))))
             ((Err e) (message e)))"#,
        "(Some 123456789012345678901234567890) None (Some 1000.0) (Some 0)",
    );
}

/// The members keep the order they were read in.
#[test]
fn an_object_keeps_its_order() {
    both(USES, &round(r#"{"z": 1, "a": 2, "m": 3}"#), r#"{"z":1,"a":2,"m":3}"#);
}

/// Escapes are read, surrogate pairs included, and written back as JSON
/// needs them: quotes, backslashes and control characters only.
#[test]
fn strings_escape_what_json_needs() {
    both(
        USES,
        r#"(match (Json::parse "\"q\\\" b\\\\ n\\n t\\t u\\u00e9 p\\ud842\\udfb7 s\\/ c\\u0001\"")
             ((Ok j) (format false "~a|~a" (unwrap (as-str j)) (to-string j)))
             ((Err e) (message e)))"#,
        "q\" b\\ n\n t\t ué p𠮷 s/ c\u{1}|\"q\\\" b\\\\ n\\n t\\t ué p𠮷 s/ c\\u0001\"",
    );
}

#[test]
fn pretty_text_is_indented_by_two() {
    both(
        USES,
        r#"(match (Json::parse "{\"a\": [1, {\"b\": null}], \"c\": []}") ((Ok j) (to-string-pretty j)) ((Err e) (message e)))"#,
        "{\n  \"a\": [\n    1,\n    {\n      \"b\": null\n    }\n  ],\n  \"c\": []\n}",
    );
}

/// What is not JSON is an `Err` naming the line and column.
#[test]
fn errors_name_where_they_are() {
    let cases = [
        ("[1,\n  ]", "expected a value but found `]` at line 2, column 3"),
        (r#"{"a" 1}"#, "expected `:` but found `1` at line 1, column 6"),
        ("[1 2]", "expected `,` or `]` but found `2` at line 1, column 4"),
        ("01", "unexpected `1` after the value at line 1, column 2"),
        ("1.e5", "expected a digit but found `e` at line 1, column 3"),
        ("tru", "expected `true` at line 1, column 1"),
        ("\"a\tb\"", "a control character (code 9) inside a string at line 1, column 3"),
        (r#""\ud800x""#, "a high surrogate escape not followed by a low one at line 1, column 2"),
        ("[", "expected a value but the input ended at line 1, column 2"),
        ("", "expected a value but the input ended at line 1, column 1"),
    ];
    let body = cases.iter().map(|(text, _)| round(text)).collect::<Vec<_>>().join(" ");
    let wanted = cases.iter().map(|(_, w)| *w).collect::<Vec<_>>().join("|");
    both(USES, &format!("(format false \"~{{~a~^|~}}\" (list {}))", body), &wanted);
}

#[test]
fn members_and_elements_are_looked_up() {
    both(
        USES,
        r#"(match (Json::parse "{\"a\": [10, 20], \"a\": 3}")
             ((Ok j) (format false "~a ~a ~a ~a ~a" (unwrap (get j "a")) (get j "b") (at (unwrap (get j "a")) 1) (at (unwrap (get j "a")) 2) (at j 0)))
             ((Err e) (message e)))"#,
        "[10,20] None (Some 20) None None",
    );
}

/// Nesting costs no stack, however deep.
#[test]
fn deep_nesting_is_read() {
    both(
        USES,
        r#"(let ((n 10000))
             (match (Json::parse (append (string::filled n #\[) (string::filled n #\])))
               ((Ok j) (let ((d 0) (x j))
                         (loop (match (at x 0) ((Some y) (setf d (+ d 1)) (setf x y)) ((None) (return))))
                         (format false "~a" d)))
               ((Err e) (message e))))"#,
        "9999",
    );
}

/// `read-json` reads one value from a stream and leaves the rest.
#[test]
fn read_json_reads_one_value_at_a_time() {
    both(
        USES,
        r#"(with-input-from-string (s "[1] {\"a\": 2} 3")
             (format false "~a ~a ~a ~a" (unwrap (read-json s)) (unwrap (read-json s)) (unwrap (read-json s)) (match (read-json s) ((Ok _) "more") ((Err _) "end"))))"#,
        "[1] {\"a\":2} 3 end",
    );
}

const POINT: &str = r#"
(defstruct Point (x int) (y int) (label Option<string>))
(impl ToJson Point
  (defmethod to-json (self) Json
    (let ((ms (the Vector<#{string Json}> (Vector::new))))
      (push ms (tuple "x" (to-json self::x)))
      (push ms (tuple "y" (to-json self::y)))
      (push ms (tuple "label" (to-json self::label)))
      (Json::Object ms))))
(impl FromJson Point
  (defmethod from-json ((j Json)) Result<Point, JsonError>
    (match (field j "x")
      ((Err e) (Result::Err e))
      ((Ok x) (match (field j "y")
                ((Err e) (Result::Err e))
                ((Ok y) (match (field j "label")
                          ((Err e) (Result::Err e))
                          ((Ok l) (Result::Ok (make-instance 'Point :x x :y y :label l))))))))))
"#;

#[test]
fn a_type_of_ones_own_converts_both_ways() {
    both(
        &format!("{}{}", USES, POINT),
        r#"(match (Json::parse "[{\"x\": 1, \"y\": 2}, {\"x\": 3, \"y\": 4, \"label\": \"p\"}]")
             ((Ok j) (match (the Result<Vector<Point>, JsonError> (Vector::from-json j))
                       ((Ok ps) (to-string (to-json ps)))
                       ((Err e) (message e))))
             ((Err e) (message e)))"#,
        r#"[{"x":1,"y":2,"label":null},{"x":3,"y":4,"label":"p"}]"#,
    );
}

/// A conversion that fails says where in the value, and what it found.
#[test]
fn a_failed_conversion_says_where() {
    both(
        &format!("{}{}", USES, POINT),
        r#"(match (Json::parse "[{\"x\": 1, \"y\": 2}, {\"x\": 3, \"y\": \"4\"}, {\"y\": 1}]")
             ((Ok j) (format false "~a | ~a"
                       (match (the Result<Vector<Point>, JsonError> (Vector::from-json j)) ((Ok _) "ok") ((Err e) (message e)))
                       (match (the Result<Point, JsonError> (Point::from-json (unwrap (at j 2)))) ((Ok _) "ok") ((Err e) (message e)))))
             ((Err e) (message e)))"#,
        r#"[1]: "y": expected an integer, found a string | missing member "x""#,
    );
}

/// A float JSON has no number for is a panic, not text that is no JSON.
#[test]
fn nan_is_not_written() {
    let e = common::eval_err(&format!("{}\n(to-string (Json::Float (- (/ 1.0 0.0) (/ 1.0 0.0))))", USES));
    assert!(e.contains("JSON has no number NaN"), "{}", e);
}

#[test]
fn an_executable_reads_and_writes_json() {
    let exe = compile_only(
        "json_exe",
        &format!(
            "{}\n{}",
            USES,
            r#"(defun main () int
  (match (Json::parse "{\"n\": [1, 2, 3]}")
    ((Ok j) (println "~a" j)
            (match (the Result<Vector<int>, JsonError> (field j "n"))
              ((Ok v) (len v))
              ((Err e) 100)))
    ((Err e) 101)))"#
        ),
    );
    let (code, stdout, stderr) = output(&mut std::process::Command::new(&exe));
    assert_eq!(code, 3, "stderr: {}", stderr);
    assert_eq!(stdout, "{\"n\":[1,2,3]}\n");
}
