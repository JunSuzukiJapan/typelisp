//! `std::process`: running child processes. Every case runs interpreted and
//! compiled; one more runs as an executable. The children are `sh`, `cat`,
//! `true` and `sleep`, which every POSIX system has.

mod common;
use common::{compile_only, eval_string, eval_string_compiled, output};

const USES: &str = "(use std::process::Command std::process::Stdio)";

/// `body` (a `string`-valued expression), interpreted and inside a compiled
/// function, both expected to give `expected`.
fn both(body: &str, expected: &str) {
    let interpreted = eval_string(&format!("{}\n{}", USES, body));
    assert_eq!(interpreted, expected, "interpreted: {}", body);
    let compiled = eval_string_compiled(&format!("{}\n(defun go () string {})\n(compile go)\n(go)", USES, body));
    assert_eq!(compiled, expected, "compiled: {}", body);
}

/// `output` collects both streams and the exit code; the child's stdin is
/// nothing, so a program that reads it sees the end at once.
#[test]
fn output_collects_the_streams_and_the_status() {
    both(
        r#"(match (output (arg (arg (Command::new "sh") "-c") "echo out; echo err 1>&2; cat; exit 3"))
             ((Ok o) (format false "~s ~s ~s ~s" o::stdout o::stderr (code o::status) (success o::status)))
             ((Err e) (message e)))"#,
        r#""out\n" "err\n" (Some 3) false"#,
    );
}

/// The arguments reach the program as they are: no shell splits them.
#[test]
fn arguments_are_passed_as_they_are() {
    both(
        r#"(match (output (args (arg (Command::new "sh") "-c") #("printf '%s|' \"$@\"" "zero" "a b" "$HOME")))
             ((Ok o) o::stdout)
             ((Err e) (message e)))"#,
        "a b|$HOME|",
    );
}

#[test]
fn env_and_current_dir_reach_the_child() {
    both(
        r#"(match (output (env (current-dir (arg (arg (Command::new "sh") "-c") "pwd -P; echo $TL_VAR") "/") "TL_VAR" "set"))
             ((Ok o) o::stdout)
             ((Err e) (message e)))"#,
        "/\nset\n",
    );
}

/// A program that cannot be started is an `Err`, not a panic.
#[test]
fn a_missing_program_is_an_err() {
    both(
        r#"(match (spawn (Command::new "typelisp-no-such-program"))
             ((Ok c) "started")
             ((Err e) (match (search (message e) "typelisp-no-such-program") ((Some _) "err") ((None) (message e)))))"#,
        "err",
    );
}

/// A piped stdin and stdout: what is written comes back, characters intact,
/// and closing stdin is what ends the child's input.
#[test]
fn spawn_gives_pipes_to_write_and_read() {
    both(
        r#"(match (spawn (stdout (stdin (Command::new "cat") (Stdio::Piped)) (Stdio::Piped)))
             ((Ok c)
              (match (stdin c) ((Some i) (write-line i "hello あ") (close i)) ((None) ()))
              (let ((line (match (stdout c) ((Some o) (let ((l (read-line o))) (close o) l)) ((None) (Option::None)))))
                (format false "~s ~a" line (success (wait c)))))
             ((Err e) (message e)))"#,
        r#"(Some "hello あ") true"#,
    );
}

/// `kill` ends the child; its status says which signal did.
#[test]
fn kill_ends_the_child() {
    both(
        r#"(match (spawn (arg (Command::new "sleep") "10"))
             ((Ok c) (kill c) (let ((s (wait c))) (format false "~s ~s ~s" (signal s) (code s) (signal (wait c)))))
             ((Err e) (message e)))"#,
        "(Some 9) None (Some 9)",
    );
}

#[test]
fn status_runs_the_child_to_its_end() {
    both(
        r#"(match (status (arg (arg (Command::new "sh") "-c") "exit 7"))
             ((Ok s) (format false "~a ~s" s (code s)))
             ((Err e) (message e)))"#,
        "exit code 7 (Some 7)",
    );
}

/// The bytes view of a pipe reads what the child wrote, byte for byte.
#[test]
fn a_pipe_can_be_read_as_bytes() {
    both(
        r#"(match (spawn (stdout (arg (arg (Command::new "sh") "-c") "printf 'A\\303\\251'") (Stdio::Piped)))
             ((Ok c)
              (let ((bytes (the Vector<int> (Vector::new))))
                (match (stdout-bytes c)
                  ((Some o) (loop (match (read-item o) ((Some b) (push bytes b)) ((None) (return)))) (close o))
                  ((None) ()))
                (wait c)
                (format false "~s" bytes)))
             ((Err e) (message e)))"#,
        "#(65 195 169)",
    );
}

/// While one task waits for a child, the others run: the ticks come before
/// the child's answer.
#[test]
fn waiting_for_a_child_parks_only_the_task() {
    both(
        r#"(let ((ticks (the Vector<int> (Vector::new))))
             (task ((lambda () () (dotimes (i 3) (sleep 0.05) (push ticks i)))))
             (match (output (arg (arg (Command::new "sh") "-c") "sleep 0.5; echo done"))
               ((Ok o) (format false "~s ~s" ticks o::stdout))
               ((Err e) (message e))))"#,
        r#"#(0 1 2) "done\n""#,
    );
}

/// An executable runs children as `typl` does.
#[test]
fn an_executable_runs_a_child() {
    let exe = compile_only(
        "process_exe",
        &format!(
            "{}\n{}",
            USES,
            r#"(defun main () int
  (match (output (arg (arg (Command::new "sh") "-c") "echo hi; exit 4"))
    ((Ok o) (print "~a" o::stdout) (match (code o::status) ((Some c) c) ((None) 100)))
    ((Err e) 101)))"#
        ),
    );
    let (code, stdout, stderr) = output(&mut std::process::Command::new(&exe));
    assert_eq!(code, 4, "stderr: {}", stderr);
    assert_eq!(stdout, "hi\n");
}
