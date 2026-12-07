//! `(defffi ...)` — declaring a C function and calling it.
//!
//! The targets are all libc, and chosen so the test suite depends on nothing
//! it has to install: `abs`, `toupper`, `getpid`, `sqrt`, `fabsf`, `srand`.
//! Between them they cover every shape a Stage-1 thunk has to build — a signed
//! narrowing argument, no arguments at all, `double` in and out, `float` in and
//! out (which crosses this boundary widened to `double`, so it is the one most
//! likely to be quietly wrong), and a `void` return.
//!
//! Every test loads the compiler, because the declaration cannot be executed
//! without it: what makes an FFI name callable is a JIT-emitted thunk, and the
//! backend that emits it is installed by loading the island.

extern crate typelisp;
mod common;
use common::{run_compiled_display_err as eval};
use typelisp::Value;

fn int(src: &str) -> i64 {
    match eval(src).expect("evaluation failed").1 {
        Value::Int(n) => n,
        other => panic!("expected an integer, got {:?}", other),
    }
}

fn float(src: &str) -> f64 {
    let (h, v) = eval(src).expect("evaluation failed");
    match v {
        Value::Boxed(id) if h.is_f64(id) => h.f64_value(id),
        Value::Boxed(id) if h.is_f32(id) => f64::from(h.f32_value(id)),
        other => panic!("expected a float, got {:?}", other),
    }
}

/// The complaint about a program that must not run — from the checker or from
/// the declaration's own execution, which are one moment apart and both
/// "typelisp refused this".
fn err(src: &str) -> String {
    match eval(src) {
        Err(e) => e,
        Ok(_) => panic!("expected a failure, but the program ran"),
    }
}

// ------------------------------------------------------------- calling out

#[test]
fn calls_a_libc_function() {
    assert_eq!(int(r#"(defffi (c-abs "abs") (i32) i32) (unsafe (c-abs -5))"#), 5);
}

#[test]
fn calls_one_with_no_arguments() {
    // Whatever it is, this process has a positive pid.
    assert!(int(r#"(defffi (c-getpid "getpid") () i32) (unsafe (c-getpid))"#) > 0);
}

#[test]
fn a_name_with_no_c_symbol_uses_its_own() {
    assert_eq!(int("(defffi abs (i32) i32) (unsafe (abs -5))"), 5);
}

#[test]
fn passes_and_returns_a_double() {
    assert_eq!(float(r#"(defffi (c-sqrt "sqrt") (f64) f64) (unsafe (c-sqrt 16.0))"#), 4.0);
}

#[test]
fn passes_and_returns_a_float() {
    // `f32` crosses as its own 32 bits; reading an `f64`'s there, or the
    // other way round, gives a number, just not this one.
    assert_eq!(float(r#"(defffi (c-fabsf "fabsf") (f32) f32) (unsafe (c-fabsf (the f32 -2.5)))"#), 2.5);
}

#[test]
fn passes_an_unsigned_argument_to_a_void_function() {
    // `srand` answers with nothing, which still has to be a word: `()`.
    assert_eq!(
        eval(r#"(defffi (c-srand "srand") (u32) ()) (unsafe (c-srand 7))"#)
            .expect("evaluation failed")
            .1,
        Value::Empty
    );
}

#[test]
fn narrows_a_signed_argument() {
    assert_eq!(int(r#"(defffi (c-toupper "toupper") (i32) i32) (unsafe (c-toupper 97))"#), 65);
}

// ------------------------------------------------------------------ strings

/// The string a program answers with.
fn text(src: &str) -> String {
    let (h, v) = eval(src).expect("evaluation failed");
    match v {
        Value::Str(id) => h.string(id).to_string(),
        other => panic!("expected a string, got {:?}", other),
    }
}

#[test]
fn passes_a_string() {
    // A typelisp string is not NUL-terminated, so this is a copy into a C
    // string and a free afterwards, not a pointer handed over.
    assert_eq!(int(r#"(defffi (c-strlen "strlen") (string) i32) (unsafe (c-strlen "hello"))"#), 5);
}

#[test]
fn returns_a_string() {
    // Copied out of C's memory, not borrowed from it: what `getenv` returns
    // points into the process environment and is not ours to hold.
    let path = text(r#"(defffi (c-getenv "getenv") (string) string) (unsafe (c-getenv "PATH"))"#);
    assert!(!path.is_empty(), "PATH came back empty");
}

#[test]
fn a_result_pointing_into_an_argument_is_copied_before_the_argument_is_freed() {
    // `strchr` answers with a pointer *into* the string it was given — which
    // here is the temporary C string this call made. Copying the result before
    // freeing that temporary is the whole reason the thunk orders the two that
    // way; the other order reads freed memory.
    assert_eq!(
        text(r#"(defffi (c-strchr "strchr") (string i32) string) (unsafe (c-strchr "hello world" 119))"#),
        "world"
    );
}

#[test]
fn a_string_argument_survives_a_collection() {
    // `rt_ffi_string_from_cstr` allocates, so a GC can run inside the thunk
    // while the argument's own string is still live. It is rooted by
    // `encode_crossing_args` before the call, which is what makes that safe.
    assert_eq!(
        text(
            r#"
            (defffi (c-strchr "strchr") (string i32) string)
            (defun probe ((s string)) string (unsafe (c-strchr s 119)))
            (probe (append "hello " "world"))
            "#
        ),
        "world"
    );
}

#[test]
fn a_null_result_says_so_rather_than_inventing_a_string() {
    // `string` has no value for "there wasn't one".
    let e = err(
        r#"(defffi (c-getenv "getenv") (string) string) (unsafe (c-getenv "TYPELISP_DEFINITELY_UNSET_XYZZY"))"#,
    );
    assert!(e.contains("null") && e.contains("ptr"), "unexpected error: {}", e);
}

#[test]
fn a_nul_inside_a_string_argument_is_refused() {
    let e = err(
        r#"
        (defffi (c-strlen "strlen") (string) i32)
        (unsafe (c-strlen (append "ab" (char->string (int->char 0)))))
        "#,
    );
    assert!(e.contains("NUL"), "unexpected error: {}", e);
}

// ------------------------------------------------- pointers and 64-bit words

#[test]
fn round_trips_a_pointer_through_malloc_and_free() {
    // The whole point of `ptr`: hold what C handed back, hand it back to C.
    // `malloc` answers with something non-null for 16 bytes.
    assert_eq!(
        int(
            r#"
            (defffi (c-malloc "malloc") (c-ulong) ptr)
            (defffi (c-free "free") (ptr) ())
            (unsafe
              (let ((p (c-malloc 16)))
                (c-free p)
                1))
            "#
        ),
        1
    );
}

#[test]
fn a_64_bit_result_keeps_its_top_bits() {
    // `strlen` answers with a `size_t`. The value here is small, but the
    // declaration is what proves `c-ulong` reaches the thunk as a full word
    // rather than being narrowed on the way.
    assert_eq!(
        int(r#"(defffi (c-strlen "strlen") (string) c-ulong) (as i32 (unsafe (c-strlen "hello")))"#),
        5
    );
}

#[test]
fn a_c_word_is_read_as_an_int_by_the_declaration_s_signedness() {
    // `atol("-1")` puts all ones in the register. What that word *means* is
    // whatever the declaration claimed, and `bignum` is the only target that
    // can hold either reading — `as i32` truncates and `try-as i32` answers
    // `None`, so without this there is no way to read a `size_t` at all.
    //
    // This is the one width where "unsigned" and "the word's own sign bit"
    // disagree: every narrower unsigned type is already non-negative in the
    // register.
    assert_eq!(
        text(
            r#"
            (defffi (c-atol "atol") (string) c-long)
            (format false "~a" (as int (unsafe (c-atol "-1"))))
            "#
        ),
        "-1"
    );
    assert_eq!(
        text(
            r#"
            (defffi (c-atol "atol") (string) c-ulong)
            (format false "~a" (as int (unsafe (c-atol "-1"))))
            "#
        ),
        "18446744073709551615"
    );
}

#[test]
fn a_compiled_body_reads_a_c_word_the_same_way() {
    // The interpreter reads the word as `typelisp_mem::fixed::to_int` at the
    // receiver's type and compiled code calls `rt_integer_from_c_ulong`, chosen
    // by the island from the receiver's type — two places, one answer.
    assert_eq!(
        text(
            r#"
            (defffi (c-atol "atol") (string) c-ulong)
            (defun f () int (as int (unsafe (c-atol "-1"))))
            (compile f)
            (format false "~a" (f))
            "#
        ),
        "18446744073709551615"
    );
}

#[test]
fn a_c_word_converts_to_nothing_but_an_int_and_the_widths() {
    // `f64` would round and `ratio`/`char` are not what a machine word means,
    // so the message is the plain "no conversion" one rather than a special
    // case. The width casts and `bignum` are the whole catalog.
    let e = err(
        r#"
        (defffi (c-atol "atol") (string) c-ulong)
        (defun f () f64 (as f64 (unsafe (c-atol "1"))))
        "#,
    );
    assert!(e.contains("no conversion"), "unexpected error: {e}");
}

#[test]
fn a_wrapper_may_return_a_pointer() {
    // The `unsafe` form's own value is the one exception to rule B, so a
    // function that hands a pointer back can be written at all.
    assert_eq!(
        int(
            r#"
            (defffi (c-malloc "malloc") (c-ulong) ptr)
            (defffi (c-free "free") (ptr) ())
            (defun get-block () ptr (unsafe (c-malloc 8)))
            (unsafe (c-free (get-block)))
            0
            "#
        ),
        0
    );
}

// -------------------------------------------------- where a raw word may not go

#[test]
fn a_pointer_outside_unsafe_is_a_type_error() {
    let e = err(
        r#"
        (defffi (c-malloc "malloc") (c-ulong) ptr)
        (defun leak () ptr (unsafe (c-malloc 8)))
        (defun use-it () i32 (let ((p (leak))) 1))
        "#,
    );
    assert!(e.contains("unsafe"), "unexpected error: {}", e);
}

#[test]
fn a_pointer_cannot_be_a_struct_field() {
    // Tagging it would drop its top three bits — the same reason this
    // language has no 64-bit integer type.
    let e = err("(defstruct handle (p ptr))");
    assert!(e.contains("tags what it holds"), "unexpected error: {}", e);
}

#[test]
fn a_pointer_cannot_be_an_enum_field() {
    let e = err("(defenum maybe-ptr (None) (Some ptr))");
    assert!(e.contains("tags what it holds"), "unexpected error: {}", e);
}

#[test]
fn a_pointer_cannot_be_a_global() {
    let e = err(
        r#"
        (defffi (c-malloc "malloc") (c-ulong) ptr)
        (defvar (buf ptr) (unsafe (c-malloc 8)))
        "#,
    );
    assert!(e.contains("tags what it holds"), "unexpected error: {}", e);
}

#[test]
fn a_pointer_cannot_be_a_type_argument() {
    let e = err("(defffi (c-nope \"abs\") (Vector<ptr>) i32)");
    assert!(e.contains("inside another type"), "unexpected error: {}", e);
}

#[test]
fn a_pointer_captured_by_a_closure_is_refused_at_compile_time() {
    // A captured binding is stored in a cell, and a cell tags what it holds.
    // The checker lets this through — captures are the bridge's notion — so
    // the bridge is where it is caught, and only when the function is
    // actually compiled.
    let e = err(
        r#"
        (defffi (c-malloc "malloc") (c-ulong) ptr)
        (defffi (c-free "free") (ptr) ())
        (defun leak () i32
          (unsafe
            (let ((p (c-malloc 8)))
              (labels ((cleanup () () (c-free p)))
                (cleanup)
                1))))
        (compile leak)
        "#,
    );
    assert!(e.contains("cell"), "unexpected error: {}", e);
}

#[test]
fn a_raw_word_carries_no_arithmetic() {
    // Deliberate: these are words on the way to or from C, not numbers.
    let e = err(
        r#"
        (defffi (c-strlen "strlen") (string) c-ulong)
        (unsafe (+ (c-strlen "ab") 1))
        "#,
    );
    assert!(!e.is_empty(), "arithmetic on a c-ulong must not check");
}

// --------------------------------------------------------- the compiled path

#[test]
fn a_compiled_body_can_call_one() {
    // The point of naming the thunk the way a `defun`'s body is named: the
    // island emits an ordinary call to `tl_c-abs` and never learns that C is
    // on the other end of it.
    assert_eq!(
        int(
            r#"
            (defffi (c-abs "abs") (i32) i32)
            (defun f ((n i32)) i32 (unsafe (c-abs n)))
            (compile f)
            (f -7)
            "#
        ),
        7
    );
}

#[test]
fn a_safe_wrapper_can_be_called_from_safe_code() {
    // The intended shape: `unsafe` once, at the declaration's only call site,
    // and a checked signature for everyone else.
    assert_eq!(
        int(
            r#"
            (defffi (c-abs "abs") (i32) i32)
            (defun abs-i32 ((n i32)) i32 (unsafe (c-abs n)))
            (+ (abs-i32 -3) (abs-i32 4))
            "#
        ),
        7
    );
}

#[test]
fn compiling_one_is_a_no_op_rather_than_an_error() {
    // `(compile f)` walks `f`'s call graph, and a declaration is already
    // compiled — the thunk is what `compile` would otherwise be asked to
    // produce. So the request is satisfied, not refused.
    assert_eq!(
        int(r#"(defffi (c-abs "abs") (i32) i32) (compile c-abs) (unsafe (c-abs -4))"#),
        4
    );
}

#[test]
fn disassembling_one_says_why_it_cannot() {
    // The failure worth avoiding is the confident wrong answer: a module built
    // from an empty body disassembles to a function that is not the one the
    // name reaches.
    let e = err(r#"(defffi (c-abs "abs") (i32) i32) (disassemble c-abs)"#);
    assert!(e.contains("defffi"), "unexpected error: {}", e);
}

// ------------------------------------------------------------ permission

#[test]
fn calling_one_outside_unsafe_is_a_type_error() {
    let e = err(r#"(defffi (c-abs "abs") (i32) i32) (c-abs -5)"#);
    assert!(e.contains("unsafe"), "unexpected error: {}", e);
    // The message is one paragraph: the source's line breaks must not leak
    // the next line's indentation into it.
    assert!(!e.contains("  "), "message carries a run of spaces: {:?}", e);
}

#[test]
fn taking_one_as_a_value_is_refused() {
    // Reifying a name builds an interpreted closure out of the definition's
    // body, and this definition has no body — so the value would be a
    // function that quietly answers `()`. Refusing beats that, and the error
    // says what to write instead.
    let e = err(
        r#"
        (defffi (c-abs "abs") (i32) i32)
        (defun run-it ((f (fn (i32) i32))) i32 (f -9))
        (unsafe (run-it c-abs))
        "#,
    );
    assert!(e.contains("cannot be used as a value") && e.contains("lambda"), "unexpected error: {}", e);
}

#[test]
fn a_lambda_around_the_call_is_a_value() {
    // The workaround the refusal names, and the reason it works: the lambda's
    // body is an ordinary call site.
    assert_eq!(
        int(
            r#"
            (defffi (c-abs "abs") (i32) i32)
            (defun run-it ((f (fn (i32) i32))) i32 (f -9))
            (run-it (unsafe (lambda ((n i32)) i32 (c-abs n))))
            "#
        ),
        9
    );
}

// --------------------------------------------------------------- refusals

#[test]
fn a_symbol_that_is_not_there_is_reported_by_name() {
    let e = err(r#"(defffi (c-nope "a_c_function_nothing_defines_xyzzy") (i32) i32)"#);
    assert!(
        e.contains("a_c_function_nothing_defines_xyzzy") && e.contains(":library"),
        "unexpected error: {}",
        e
    );
}

#[test]
fn a_library_that_is_not_there_lists_what_was_tried() {
    let e = err(r#"(defffi (c-nope "nope") (i32) i32 :library "typelisp-probe-absent")"#);
    assert!(
        e.contains("typelisp-probe-absent") && e.contains("tried"),
        "unexpected error: {}",
        e
    );
}

#[test]
fn a_type_c_cannot_be_given_is_refused() {
    // `sexpr` is a perfectly good typelisp type and no C type at all.
    let e = err(r#"(defffi (c-nope "abs") (Sexpr) i32)"#);
    assert!(e.contains("cannot spell"), "unexpected error: {}", e);
}

#[test]
fn a_unit_parameter_is_refused() {
    // `()` is a return type here, not something to pass.
    let e = err(r#"(defffi (c-nope "abs") (()) i32)"#);
    assert!(e.contains("()"), "unexpected error: {}", e);
}

#[test]
fn rest_cannot_be_declared() {
    let e = err(r#"(defffi (c-printf "printf") (i32 &rest i32) i32)"#);
    assert!(e.contains("variadic"), "unexpected error: {}", e);
}

#[test]
fn a_builtin_s_name_is_refused_in_its_module() {
    // `std::sexpr` is where `sexpr-car` lives, so this would replace it.
    let e = err(r#"(module std (module sexpr (defffi (sexpr-car "abs") (i32) i32)))"#);
    assert!(e.contains("built-in"), "unexpected error: {}", e);
}

#[test]
fn a_declaration_in_a_module_may_share_a_builtin_s_name() {
    // `m::sexpr-car` is not the builtin, and a compiled call to it reaches the
    // C function rather than the builtin's runtime shim — a call is lowered by
    // its path, not by its last segment.
    assert_eq!(
        int(
            r#"
            (module m (shadow sexpr-car) (pub defffi (sexpr-car "abs") (i32) i32))
            (defun f ((n i32)) i32 (unsafe (m::sexpr-car n)))
            (compile f)
            (f -7)
            "#
        ),
        7
    );
}

#[test]
fn declaring_a_name_twice_is_refused() {
    let e = err(r#"(defffi (c-abs "abs") (i32) i32) (defffi (c-abs "labs") (i32) i32)"#);
    assert!(e.contains("already defined"), "unexpected error: {}", e);
}

#[test]
fn a_generic_declaration_is_refused() {
    let e = err(r#"(defffi (c-id<t> "abs") (t) t)"#);
    assert!(!e.is_empty(), "a generic FFI declaration must not be accepted");
}

// ---------------------------------------------------------------- callbacks
//
// A `defffi` parameter declared `(fn (T...) R)` takes a function C calls
// back. libc's `qsort` is the caller: its comparator gets two pointers into
// the buffer, which `strncmp` compares a byte at a time, and `strstr(p, "")`
// reads the sorted buffer back as a string.

const QSORT: &str = r#"
(defffi (c-free "free") (ptr) ())
(defffi (c-strdup "strdup") (string) ptr)
(defffi (c-strncmp "strncmp") (ptr ptr c-ulong) i32)
(defffi (text-of "strstr") (ptr string) string)
(defffi (c-qsort "qsort") (ptr c-ulong c-ulong (fn (ptr ptr) i32)) ())
"#;

/// `body` inside a function that sorts the 4 bytes of `s` with `(c-qsort buf 4 1 CMP)`,
/// where `CMP` is written by `body` — and the sorted text.
fn sorted(defs: &str, cmp: &str) -> String {
    text(&format!(
        "{}{}
         (defun sort4 ((s string)) string
           (unsafe
             (let ((buf (c-strdup s)))
               {}
               (let ((r (text-of buf \"\"))) (c-free buf) r))))
         (sort4 \"cadb\")",
        QSORT, defs, cmp
    ))
}

#[test]
fn a_top_level_function_is_a_callback() {
    let src = "(defun desc ((a ptr) (b ptr)) i32 (unsafe (c-strncmp b a 1)))";
    assert_eq!(sorted(src, "(c-qsort buf 4 1 desc)"), "dcba");
}

#[test]
fn a_lambda_without_free_variables_is_a_callback() {
    assert_eq!(sorted("", "(c-qsort buf 4 1 (lambda ((a ptr) (b ptr)) i32 (c-strncmp a b 1)))"), "abcd");
}

/// The local function and the sibling it calls are lifted together.
#[test]
fn a_local_function_without_free_variables_is_a_callback() {
    let cmp = "(labels ((cmp ((a ptr) (b ptr)) i32 (flip (c-strncmp a b 1)))
                        (flip ((n i32)) i32 (- (the i32 0) n)))
                 (c-qsort buf 4 1 cmp))";
    assert_eq!(sorted("", cmp), "dcba");
}

/// The same three, with the function that passes them compiled.
#[test]
fn a_compiled_caller_passes_callbacks() {
    let src = format!(
        "{}
         (defun desc ((a ptr) (b ptr)) i32 (unsafe (c-strncmp b a 1)))
         (defun sort3 ((s string)) string
           (unsafe
             (let ((buf (c-strdup s)))
               (c-qsort buf 3 1 desc)
               (let ((r1 (text-of buf \"\")))
                 (c-qsort buf 3 1 (lambda ((a ptr) (b ptr)) i32 (c-strncmp a b 1)))
                 (let ((r2 (text-of buf \"\")))
                   (c-free buf)
                   (append r1 r2))))))
         (compile sort3)
         (sort3 \"bca\")",
        QSORT
    );
    assert_eq!(text(&src), "cbaabc");
}

/// Inside a generic body each instantiation passes C its own function: a
/// `lambda`, a `labels` function, a top-level function, and a generic
/// function at the type arguments C's type decides; the same compiled.
#[test]
fn a_generic_body_passes_callbacks() {
    let src = format!(
        "{}
         (defun desc ((a ptr) (b ptr)) i32 (unsafe (c-strncmp b a 1)))
         (defun same<T> ((a T) (b T)) i32 (the i32 0))
         (defun sorted<T> ((s string) (tag T) (how i32)) string
           (unsafe
             (let ((buf (c-strdup s)))
               (labels ((cmp ((a ptr) (b ptr)) i32 (flip (c-strncmp a b 1)))
                        (flip ((n i32)) i32 (- (the i32 0) n)))
                 (case how
                   (0 (c-qsort buf 4 1 (lambda ((a ptr) (b ptr)) i32 (c-strncmp a b 1))))
                   (1 (c-qsort buf 4 1 cmp))
                   (2 (c-qsort buf 4 1 desc))
                   (:else (c-qsort buf 4 1 same))))
               (let ((r (text-of buf \"\"))) (c-free buf) r))))
         (defun all () string
           (append (sorted \"cadb\" 1 0) (sorted \"cadb\" \"x\" 0) (sorted \"cadb\" true 1)
                   (sorted \"cadb\" 1 2) (sorted \"aaaa\" 1 3)))",
        QSORT
    );
    let want = "abcdabcddcbadcbaaaaa";
    assert_eq!(text(&format!("{} (all)", src)), want);
    assert_eq!(text(&format!("{} (compile all) (all)", src)), want);
}

/// A `macrolet` macro's body runs while the program is checked: it may pass
/// C a callback, and call a definition through `~/name/`.
#[test]
fn a_local_macro_passes_a_callback() {
    let src = format!(
        "{}
         (defun bang ((s string) (colon bool) (at bool)) string (append s \"!\"))
         (defun f () string
           (macrolet ((sorted (s)
                        (let ((txt (unsafe (let ((buf (c-strdup (sexpr-str s))))
                                             (c-qsort buf 4 1 (lambda ((a ptr) (b ptr)) i32 (c-strncmp a b 1)))
                                             (let ((r (text-of buf \"\"))) (c-free buf) r)))))
                          (Str (format false \"~/bang/\" txt)))))
             (sorted \"cadb\")))
         (f)",
        QSORT
    );
    assert_eq!(text(&src), "abcd!");
}

/// A C function whose first parameter is a callback: the first argument
/// is checked where it is written, as any callback is, so one that names a
/// local is refused.
#[test]
fn a_callback_may_be_the_first_argument() {
    // glibc does not export `atexit` from libc.so (it lives in
    // libc_nonshared.a), so the symbol is `__cxa_atexit`, which both glibc
    // and macOS export.
    let e = err(r#"(defffi (c-atexit "__cxa_atexit") ((fn (ptr) ()) ptr ptr) i32)
                   (defun f ((k i32) (p ptr)) i32
                     (unsafe (c-atexit (lambda ((a ptr)) () (let ((x k)) ())) p p)))"#);
    assert!(e.contains("refers to `k`"), "unexpected error: {}", e);
}

#[test]
fn a_lambda_that_captures_is_refused() {
    let e = err(&format!(
        "{}(defun f ((k i32)) () (unsafe (c-qsort (c-strdup \"ab\") 2 1 (lambda ((a ptr) (b ptr)) i32 k))))",
        QSORT
    ));
    assert!(e.contains("refers to `k`"), "unexpected error: {}", e);
}

/// A sibling's capture is the passed function's too: they share one
/// environment.
#[test]
fn a_local_function_whose_sibling_captures_is_refused() {
    let e = err(&format!(
        "{}(defun f ((k i32)) ()
             (unsafe (labels ((g ((a ptr) (b ptr)) i32 (h)) (h () i32 k))
                       (c-qsort (c-strdup \"ab\") 2 1 g))))",
        QSORT
    ));
    assert!(e.contains("`h` refers to `k`"), "unexpected error: {}", e);
}

#[test]
fn a_variable_holding_a_function_is_refused() {
    let e = err(&format!(
        "{}(defun f () ()
             (unsafe (let ((k (lambda ((a ptr) (b ptr)) i32 0))) (c-qsort (c-strdup \"ab\") 2 1 k))))",
        QSORT
    ));
    assert!(e.contains("`k` is a variable"), "unexpected error: {}", e);
}

#[test]
fn a_callback_cannot_return_a_string() {
    let e = err(r#"(defffi (c-q "qsort") (ptr c-ulong c-ulong (fn (ptr ptr) string)) ())"#);
    assert!(e.contains("cannot return `string`"), "unexpected error: {}", e);
}

/// A `panic` in the callback does not unwind through `qsort`: it is raised
/// once `qsort` returns, as the error of the call around it.
#[test]
fn a_panic_in_a_callback_is_raised_after_the_c_call_returns() {
    let e = err(&format!(
        "{}(unsafe (c-qsort (c-strdup \"dcba\") 4 1 (lambda ((a ptr) (b ptr)) i32 (panic \"boom\"))))",
        QSORT
    ));
    assert!(e.contains("boom"), "unexpected error: {}", e);
}

/// Once a callback has failed, C's further calls to it return at once
/// without running it: the comparator ran exactly once.
#[test]
fn a_failed_callback_is_not_run_again_before_the_c_call_returns() {
    let src = format!(
        "{}(defvar (calls int) 0)
         (catch 'out
           (progn
             (unsafe (c-qsort (c-strdup \"dcba\") 4 1
                              (lambda ((a ptr) (b ptr)) i32 (progn (setf calls (+ calls 1)) (throw 'out ())))))
             ()))
         calls",
        QSORT
    );
    assert_eq!(int(&src), 1);
}

/// A `throw` out of the callback reaches the `catch` around the C call.
#[test]
fn a_throw_out_of_a_callback_reaches_the_catch_around_the_c_call() {
    let src = format!(
        "{}(defun f () int
             (catch 'out
               (progn (unsafe (c-qsort (c-strdup \"dcba\") 4 1 (lambda ((a ptr) (b ptr)) i32 (throw 'out 7)))) 0)))
         (f)",
        QSORT
    );
    assert_eq!(int(&src), 7);
}

/// Redefining a function passed to C before gives it an entry of its own:
/// the next call runs the new body, not the one the first entry was made for.
#[test]
fn a_redefined_callback_runs_its_new_body() {
    let src = format!(
        "{}(defun cmp ((a ptr) (b ptr)) i32 (unsafe (c-strncmp a b 1)))
         (defun sort4 ((s string)) string
           (unsafe (let ((buf (c-strdup s))) (c-qsort buf 4 1 cmp) (let ((r (text-of buf \"\"))) (c-free buf) r))))
         (defvar (ascending string) (sort4 \"cadb\"))
         (defun cmp ((a ptr) (b ptr)) i32 (unsafe (c-strncmp b a 1)))
         (append ascending (sort4 \"cadb\"))",
        QSORT
    );
    assert_eq!(text(&src), "abcddcba");
}

/// C calling a callback at exit — a function given to `atexit` — stops the
/// process with the reason, after the program's heap is gone. The heap's
/// registration ends with it, so the check reads nothing that was freed.
#[test]
fn a_callback_called_at_exit_stops_with_the_reason() {
    let dir = std::env::temp_dir().join(format!("typelisp-ffi-atexit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create the scratch directory");
    let file = dir.join("main.typl");
    // glibc does not export `atexit` from libc.so (see
    // `a_callback_may_be_the_first_argument`), so the symbol is `__cxa_atexit`.
    std::fs::write(
        &file,
        r#"(defffi (c-strdup "strdup") (string) ptr)
(defffi (c-atexit "__cxa_atexit") ((fn (ptr) ()) ptr ptr) i32)
(defun on-exit ((a ptr)) () (println "callback ran"))
(unsafe (let ((p (c-strdup "x"))) (c-atexit on-exit p p)))
(println "main done")
"#,
    )
    .expect("write the program");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_typl"))
        .arg(&file)
        .output()
        .expect("failed to start the typl binary");
    let _ = std::fs::remove_dir_all(&dir);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stdout.contains("main done"), "the program did not run: {}", stdout);
    assert!(!stdout.contains("callback ran"), "the callback ran after the program ended: {}", stdout);
    assert!(stderr.contains("from a function C runs at exit"), "unexpected stderr: {}", stderr);
    assert!(!out.status.success(), "the process did not stop");
}
