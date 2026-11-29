//! `std::encoding`'s Base64. Every case runs interpreted and compiled; one
//! more runs as an executable.

mod common;
use common::{both, compile_only, output};

const USES: &str = "(use std::encoding::base64-encode std::encoding::base64-decode std::string::string->utf8 std::string::utf8->string)";

/// RFC 4648's test vectors, both ways, padded and not.
#[test]
fn the_rfc_vectors_encode_and_decode() {
    both(
        USES,
        r#"(let ((out ""))
             (doiter (s (iter (split ",f,fo,foo,foob,fooba,foobar" ",")))
               (let ((e (base64-encode (string->utf8 s))) (u (base64-encode (string->utf8 s) :pad false)))
                 (setf out (append out (format false " ~a/~a/~a/~a" e u
                                   (match (base64-decode e) ((Ok b) (unwrap (utf8->string b))) ((Err x) (message x)))
                                   (match (base64-decode u :pad false) ((Ok b) (unwrap (utf8->string b))) ((Err x) (message x))))))))
             out)"#,
        " /// Zg==/Zg/f/f Zm8=/Zm8/fo/fo Zm9v/Zm9v/foo/foo Zm9vYg==/Zm9vYg/foob/foob Zm9vYmE=/Zm9vYmE/fooba/fooba Zm9vYmFy/Zm9vYmFy/foobar/foobar",
    );
}

/// The URL-safe alphabet differs in the last two digits only.
#[test]
fn the_url_safe_alphabet() {
    both(
        USES,
        r#"(let ((v (the Vector<int> (Vector::new))))
             (push v 251) (push v 255) (push v 191)
             (format false "~a ~a ~s ~s" (base64-encode v) (base64-encode v :url true) (base64-decode "-_-_" :url true) (match (base64-decode "-_-_") ((Ok _) "ok") ((Err e) (message e)))))"#,
        "+/+/ -_-_ (Ok #(251 255 191)) \"`-` is not a Base64 digit at column 1\"",
    );
}

/// Decoding is strict: one byte string has one text.
#[test]
fn decoding_is_strict() {
    let cases = [
        ("Zg=", "", "expected 2 `=` at the end, found 1"),
        ("Zg", "", "expected 2 `=` at the end, found 0"),
        ("Zg==", ":pad false", "padding, which `:pad false` does not take"),
        ("Zh==", "", "the last digit has bits no byte uses"),
        ("Zm9=", "", "the last digit has bits no byte uses"),
        ("Zm9v!", "", "`!` is not a Base64 digit at column 5"),
        ("Z===", "", "the text ends one digit into a group of four, which no byte string gives"),
        ("Zg==Zg==", "", "`Z` after the padding at column 5"),
        ("Zm 9v", "", "` ` is not a Base64 digit at column 3"),
    ];
    let body = cases
        .iter()
        .map(|(s, opts, _)| format!("(match (base64-decode {:?} {}) ((Ok b) (format false \"~s\" b)) ((Err e) (message e)))", s, opts))
        .collect::<Vec<_>>()
        .join(" ");
    let wanted = cases.iter().map(|(_, _, w)| *w).collect::<Vec<_>>().join("|");
    both(USES, &format!("(format false \"~{{~a~^|~}}\" (list {}))", body), &wanted);
}

/// Every byte value survives the round trip.
#[test]
fn every_byte_round_trips() {
    both(
        USES,
        r#"(let ((v (the Vector<int> (Vector::new))))
             (dotimes (i 256) (push v (- 255 i)))
             (match (base64-decode (base64-encode v)) ((Ok w) (format false "~a" (equalp v w))) ((Err e) (message e))))"#,
        "true",
    );
}

#[test]
fn a_value_that_is_no_byte_panics() {
    let e = common::eval_err(&format!("{}\n(let ((v (the Vector<int> (Vector::new)))) (push v 256) (base64-encode v))", USES));
    assert!(e.contains("256 is not a byte"), "{}", e);
}

#[test]
fn an_executable_encodes_and_decodes() {
    let exe = compile_only(
        "base64_exe",
        &format!(
            "{}\n{}",
            USES,
            r#"(defun main () int
  (let ((e (base64-encode (string->utf8 "typelisp"))))
    (println "~a" e)
    (match (base64-decode e) ((Ok b) (len b)) ((Err _) 100))))"#
        ),
    );
    let (code, stdout, stderr) = output(&mut std::process::Command::new(&exe));
    assert_eq!(code, 8, "stderr: {}", stderr);
    assert_eq!(stdout, "dHlwZWxpc3A=\n");
}
