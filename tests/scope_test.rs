//! Tests for the built-in `Scope<V>` (a stack of `String`-keyed frames —
//! the (typelisp-hosted) compiler body's replacement for a bare `HashTable`
//! as `env`/`fn-env`, see `src/compiler.rs`'s module doc comment for the
//! "list of scopes" model this implements).
//!
//! Two representations back the one method surface (unification Stage 8),
//! dispatched statically on the element type `V` (`Interp::scope_is_heap`):
//! the `Scope<int>` tests below run the Rust-native `RtValue::Scope` path
//! (the same one `compiler.rs`'s `Scope<llvm-value>`/`Scope<llvm-function>`
//! use), the `Scope<Option<Sexpr>>`/`Scope<Vector<int>>` tests the GC-heap
//! `StructPayload::Frames` path. Both families assert the same observable
//! semantics — that equivalence is the point.

extern crate typelisp;
mod common;
use common::run_with_prelude_under_gc_stress;
use typelisp::{Checker, EvalError, Heap, Interp, Reader, Value};

fn run(src: &str) -> Result<Value, EvalError> {
    let mut h = Heap::with_capacity(1 << 16);
    let mut chk = Checker::new();
    chk.publish_names(&h);
    let r = Reader::new();
    let vs = r.read_all(&mut h, src).expect("read failed");
    let interp = Interp::new();
    let mut last = Value::Empty;
    for v in vs {
        let tl = chk.check_form(&mut h, &interp, v).expect("check failed");
        if let Some(val) = interp.exec(&mut h, tl).map_err(EvalError::into_kind)? {
            last = val;
        }
    }
    Ok(last)
}

fn eval_ok(src: &str) -> Value {
    run(src).expect("eval failed")
}

#[test]
fn new_scope_supports_set_then_get() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"x\" 42)
                   (match (get s \"x\") ((Some v) v) ((None) 0))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(42));
}

#[test]
fn get_missing_key_returns_none() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (match (get s \"missing\") ((Some v) v) ((None) -1))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(-1));
}

#[test]
fn push_frame_shadows_the_same_name_in_the_new_top_frame() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"x\" 1)
                   (push-frame s)
                   (set s \"x\" 2)
                   (match (get s \"x\") ((Some v) v) ((None) 0))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(2));
}

#[test]
fn pop_frame_reveals_the_shadowed_outer_binding_again() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"x\" 1)
                   (push-frame s)
                   (set s \"x\" 2)
                   (pop-frame s)
                   (match (get s \"x\") ((Some v) v) ((None) 0))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(1));
}

#[test]
fn pop_frame_removes_a_name_only_visible_in_the_popped_frame() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (push-frame s)
                   (set s \"y\" 9)
                   (pop-frame s)
                   (match (get s \"y\") ((Some v) v) ((None) -1))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(-1));
}

#[test]
fn set_always_writes_into_the_most_recently_pushed_frame() {
    // Two names set in two different frames must both stay visible — `set`
    // never overwrites an outer frame's own slot for a *different* name.
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"a\" 1)
                   (push-frame s)
                   (set s \"b\" 2)
                   (+ (match (get s \"a\") ((Some v) v) ((None) 0))
                      (match (get s \"b\") ((Some v) v) ((None) 0)))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(3));
}

#[test]
fn clone_frames_shares_existing_frames_without_copying_their_entries() {
    // A name set *before* `clone-frames` is visible through the clone too —
    // proving the clone shares the original's frames (by reference) rather
    // than starting empty.
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"x\" 7)
                   (let ((s2 (clone-frames s)))
                     (match (get s2 \"x\") ((Some v) v) ((None) -1)))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(7));
}

#[test]
fn clone_frames_mutation_through_the_shared_frame_is_visible_in_both() {
    // Since `clone-frames` shares (not copies) the underlying frame, a
    // mutation made through the clone — to a name that already lived in a
    // *shared* frame — is visible back through the original too.
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"x\" 1)
                   (let ((s2 (clone-frames s)))
                     (set s2 \"x\" 2)
                     (match (get s \"x\") ((Some v) v) ((None) -1)))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(2));
}

#[test]
fn pushing_a_frame_on_the_clone_does_not_affect_the_original() {
    // A new frame pushed onto the clone (and a name set into it) must not
    // become visible through the original `Scope` — `clone-frames` makes an
    // independent *list* of frames, even though the frames it starts with
    // are shared.
    let src = "(use std::collections::Scope) (defun make-s () Scope<int> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (let ((s2 (clone-frames s)))
                     (push-frame s2)
                     (set s2 \"only-in-clone\" 5))
                   (match (get s \"only-in-clone\") ((Some v) v) ((None) -1))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(-1));
}

// ---- heap-repr `V` (`Scope<Option<Sexpr>>` etc. — `StructPayload::Frames`) ---------
//
// The same method surface as above, backed by the GC-heap representation
// (unification Stage 8). Each test mirrors a native-path sibling; the
// returned `i64` is extracted from the stored `Sexpr` with `sexpr-int` (`match`
// on a `Sexpr` is fenced off — Symbol/Sexpr redesign Phase 5), so a corrupted
// round-trip fails loudly rather than comparing equal by accident.

#[test]
fn heap_scope_set_then_get_roundtrips() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"x\" (quote 42))
                   (match (get s \"x\")
                     ((Some v) (sexpr-int v))
                     ((None) -1))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(42));
}

#[test]
fn heap_scope_get_missing_key_returns_none() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (match (get s \"missing\") ((Some v) 0) ((None) -1))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(-1));
}

#[test]
fn heap_scope_push_frame_shadows_and_pop_frame_unshadows() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun as-int ((o Option<Option<Sexpr>>)) int
                 (match o
                   ((Some v) (sexpr-int v))
                   ((None) -1)))
               (defun f () bool
                 (let ((s (make-s)))
                   (set s \"x\" (quote 1))
                   (push-frame s)
                   (set s \"x\" (quote 2))
                   (let ((shadowed (as-int (get s \"x\"))))
                     (pop-frame s)
                     (let ((unshadowed (as-int (get s \"x\"))))
                       (if (eq shadowed 2) (eq unshadowed 1) false)))))
               (f)";
    assert_eq!(eval_ok(src), Value::Bool(true));
}

#[test]
fn heap_scope_pop_frame_removes_a_name_only_visible_in_the_popped_frame() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (push-frame s)
                   (set s \"y\" (quote 9))
                   (pop-frame s)
                   (match (get s \"y\") ((Some v) 0) ((None) -1))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(-1));
}

#[test]
fn heap_scope_clone_frames_shares_existing_frames() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"x\" (quote 7))
                   (let ((s2 (clone-frames s)))
                     (match (get s2 \"x\")
                       ((Some v) (sexpr-int v))
                       ((None) -1)))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(7));
}

#[test]
fn heap_scope_clone_frames_mutation_through_the_shared_frame_is_visible_in_both() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (set s \"x\" (quote 1))
                   (let ((s2 (clone-frames s)))
                     (set s2 \"x\" (quote 2))
                     (match (get s \"x\")
                       ((Some v) (sexpr-int v))
                       ((None) -1)))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(2));
}

#[test]
fn heap_scope_pushing_a_frame_on_the_clone_does_not_affect_the_original() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (let ((s2 (clone-frames s)))
                     (push-frame s2)
                     (set s2 \"only-in-clone\" (quote 5)))
                   (match (get s \"only-in-clone\") ((Some v) 0) ((None) -1))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(-1));
}

/// `Heap::scope_set` panics on an empty frame stack (the mem layer's
/// internal-invariant-trap convention), but every frame is poppable from
/// typelisp — the interpreter must pre-check and report a catchable
/// `EvalError` instead, matching the native path's own behavior.
#[test]
fn heap_scope_set_with_every_frame_popped_is_a_catchable_error_not_a_panic() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun f () ()
                 (let ((s (make-s)))
                   (pop-frame s)
                   (set s \"x\" (quote 1))))
               (f)";
    match run(src) {
        Err(EvalError::Internal(msg)) => assert!(msg.contains("no frame to write into"), "unexpected message: {}", msg),
        other => panic!("expected an Internal eval error, got {:?}", other),
    }
}

/// A boxed-struct element (`Vector<int>`, heap-repr via `struct_types`)
/// keeps its reference semantics through the scope: what `get` hands back
/// is the *same* vector box that `set` stored, so a `push` through the
/// retrieved handle is visible through the original one.
#[test]
fn heap_scope_stores_a_boxed_struct_element_by_reference() {
    let src = "(use std::collections::Scope) (defun make-v () Vector<int> (Vector::new))
               (defun make-s () Scope<Vector<int>> (Scope::new))
               (defun f () int
                 (let ((s (make-s)))
                   (let ((v (make-v)))
                     (push v 10)
                     (set s \"v\" v)
                     (match (get s \"v\")
                       ((Some w) (push w 20))
                       ((None) ()))
                     (len v))))
               (f)";
    assert_eq!(eval_ok(src), Value::Int(2));
}

/// The heap-scope GC contract end to end: values stored in a
/// `Scope<Option<Sexpr>>`'s frames survive collections triggered by later
/// allocations — kept alive through the binding's `Slot::Heap` cell, the
/// scope box, `StructPayload::Frames` and the frame's values, all traced by
/// the mark phase alone. Mirrors `hashtable_test.rs`'s
/// `sexpr_values_survive_gc_pressure`: the kept list is built at run time,
/// since a quoted one stays alive through the function body that holds it,
/// and a few churning writes are enough under GC stress.
#[test]
fn heap_scope_sexpr_values_survive_gc_pressure() {
    let src = "(use std::collections::Scope) (defun make-s () Scope<Option<Sexpr>> (Scope::new))
               (defun f () Option<Sexpr>
                 (let ((s (make-s)))
                   (set s \"keep\" (cons (quote a) (quote (b c d e))))
                   (dotimes (i 5)
                     (set s \"churn\" (quote (x y z))))
                   (match (get s \"keep\") ((Some v) v) ((None) (quote boom)))))
               (f)";
    let (v, mut s) = run_with_prelude_under_gc_stress(src).expect("eval failed");
    assert_eq!(s.printed(v), "(a b c d e)");
}
