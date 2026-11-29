//! `std::regex`: regular expressions over the `regex` crate. Every case runs
//! interpreted and compiled; one more runs as an executable.

mod common;
use common::{compile_only, eval_string, eval_string_compiled, output};

const USES: &str = "(use std::regex::Regex std::regex::RegexMatch std::regex::Captures)";

/// A `Regex` from a pattern the cases know is valid.
const DEFS: &str = r##"(defun re ((p string)) Regex
  (match (Regex::new p) ((Ok r) r) ((Err e) (panic (message e)))))"##;

/// `body` (a `string`-valued expression), interpreted and inside a compiled
/// function, both expected to give `expected`.
fn both(body: &str, expected: &str) {
    let interpreted = eval_string(&format!("{}\n{}\n{}", USES, DEFS, body));
    assert_eq!(interpreted, expected, "interpreted: {}", body);
    let compiled = eval_string_compiled(&format!("{}\n{}\n(defun go () string {})\n(compile go)\n(go)", USES, DEFS, body));
    assert_eq!(compiled, expected, "compiled: {}", body);
}

#[test]
fn is_match_answers_whether_the_expression_matches_anywhere() {
    both(r#"(format false "~a ~a" (is-match (re "b+") "abbc") (is-match (re "^b") "abbc"))"#, "true false");
}

/// Positions count characters, as `length` and `substring` do, not bytes.
#[test]
fn find_reports_character_positions() {
    both(
        r#"(match (find (re "[0-9]+") "あいう 42 え")
             ((Some m) (format false "~a ~a ~a" (start m) (end m) (as-str m)))
             ((None) "none"))"#,
        "4 6 42",
    );
    both(r#"(format false "~s" (find (re "z") "abc"))"#, "None");
}

#[test]
fn find_all_finds_every_match_left_to_right() {
    both(
        r#"(let ((out (the Vector<string> (Vector::new))))
             (doiter (m (iter (find-all (re "[a-z]+") "ab 1 cd ええ ef"))) (push out (as-str m)))
             (format false "~s" out))"#,
        r#"#("ab" "cd" "ef")"#,
    );
}

/// A group that took no part in the match is `None`, and so is a number no
/// group has; a named group is found by its name.
#[test]
fn captures_give_each_group() {
    both(
        r#"(match (captures (re "(?<y>[0-9]{4})-([0-9]{2})(x)?") "on 2026-11")
             ((Some c) (format false "~a ~a ~a ~a ~s ~s ~s"
                         (len c) (get c 0) (get c 2) (name c "y") (get c 3) (get c 9) (name c "nope")))
             ((None) "none"))"#,
        "4 (Some 2026-11) (Some 11) (Some 2026) None None None",
    );
}

#[test]
fn captures_all_gives_the_groups_of_every_match() {
    both(
        r#"(let ((out (the Vector<string> (Vector::new))))
             (doiter (c (iter (captures-all (re "([a-z])=([0-9])") "a=1 b=2 c=3")))
               (match (get c 2) ((Some m) (push out (as-str m))) ((None) ())))
             (format false "~s" out))"#,
        r#"#("1" "2" "3")"#,
    );
}

#[test]
fn replace_expands_group_references() {
    both(
        r#"(let ((d (re "(?<y>[0-9]{4})-([0-9]{2})")))
             (format false "~a|~a|~a"
               (replace d "2026-11 1999-01" "$2/${y}")
               (replace-all d "2026-11 1999-01" "$2/${y}")
               (replace-all (re "a") "banana" "$$")))"#,
        "11/2026 1999-01|11/2026 01/1999|b$n$n$",
    );
}

#[test]
fn split_leaves_an_empty_piece_between_adjacent_matches() {
    both(r#"(format false "~s" (split (re ",\\s*") "a, b,c,,d"))"#, r#"#("a" "b" "c" "" "d")"#);
    both(r#"(format false "~s" (split (re "x") "abc"))"#, r#"#("abc")"#);
}

/// A pattern that is not a regular expression is an `Err`, not a panic.
#[test]
fn an_invalid_pattern_is_an_err() {
    both(
        r#"(match (Regex::new "a(") ((Ok r) "ok") ((Err e) (match (search (message e) "unclosed group") ((Some _) "err") ((None) (message e)))))"#,
        "err",
    );
}

#[test]
fn a_regex_prints_its_pattern() {
    both(r#"(format false "~s ~a" (re "a+b") (re "a+b"))"#, r#"#<regex "a+b"> a+b"#);
}

/// The same pattern compiled twice answers the same.
#[test]
fn compiling_a_pattern_again_gives_the_same_expression() {
    both(
        r#"(let ((a (re "[0-9]+")) (b (re "[0-9]+")))
             (format false "~a ~a" (equal (as-str a) (as-str b)) (len (find-all b "1 22 333"))))"#,
        "true 3",
    );
}

/// An executable links the regex runtime and gives what the interpreter does.
#[test]
fn an_executable_matches_as_the_interpreter_does() {
    let exe = compile_only(
        "regex_exe",
        &format!(
            "{}\n{}\n{}",
            USES,
            DEFS,
            r#"(defun main () i32
  (progn
    (println "~a" (replace-all (re "(\\w+)@(\\w+)") "ann@ex bob@ey" "$2:$1"))
    (match (find (re "い+") "あいいう") ((Some m) (println "~a ~a" (start m) (end m))) ((None) (println "none")))
    0))"#
        ),
    );
    let (code, stdout, stderr) = output(&mut std::process::Command::new(&exe));
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert_eq!(stdout, "ex:ann ey:bob\n1 3\n");
}
