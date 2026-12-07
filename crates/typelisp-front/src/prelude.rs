//! The typelisp prelude: library functions written in typelisp itself
//! rather than Rust, following [language-design.md](../docs/dev/language-design.md)
//! §4's split — anything expressible purely as a combination of existing
//! primitives belongs here, not in the checker/interpreter.
//!
//! There is no automatic "every program gets this for free" loading yet:
//! callers (the REPL, or a test harness) must explicitly load it once,
//! against the same [`Heap`]/[`Checker`]/[`Interp`] the rest of the program
//! will use, before processing any user source. The prelude source is fixed
//! and known-good, so a failure here is a bug in this file, not a user
//! error — [`load_interpreted`] panics rather than threading a `Result`
//! callers would have no real recovery from.
//!
//! What lives here is source text and the interpreted load of it. The
//! committed *precompiled* bodies, and installing them over the definitions
//! this load registers, belong to the backend
//! (`crate::compile::prelude_bootstrap`, whose `load` is what
//! `typelisp::load_prelude` names) — the prelude is a front-end asset, its
//! machine code is not.

use crate::{Checker, Heap, Interp, Reader, Value};

/// The committed prelude dump: the checked state these definitions produce,
/// paired with the bitcode holding their native bodies. Written by
/// `scripts/regen-prelude-bitcode.sh`, applied by
/// `typelisp::compile::prelude_bootstrap::load`.
///
/// It lives in *this* crate, not the backend's, because an AOT executable
/// links only `typelisp-front`: the checked-state half is what its `eval` needs
/// to have the prelude in scope, and it cannot reach a file the backend owns.
/// The bitcode half is opaque here — nothing in this crate parses it.
pub const DUMP: &[u8] = include_bytes!("prelude.typld");

/// What to run when [`DUMP`] no longer matches [`SOURCE`]. Lives here, next to
/// both, so the backend's loader and the front end's `eval`-environment builder
/// name the same script.
pub const REGEN_SCRIPT: &str = "scripts/regen-prelude-bitcode.sh";

/// Every source [`DUMP`] was built from, in load order.
///
/// Two, not one: the dump carries the core macro layer's definitions
/// ([`crate::core_macros::SOURCE`]) as well as this module's, because that
/// layer loads as part of the prelude load and a from-dump start would
/// otherwise come up with no `cond`/`case`. Staleness is judged against both
/// ([`crate::dump::verify_sources_digest`]) — hashing only `SOURCE` would let
/// an edit to the core layer ship against a dump that no longer matches it.
pub fn dumped_sources() -> [&'static str; 2] {
    [crate::core_macros::SOURCE, SOURCE.as_str()]
}

/// The prelude: [`SOURCE_TEMPLATE`] with its `#%tuples` line replaced by
/// [`tuple_source`]'s definitions.
pub static SOURCE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    const MARK: &str = "#%tuples\n";
    assert_eq!(SOURCE_TEMPLATE.matches(MARK).count(), 1, "the prelude has one `#%tuples` line");
    SOURCE_TEMPLATE.replacen(MARK, &tuple_source(), 1)
});

/// The tuple types `#{T0 T1 ...}`, one `defstruct` per arity from 1 to
/// [`TUPLE_MAX_ARITY`](crate::TUPLE_MAX_ARITY), each with `Equal`, `Ord`
/// (lexicographic), `Hash` and `print-object` — and the `tuple` macro that
/// builds one from evaluated arguments. Generated because the twelve copies
/// differ only in their arity.
fn tuple_source() -> String {
    use crate::types::{tuple_field, tuple_path};
    use crate::TUPLE_MAX_ARITY;
    use std::fmt::Write;
    let mut out = String::new();
    for n in 1..=TUPLE_MAX_ARITY {
        let path = tuple_path(n).to_string();
        let params: Vec<String> = (0..n).map(|i| format!("T{}", i)).collect();
        let generic = format!("{}<{}>", path, params.join(","));
        let fields: Vec<String> = (0..n).map(tuple_field).collect();
        let bound = |tr: &str| params.iter().map(|p| format!("({} {})", tr, p)).collect::<Vec<_>>().join(" ");
        let name = format!("tuple{}<{}>", n, params.join(","));
        let slots: Vec<String> = params.iter().zip(&fields).map(|(p, f)| format!("(pub {} {})", f, p)).collect();
        writeln!(out, "(module %internal (pub defstruct {} {}))", name, slots.join(" ")).unwrap();
        // `new`: the elements in order, what the `tuple` macro calls.
        let new_params: Vec<String> = params.iter().enumerate().map(|(i, p)| format!("(x{} {})", i, p)).collect();
        let new_slots: Vec<String> = fields.iter().enumerate().map(|(i, f)| format!(":{} x{}", f, i)).collect();
        writeln!(
            out,
            "(impl<{}> {} (pub defmethod new ({}) Self (make-instance '{} {})))",
            params.join(","),
            generic,
            new_params.join(" "),
            path,
            new_slots.join(" ")
        )
        .unwrap();
        // `equal`: every element, left to right.
        let eqs: Vec<String> = fields.iter().map(|f| format!("(equal self::{f} other::{f})")).collect();
        let eq_body = if n == 1 { eqs[0].clone() } else { format!("(and {})", eqs.join(" ")) };
        writeln!(
            out,
            "(impl<{}> Equal {} (:where {}) (defmethod equal (self (other Self)) bool {}))",
            params.join(","),
            generic,
            bound("Equal"),
            eq_body
        )
        .unwrap();
        // `<`: the first element that differs decides.
        let mut less = format!("(< self::{f} other::{f})", f = fields[n - 1]);
        for f in fields[..n - 1].iter().rev() {
            less = format!("(if (< self::{f} other::{f}) true (if (< other::{f} self::{f}) false {less}))");
        }
        writeln!(out, "(impl<{}> Ord {} (:where {}) (defmethod < (self (other Self)) bool {}))", params.join(","), generic, bound("Ord"), less)
            .unwrap();
        // `sxhash`: the elements' hashes folded as `h * 31 + x`, kept in range
        // at every step.
        let mut hash = format!("(sxhash self::{})", fields[0]);
        for f in &fields[1..] {
            hash = format!("(logand (+ (* 31 {hash}) (sxhash self::{f})) *sxhash-mask*)");
        }
        writeln!(out, "(impl<{}> Hash {} (:where {}) (defmethod sxhash (self) int {}))", params.join(","), generic, bound("Hash"), hash).unwrap();
        // `#{a b}`, each element printed with the same `escape`.
        let directives = vec!["~a"; n].join(" ");
        let shown: Vec<String> = fields.iter().map(|f| format!("(print-object self::{f} escape)")).collect();
        writeln!(
            out,
            "(impl<{}> print-object {} (:where {}) (defmethod print-object (self (escape bool)) string (format false \"#{{{}}}\" {})))",
            params.join(","),
            generic,
            bound("print-object"),
            directives,
            shown.join(" ")
        )
        .unwrap();
    }
    // `(tuple a b ...)`: the constructor of the arity the call has. In
    // `std::primitive`, beside the `Sexpr` constructor spelled `tuple`: a name
    // `std::prelude` offers is one path, so the two have to be one module's.
    let mut arms = String::new();
    for n in 1..=TUPLE_MAX_ARITY {
        write!(arms, " ({} `({}::new ,@xs))", n, tuple_path(n)).unwrap();
    }
    writeln!(
        out,
        "(module primitive (pub defmacro tuple (&rest xs) \"Builds the tuple `#{{a b ...}}` of the evaluated arguments.\" \
         (labels ((count ((l Option<Sexpr>)) int (if (sexpr-consp l) (+ 1 (count (sexpr-cdr l))) 0))) \
         (case (count xs){} (:else (panic (format false \"tuple: takes 1 to {} elements, got ~a\" (count xs))))))))",
        arms, TUPLE_MAX_ARITY
    )
    .unwrap();
    out
}

/// `consp`/`null`/`atom` only need `match` on `Sexpr`'s `Cons`/`Nil`
/// constructors (already checker-level features); `equal` is the
/// recursive-structural counterpart to `eq` (registry::sexpr_assoc) —
/// `Cons` cells compare by walking both sides, and `Str` compares by
/// content (via the primitive `string` type's own `eq`, since two
/// separately-built `Sexpr::Str`s are never `eq`-identical even with the
/// same text); every other variant (`Nil`/`Int`/`Float`/`Char`/`Bool`/`Sym`)
/// is already correctly handled by `eq` itself.
///
/// The rest is a `Sexpr`-list library (roadmap step 7b — cl-equivalence
/// catalog §2.2 e). Every
/// function operates on plain `Sexpr` — no generics are needed here (unlike
/// `HashTable<K,V>`) since a typelisp "list" already *is*
/// `Sexpr`, a single concrete type — every Lisp's lists are built from cons
/// cells, never a separate homogeneous array type. Item-based predicates (`member`/
/// `remove`/`count`/`position`) compare with `eq` (matching CL's default
/// `eql` test); their `-if` counterparts take a `(fn (Sexpr) bool)` instead.
/// A helper a later definition depends on is placed earlier in this string,
/// and that is a necessity, not a convention: a top-level `defun` may only
/// call a name already seen. This file needs no `defsignature` anywhere — it
/// has no mutual recursion at top level, which is worth keeping true.
///
/// `nconc`/`nreverse` are destructive (mutate existing cons cells via
/// `set-car`/`set-cdr` instead of allocating new ones — see those functions'
/// own comment below).
///
/// `Option<T>`/`Result<T,E>` accessors (`unwrap`/`unwrap-or`/`is-some`/
/// `is-none`/`is-ok`/`is-err`) are methods, not `defun`s — see the
/// comment above their definitions below for why. `identity`/`const`/
/// `compose`/`flip` are generic `defun`s — see the comment above their
/// definitions for why those, unlike the accessors, fit `defun` rather than
/// a method. `gcd`/`lcm`/`signum`/`abs` (catalog §2.2f), `sort` (§2.2c,
/// the `Sexpr`-list free function), and `assoc` (§4.2's list section) round
/// out step 7c — `min`/`max`/`range` are not in the catalog, so they're left
/// undone rather than guessed at.
///
/// `until`/`while-let` (roadmap step 8b, catalog §1.1) use `,@`
/// (unquote-splicing, step 8a, by now already exercised by the loop/branch
/// primitive reduction set further up) — see their own comments below.
/// `case` (step 8c) additionally builds its expansion dynamically (mapping
/// over `&rest clauses`) rather than from one fixed template — see its own
/// comment for the key-quoting design decision this forces. `do` (step 8d)
/// completes the roadmap's step-8 macro set, parallel-stepping multiple
/// bindings via `gensym`-fresh temporaries (see its own comment).
pub const SOURCE_TEMPLATE: &str = r##"
;; `not`: moved here from a Rust builtin (it has no dependency on the GC
;; heap or anything else Rust-only — a plain `if`/`bool` round trip) so it
;; compiles through the ordinary `core_bridge`/`compiler.rs` pipeline like any
;; other `defun`, instead of needing a "compiled code calling a Rust
;; builtin" mechanism — see `compiler.rs`'s module doc comment's `loop`/
;; `break`/`return`/`setf` stage note (`while`'s own expansion calls `not`
;; unconditionally, so this is what makes `while`/`dotimes` compilable at
;; all). `and`/`or` (below) still need special-form treatment for short-
;; circuiting; `not` never did.
(defun not ((b bool)) bool (if b false true))
;; `consp`/`null`/`atom` and the rest of the user-facing `Sexpr` list surface
;; (`length`/`append`/`nth`/`member`/`sort`/`assoc`/`dolist`/... ) were removed
;; in the Symbol/Sexpr redesign (Phase 5, `docs/dev/symbol-sexpr-redesign.md`):
;; `Sexpr` is now an internal type (read/eval/print/`defmacro`/self-hosting
;; `compiler.rs`), navigated with the `sexpr-*` accessor layer, not a
;; user-facing list datum. A homogeneous-collection API is to be redesigned on
;; top of `Vector<T>` and the generic `cons<T,U>` pair. `,@` (unquote-splicing)
;; keeps an internal `sexpr-append` (below); `equal`/`equalp` are now Rust
;; builtins (`registry.rs`). The island navigates `Sexpr` with the `sexpr-*`
;; layer and uses `string` methods (`append`/`equal`/`length`) for name work.

;; `symbol->string`/`intern` are Rust builtins (`Interp::eval_builtin`)
;; rather than prelude `defun`s: they bridge the interned `symbol` handle
;; to/from its textual name directly against the intern table.

;; `unreachable`/`todo` (cl-equivalence-catalog.md §1.2): placeholders for
;; "this branch can't be reached" / "not implemented yet", each a
;; zero-argument macro expanding to a fixed `panic` call — no new special
;; form needed in Rust, unlike `the` (a real checker extension, since
;; annotating a type can't be done by macro expansion alone).
(defmacro unreachable () `(panic "unreachable"))
(defmacro todo () `(panic "todo"))

;; The printer control variables (CLHS 22.1.1). Each is documented with the
;; printing section further down; they are defined here, ahead of everything
;; else, because printing reads all of them and `gensym` below already prints
;; (it formats the names it makes).
(module fmt
(pub defvar (*print-pretty* bool) false)
(pub defvar (*print-right-margin* int) 80)
(pub defvar (*print-miser-width* int) 0)
(pub defvar (*print-circle* bool) false)
(pub defvar (*print-level* int) 0)
(pub defvar (*print-length* int) 0)
(pub defvar (*print-base* int) 10)
(pub defvar (*print-radix* bool) false)
(pub defvar (*print-readably* bool) false)
(pub defvar (*print-lines* int) 0)
(pub defvar (*print-array* bool) true))

;; Loop/branch primitive reduction (LLVMコンパイラ作業に先立つ整理): `loop`/
;; `break`/`return` (looping) and `if`/`match` (branching) are the only forms
;; the checker/interpreter/compiler need to understand natively going
;; forward — `while`/`dotimes`/`dolist`/`when`/`unless`/`and`/`or`/`cond`/
;; `if-let` used to be hand-rolled `Expr`-producing Rust functions in
;; `typeck::expr` (`check_while`/`check_dotimes`/`check_dolist`/
;; `check_when`/`check_and_or`/`check_cond`/`check_if_let`), each duplicating
;; logic the *macro* system can express directly, the same way `until`/
;; `while-let`/`case`/`do` already do further down. Moving them to `defmacro`
;; means the checker only ever sees `if`/`match`/`loop`/`break`/`return` as
;; the irreducible control-flow primitives — fewer `Expr` variants for both
;; the tree-walking interpreter and (especially) the LLVM compiler
;; (`src/compile/`) to special-case. Most of the set (`while`/`dotimes`/
;; `dolist`/`when`/`unless`/`cond`/`if-let`) lives further down, right after
;; `append` — `,@` (unquote-splicing) always desugars through a call to
;; `append` (`typeck::quote`), even when nothing follows the
;; splice in the same list, so any macro using `,@` needs `append` already
;; registered. `and`/`or` are the exception, kept here: `equal` (just below)
;; already calls `and`, so they must be registered before it — and unlike
;; the others, their recursive-descent shape never needs to splice a `&rest`
;; list into a *partially-built* template, only to `cons` one fixed element
;; onto the front of it, which needs no `append` at all.

;; `and`/`or`: a self-recursive macro — each expansion peels off one
;; argument and re-emits a (shorter) `(and ...)`/`(or ...)` call, which the
;; checker re-expands the same way it already re-expands `case`'s `cond`
;; output (`typeck::expr`'s macro arm recursively re-`check`s its own
;; expansion) — this is the first macro in the prelude whose expansion
;; mentions *itself* by name rather than a different macro, but the
;; mechanism is identical; termination follows from `cdr`/`null` shrinking
;; `args` by one each step.
;; Macro bodies navigate their `Sexpr` argument (`args`) through the
;; `sexpr-*` layer (`sexpr-null`/`sexpr-car`/`sexpr-cdr`/`sexpr-cons`), not
;; the user-facing `car`/`cdr`/`cons` (Phase 4 repurposes those to a generic
;; `cons<T,U>` pair) — Symbol/Sexpr redesign Phase 2. The quasiquote/`list`
;; templates still emit ordinary `car`/`cdr`/`if` symbols into the *expansion*
;; (user code), untouched.

;; `equal`/`equalp` (CL structural equality) are now Rust builtins
;; (`registry.rs`, `Interp::eval_builtin`'s `sexpr_equal`/`sexpr_equalp`), not
;; prelude `defun`s: the Symbol/Sexpr redesign fenced `match` off `Sexpr`
;; (Phase 5), and they are the one piece of the old user-facing `Sexpr` surface
;; kept (equality, not list manipulation — `case` expands to `(equal ..)`, and
;; they are the ubiquitous structural-comparison primitive). `length`/`append`
;; and the rest of the list operations were removed (see the note by the old
;; `consp` location above); `,@` keeps an internal `sexpr-append` (below), and
;; `compiler.rs` uses the `sexpr-*` layer plus `string` methods.

;; `sexpr-append`: the island's `Sexpr` list concatenation, for `,@`
;; (unquote-splicing — `typeck::quote` desugars each splice to a
;; `(sexpr-append spliced rest)` call) and `compiler.rs`. Navigates with the
;; `sexpr-*` layer (no `match`, no user-facing `car`/`cdr`). Placed here, before
;; the macros below, since every one of them uses `,@` in its expansion, and
;; that desugaring needs `sexpr-append` already registered.

;; The rest of the loop/branch primitive reduction set (see the comment by
;; `and`/`or` above) — placed here, right after `sexpr-append`, since every one
;; of these uses `,@` (unquote-splicing) somewhere in its expansion, and `,@`
;; always desugars through a call to `append` (`typeck::quote`).

;; `while`: the *first* layer of sugar over `loop`. `if` always takes
;; exactly 3 arguments (`typeck::control`, no CL-style implicit-`Unit`
;; 2-arg form), so the early-exit check needs an explicit `()` else branch —
;; `(break)` carries no value, so `(if (not test) (break) ())` is always
;; `Unit`-typed, matching `while`'s own `Unit` result —
;; `typeck::looping`'s `Never`-seeded `join_types` widens to `Unit`
;; automatically once this `break` is found, with no special-casing needed
;; (unlike the old `check_while`, which seeded the loop-stack frame with
;; `Unit` directly).
(module control
(pub defmacro while (test &rest body) `(loop (if (not ,test) (break) ()) ,@body)))


;; ---------------------------------------------------------------------------
;; `gensym` (cl-parity-plan.md Phase 4c).
;;
;; A prelude function, not a Rust builtin, so that CL's `*gensym-counter*` can
;; be a real variable a program can read and set — a builtin's counter lived on
;; the `Heap` and nothing could name it. The interpreted and compiled paths
;; still share one sequence, because they now share this one definition and its
;; one global.
;;
;; The name starts with a space, which no source can write, so a generated
;; binding cannot collide with a written one. That is the whole guarantee:
;; symbols here are always interned, so two `gensym`s are distinct because
;; their *names* differ, not because they are separate uninterned objects as in
;; CL. Uninterned symbols would buy nothing — every place a symbol acts as a
;; binder is keyed by name (`Env::vars`), so two same-named uninterned symbols
;; would collide exactly where it matters most.
(module symbol
(pub defvar (*gensym-counter* int) 0)

(pub defun gensym (&optional (prefix string "g")) symbol
  "A fresh symbol, named from `prefix` and `*gensym-counter*`. CL's `gensym`."
  (let ((n *gensym-counter*))
    (progn
      (setf *gensym-counter* (+ n 1))
      (intern (format false " ~a~a" prefix n))))))

;; `dotimes`: `gensym` replaces the old `check_dotimes`'s "leading-space,
;; unwritable-in-source" hidden binding trick with the macro system's own
;; (already-proven, see `case`'s `tmp`) hygiene mechanism.
(module control
(pub defmacro dotimes (spec &rest body)
  (let ((var (sexpr-car spec)) (count-expr (sexpr-car (sexpr-cdr spec))) (limit (gensym)))
    `(let ((,var 0) (,limit ,count-expr))
       (while (< ,var ,limit) ,@body (setf ,var (+ ,var 1))))))

;; `dolist`: walk a `Sexpr` cons list, binding `var` to each element (each a
;; `Sexpr`). Unlike `doiter` — which iterates a *homogeneous* `Vector<T>`/any
;; `Iter` and yields a single static `Item` type — `dolist`'s element is the
;; heterogeneous `Sexpr` itself, so the loop body dispatches on its shape with
;; an ordinary `match` (`(match var ((Cons a d) ...) ((Sym s) ...) ...)`);
;; `dolist` deliberately does *not* fuse that `match` in, keeping iteration and
;; per-element pattern dispatch orthogonal (the body is a plain `progn`, so it
;; can also just use `var` without matching). `spec` is `(var list-form)` or
;; `(var list-form result-form)`; like `dotimes`/`doiter`, `gensym` gives the
;; cursor a fresh name so `list-form` is evaluated exactly once and the binding
;; can't collide with a same-named variable at the use site. `var` is bound to
;; `(sexpr-car cursor)` inside the loop, so `typeck::expr` infers its type
;; (`Sexpr`) with no annotation, exactly as `doiter`/`dotimes` rely on — no
;; checker special form. The optional `result-form` becomes the whole
;; construct's value (default `()`/`Unit`); unlike CL it is evaluated *outside*
;; `var`'s scope (CL binds `var` to nil there), which is cleaner here since a
;; result form references an accumulator, never the exhausted `var`. An
;; improper/dotted list stops at the first non-`cons` cdr (the `sexpr-consp`
;; guard), never erroring. The absent-`result-form` default is a bare `()`,
;; which is the empty list here: the `if`'s other branch (`sexpr-car`) is
;; `Option<Sexpr>`, so `()` denotes that type's `None` rather than `Unit`.
;; The `the` is what supplies that expectation: an `if` checks its branches
;; in order, so the bare `()` would otherwise settle as `Unit` before the
;; other branch is ever looked at.
;; It used to have to be spelled `(Nil)` for exactly the reason that no
;; longer holds — `Sexpr` carried the empty list, `()` did not, and the two
;; branches would not agree.
(pub defmacro dolist (spec &rest body)
  (let ((var (sexpr-car spec))
        (list-expr (sexpr-car (sexpr-cdr spec)))
        (rest-spec (sexpr-cdr (sexpr-cdr spec)))
        (cursor (gensym)))
    (let ((result (if (sexpr-null rest-spec) (the Option<Sexpr> ()) (sexpr-car rest-spec))))
      `(let ((,cursor ,list-expr))
         (while (sexpr-consp ,cursor)
           (let ((,var (sexpr-car ,cursor))) ,@body)
           (setf ,cursor (sexpr-cdr ,cursor)))
         ,result)))))

;; `when`/`unless`: single-armed `if`. The taken side ends in a trailing
;; `()` (after `body`, not instead of it) so its value is always `Unit`,
;; discarding whatever `body`'s own last form would otherwise evaluate to —
;; matching the old `check_when`'s explicit `body.push(unit_node())`. The
;; *untaken* side is bare `()` too; both resolve to `Unit` (not the empty list)
;; via `typeck::expr`'s `Value::Empty` special case, the same two-faced
;; `()` the rest of the language already relies on (see
;; `docs/dev/language-design.md` §0) — without the taken side's trailing `()`,
;; `if`'s `then`/`els` types would only agree by coincidence (e.g. `(when c
;; 5)` would try to unify `i32` against `els`'s `Unit` and fail to check).

;; `cond`: nested `if`s, one clause peeled off per recursive expansion (same
;; self-recursion shape as `and`/`or` above). `else`-detection mirrors
;; `case`'s own `(eq (car c) (quote else))`.

;; `if-let`: exactly the two-armed `match` `typeck::matching` used to
;; build directly (a constructor-pattern arm plus a wildcard `else` arm) —
;; the same shape `while-let` (further down) uses for its own loop
;; condition. Uses no `,@`, so it could have lived next to `and`/`or`
;; instead — kept here purely to group the whole reduction set together.
(module control
(pub defmacro if-let (binding then els)
  (let ((pattern (sexpr-car binding)) (val (sexpr-car (sexpr-cdr binding))))
    `(match ,val (,pattern ,then) (_ ,els)))))

;; `nthcdr`/`nth`/`elt`/`last`/`butlast`/`take`/`subseq`/`copy-list`/`member`/
;; `any` and the destructive `nconc`/`nreverse` were removed with the rest of
;; the user-facing `Sexpr` list surface (Symbol/Sexpr redesign Phase 5). The
;; homogeneous-collection combinators (`map`/`filter`/`foldl`/... ) live further
;; down as generic `Iter` combinators over `Vector<T>`/`HashTable<K,V>`; a
;; `cons<T,U>`/`Sexpr` list API is to be redesigned later.

;; Option<T>/Result<T,E> accessors (roadmap step 7c). Written as methods,
;; not `defun`s: `unwrap`/`unwrap-or` need the same name on both `Option<T>`
;; and `Result<T,E>`, which only an instance method's per-receiver-type assoc
;; table allows (a free function has exactly one signature for its name —
;; see registry::int_assoc's step-6 comment for the same constraint on `+`).
;; `(unwrap opt)` resolves via `typeck::method`: it checks
;; `opt` first, then looks up `unwrap` in *its* type's assoc table, so the
;; same call syntax reaches `Option`'s or `Result`'s method independently.
;; The receiver's type parameter (`T`/`E` here) is resolved per call site
;; from the receiver's concrete type, exactly like `HashTable<K,V>`'s own
;; methods — no relation to `defun`'s separate generic-parameter syntax.
(impl<T> Option<T>
  (pub defmethod unwrap (self) T
    (match self ((Some x) x) ((None) (panic "unwrap: called on None"))))
  (pub defmethod unwrap-or (self (default T)) T
    (match self ((Some x) x) ((None) default)))
  (pub defmethod is-some (self) bool
    (match self ((Some _) true) ((None) false)))
  (pub defmethod is-none (self) bool
    (not (is-some self))))

(impl<T,E> Result<T,E>
  (pub defmethod unwrap (self) T
    (match self ((Ok x) x) ((Err _) (panic "unwrap: called on err"))))
  (pub defmethod unwrap-or (self (default T)) T
    (match self ((Ok x) x) ((Err _) default)))
  (pub defmethod is-ok (self) bool
    (match self ((Ok _) true) ((Err _) false)))
  (pub defmethod is-err (self) bool
    (not (is-ok self))))

;; Rust's combinators on `Option`/`Result`. Methods for the same reason as
;; `unwrap` above: `map`/`and-then`/`or-else`/`unwrap-or-else`/`expect` are
;; one name on both types. A method named `map` does not shadow the `Iter`
;; combinator `map`: a call reaches the method only when its first argument's
;; type has one. The receiver comes first, so they chain with `->`.
(impl<T> Option<T>
  (pub defmethod map<U> (self (f (fn (T) U))) Option<U>
    (match self ((Some x) (Option::Some (f x))) ((None) (Option::None))))
  (pub defmethod and-then<U> (self (f (fn (T) Option<U>))) Option<U>
    (match self ((Some x) (f x)) ((None) (Option::None))))
  (pub defmethod or-else (self (f (fn () Option<T>))) Option<T>
    (match self ((Some _) self) ((None) (f))))
  (pub defmethod ok-or<E> (self (e E)) Result<T,E>
    (match self ((Some x) (Result::Ok x)) ((None) (Result::Err e))))
  (pub defmethod unwrap-or-else (self (f (fn () T))) T
    (match self ((Some x) x) ((None) (f))))
  (pub defmethod expect (self (msg string)) T
    (match self ((Some x) x) ((None) (panic msg)))))

(impl<T,E> Result<T,E>
  (pub defmethod map<U> (self (f (fn (T) U))) Result<U,E>
    (match self ((Ok x) (Result::Ok (f x))) ((Err e) (Result::Err e))))
  (pub defmethod map-err<E2> (self (f (fn (E) E2))) Result<T,E2>
    (match self ((Ok x) (Result::Ok x)) ((Err e) (Result::Err (f e)))))
  (pub defmethod and-then<U> (self (f (fn (T) Result<U,E>))) Result<U,E>
    (match self ((Ok x) (f x)) ((Err e) (Result::Err e))))
  (pub defmethod or-else<E2> (self (f (fn (E) Result<T,E2>))) Result<T,E2>
    (match self ((Ok x) (Result::Ok x)) ((Err e) (f e))))
  (pub defmethod unwrap-or-else (self (f (fn (E) T))) T
    (match self ((Ok x) x) ((Err e) (f e))))
  (pub defmethod expect (self (msg string)) T
    (match self ((Ok x) x) ((Err _) (panic msg)))))

;; Clojure's `->`: each step gets the value so far as its first argument.
;; A bare symbol `g` is the step `(g)`.
(module control
(pub defmacro -> (x &rest forms)
  (if (sexpr-null forms)
      x
      (let ((step (sexpr-car forms)))
        `(-> ,(if (sexpr-consp step)
                  `(,(sexpr-car step) ,x ,@(sexpr-cdr step))
                  `(,step ,x))
             ,@(sexpr-cdr forms))))))

;; Higher-order helpers (roadmap step 7c) — the motivating use case for
;; `defun`'s generic type parameters (`typeck::call`'s `unify`/
;; `subst_apply` integration): each is plain `defun`, not a method, since
;; none of them is a method "on" a receiver type — they operate purely on
;; function values. `compose`/`flip` return a `lambda`, which closes over the
;; outer defun's parameters (`f`/`g`) the same way any nested lambda would.
(defun identity<T> ((x T)) T x)
(defun const<A,B> ((x A) (y B)) A x)

;; CL's `complement`: the predicate that answers the opposite. `const` above
;; is CL's `constantly` applied to its argument — CL's `constantly` itself
;; (the *function* that ignores its arguments) is not here, because the type
;; of the argument it ignores appears only in the return type, and this
;; checker resolves a type parameter from the *arguments* (there is no
;; explicit type application either). `(lambda ((x T)) A v)` says it inline in
;; the same space.
(pub defun complement<A> ((pred (fn (A) bool))) (fn (A) bool)
  "The predicate that answers what `pred` does not."
  (lambda ((x A)) bool (not (pred x))))
(defun compose<A,B,C> ((f (fn (B) C)) (g (fn (A) B))) (fn (A) C)
  (lambda ((x A)) C (f (g x))))
(defun flip<A,B,C> ((f (fn (A B) C))) (fn (B A) C)
  (lambda ((y B) (x A)) C (f x y)))

;; `print`/`println` as methods on each scalar type, so a bare `println` can be
;; passed where a `(fn (T) ())` is expected. A call written as
;; `(println ...)` is the format special form, which takes a control string;
;; these are reached only as function values. Each prints its receiver the
;; way `~a` does, through the same printer.
(impl bool
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl char
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl string
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl int
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl i8
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl i16
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl i32
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl u8
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl u16
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl u32
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl f32
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl f64
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl ratio
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))
(impl rational
  (pub defmethod print (self) () (print "~a" self))
  (pub defmethod println (self) () (println "~a" self)))

;; CL's numeric catalog beyond the primitive machine operations
;; (`+`/`-`/`*`/`/`/`mod`/comparisons/conversions, which are Rust builtins in
;; `registry.rs`): `abs`/`signum` (all numbers), `rem` (all reals), `gcd`/`lcm`
;; (integers only), and `expt` (all numbers). Written here as ordinary typelisp
;; *methods* — not Rust builtins — so they compile through the normal function
;; path (`(compile f)` where `f` uses them) instead of needing a native-lowered
;; `rt_*` shim per operation. A method dispatches on the receiver type, so
;; the same `abs`/`signum`/... name overloads across `i32`/`int`/`f64`/
;; `ratio`; each is built only from that type's primitives. `mod`/`rem` follow
;; CL: `mod` is floored (integer `mod` is a builtin; `f64`/`ratio` `mod` here
;; is `a - b*floor(a/b)`), `rem` truncated (`a - b*truncate(a/b)` — for the
;; fixed widths `a - b*(a/b)`, whose `/` truncates toward zero, and for `int`
;; the builtin `truncate`, since its `/` is CL's rational one).
;;
;; Two checker quirks shape how these are spelled: (1) a binary op dispatches on
;; its *first* argument's type, and a bare integer literal there defaults to
;; `int`, so negating any other integer type must be `(* self -1)`
;; (receiver-first), never `(- 0 self)`. (2) A bare literal in tail position
;; doesn't adopt an `i32`/`ratio` result type, so `signum` uses CL's own
;; `(if (zerop x) x (/ x (abs x)))` (which also gives `f64` the CL result: the
;; zero itself for `0.0`, not Rust's `1.0`) and `lcm`'s zero case uses
;; `(- self self)` — both carry the receiver's type without a bare literal.

;; --- i32 ---
(impl i32
  (pub defmethod abs (self) i32 (if (< self 0) (* self -1) self))
  (pub defmethod signum (self) i32 (if (= self 0) self (/ self (abs self))))
  (pub defmethod gcd (self (b i32)) i32 (if (= b 0) (abs self) (gcd b (mod self b))))
  (pub defmethod lcm (self (b i32)) i32
    (if (or (= self 0) (= b 0)) (- self self) (/ (abs (* self b)) (gcd self b)))))

;; --- f64 --- (`mod`/`rem` via the quotient identity)
(impl f64
  (pub defmethod abs (self) f64 (if (< self 0.0) (* self -1.0) self))
  (pub defmethod signum (self) f64 (if (= self 0.0) self (/ self (abs self))))
  (pub defmethod mod (self (b f64)) f64 (- self (* b (floor (/ self b)))))
  (pub defmethod rem (self (b f64)) f64 (- self (* b (truncate (/ self b))))))

;; --- int --- (negation is `(- 0 self)`: a bare integer literal is an
;; `int`, the receiver's own type, so the first operand dispatches correctly
;; with no conversion. `expt` is non-negative-exponent only — a negative one
;; would be a `ratio`, which an `int`-returning method can't hold)
(impl int
  (pub defmethod abs (self) int
    (if (< self 0) (- 0 self) self))
  (pub defmethod signum (self) int
    (if (= self 0) self (truncate self (abs self))))
  (pub defmethod rem (self (b int)) int (- self (* b (truncate self b))))
  (pub defmethod gcd (self (b int)) int
    (if (= b 0) (abs self) (gcd b (mod self b))))
  (pub defmethod lcm (self (b int)) int
    (if (or (= self 0) (= b 0)) 0
        (truncate (abs (* self b)) (gcd self b)))))
;; Exponentiation by squaring (log-depth recursion — a linear `e`-deep
;; recursion overflows the interpreter's tree-walking stack for large `e`).
(impl int
  (pub defmethod expt (self (e int)) int
    (if (< e 0)
        (panic "expt: negative exponent has no int result (it would be a ratio)")
        (if (= e 0) 1
            (if (= (mod e 2) 0)
                (let ((h (expt self (truncate e 2)))) (* h h))
                (* self (expt self (- e 1))))))))

;; --- ratio --- (`ratio->int` truncates toward zero, so `(int->ratio
;; (ratio->int q))` is `truncate(q)`; `rem` uses it directly, `mod` adjusts
;; the remainder by `b` when their signs differ, i.e. floored)
(impl ratio
  (pub defmethod abs (self) ratio
    (if (< self (int->ratio 0)) (- (int->ratio 0) self) self))
  (pub defmethod signum (self) ratio
    (if (= self (int->ratio 0)) self (/ self (abs self))))
  (pub defmethod rem (self (b ratio)) ratio
    (- self (* b (int->ratio (ratio->int (/ self b))))))
  (pub defmethod mod (self (b ratio)) ratio
    (let ((r (rem self b)))
      (if (or (and (< r (int->ratio 0)) (> b (int->ratio 0)))
              (and (> r (int->ratio 0)) (< b (int->ratio 0))))
          (+ r b)
          r))))
;; `expt` takes an `int` exponent, as `int`'s does: CL's `(expt 2/3 3)`.
;; An integer exponent is the case CL answers exactly; a negative one takes
;; the reciprocal. By squaring, for the same reason as `int`'s above.
(module %internal (pub defun ratio-expt-int ((base ratio) (n int)) ratio
  (if (< n 0)
      (%internal::ratio-expt-int (/ (int->ratio 1) base) (- 0 n))
      (if (= n 0) (int->ratio 1)
          (let ((h (%internal::ratio-expt-int base (truncate n 2))))
            (if (= (mod n 2) 0) (* h h) (* base (* h h))))))))
(impl ratio
  (pub defmethod expt (self (e int)) ratio (%internal::ratio-expt-int self e)))

;; CL's numeric predicates (`zerop`/`plusp`/`minusp`/`evenp`/`oddp`) and
;; increment/decrement shorthands (`1+`/`1-`), built from the primitives
;; above the same way `abs`/`signum`/`rem` are — per-type methods rather
;; than one generic definition, for the same reason (a method resolves by
;; the receiver's exact type, not by a trait bound). `evenp`/`oddp` are
;; integer-only (CL signals a type error on a non-integer; `i32`/
;; `int` here). See the `--- ratio ---` section above for why its `0`/`1`
;; literals are spelled `(int->ratio 0)`/`(int->ratio 1)` rather than bare
;; `0`/`1`: a literal argument doesn't pick up the receiver's type on its
;; own (an `int` receiver needs no such spelling, since a bare literal
;; already is one).
;; --- i32 ---
(impl i32
  (pub defmethod zerop (self) bool (= self 0))
  (pub defmethod plusp (self) bool (> self 0))
  (pub defmethod minusp (self) bool (< self 0))
  (pub defmethod evenp (self) bool (= (mod self 2) 0))
  (pub defmethod oddp (self) bool (/= (mod self 2) 0))
  (pub defmethod 1+ (self) i32 (+ self 1))
  (pub defmethod 1- (self) i32 (- self 1)))
;; --- f64 --- (no evenp/oddp: CL requires an integer argument)
(impl f64
  (pub defmethod zerop (self) bool (= self 0.0))
  (pub defmethod plusp (self) bool (> self 0.0))
  (pub defmethod minusp (self) bool (< self 0.0))
  (pub defmethod 1+ (self) f64 (+ self 1.0))
  (pub defmethod 1- (self) f64 (- self 1.0)))
;; --- int ---
(impl int
  (pub defmethod zerop (self) bool (= self 0))
  (pub defmethod plusp (self) bool (> self 0))
  (pub defmethod minusp (self) bool (< self 0))
  (pub defmethod evenp (self) bool (= (mod self 2) 0))
  (pub defmethod oddp (self) bool (/= (mod self 2) 0))
  (pub defmethod 1+ (self) int (+ self 1))
  (pub defmethod 1- (self) int (- self 1)))
;; --- ratio --- (no evenp/oddp: CL requires an integer argument)
(impl ratio
  (pub defmethod zerop (self) bool (= self (int->ratio 0)))
  (pub defmethod plusp (self) bool (> self (int->ratio 0)))
  (pub defmethod minusp (self) bool (< self (int->ratio 0)))
  (pub defmethod 1+ (self) ratio (+ self (int->ratio 1)))
  (pub defmethod 1- (self) ratio (- self (int->ratio 1))))
;; --- rational --- CL's `rational`: an `int` or a `ratio`. A method that is
;; more than a comparison is `ratio`'s on the value as a `ratio`
;; (`rational->ratio`), and the `rational` return type normalizes the answer
;; back (an integer-valued one becomes the `int`). A bare `0`/`1` needs no
;; spelling here: an `int` reaches a `rational` parameter as it is.
(impl rational
  (pub defmethod abs (self) rational (abs (rational->ratio self)))
  (pub defmethod signum (self) rational (signum (rational->ratio self)))
  (pub defmethod rem (self (b rational)) rational (rem (rational->ratio self) (rational->ratio b)))
  (pub defmethod mod (self (b rational)) rational (mod (rational->ratio self) (rational->ratio b)))
  (pub defmethod expt (self (e int)) rational (expt (rational->ratio self) e))
  (pub defmethod zerop (self) bool (= self 0))
  (pub defmethod plusp (self) bool (> self 0))
  (pub defmethod minusp (self) bool (< self 0))
  (pub defmethod 1+ (self) rational (+ self 1))
  (pub defmethod 1- (self) rational (- self 1)))

;; `pi`: CL's `long-float` circle-ratio constant, `f64`-valued here (this
;; language's only floating-point type).
(module num
(pub defconstant (pi f64) 3.141592653589793 "The ratio of a circle's circumference to its diameter."))

;; The rest of CL's bitwise catalog (CLHS 12.10), all defined in terms of the
;; `logand`/`logior`/`logxor`/`lognot` primitives above (`registry.rs`) —
;; these compile via the normal path (built from already-native ops), unlike
;; the primitives themselves.
;; --- i32 ---
(impl i32
  (pub defmethod logeqv (self (b i32)) i32 (lognot (logxor self b)))
  (pub defmethod lognand (self (b i32)) i32 (lognot (logand self b)))
  (pub defmethod lognor (self (b i32)) i32 (lognot (logior self b)))
  (pub defmethod logandc1 (self (b i32)) i32 (logand (lognot self) b))
  (pub defmethod logandc2 (self (b i32)) i32 (logand self (lognot b)))
  (pub defmethod logorc1 (self (b i32)) i32 (logior (lognot self) b))
  (pub defmethod logorc2 (self (b i32)) i32 (logior self (lognot b))))
;; --- int ---
(impl int
  (pub defmethod logeqv (self (b int)) int (lognot (logxor self b)))
  (pub defmethod lognand (self (b int)) int (lognot (logand self b)))
  (pub defmethod lognor (self (b int)) int (lognot (logior self b)))
  (pub defmethod logandc1 (self (b int)) int (logand (lognot self) b))
  (pub defmethod logandc2 (self (b int)) int (logand self (lognot b)))
  (pub defmethod logorc1 (self (b int)) int (logior (lognot self) b))
  (pub defmethod logorc2 (self (b int)) int (logior self (lognot b))))

;; CL's character catalog beyond the primitives in `registry::char_assoc`
;; (`upcase`/`downcase`/`<`/`alphap`/`digitp`/`char->int`/`equalp`).
;; cl-parity-plan.md Phase 2a.
;;
;; Naming follows this file's existing character/predicate convention rather
;; than CL's spelling: the receiver's static type already says "char", so
;; `char-lessp`/`upper-case-p`/`char-name`/`digit-char` become `lessp`/
;; `upper-casep`/`char->name`/`digit->char` — the same collapse
;; `alpha-char-p`->`alphap` and `zerop`/`evenp` already made, and the same
;; `char->int`/`char->string` conversion spelling this type already carries.
;; `docs/ja/reference/functions/collections.md` §2 lists the CL correspondence for each.
;;
;; EVERY body below works on `char->int` code points and never calls
;; `upcase`/`downcase`/`alphap`/`digitp`/`int->char`. That was once a
;; *constraint*: those five had no island lowering, so reaching one would have
;; made this whole section interpreted-only and opened a
;; `PRELUDE_COMPILE_UNSUPPORTED` hole — which is exactly what the first draft
;; of this section did, and what `externs::native_lowered_primitive_methods`
;; exists to catch. The five are lowered now (one `rt_char_*` shim each, and
;; `rt_int_to_char` for the conversion), so the constraint is gone and the
;; code-point spelling is merely what is already here and already tested.
;; Anything new may call them directly.
;;
;; ASCII-only, like `char_assoc`'s own `upcase`/`alphap`: classifying a
;; non-ASCII code point needs Unicode tables the runtime does not carry.
(module %internal (pub defun ascii-alpha-code ((n int)) bool
  (or (and (>= n 65) (<= n 90)) (and (>= n 97) (<= n 122)))))
(module %internal (pub defun ascii-digit-code ((n int)) bool (and (>= n 48) (<= n 57))))
;; Case-folds an upper-case ASCII letter down, leaving everything else alone —
;; the code-point-level half of `char`'s `equalp`, reused by the four
;; case-insensitive order comparisons below.
(module %internal (pub defun ascii-downcase-code ((n int)) int
  (if (and (>= n 65) (<= n 90)) (+ n 32) n)))

;; `char/=`: CL's inequality. `char` had `equal` but no `/=`, so the checker's
;; variadic `/=` sugar (`check_variadic_cmp`, `docs/ja/reference/functions/numbers.md` §8.1) had no binary
;; method to expand onto for characters.
(impl char
  (pub defmethod /= (self (b char)) bool (not (equal self b))))
;; The case-insensitive order comparisons (`char-lessp` and friends). CL
;; defines them by case-folding both operands, which is what `equalp` on
;; `char` already does for equality — these are its ordering siblings.
(impl char
  (pub defmethod lessp (self (b char)) bool
    (< (%internal::ascii-downcase-code (char->int self)) (%internal::ascii-downcase-code (char->int b))))
  (pub defmethod greaterp (self (b char)) bool
    (> (%internal::ascii-downcase-code (char->int self)) (%internal::ascii-downcase-code (char->int b))))
  (pub defmethod not-lessp (self (b char)) bool
    (>= (%internal::ascii-downcase-code (char->int self)) (%internal::ascii-downcase-code (char->int b))))
  (pub defmethod not-greaterp (self (b char)) bool
    (<= (%internal::ascii-downcase-code (char->int self)) (%internal::ascii-downcase-code (char->int b)))))
;; Case classification. `both-casep` is CL's `both-case-p`: whether this
;; character has *both* cases, i.e. whether case conversion means anything for
;; it — true for ASCII letters, false for digits and punctuation.
(impl char
  (pub defmethod upper-casep (self) bool
    (let ((n (char->int self))) (and (>= n 65) (<= n 90))))
  (pub defmethod lower-casep (self) bool
    (let ((n (char->int self))) (and (>= n 97) (<= n 122))))
  (pub defmethod both-casep (self) bool (%internal::ascii-alpha-code (char->int self)))
  (pub defmethod alphanumericp (self) bool
    (let ((n (char->int self))) (or (%internal::ascii-alpha-code n) (%internal::ascii-digit-code n)))))
;; `graphic-char-p`: printable, space included, everything else excluded.
(impl char
  (pub defmethod graphicp (self) bool
    (let ((n (char->int self))) (and (>= n 32) (< n 127)))))
;; `standard-char-p`: CL's 96-character standard set — the graphic characters
;; plus newline, and nothing else.
(impl char
  (pub defmethod standardp (self) bool
    (let ((n (char->int self))) (or (and (>= n 32) (< n 127)) (= n 10)))))

;; CL's `digit-char-p`: the character's *weight* in `radix`, or `None` when it
;; is not a digit in that radix. This is the CL-conformant reading of that
;; name; the existing `digitp` (ASCII decimal, `bool`) is deliberately left
;; alone rather than redefined, because this file's own reader
;; (`reader-scan-atom`) and the self-hosting island both call it as a
;; predicate.
;;
;; A free `defun` rather than a method, and likewise `digit->char`: CL
;; gives both an optional radix, which a method could not declare when
;; these were written. Phase 5b lifted that restriction and they stayed
;; `defun`s — nothing at a call site tells the two apart for a `char`
;; receiver, so moving them would be churn.
(module char
(pub defun digit-weight ((c char) &optional (radix int 10)) Option<int>
  (let* ((n (char->int c))
         ;; `-1` means "not a digit character at all", which the range test
         ;; below rejects along with a weight too large for `radix`.
         (w (cond ((std::%internal::ascii-digit-code n) (- n 48))
                  ((and (>= n 97) (<= n 122)) (+ (- n 97) 10))
                  ((and (>= n 65) (<= n 90)) (+ (- n 65) 10))
                  (:else -1))))
    (if (and (>= w 0) (< w radix)) (Option::Some w) (Option::None))))
;; CL's `digit-char`: the inverse — the character standing for `weight` in
;; `radix`, or `None` when the weight is out of range. Digits use `0`-`9` and
;; the rest upper-case letters, as CL specifies (so `radix` tops out at 36).
;; Indexing a literal with `string`'s `ref` rather than computing a code point
;; keeps this off `int->char`, per this section's header.
(pub defun digit->char ((weight int) &optional (radix int 10)) Option<char>
  (if (or (< weight 0) (>= weight radix))
      (Option::None)
      (Option::Some (ref "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ" weight)))))
;; CL's `char-name`/`name-char`, over exactly the characters this language's
;; reader spells by name (`read::reader`'s named-character table). Anything
;; else gets `None`, which is what CL says for every graphic character.
;; `name->char` accepts the reader's aliases (`linefeed`, `null`) too, and is
;; case-insensitive because the reader's own lookup is.
(impl char
  (pub defmethod char->name (self) Option<string>
    (cond ((equal self #\newline)   (Option::Some "newline"))
          ((equal self #\space)     (Option::Some "space"))
          ((equal self #\tab)       (Option::Some "tab"))
          ((equal self #\return)    (Option::Some "return"))
          ((equal self #\page)      (Option::Some "page"))
          ((equal self #\nul)       (Option::Some "nul"))
          ((equal self #\backspace) (Option::Some "backspace"))
          (:else (Option::None)))))
(module char
(pub defun name->char ((name string)) Option<char>
  (cond ((equalp name "space")     (Option::Some #\space))
        ((equalp name "newline")   (Option::Some #\newline))
        ((equalp name "linefeed")  (Option::Some #\newline))
        ((equalp name "tab")       (Option::Some #\tab))
        ((equalp name "return")    (Option::Some #\return))
        ((equalp name "page")      (Option::Some #\page))
        ((equalp name "nul")       (Option::Some #\nul))
        ((equalp name "null")      (Option::Some #\nul))
        ((equalp name "backspace") (Option::Some #\backspace))
        (:else (Option::None)))))

;; CL's string catalog beyond the primitives in `registry::string_assoc`
;; (`upcase`/`downcase`/`length`/`ref`/`substring`/`append`/`equal`/`<`).
;; cl-parity-plan.md Phase 2b.
;;
;; Same naming rule as the character section above — the receiver's static
;; type already says "string", so `string-trim`/`string-capitalize`/
;; `string-lessp`/`make-string` become `trim`/`capitalize`/`lessp`/
;; `string::filled`. And the same compilability rule: nothing here reaches
;; `upcase`/`downcase` (unlowered on both `string` and `char`), so case
;; conversion goes through the two code-point helpers below, which index a
;; literal alphabet with `string`'s `ref` — lowered, unlike `int->char`.
(module %internal (pub defun ascii-upcase-char ((c char)) char
  (let ((n (char->int c)))
    (if (and (>= n 97) (<= n 122)) (ref "ABCDEFGHIJKLMNOPQRSTUVWXYZ" (- n 97)) c))))
(module %internal (pub defun ascii-downcase-char ((c char)) char
  (let ((n (char->int c)))
    (if (and (>= n 65) (<= n 90)) (ref "abcdefghijklmnopqrstuvwxyz" (- n 65)) c))))

;; `string/=`: CL's inequality, the counterpart of `char`'s `/=` above.
(impl string
  (pub defmethod /= (self (b string)) bool (not (equal self b))))
;; `string-lessp` and friends: CL's case-insensitive order comparisons.
;; Lexicographic on case-folded code points, with the shorter string first on
;; a common prefix — the same order `<` gives, folded.
(module %internal (pub defun string-fold-compare ((a string) (b string)) int
  "-1/0/1 for a < b / a = b / a > b, comparing case-folded code points."
  (let ((i 0) (n (min (length a) (length b))) (r 0))
    (progn
      (while (and (< i n) (= r 0))
        (let ((x (%internal::ascii-downcase-code (char->int (ref a i))))
              (y (%internal::ascii-downcase-code (char->int (ref b i)))))
          (progn (if (< x y) (setf r -1) (if (> x y) (setf r 1) 0)) (setf i (+ i 1)))))
      (if (/= r 0) r
          (if (< (length a) (length b)) -1 (if (> (length a) (length b)) 1 0)))))))
(impl string
  (pub defmethod lessp (self (b string)) bool (< (%internal::string-fold-compare self b) 0))
  (pub defmethod greaterp (self (b string)) bool (> (%internal::string-fold-compare self b) 0))
  (pub defmethod not-lessp (self (b string)) bool (>= (%internal::string-fold-compare self b) 0))
  (pub defmethod not-greaterp (self (b string)) bool (<= (%internal::string-fold-compare self b) 0)))

;; `make-string`: `n` copies of `c`. A static method, so it reads like every
;; other constructor in this language (`Vector::new`, `HashTable::new`) rather
;; than as a `make-*` free function — cl-parity-plan.md §1.1.
(impl string
  (pub defmethod filled ((n int) (c char)) string
    (let ((out "") (i 0))
      (progn
        (while (< i n) (progn (setf out (append out (char->string c))) (setf i (+ i 1))))
        out))))

;; cl-parity-plan.md Phase 3e: the readers for CL's sequence keywords
;; (`:key`/`:test`/`:test-not`/`:start`/`:end`/`:from-end`/`:count`). Each
;; turns one omitted-or-given keyword into the plain value a loop wants; the
;; loop *cores* that use them are further down, with the `Iter` library.
;;
;; **Every keyword is declared without a default.** That is forced, not
;; stylistic: a defaulted `&optional`/`&key` parameter's declared type may not
;; mention the function's own type parameters (`typeck::lambda_list`),
;; and `:key`/`:test` are function types over the element type. A defaultless
;; parameter arrives as `Option<...>`, so the default lives in the body.
(module %internal (pub defun seq-in-bounds ((i int) (start Option<int>) (end Option<int>)) bool
  "Whether index `i` lies in the `:start`/`:end` window `[start, end)`."
  (if (match start ((Some s) (< i s)) ((None) false))
      false
      (match end ((Some e) (< i e)) ((None) true)))))

(module %internal (pub defun seq-flag ((b Option<bool>)) bool
  "A boolean keyword (`:from-end`); false when the caller omitted it."
  (match b ((Some v) v) ((None) false))))

(module %internal (pub defun seq-limit ((n Option<int>)) int
  "`:count` as a plain limit; -1 (no limit) when the caller omitted it."
  (match n ((Some v) v) ((None) -1))))

;; `seq-in-bounds` answers "is this index inside the window" for a scan that
;; walks the whole sequence anyway. The two below are for the other shape —
;; a loop that *starts* at the window and stops at its end (`replace`'s two
;; cursors), where the bound has to be a number before the loop begins.
(module %internal (pub defun seq-window-start ((s Option<int>)) int
  "`:start` as an index; 0 when the caller omitted it."
  (match s ((Some v) v) ((None) 0))))

(module %internal (pub defun seq-window-end ((e Option<int>) (n int)) int
  "`:end` as an index; the sequence's length `n` when the caller omitted it."
  (match e ((Some v) v) ((None) n))))

;; Whether `n` characters of `a` from `ai` and of `b` from `bi` all satisfy
;; `same`, which is called with `b`'s character first — CL's rule for `:test`
;; in this family is that the *first* sequence's element goes first, and `b`
;; is the pattern at both call sites below.
(module %internal (pub defun string-window-equal ((a string) (ai int) (b string) (bi int) (n int)
                            (same (fn (char char) bool)))
    bool
  (let ((k 0) (ok true))
    (progn
      (while (if ok (< k n) false)
        (progn
          (unless (same (ref b (+ bi k)) (ref a (+ ai k))) (setf ok false))
          (setf k (+ k 1))))
      ok))))

;; `search`: the index where `sub` first occurs in `self`, or `None`.
;; CL spells the arguments the other way round (`(search pattern sequence)`);
;; this takes the receiver first like every other method here, and
;; `docs/ja/reference/functions/collections.md` §1 records the difference.
;; The empty string occurs at index 0, as CL says.
;;
;; **The window keywords are named, not numbered.** CL calls them
;; `:start1`/`:end1` (the pattern) and `:start2`/`:end2` (the sequence
;; searched); with the arguments the other way round those numbers would each
;; mean the opposite of what a CL programmer expects, and would do so
;; silently. `:start`/`:end` bound the receiver and `:sub-start`/`:sub-end`
;; the pattern, so a `:start1` written out of habit is an unknown keyword
;; rather than a wrong answer. `mismatch` below keeps CL's numbers, because
;; there the argument order does agree.
(impl string
  (pub defmethod search (self (sub string)
                     &key (key (fn (char) char)) (test (fn (char char) bool))
                          (test-not (fn (char char) bool)) (from-end bool)
                          (start int) (end int) (sub-start int) (sub-end int))
      Option<int>
    (let ((proj (match key ((Some f) f) ((None) (lambda ((c char)) char c)))))
      (let ((same (lambda ((p char) (q char)) bool
                    (match test
                      ((Some f) (f (proj p) (proj q)))
                      ((None) (match test-not
                                ((Some g) (not (g (proj p) (proj q))))
                                ((None) (equal (proj p) (proj q)))))))))
        (let ((e (%internal::seq-window-end end (length self)))
              (ps (%internal::seq-window-start sub-start))
              (last (%internal::seq-flag from-end))
              (found (the Option<int> (Option::None)))
              (i (%internal::seq-window-start start)))
          (let ((m (- (%internal::seq-window-end sub-end (length sub)) ps)))
            (progn
              (while (if (<= (+ i m) e) (if last true (is-none found)) false)
                (progn
                  (when (%internal::string-window-equal self i sub ps m same)
                    (setf found (Option::Some i)))
                  (setf i (+ i 1))))
              found)))))))
;; `mismatch`: the index of the first position where the two differ, or `None`
;; when one is a prefix of the other *and* they are the same length — i.e.
;; `None` exactly when they are `equal`. A length difference mismatches at the
;; shorter one's end, which is CL's answer too.
;;
;; `:from-end` aligns the two windows at their *ends* and answers one past the
;; rightmost difference, which is what CL's own wording ("one plus the index
;; of the rightmost position in which the sequences differ") comes to. Every
;; index returned is an index into the receiver, windows or no windows.
(impl string
  (pub defmethod mismatch (self (b string)
                       &key (key (fn (char) char)) (test (fn (char char) bool))
                            (test-not (fn (char char) bool)) (from-end bool)
                            (start1 int) (end1 int) (start2 int) (end2 int))
      Option<int>
    (let ((proj (match key ((Some f) f) ((None) (lambda ((c char)) char c)))))
      (let ((same (lambda ((p char) (q char)) bool
                    (match test
                      ((Some f) (f (proj p) (proj q)))
                      ((None) (match test-not
                                ((Some g) (not (g (proj p) (proj q))))
                                ((None) (equal (proj p) (proj q)))))))))
        (let ((s1 (%internal::seq-window-start start1)) (e1 (%internal::seq-window-end end1 (length self)))
              (s2 (%internal::seq-window-start start2)) (e2 (%internal::seq-window-end end2 (length b))))
          (let ((n (min (- e1 s1) (- e2 s2)))
                (found (the Option<int> (Option::None)))
                (k 0))
            (if (%internal::seq-flag from-end)
                (progn
                  (while (if (is-none found) (< k n) false)
                    (progn
                      (setf k (+ k 1))
                      (unless (same (ref b (- e2 k)) (ref self (- e1 k)))
                        (setf found (Option::Some (+ (- e1 k) 1))))))
                  (match found
                    ((Some j) (Option::Some j))
                    ((None) (if (= (- e1 s1) (- e2 s2)) (Option::None) (Option::Some (- e1 n))))))
                (progn
                  (while (if (is-none found) (< k n) false)
                    (progn
                      (unless (same (ref b (+ s2 k)) (ref self (+ s1 k)))
                        (setf found (Option::Some (+ s1 k))))
                      (setf k (+ k 1))))
                  (match found
                    ((Some j) (Option::Some j))
                    ((None) (if (= (- e1 s1) (- e2 s2)) (Option::None) (Option::Some (+ s1 n))))))))))))) 

;; The `string-trim` family. `bag` is the set of characters to strip, spelled
;; as a string (CL takes any character sequence; a string *is* the character
;; sequence this language has). A free `defun` with an `&optional` default of
;; the usual whitespace — the same history as `digit-weight` above: written
;; before a method could take `&optional`, and left alone once it could.
(module %internal (pub defun char-in-bag ((c char) (bag string)) bool
  (let ((i 0) (n (length bag)) (hit false))
    (progn
      (while (and (< i n) (not hit))
        (progn (if (equal (ref bag i) c) (progn (setf hit true) ()) ()) (setf i (+ i 1))))
      hit))))
(module string
(pub defun left-trim ((s string) &optional (bag string " \t\n\r")) string
  (let ((i 0) (n (length s)))
    (progn
      (while (and (< i n) (std::%internal::char-in-bag (ref s i) bag)) (setf i (+ i 1)))
      (substring s i n))))
(pub defun right-trim ((s string) &optional (bag string " \t\n\r")) string
  (let ((j (length s)))
    (progn
      (while (and (> j 0) (std::%internal::char-in-bag (ref s (- j 1)) bag)) (setf j (- j 1)))
      (substring s 0 j))))
(pub defun trim ((s string) &optional (bag string " \t\n\r")) string
  (right-trim (left-trim s bag) bag)))

;; `parse-integer`: CL's, under this language's name and with its `Result` —
;; the text is runtime input the caller does not control, so failure is a
;; value, not a panic. Whitespace around the number is skipped (the same bag
;; `trim` uses), then an optional sign, then digits of `radix` read by
;; `digit-weight`. `junk-allowed` stops at the first non-digit instead of
;; rejecting what follows; with no digits at all the answer is still `Err`,
;; where CL returns `nil` (the `Err` is this language's "no value"). CL's second
;; value, the index reading stopped at, is not returned.
;;
;; A radix outside 2..36 is the caller's mistake, not the text's, so it panics.
(module num
(pub defun parse-int ((s string) &key (radix int 10) (junk-allowed bool false)) Result<int, ParseIntError>
  "The integer written in `s` in base `radix` (default 10), skipping
   surrounding whitespace. `Err` unless all of `s` is that integer -- or, with
   `:junk-allowed true`, unless it at least begins with one."
  (progn
    (when (or (< radix 2) (> radix 36))
      (panic (format false "parse-int: radix ~a is not between 2 and 36" radix)))
    (let ((n (length s)) (i 0) (neg false) (acc 0) (digits 0) (going true))
      (progn
        (while (and (< i n) (std::%internal::char-in-bag (ref s i) " \t\n\r")) (setf i (+ i 1)))
        (when (< i n)
          (cond ((equal (ref s i) #\-) (progn (setf neg true) (setf i (+ i 1)) ()))
                ((equal (ref s i) #\+) (progn (setf i (+ i 1)) ()))
                (:else ())))
        (while (and going (< i n))
          (match (digit-weight (ref s i) radix)
            ((Some w) (progn (setf acc (+ (* acc radix) w)) (setf digits (+ digits 1)) (setf i (+ i 1)) ()))
            ((None) (progn (setf going false) ()))))
        (unless junk-allowed
          (while (and (< i n) (std::%internal::char-in-bag (ref s i) " \t\n\r")) (setf i (+ i 1))))
        (if (or (= digits 0) (and (not junk-allowed) (< i n)))
            (the Result<int, ParseIntError>
              (Result::Err (ParseIntError::ParseIntError
                             (format false "parse-int: invalid integer literal: ~s" s))))
            (Result::Ok (if neg (- 0 acc) acc))))))))

;; `string-capitalize`: each word's first character up, the rest down, where a
;; word is a maximal run of alphanumerics — CL's own definition.
(impl string
  (pub defmethod capitalize (self) string
    (let ((out "") (i 0) (n (length self)) (in-word false))
      (progn
        (while (< i n)
          (let ((c (ref self i)))
            (progn
              (if (alphanumericp c)
                  (progn
                    (setf out (append out (char->string (if in-word (%internal::ascii-downcase-char c) (%internal::ascii-upcase-char c)))))
                    (setf in-word true))
                  (progn (setf out (append out (char->string c))) (setf in-word false)))
              (setf i (+ i 1)))))
        out))))

;; `split`: the pieces of `self` between occurrences of `sep`. Not CL (which
;; has no splitter at all), but the operation every program that reads lines
;; ends up writing. Adjacent separators produce empty pieces, and an empty
;; separator is rejected rather than looping forever.
(impl string
  (pub defmethod split (self (sep string)) Vector<string>
    (let ((out (the Vector<string> (Vector::new))) (rest self) (going true))
      (progn
        (if (= (length sep) 0) (panic "split: the separator must not be empty") ())
        (while going
          (match (search rest sep)
            ((Some k)
             (progn
               (push out (substring rest 0 k))
               (setf rest (substring rest (+ k (length sep)) (length rest)))
               ()))
            ((None) (progn (push out rest) (setf going false) ()))))
        out))))

;; `to-string`: a value's `~a` rendering as a string. CL reaches this through
;; `princ-to-string`/`write-to-string` (Phase 8a); this is the receiver-first
;; form, per scalar type rather than as one generic `defun` because `format`'s
;; `&rest` demands a concretely Sexpr-encodable element type and rejects a
;; type variable outright.
(impl int
  (pub defmethod to-string (self) string (format false "~a" self)))
(impl i32
  (pub defmethod to-string (self) string (format false "~a" self)))
(impl f64
  (pub defmethod to-string (self) string (format false "~a" self)))
(impl bool
  (pub defmethod to-string (self) string (format false "~a" self)))
(impl char
  (pub defmethod to-string (self) string (char->string self)))
(impl string
  (pub defmethod to-string (self) string self))

;; `sort`/`insert-sorted`/`member`/`assoc`/`every`/`any` (user-facing `Sexpr`
;; list operations) were removed with the rest of the `Sexpr` list surface
;; (Symbol/Sexpr redesign Phase 5). The self-hosting compiler (`compiler.rs`)
;; needs none of them: it navigates its `Sexpr` AST with the `sexpr-*` accessor
;; layer and concatenates/compares names with the `string` instance methods
;; (`append`/`equal`/`length` on `string`, `registry::string_assoc`).

;; `until`/`while-let` (roadmap step 8b, cl-equivalence-catalog.md §1.1):
;; pure template expansions using `,@` (unquote-splicing, step 8a) —
;; `&rest body` is one `Sexpr` list of forms, and `,@body` splices them into
;; the expansion as multiple sibling forms rather than nesting that list as
;; a single (mistyped) form.
;;
;; `until` is `while` with the condition negated.
(module control
(pub defmacro until (test &rest body) `(while (not ,test) ,@body)))
;;
;; `while-let` loops for as long as `binding`'s pattern matches `val`,
;; re-evaluating `val` each iteration (so it can be a call like `(next i)`
;; that observes mutated state) — same idea `if-let` uses
;; (`typeck::matching`: a `match` whose non-matching arm is the "false"
;; branch), but built from `loop`/`match`/`break` rather than checker-level
;; machinery, and looping instead of running once. `binding` is `(pattern
;; val)`; `pattern` must be a constructor pattern (e.g. `(Some x)`) to
;; usefully narrow `val`'s type — a bare variable would match unconditionally
;; (binding the whole scrutinee) and the macro would loop forever.
(module control
(pub defmacro while-let (binding &rest body)
  (let ((pattern (sexpr-car binding))
        (val (sexpr-car (sexpr-cdr binding))))
    `(loop (match ,val (,pattern ,@body) (_ (break)))))))

;; `doiter`: iterate a value of any type implementing the `Iter` trait
;; (`Item`/`next`, declared
;; further down once `deftrait`/`impl` exist) by repeatedly calling `next`,
;; binding `var` to each yielded `Item` until `(None)`. Same hidden-binding
;; trick `dotimes`/`dolist` use (`gensym` evaluates `coll-expr` exactly
;; once into `tmp`, so the value being iterated isn't re-built every
;; iteration) layered on top of `while-let` — `(next ,tmp)` is `while-let`'s
;; re-evaluated-every-iteration `val`, which is exactly the "observe `next`'s
;; mutated state each time" behavior `Iter` needs. `var`'s type is never
;; named here: `typeck::pattern` infers a `(Some var)` pattern's
;; binding type from the scrutinee's own type (`next`'s return, `Option<Item>`)
;; the same way it already does for every other `match`, so this needs no
;; checker-level special form — `(next tmp)` resolves through the ordinary
;; instance-method/trait-bound call machinery (`typeck::method`),
;; concrete or `where`-bounded type variable alike.
(module iter
(pub defmacro doiter (spec &rest body)
  (let ((var (sexpr-car spec))
        (coll-expr (sexpr-car (sexpr-cdr spec)))
        (tmp (gensym)))
    `(let ((,tmp ,coll-expr))
       (while-let ((Some ,var) (next ,tmp)) ,@body)))))

;; `sexpr-map`: the island's own `Sexpr`→`Sexpr` list map, for macro bodies
;; (`case`/`do` below) that build their expansion by transforming a clause /
;; binding list at expansion time. It navigates with the `sexpr-*` layer
;; (`sexpr-consp`/`sexpr-car`/`sexpr-cdr`/`sexpr-cons`) rather than the
;; user-facing `car`/`cdr`/`consp`, per the Symbol/Sexpr redesign — the plain
;; `map` is now the generic `Iter` combinator further down (an iterator, not a
;; `Sexpr`, so it cannot walk a macro's argument list). Macro authors doing
;; the same should likewise reach for `sexpr-*` (see the redesign doc §7).
(module sexpr
(pub defun sexpr-map ((f (fn (Option<Sexpr>) Option<Sexpr>)) (lst Option<Sexpr>)) Option<Sexpr>
  (if (sexpr-consp lst)
      (sexpr-cons (f (sexpr-car lst)) (sexpr-map f (sexpr-cdr lst)))
      ())))

;; `case` (roadmap step 8c, catalog §1.1): `(case expr (key1 body1...)
;; (key2 body2...) ... (:else default...))` expands to `(cond ((eq tmp key1)
;; body1...) ((eq tmp key2) body2...) ... (:else default...))`, where `tmp` is
;; a `gensym`-fresh binding for `expr`'s value — `expr` is evaluated exactly
;; once (matching CL's `case`), not once per clause, and `gensym` keeps the
;; binding from capturing/being captured by a same-named variable at the use
;; site (this macro's only hygiene concern, since every other name it
;; introduces — `cond`/`eq`/`let` — is a keyword or builtin, not a binding
;; the call site could collide with).
;;
;; Unlike CL, a clause's `key` is **not** implicitly quoted — `case` is a
;; `defmacro`, which only ever sees `clauses` as unevaluated `Sexpr` forms
;; with no static type (typelisp has no dynamic `eql`-across-any-type the
;; way CL does), so there's no way to know at expansion time whether `expr`
;; is e.g. `i32` (where `key` must stay a bare literal like `1`) or `Sexpr`
;; (where a symbol key needs an explicit `'sym` — written by the caller,
;; same as any other quoted symbol). This means `(case x (1 ...))` works
;; directly, but a symbol-keyed clause must be written `(case x ('a ...))`.
;; Each key is matched via `equal`, not CL's own `eql` — a deliberate,
;; documented departure (`docs/cl-equivalence-catalog.md`'s eq/eql/equal/
;; equalp section): ANSI CL's `case` uses `eql`, which never does structural
;; string comparison, so a string-literal key would (almost) never actually
;; match in real CL either. This language's `case` is built on `equal`
;; instead specifically so a `string` key still works by content — the same
;; design goal that originally motivated giving every scalar type its own
;; `eq` method (now corrected to real identity; `equal` is the one that
;; keeps `case` working uniformly across types, `string` included).

;; `do` (roadmap step 8d, catalog §1.1): `(do ((var1 init1 step1)
;; (var2 init2 step2) ...) (test result...) body...)`. Each binding's `step`
;; is required (no CL-style "omit step to leave the variable unstepped" —
;; not in the catalog, so left unimplemented rather than guessed at).
;;
;; Expands to `(let ((var1 init1) (var2 init2) ...) (while (not test) body...
;; <parallel step update>) result...)`. The step update must be *parallel*
;; (CL semantics: every step expression is evaluated against the *old*
;; values before any variable is updated — `(do ((a 0 b) (b 1 (+ a b))) ...)`
;; must see `b`'s old value when computing the new `a`, not the just-updated
;; one), so each step's value is first evaluated into a `gensym`-fresh
;; temporary, and only then assigned back with `setf` — a sequential
;; `(setf var1 step1) (setf var2 step2)` would let `step2` observe `var1`'s
;; *new* value, breaking parallelism.
;;
;; Building this means mapping over `bindings` three different ways (the
;; `(var init)` pairs for the `let`, the `(temp step)` pairs for computing
;; new values, and the `(var temp)` pairs for assigning them back) — `map`
;; only takes one list, so rather than three separate `gensym` calls per
;; binding needing to line up across three passes, `temps` is computed once
;; up front as `((temp1 var1 step1) (temp2 var2 step2) ...)` and each later
;; pass just projects the two fields it needs out of that same triple.
(module control
(pub defmacro do (bindings test-result &rest body)
  (let ((test (sexpr-car test-result))
        (result (sexpr-cdr test-result))
        (temps (sexpr-map (lambda ((b Option<Sexpr>)) Option<Sexpr> (list (gensym) (sexpr-car b) (sexpr-car (sexpr-cdr (sexpr-cdr b)))))
                     bindings)))
    `(let ,(sexpr-map (lambda ((b Option<Sexpr>)) Option<Sexpr> (list (sexpr-car b) (sexpr-car (sexpr-cdr b)))) bindings)
       (while (not ,test)
         ,@body
         (let ,(sexpr-map (lambda ((tr Option<Sexpr>)) Option<Sexpr> (list (sexpr-car tr) (sexpr-car (sexpr-cdr (sexpr-cdr tr))))) temps)
           ,@(sexpr-map (lambda ((tr Option<Sexpr>)) Option<Sexpr> (list (quote setf) (sexpr-car (sexpr-cdr tr)) (sexpr-car tr))) temps)))
       ,@result))))

;; ---------------------------------------------------------------------------
;; `destructuring-bind` (cl-parity-plan.md Phase 4a).
;;
;; CL's binding form for taking a list apart by shape. Every variable it binds
;; has type `Option<Sexpr>` -- not a limitation of the implementation but of
;; what there is to bind: an S-expression list is the only kind of list this
;; language has, so there is no other type its elements could be given.
;; Narrow with `match` where a scalar is wanted, the way a `defmacro` body
;; does.
;;
;; The lambda list is `defmacro`'s, for the reason CL shares one between them:
;; the two forms exist to take apart the same thing. Required parameters,
;; then `&optional` (with defaults), then `&rest`/`&body`, then `&key` (with
;; defaults). Nested lambda lists are not supported -- `defmacro` does not
;; take them either, and the two should stay one rule.
;;
;; A shape mismatch is a `panic`, which is what CL's error is. The check has
;; to be written because `sexpr-car`/`sexpr-cdr` are lenient: `(sexpr-car ())`
;; is `()`, so a chain of them binds a short list to a row of empties and says
;; nothing at all.
;;
;; The expansion is nested `let*`s, one per parameter, each reading the tail
;; variable the one before it left. Not nested `match`es, which is the other
;; obvious shape: a defaulted parameter would need the whole remainder
;; duplicated into both arms, and the duplication compounds per `&optional`.

(module %internal (pub defun dbind-head ((l Option<Sexpr>) (ll Option<Sexpr>)) Option<Sexpr>
  "The first element of `l`; an error naming the lambda list if there is none."
  (match l
    ((Cons a _) a)
    (_ (panic (format false "destructuring-bind: too few elements for ~a" ll))))))

(module %internal (pub defun dbind-end ((l Option<Sexpr>) (ll Option<Sexpr>)) ()
  "Nothing may be left over -- a lambda list is exact unless it says `&rest`
   or `&key`."
  (match l
    ((Cons _ _) (panic (format false "destructuring-bind: too many elements for ~a" ll)))
    (_ ()))))

;; A `&key` parameter is looked up by its keyword: the parameter `a` is
;; passed under `:a`, the symbol named `a` in the keyword module, and a
;; plist key matches it when it is that very symbol.

(module %internal (pub defun dbind-keyword ((name Option<Sexpr>)) symbol
  "The keyword a `&key` parameter is passed under: `a` -> `:a`."
  (intern (sexpr-sym-name name) "keyword")))

(module %internal (pub defun dbind-key-lookup ((l Option<Sexpr>) (name Option<Sexpr>)) Option<Option<Sexpr>>
  "The value the plist `l` gives the `&key` parameter `name`. The first one
   wins, as CL's does. `None` tells absent from present-and-`()`, which is
   what lets the default stay unevaluated."
  (match l
    ((Cons k rest)
      (match rest
        ((Cons v more)
          (if (match k ((Sym s) (eq s (%internal::dbind-keyword name))) (_ false))
              (Option::Some v)
              (%internal::dbind-key-lookup more name)))
        (_ (panic "destructuring-bind: the &key part has an odd number of elements"))))
    (_ (Option::None)))))

(module %internal (pub defun dbind-name-memberp ((kw symbol) (params Option<Sexpr>)) bool
  "Whether the keyword `kw` is the one some parameter of `params` is passed under."
  (match params
    ((Cons a rest) (if (eq kw (%internal::dbind-keyword a)) true (%internal::dbind-name-memberp kw rest)))
    (_ false))))

(module %internal (pub defun dbind-keys-known ((l Option<Sexpr>) (allowed Option<Sexpr>) (ll Option<Sexpr>)) ()
  "Every keyword in the plist `l` is one the lambda list named. CL's
   `&allow-other-keys` has no counterpart, the same as in `defmacro`."
  (match l
    ((Cons k rest)
      (match rest
        ((Cons _ more)
          (if (match k ((Sym s) (%internal::dbind-name-memberp s allowed)) (_ false))
              (%internal::dbind-keys-known more allowed ll)
              (panic (format false "destructuring-bind: ~s is not a keyword of ~a" k ll))))
        (_ (panic (format false "destructuring-bind: the &key part of ~a has an odd number of elements" ll)))))
    (_ ()))))

;; --- building the expansion ----------------------------------------------

(module %internal (pub defun dbind-par-name ((p Option<Sexpr>)) Option<Sexpr>
  "A parameter's name: `x`, or the `x` of `(x default)`."
  (match p ((Cons a _) a) (_ p))))

(module %internal (pub defun dbind-par-default ((p Option<Sexpr>)) Option<Sexpr>
  "A parameter's default form, or `()` when it was written bare."
  (match p ((Cons _ d) (sexpr-car d)) (_ (quote ())))))

(module %internal (pub defun dbind-plain-name ((p Option<Sexpr>) (whole Option<Sexpr>)) Option<Sexpr>
  "A parameter that may not carry a default: a required one, or the one after
   `&rest`. A list here can only be CL's *nested* lambda list, which is not
   supported -- and saying so is the whole point of this check, because
   `dbind-par-name` would otherwise read `(b c)` as `b` defaulting to `c` and
   bind the sublist to `b` without a word."
  (match p
    ((Cons _ _) (panic (format false "destructuring-bind: ~a is a nested lambda list, which is not supported (in ~a)" p whole)))
    (_ p))))

(module %internal (pub defun dbind-keyword-list ((params Option<Sexpr>)) Option<Sexpr>
  "The `&key` section's parameter names, for the unknown-key check."
  (sexpr-map (lambda ((q Option<Sexpr>)) Option<Sexpr> (%internal::dbind-par-name q)) params)))

(module %internal (pub defun dbind-tail ((closed bool) (tv Option<Sexpr>) (whole Option<Sexpr>) (body Option<Sexpr>)) Option<Sexpr>
  "What runs once everything is bound: the body, preceded by the
   nothing-left-over check when the lambda list was an exact one."
  (if closed
      `(progn (%internal::dbind-end ,tv (quote ,whole)) ,@body)
      `(progn ,@body))))

(module %internal (pub defun dbind-keys ((ll Option<Sexpr>) (tv Option<Sexpr>) (whole Option<Sexpr>) (body Option<Sexpr>)) Option<Sexpr>
  "The `&key` section: one binding per keyword, all reading the same tail."
  (match ll
    ((Cons p rest)
      (let ((g (gensym)))
        `(let ((,(%internal::dbind-par-name p)
                 (match (%internal::dbind-key-lookup ,tv (quote ,(%internal::dbind-par-name p)))
                   ((Some ,g) ,g)
                   ((None) ,(%internal::dbind-par-default p)))))
           ,(%internal::dbind-keys rest tv whole body))))
    (_ (%internal::dbind-tail false tv whole body)))))

(module %internal (pub defun dbind-restkey ((ll Option<Sexpr>) (tv Option<Sexpr>) (whole Option<Sexpr>) (body Option<Sexpr>)) Option<Sexpr>
  "The `&rest`/`&body` and `&key` sections. Its own function so that the
   required walk and the `&optional` walk can both hand off to it without
   calling each other -- nothing in the prelude may be forward-declared, and
   two walks that call each other would need it."
  (match ll
    ((Cons p rest)
      (cond
        ((or (equal p (quote &rest)) (equal p (quote &body)))
         `(let ((,(%internal::dbind-plain-name (%internal::dbind-head rest whole) whole) ,tv))
            ,(%internal::dbind-restkey (sexpr-cdr rest) tv whole body)))
        ((equal p (quote &key))
         `(progn
            (%internal::dbind-keys-known ,tv (quote ,(%internal::dbind-keyword-list rest)) (quote ,whole))
            ,(%internal::dbind-keys rest tv whole body)))
        (true (panic (format false "destructuring-bind: ~a comes after &rest in ~a" p whole)))))
    (_ (%internal::dbind-tail false tv whole body)))))

(module %internal (pub defun dbind-opts ((ll Option<Sexpr>) (tv Option<Sexpr>) (whole Option<Sexpr>) (body Option<Sexpr>)) Option<Sexpr>
  "The `&optional` section: the element if there is one, else the default --
   which is written into the arm that needs it, so it is not evaluated when
   the element was there."
  (match ll
    ((Cons p rest)
      (cond
        ((or (equal p (quote &rest)) (equal p (quote &body)) (equal p (quote &key)))
         (%internal::dbind-restkey ll tv whole body))
        (true
          (let ((g (gensym)) (next (gensym)))
            `(let* ((,(%internal::dbind-par-name p) (match ,tv ((Cons ,g _) ,g) (_ ,(%internal::dbind-par-default p))))
                    (,next (sexpr-cdr ,tv)))
               ,(%internal::dbind-opts rest next whole body))))))
    (_ (%internal::dbind-tail true tv whole body)))))

(module %internal (pub defun dbind-parts ((ll Option<Sexpr>) (tv Option<Sexpr>) (whole Option<Sexpr>) (body Option<Sexpr>)) Option<Sexpr>
  "The required section, and the hand-off to each marker's own builder."
  (match ll
    ((Cons p rest)
      (cond
        ((equal p (quote &optional)) (%internal::dbind-opts rest tv whole body))
        ((or (equal p (quote &rest)) (equal p (quote &body)) (equal p (quote &key)))
         (%internal::dbind-restkey ll tv whole body))
        (true
          (let ((next (gensym)))
            `(let* ((,(%internal::dbind-plain-name p whole) (%internal::dbind-head ,tv (quote ,whole)))
                    (,next (sexpr-cdr ,tv)))
               ,(%internal::dbind-parts rest next whole body))))))
    (_ (%internal::dbind-tail true tv whole body)))))

(module control
(pub defmacro destructuring-bind (lambda-list form &rest body)
  "Bind the variables of `lambda-list` to the parts of the list `form`
   evaluates to, then run `body`. Every variable is an `Option<Sexpr>`."
  (let ((tv (gensym)))
    `(let ((,tv ,form))
       ,(std::%internal::dbind-parts lambda-list tv lambda-list body)))))

;; `Iter`: the trait `doiter` requires every iterable type to implement — a single
;; `next` method returning the next element, or `(None)` once exhausted.
;; `Self` mutates in place across calls (no immutable "next state" returned
;; alongside the element — see the trait machinery's design notes): a
;; `next` implementation is expected to update its own fields via `setf`,
;; the same mutation a boxed struct's shared representation already gives
;; every `defstruct` instance.
(module iter
(pub deftrait Iter ()
  (:type Item)
  (defmethod next (self) Option<Item>)))

;; `Push`: a collection one element at a time can be added to — the one name
;; `(push c x)` for each library collection's own way of adding (`Vector`'s
;; `push`, `Deque`'s `push-back`, `Array`'s `push-extend`, `HashSet`'s
;; `insert`), so a generic function can fill any of them.
(module iter
(pub deftrait Push ()
  (:type Item)
  (defmethod push (self (x Item)) ()))
;; `Pop`: a collection the last element `push` added can be taken back out
;; of — `None` when it is empty. Apart from `Push` because a `HashSet` has no
;; last element.
(pub deftrait Pop ()
  (:type Item)
  (defmethod pop (self) Option<Item>)))

;; `vector-iter<T>` is `Vector<T>`'s own iterator: a shared reference to the
;; vector being walked (`vec`, sharing the same underlying box
;; — pushing to the original after creating an iterator is visible through
;; it, matching Rust's own growable-vec iterators) plus a cursor position
;; (`pos`). `Vector<T>` is deliberately *not* `Iter` itself (its `next` would
;; have to choose between starting over and corrupting external iteration
;; state — `vector-iter<T>` is the conventional fix: a separate, independent
;; cursor per `(v::iter)` call).
(module vec
(pub defstruct vector-iter<T> (vec Vector<T>) (pos int))
(impl<T> Iter vector-iter<T>
  (:type Item T)
  (defmethod next (self) Option<T>
    (if (< self::pos (len self::vec))
        (let ((v (get self::vec self::pos)))
          (setf self::pos (+ self::pos 1))
          (Option::Some v))
        (Option::None))))
(impl<T> Vector<T>
  (pub defmethod iter (self) vector-iter<T> (make-instance 'vector-iter :vec self :pos 0)))
;; The built-in `push` and `pop` are the methods.
(impl<T> Push Vector<T> (:type Item T))
(impl<T> Pop Vector<T> (:type Item T)))

;; Generic collection combinators (redesign Phase 4). Each takes an
;; *iterator* — any type implementing the `Iter` trait — rather than one
;; specific collection, so a single definition serves `Vector<T>`,
;; `HashTable<K,V>`, and any future `Iter` type. Call as `(map (iter coll)
;; f)`: `(iter coll)` bridges a collection to its cursor (`Vector<T>`'s
;; `vector-iter<T>`, `HashTable<K,V>`'s `hashtable-iter<K,V>`), and these walk
;; that cursor with `doiter`.
;;
;; The element type `A` is the iterator's associated `Item`, declared via
;; `(:where (Iter I (Item A)))` — a *polymorphic* associated-type pin: `A` is
;; one of the function's own type parameters, inferred at each call site from
;; the predicate/mapping function's argument type and verified against the
;; iterator's real `Item` (`typeck::call`'s where-bound validation).
;; This is why they are generic `defun`s, not methods: `map`/`foldl`/
;; `foldr` need type variables (`U`/`B`, the mapped element / accumulator)
;; beyond the receiver's, which a method — generic only through its owner's
;; parameters — cannot introduce.
;;
;; Results that are themselves collections materialize into a fresh `Vector`
;; (there is no generic "rebuild the original container" facility; the lazy
;; versions are the `lazy` module's, further down); `foldr`/`reverse` first buffer the whole input into a
;; `Vector` because an `Iter` is forward-only. `find-if`/`position-if`/
;; `count-if`/`remove-if` take a predicate, not an element, matching CL's
;; own `-if` family. The item-based `find`/`position`/`count` (CL's own
;; versions, alongside `member`/`sort` below) live further down. A freshly
;; built result vector is pinned with `the`, since a bare `(Vector::new)` has
;; nothing to infer its element type from.
(module iter
(pub defun map<I,A,U> ((it I) (f (fn (A) U))) Vector<U> (:where (Iter I (Item A)))
  (let ((out (the Vector<U> (Vector::new))))
    (doiter (x it) (push out (f x)))
    out))
(pub defun filter<I,A> ((it I) (pred (fn (A) bool))) Vector<A> (:where (Iter I (Item A)))
  (let ((out (the Vector<A> (Vector::new))))
    (doiter (x it) (if (pred x) (push out x) ()))
    out))
;; Rust's `collect`: run an iterator to its end, keeping every element. What
;; turns a `lazy` chain into a value.
(pub defun collect<I,A> ((it I)) Vector<A> (:where (Iter I (Item A)))
  (let ((out (the Vector<A> (Vector::new))))
    (doiter (x it) (push out x))
    out))
(pub defun foldl<I,A,B> ((it I) (f (fn (B A) B)) (init B)) B (:where (Iter I (Item A)))
  (let ((acc init))
    (doiter (x it) (setf acc (f acc x)))
    acc))
(pub defun foldr<I,A,B> ((it I) (f (fn (A B) B)) (init B)) B (:where (Iter I (Item A)))
  (let ((buf (the Vector<A> (Vector::new))))
    (doiter (x it) (push buf x))
    (let ((acc init) (i (- (len buf) 1)))
      (while (>= i 0)
        (setf acc (f (get buf i) acc))
        (setf i (- i 1)))
      acc))))
(module seq
(pub defun reverse<I,A> ((it I)) Vector<A> (:where (Iter I (Item A)))
  (let ((buf (the Vector<A> (Vector::new))))
    (doiter (x it) (push buf x))
    (let ((out (the Vector<A> (Vector::new))) (i (- (len buf) 1)))
      (while (>= i 0)
        (push out (get buf i))
        (setf i (- i 1)))
      out))))
;; ---------------------------------------------------------------------------
;; cl-parity-plan.md Phase 3e: the loop cores the sequence keywords feed.
;; The five keyword *readers* are further up (they are needed by `string`'s
;; own `search`/`mismatch`, which come before this section).
;;
;; **Why the cores take a `hit` closure rather than the keywords themselves.**
;; `Option<(fn (A) A)>` is not writable as a declared type — inside `<..>`
;; the reader's type grammar takes no parenthesized type but `()`
;; (`read::reader::read_type_in_args`). A `&key` parameter gets that type
;; without anyone spelling it. So the keyword unpacking has to stay
;; in the function that declared the keywords, and what crosses into a core is
;; an ordinary `(fn (i32 A) bool)` closed over them.

;; The forward scan the searches share. `last` is `:from-end`: instead of a
;; second pass it simply stops breaking, so the final match wins — which is
;; what "from the end" means for a one-shot forward cursor, and costs nothing
;; when it is off.
(module %internal (pub defun seq-find-core<I,A> ((it I) (hit (fn (int A) bool)) (last bool)) Option<A>
  (:where (Iter I (Item A)))
  (let ((result (the Option<A> (Option::None))) (i 0) (found false))
    (doiter (x it)
      (progn
        (when (hit i x) (progn (setf result (Option::Some x)) (setf found true) ()))
        (setf i (+ i 1))
        (if (if found (not last) false) (break) ())))
    result)))

(module %internal (pub defun seq-position-core<I,A> ((it I) (hit (fn (int A) bool)) (last bool)) Option<int>
  (:where (Iter I (Item A)))
  "[`seq-find-core`] reporting the index instead of the element. The index is
   into the whole sequence, not into the `:start`/`:end` window — CL's rule."
  (let ((result (the Option<int> (Option::None))) (i 0) (found false))
    (doiter (x it)
      (progn
        (when (hit i x) (progn (setf result (Option::Some i)) (setf found true) ()))
        (setf i (+ i 1))
        (if (if found (not last) false) (break) ())))
    result)))

(module %internal (pub defun seq-count-core<I,A> ((it I) (hit (fn (int A) bool))) int
  (:where (Iter I (Item A)))
  (let ((n 0) (i 0))
    (doiter (x it)
      (progn (when (hit i x) (setf n (+ n 1))) (setf i (+ i 1)) ()))
    n)))

;; `remove`/`substitute` and their `-if` variants. `act` decides what an
;; *affected* match contributes: `None` drops it, `(Some v)` puts `v` in its
;; place. An element that does not match, or that `:count` has used up, passes
;; through unchanged — CL's rule, and the reason this cannot be written as a
;; filter over the window alone.
;;
;; A materialized copy, because `:count` together with `:from-end` cannot know
;; which matches to affect until it knows how many there are — that pairing is
;; the only case that walks twice, and the counting pass is skipped otherwise
;; (which also keeps a caller's `:key`/`:test` from being called twice per
;; element for nothing). The copy itself costs nothing extra in principle: the
;; result is a fresh `Vector` either way. It is spelled out rather than
;; delegated to `copy-seq`
;; because `copy-seq` is defined further down this file, and a top-level
;; `defun` may only call a name already seen.
(module %internal (pub defun seq-edit-core<I,A> ((it I) (hit (fn (int A) bool)) (act (fn (A) Option<A>))
                           (limit int) (last bool)) Vector<A>
  (:where (Iter I (Item A)))
  (let ((buf (the Vector<A> (Vector::new))) (out (the Vector<A> (Vector::new)))
        (total 0) (seen 0) (i 0))
    (progn
      (doiter (x it) (push buf x))
      (when (if (< limit 0) false last)
        (while (< i (len buf))
          (progn (when (hit i (get buf i)) (setf total (+ total 1))) (setf i (+ i 1)) ())))
      (let ((skip (if (< limit 0) 0 (if last (if (> total limit) (- total limit) 0) 0))))
        (progn
          (setf i 0)
          (while (< i (len buf))
            (let ((x (get buf i)))
              (progn
                (if (hit i x)
                    (progn
                      (setf seen (+ seen 1))
                      (if (if (< limit 0) true (if last (> seen skip) (<= seen limit)))
                          (match (act x) ((Some v) (push out v)) ((None) ()))
                          (push out x))
                      ())
                    (progn (push out x) ()))
                (setf i (+ i 1))
                ())))
          out))))))

;; Whether any element of `hay` satisfies `hit` — the membership test the set
;; operations share, with their `:key`/`:test` already folded into `hit`.
(module %internal (pub defun seq-any-core<A> ((hay Vector<A>) (hit (fn (A) bool))) bool
  (let ((found false) (i 0))
    (progn
      (while (if found false (< i (len hay)))
        (progn (when (hit (get hay i)) (setf found true)) (setf i (+ i 1)) ()))
      found))))

;; The duplicate-removal both `remove-duplicates` and `delete-duplicates`
;; perform, with `:key`/`:test`/`:test-not` already folded into `same`.
;; `last` is `:from-end`, which chooses *which* of a group of equals survives:
;; off (CL's default) keeps the last, on keeps the first. An element outside
;; the `[start, end)` window is neither dropped nor compared against.
(module %internal (pub defun seq-dedup-core<I,A> ((it I) (same (fn (A A) bool))
                            (start Option<int>) (end Option<int>) (last bool))
    Vector<A>
  (:where (Iter I (Item A)))
  (let ((buf (the Vector<A> (Vector::new))) (out (the Vector<A> (Vector::new))) (i 0))
    (progn
      (doiter (x it) (push buf x))
      (while (< i (len buf))
        (let ((x (get buf i)))
          (progn
            (if (%internal::seq-in-bounds i start end)
                (let ((dup false) (j (if last 0 (+ i 1))) (stop (if last i (len buf))))
                  (progn
                    (while (< j stop)
                      (progn
                        (when (if (%internal::seq-in-bounds j start end) (same x (get buf j)) false)
                          (setf dup true))
                        (setf j (+ j 1))
                        ()))
                    (if dup () (push out x))
                    ()))
                (progn (push out x) ()))
            (setf i (+ i 1))
            ())))
      out))))

;; Non-destructive insertion sort, stable: the inner shift uses strict `cmp`,
;; so elements equal under `cmp` keep their input order. `proj` is `:key`,
;; already defaulted to the identity by the caller — CL compares the
;; projections, not the elements.
(module %internal (pub defun seq-sort-core<I,A> ((it I) (cmp (fn (A A) bool)) (proj (fn (A) A))) Vector<A>
  (:where (Iter I (Item A)))
  (let ((out (the Vector<A> (Vector::new))))
    (doiter (x it)
      (let ((j (len out)))
        (push out x)
        (while (if (> j 0) (cmp (proj x) (proj (get out (- j 1)))) false)
          (set out j (get out (- j 1)))
          (setf j (- j 1)))
        (set out j x)))
    out)))

(module seq
(pub defun find-if<I,A> ((it I) (pred (fn (A) bool))
                     &key (key (fn (A) A)) (start int) (end int) (from-end bool))
    Option<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-find-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (pred (proj y)) false))
      (std::%internal::seq-flag from-end))))
(pub defun position-if<I,A> ((it I) (pred (fn (A) bool))
                         &key (key (fn (A) A)) (start int) (end int) (from-end bool))
    Option<int>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-position-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (pred (proj y)) false))
      (std::%internal::seq-flag from-end))))
(pub defun position-if-not<I,A> ((it I) (pred (fn (A) bool))
                             &key (key (fn (A) A)) (start int) (end int) (from-end bool))
    Option<int>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-position-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (not (pred (proj y))) false))
      (std::%internal::seq-flag from-end))))
(pub defun count-if<I,A> ((it I) (pred (fn (A) bool))
                      &key (key (fn (A) A)) (start int) (end int))
    int
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-count-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (pred (proj y)) false)))))
(pub defun remove-if<I,A> ((it I) (pred (fn (A) bool))
                       &key (key (fn (A) A)) (start int) (end int) (from-end bool) (count int))
    Vector<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-edit-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (pred (proj y)) false))
      (lambda ((y A)) Option<A> (Option::None))
      (std::%internal::seq-limit count) (std::%internal::seq-flag from-end)))))
;; `cons-cell<A,B>`: a generic 2-field product, needed below purely because
;; typelisp has no built-in tuple syntax. Named and shaped after Lisp's own
;; convention for storing two values — a cons cell, `car`/`cdr` — rather
;; than an arbitrary `first`/`second` struct; unlike the built-in `Sexpr`
;; `Cons` (whose `car`/`cdr` are each dynamically, independently typed —
;; see the note on `Sexpr` deliberately having no `Iter` impl, just below),
;; `cons-cell<A,B>`'s `car`/`cdr` are the type parameters `A`/`B`, fixed
;; once per instantiation — sound to build generically the same way
;; `Vector<T>`/`vector-iter<T>` are. `HashTable<K,V>::entries`
;; (`HashTable`'s definition (`typeck::builtins`)) yields a `Vector<cons-cell<K,V>>` of `(key
;; . value)` pairs.
(module sexpr
(pub defstruct cons-cell<A,B> (pub car A) (pub cdr B)))

;; `cons`/`car`/`cdr`: the generic pair API (Symbol/Sexpr redesign Phase 4b).
;; `cons` builds a `cons-cell<A,B>`; `car`/`cdr` are `cons-cell`'s own
;; field-accessor methods (a `defstruct` generates `(car p)`/`(cdr p)` for its
;; `car`/`cdr` fields — no free `defun` needed, and a receiver-typed method is
;; what lets `(car p)` project a *statically typed* `A`). `cons` is a free
;; `defun` (not just the `cons-cell::new` constructor) so it reads like Lisp and
;; can be passed as a value. The `Sexpr` cons cell — a heterogeneous, dynamically
;; typed list node — is a different thing entirely, built/walked through the
;; `sexpr-*` island layer (`sexpr-cons`/`sexpr-car`/`sexpr-cdr`), never this
;; pair. Mutate a pair field with `(setf p::car v)`.
(module sexpr
(pub defun cons<A,B> ((a A) (b B)) cons-cell<A,B> (make-instance 'cons-cell :car a :cdr b)))

;; CL's 2-argument `floor`/`ceiling`/`round`/`truncate` (`(floor 7 2) => 3,
;; 1`): a division that reports both quotient and remainder. CL returns them
;; as two values; typelisp has no multiple-value mechanism (`docs/dev/
;; cl-missing-classes-and-methods.md` §3.4), but `cons`/`car`/`cdr` just
;; above are already a *generic, statically-typed* pair (`cons-cell<A,B>`,
;; not a homogeneous list), so the two results fit it directly with no new
;; mechanism: `(car (floor-div x y))`/`(cdr (floor-div x y))`. Named `*-div`
;; rather than reusing `floor` etc. outright because a method dispatches
;; on receiver *type*, not arity — one name can't hold both the existing
;; unary rounding method and a binary one on the same receiver type.
;;
;; Only `floor-div` touches a primitive directly (the already-floored `mod`
;; builtin/method); the other three are built from it: `ceiling-div` bumps
;; the quotient by one whenever the division isn't exact (the real quotient
;; always lies in `[fq, fq+1)`, regardless of either operand's sign, so
;; `fq+1` is always the correct other candidate); `round-div` picks whichever
;; of `fq`/`fq+1` is nearer by comparing `|2*remainder|` to `|b|` (sign-
;; agnostic since `floor-div`'s remainder always shares `b`'s sign), breaking
;; an exact tie toward the even quotient (CL's round-half-to-even, as the
;; unary `round` also does); `truncate-div` doesn't share `floor-div`'s
;; helper since it needs the opposite (truncated) remainder, already
;; available as `rem`.
;; --- int ---
(impl int
  (pub defmethod floor-div (self (b int)) cons-cell<int,int>
    (let ((r (mod self b))) (cons (truncate (- self r) b) r)))
  (pub defmethod truncate-div (self (b int)) cons-cell<int,int>
    (cons (truncate self b) (rem self b)))
  (pub defmethod ceiling-div (self (b int)) cons-cell<int,int>
    (let ((fd (floor-div self b)))
      (if (= (cdr fd) 0) fd
          (let ((q (+ (car fd) 1))) (cons q (- self (* q b)))))))
  (pub defmethod round-div (self (b int)) cons-cell<int,int>
    (let ((fd (floor-div self b)))
      (let ((fq (car fd)) (fr (cdr fd)))
        (let ((afr2 (abs (* fr 2))) (ab (abs b)))
          (if (< afr2 ab) fd
              (if (> afr2 ab) (let ((q (+ fq 1))) (cons q (- self (* q b))))
                  (if (= (mod fq 2) 0) fd
                      (let ((q (+ fq 1))) (cons q (- self (* q b))))))))))))

;; --- i32 ---
(impl i32
  (pub defmethod floor-div (self (b i32)) cons-cell<i32,i32>
    (let ((r (mod self b))) (cons (/ (- self r) b) r)))
  (pub defmethod truncate-div (self (b i32)) cons-cell<i32,i32>
    (cons (/ self b) (rem self b)))
  (pub defmethod ceiling-div (self (b i32)) cons-cell<i32,i32>
    (let ((fd (floor-div self b)))
      (if (= (cdr fd) 0) fd
          (let ((q (+ (car fd) 1))) (cons q (- self (* q b)))))))
  (pub defmethod round-div (self (b i32)) cons-cell<i32,i32>
    (let ((fd (floor-div self b)))
      (let ((fq (car fd)) (fr (cdr fd)))
        (let ((afr2 (abs (* fr 2))) (ab (abs b)))
          (if (< afr2 ab) fd
              (if (> afr2 ab) (let ((q (+ fq 1))) (cons q (- self (* q b))))
                  (if (= (mod fq 2) 0) fd
                      (let ((q (+ fq 1))) (cons q (- self (* q b))))))))))))

;; --- f64 ---
(impl f64
  (pub defmethod floor-div (self (b f64)) cons-cell<f64,f64>
    (let ((r (mod self b))) (cons (/ (- self r) b) r)))
  (pub defmethod truncate-div (self (b f64)) cons-cell<f64,f64>
    (cons (truncate (/ self b)) (rem self b)))
  (pub defmethod ceiling-div (self (b f64)) cons-cell<f64,f64>
    (let ((fd (floor-div self b)))
      (if (= (cdr fd) 0.0) fd
          (let ((q (+ (car fd) 1.0))) (cons q (- self (* q b)))))))
  (pub defmethod round-div (self (b f64)) cons-cell<f64,f64>
    (let ((fd (floor-div self b)))
      (let ((fq (car fd)) (fr (cdr fd)))
        (let ((afr2 (abs (* fr 2.0))) (ab (abs b)))
          (if (< afr2 ab) fd
              (if (> afr2 ab) (let ((q (+ fq 1.0))) (cons q (- self (* q b))))
                  (if (= (mod fq 2.0) 0.0) fd
                      (let ((q (+ fq 1.0))) (cons q (- self (* q b))))))))))))

;; --- ratio --- CL's rounding of a rational: the unary `floor`/`ceiling`/
;; `truncate`/`round` answer the integer (CL's first value), the `*-div`
;; forms the integer quotient and the `ratio` remainder, and the `f`-prefixed
;; ones the same integer as an `f64`. Every one is exact: the quotient comes
;; from `ratio->int` (truncation toward zero), never from a float, and
;; `round` breaks a tie toward the even integer as CL does.
(impl ratio
  (pub defmethod truncate (self) int (ratio->int self))
  (pub defmethod floor (self) int
    (let ((q (ratio->int self))) (if (< self (int->ratio q)) (- q 1) q)))
  (pub defmethod ceiling (self) int
    (let ((q (ratio->int self))) (if (> self (int->ratio q)) (+ q 1) q)))
  (pub defmethod round (self) int
    (let* ((q (floor self)) (twice (* (- self (int->ratio q)) (int->ratio 2))))
      (if (< twice (int->ratio 1)) q
          (if (> twice (int->ratio 1)) (+ q 1)
              (if (= (mod q 2) 0) q (+ q 1))))))
  (pub defmethod ffloor (self) f64 (int->float (floor self)))
  (pub defmethod fceiling (self) f64 (int->float (ceiling self)))
  (pub defmethod ftruncate (self) f64 (int->float (truncate self)))
  (pub defmethod fround (self) f64 (int->float (round self)))
  (pub defmethod floor-div (self (b ratio)) cons-cell<int,ratio>
    (let ((q (floor (/ self b)))) (cons q (- self (* b (int->ratio q))))))
  (pub defmethod ceiling-div (self (b ratio)) cons-cell<int,ratio>
    (let ((q (ceiling (/ self b)))) (cons q (- self (* b (int->ratio q))))))
  (pub defmethod truncate-div (self (b ratio)) cons-cell<int,ratio>
    (let ((q (truncate (/ self b)))) (cons q (- self (* b (int->ratio q))))))
  (pub defmethod round-div (self (b ratio)) cons-cell<int,ratio>
    (let ((q (round (/ self b)))) (cons q (- self (* b (int->ratio q)))))))
;; --- rational --- the same, on the value as a `ratio`.
(impl rational
  (pub defmethod truncate (self) int (rational->int self))
  (pub defmethod floor (self) int (floor (rational->ratio self)))
  (pub defmethod ceiling (self) int (ceiling (rational->ratio self)))
  (pub defmethod round (self) int (round (rational->ratio self)))
  (pub defmethod ffloor (self) f64 (ffloor (rational->ratio self)))
  (pub defmethod fceiling (self) f64 (fceiling (rational->ratio self)))
  (pub defmethod ftruncate (self) f64 (ftruncate (rational->ratio self)))
  (pub defmethod fround (self) f64 (fround (rational->ratio self)))
  (pub defmethod floor-div (self (b rational)) cons-cell<int,rational>
    (let ((q (floor (/ self b)))) (cons q (- self (* b q)))))
  (pub defmethod ceiling-div (self (b rational)) cons-cell<int,rational>
    (let ((q (ceiling (/ self b)))) (cons q (- self (* b q)))))
  (pub defmethod truncate-div (self (b rational)) cons-cell<int,rational>
    (let ((q (truncate (/ self b)))) (cons q (- self (* b q)))))
  (pub defmethod round-div (self (b rational)) cons-cell<int,rational>
    (let ((q (round (/ self b)))) (cons q (- self (* b q))))))
;; --- int --- CL's two-argument `floor`/`ceiling`/`round` (and `truncate`,
;; the builtin they are built on): the integer quotient, CL's first value.
;; `/` on two `int`s is CL's `/`, a `rational`. The divisor is required — a
;; method's name is one signature, and `truncate`'s is the builtin's.
;; `floor` subtracts the floored remainder first, so the division is exact;
;; `ceiling` is one more unless that division was exact; `round` takes the
;; nearer of the two, the even one on a tie, as CL does.
(impl int
  (pub defmethod floor (self (b int)) int (truncate (- self (mod self b)) b))
  (pub defmethod ceiling (self (b int)) int
    (let ((f (floor self b))) (if (= (* f b) self) f (+ f 1))))
  (pub defmethod round (self (b int)) int
    (let* ((f (floor self b)) (r2 (abs (* (- self (* f b)) 2))) (ab (abs b)))
      (if (< r2 ab) f
          (if (> r2 ab) (+ f 1)
              (if (= (mod f 2) 0) f (+ f 1)))))))

;; `Sexpr` deliberately has **no** `Iter` impl: `Iter`'s `Item` must be one
;; fixed type per impl (`vector-iter<T>`'s `Item` is `T`, `hashtable-
;; iter<K,V>`'s is `cons-cell<K,V>`, both parameters fixed once per
;; instantiation) — but a `Sexpr` list has no such parameter. Each `Sexpr` cons
;; cell's `car` is independently, dynamically typed (`(1 "a" foo)` is a
;; perfectly ordinary list), so there is no single, correct `Item` to
;; declare; `Item = Sexpr` would type-check but throws away exactly the
;; static type information `Iter`/`doiter` exist to provide. `Sexpr` recursion
;; through the `sexpr-*` layer (`sexpr-consp`/`sexpr-car`/`sexpr-cdr`) is the
;; correct way to walk a `Sexpr` list.

;; `HashTable<K,V>` iteration. (Its `get`/`set`/`remove` are further down,
;; with `Hash` — they need the key type's own `sxhash` and `equal`, so they
;; cannot be written before the trait that supplies them.)
;;
;; `keys`/`values`/`entries` are Rust builtins (`HashTable`'s definition (`typeck::builtins`),
;; `eval_builtin_method`'s `"hashtable"` arm) — a `HashMap` has no stable,
;; resumable cursor the way `Vector<T>`'s index does, so each call snapshots
;; the table's current contents into a fresh `Vector`, the same "iterating
;; over a snapshot" trade-off `vector-iter<T>` itself already makes for
;; `Vector<T>` (mutating the source table mid-iteration is simply not
;; observed, unlike `vector-iter<T>`'s shared reference). `hashtable-iter<K,V>`
;; reuses `vector-iter<T>`'s exact cursor logic over that snapshot rather
;; than duplicating it.
(module collections
(pub defstruct hashtable-iter<K,V> (snapshot Vector<cons-cell<K,V>>) (pos int))
(impl<K,V> Iter hashtable-iter<K,V>
  (:type Item cons-cell<K,V>)
  (defmethod next (self) Option<cons-cell<K,V>>
    (if (< self::pos (len self::snapshot))
        (let ((e (get self::snapshot self::pos)))
          (setf self::pos (+ self::pos 1))
          (Option::Some e))
        (Option::None))))
(impl<K,V> HashTable<K,V>
  (pub defmethod iter (self) hashtable-iter<K,V> (make-instance 'hashtable-iter :snapshot (entries self) :pos 0))))

;; CL's `maphash` and `hash-table-size`, receiver-first and without the type
;; name in the method name (§1.1 of cl-parity-plan.md) — `(maphash h f)` and
;; `(size h)`, next to the `count` the table already had.
;;
;; `size` is `count`: this table is a Rust `HashMap`, which has no
;; user-visible capacity distinct from its occupancy, and reporting a made-up
;; number would be worse than reporting the real one. CL only promises that
;; `hash-table-size` is a non-negative integer.
(impl<K,V> HashTable<K,V>
  (pub defmethod maphash (self (f (fn (K V) ()))) ()
    "Call `f` on every key/value pair, in no particular order. CL's `maphash`."
    (doiter (e (iter self)) (f (car e) (cdr e))))
  (pub defmethod size (self) int
    "How many entries the table holds. CL's `hash-table-size`, which this
language reports as the occupancy — a Rust `HashMap` has no separate
user-visible capacity."
    (count self)))

;; `Equal`/`Ord`: user-visible equality/ordering *traits*. `Equal` is what
;; `equal` uses: a type that implements it answers `(equal a b)`, and one
;; that does not is refused there. `=` on a type variable bounded by
;; `Equal` is `equal`, and `/=` is its negation. The searches below compare by
;; `eql` unless given `:test`, which is CL's default. `sort` takes an explicit
;; comparator (CL's own required `predicate` argument) instead of an `Ord`
;; bound, so any strict-weak-order function works, not just a type's natural
;; `Ord` impl.
;;
;; `Ord` is Rust's `PartialOrd`, its methods the operators `<` `<=` `>` `>=`,
;; and inherits `Equal` as `PartialOrd: PartialEq` does. Only `<` is left to
;; the implementor; the other three have default bodies. A type whose
;; built-in operators have the trait's signatures needs no body at all.
(module cmp
(pub deftrait Equal ()
  (defmethod equal (self (other Self)) bool))
(pub deftrait Ord (Equal)
  (defmethod < (self (other Self)) bool)
  (defmethod <= (self (other Self)) bool
    "`a<=b` iff not `b<a`."
    (not (< other self)))
  (defmethod > (self (other Self)) bool
    "`a>b` iff `b<a`."
    (< other self))
  (defmethod >= (self (other Self)) bool
    "`a>=b` iff not `a<b`."
    (not (< self other)))))

;; Scalar `Equal` impls. A type whose builtin `equal` method has the trait's
;; signature needs no body: that method is the trait's. The numbers' `equal`
;; is `=`; `string`'s compares the contents, case-sensitively; `char`'s and
;; `bool`'s compare the values. `symbol` has no `equal` of its own, and its
;; `eq` is content equality (symbols are interned). The narrow integer widths
;; and `f32` are further down, with the arithmetic traits.
(impl Equal i32)
(impl Equal f64)
(impl Equal int)
(impl Equal ratio)
(impl Equal rational)
(impl Equal bool)
(impl Equal char)
(impl Equal string)
(impl Equal symbol (defmethod equal (self (other Self)) bool (eq self other)))

;; `Sexpr`'s builtin `equal` is CL's `equal`: conses by structure, strings by
;; content, every other atom by `eql`. A struct inside is compared as CL
;; compares one, by identity, whatever `impl Equal` its type has: the
;; comparison walks values at run time and calls no method.
(impl Equal Sexpr)

;; Rust's `PartialEq` for `Option<T>`/`Result<T,E>`: the same variant, and
;; contents that are `equal` by their own type's `Equal`. A list is an
;; `Option<Sexpr>`, so two lists compare by `Sexpr`'s `equal`.
(impl<T> Equal Option<T> (:where (Equal T))
  (defmethod equal (self (other Self)) bool
    (match self
      ((Some x) (match other ((Some y) (equal x y)) ((None) false)))
      ((None) (is-none other)))))
(impl<T,E> Equal Result<T,E> (:where (Equal T) (Equal E))
  (defmethod equal (self (other Self)) bool
    (match self
      ((Ok x) (match other ((Ok y) (equal x y)) ((Err _) false)))
      ((Err e) (match other ((Ok _) false) ((Err f) (equal e f)))))))

;; Scalar `Ord` impls. Every scalar here has the four built-in comparison
;; operators (code-point order for `char`, lexicographic for `string`), and
;; they are the trait's methods. `bool`/`symbol` carry no meaningful
;; order, so no `Ord` for them. Each also needs its `Equal` impl above, since
;; `Ord` inherits `Equal`.
(impl Ord i32)
(impl Ord f64)
(impl Ord int)
(impl Ord ratio)
(impl Ord rational)
(impl Ord char)
(impl Ord string)

;; The other integer widths and `f32`.
(impl Equal i8)
(impl Equal i16)
(impl Equal u8)
(impl Equal u16)
(impl Equal u32)
(impl Equal f32)

(impl Ord i8)
(impl Ord i16)
(impl Ord u8)
(impl Ord u16)
(impl Ord u32)
(impl Ord f32)

;; ---------------------------------------------------------------------
;; `Hash` — CL's `sxhash`, as a trait.
;;
;; CL states the contract as an implication: `(equal x y)` implies
;; `(= (sxhash x) (sxhash y))`. Making it a trait with `Equal` as its supertrait
;; says the same thing in this language's own terms — a type that can be
;; hashed is a type whose values can be compared, and `sxhash` must agree
;; with that comparison. The reverse does not hold: two different values may
;; share a hash, and any user impl has to be written on that understanding.
;;
;; Results are non-negative and fit in 30 bits — CL calls the result a
;; *fixnum*, and staying well inside one keeps a hash usable as an index
;; without a sign check and cheap to combine.
;; `sxhash` is declared without a docstring on purpose: a lone trailing
;; string in a trait method is the *default body's* return value, not a
;; docstring (`take_leading_docstring`'s rule), and this method has no
;; default body. Its contract is the paragraph above.
(module hash
(pub deftrait Hash (Equal)
  (defmethod sxhash (self) int))

;; The mask that keeps a hash non-negative and fixnum-sized: 2^30-1.
(pub defconstant (*sxhash-mask* int) 1073741823))

;; FNV-1a over a string's code points, written in typelisp rather than Rust:
;; it is pure arithmetic on values the language already has, which is the
;; side of the Rust-builtin policy line it falls on.
;;
;; The **32-bit** variant, deliberately, and exactly: `u32` arithmetic is
;; arithmetic modulo 2^32 (`docs/ja/reference/functions/numbers.md` §1), which is the ring FNV-32
;; is defined over — so `h * prime` here *is* FNV-32's step, with no masking
;; to arrange it. The running hash has to stay `u32`: in `int` it would never
;; wrap, and would grow by the prime's 24 bits with every character. Each
;; code point is folded in through its low 32 bits, which is all of it (a
;; Unicode scalar value fits 21). The final `*sxhash-mask*` is what makes the
;; result the non-negative 30-bit fixnum `Hash`'s contract promises.
(module %internal (pub defconstant (*fnv-offset-basis* u32) 2166136261))
(module %internal (pub defconstant (*fnv-prime* u32) 16777619))

(module hash
(pub defun sxhash-string ((s string)) int
  "FNV-1a over `s`'s code points — the hash `string`'s `Hash` impl uses."
  (let ((h std::%internal::*fnv-offset-basis*) (i 0) (n (length s)))
    (progn
      (while (< i n)
        (progn
          (setf h (* (logxor h (as u32 (char->int (ref s i)))) std::%internal::*fnv-prime*))
          (setf i (+ i 1))))
      (logand (as int h) *sxhash-mask*))))

(impl Hash int    (defmethod sxhash (self) int (logand self *sxhash-mask*)))
(impl Hash i32    (defmethod sxhash (self) int (logand (as int self) *sxhash-mask*)))
(impl Hash i8     (defmethod sxhash (self) int (logand (as int self) *sxhash-mask*)))
(impl Hash i16    (defmethod sxhash (self) int (logand (as int self) *sxhash-mask*)))
(impl Hash u8     (defmethod sxhash (self) int (logand (as int self) *sxhash-mask*)))
(impl Hash u16    (defmethod sxhash (self) int (logand (as int self) *sxhash-mask*)))
(impl Hash u32    (defmethod sxhash (self) int (logand (as int self) *sxhash-mask*)))
(impl Hash bool   (defmethod sxhash (self) int (if self 1231 1237)))
(impl Hash char   (defmethod sxhash (self) int (char->int self)))
(impl Hash string (defmethod sxhash (self) int (sxhash-string self)))
(impl Hash symbol (defmethod sxhash (self) int (sxhash-string (symbol->string self))))
(impl Hash ratio  (defmethod sxhash (self) int
  (logand (+ (* 31 (sxhash (numerator self))) (sxhash (denominator self))) *sxhash-mask*)))
(impl Hash rational (defmethod sxhash (self) int
  (logand (+ (* 31 (sxhash (numerator self))) (sxhash (denominator self))) *sxhash-mask*))))

;; ---------------------------------------------------------------------------
;; `HashTable<K,V>`'s lookup, insert and delete — cl-parity-plan.md Phase 6a.
;;
;; A table hashes and compares its keys with the two functions it was made
;; with, which `:test` chose: `(HashTable::new :test 'equal)` is
;; `(%internal::hashtable-equal)` (`typeck::path_call`), and so on for `eq`,
;; `eql` (the default) and `equalp`. Only `equal`'s needs the key type's own
;; methods — `sxhash`, and `Equal`'s `equal` reached through `Hash`'s
;; supertrait — and asks for them where the table is made. The other three
;; hash with the runtime's hashes that agree with their test.
;;
;; What the layer below answers is the part that needs no opinion about keys:
;; `bucket-count`/`bucket-key`/`bucket-value` read the entries that share one
;; hash, and `bucket-put`/`bucket-delete` write them
;; (`HashTable`'s definition (`typeck::builtins`)). A table's contract — two
;; keys its test calls the same have the same hash — is exactly what makes
;; one bucket the right and only place to look.
(module %internal
(pub defun hashtable-eq<K,V> () HashTable<K,V>
  (HashTable::new (lambda ((k K)) int (sxhash-eq k)) (lambda ((a K) (b K)) bool (eq a b))))
(pub defun hashtable-eql<K,V> () HashTable<K,V>
  (HashTable::new (lambda ((k K)) int (sxhash-eql k)) (lambda ((a K) (b K)) bool (eql a b))))
(pub defun hashtable-equal<K,V> () HashTable<K,V>
  (:where (Hash K))
  (HashTable::new (lambda ((k K)) int (sxhash k)) (lambda ((a K) (b K)) bool (equal a b))))
(pub defun hashtable-equalp<K,V> () HashTable<K,V>
  (HashTable::new (lambda ((k K)) int (sxhash-equalp k)) (lambda ((a K) (b K)) bool (equalp a b))))
(pub defun hashtable-bucket-index<K,V> ((self HashTable<K,V>) (h int) (k K)) int
  "Where `k` sits in `h`'s bucket, or -1 when it is not there."
  (let ((same (test-function self)) (n (bucket-count self h)) (i 0) (found -1))
    (progn
      (while (if (< found 0) (< i n) false)
        (progn
          (when (same (bucket-key self h i) k) (setf found i))
          (setf i (+ i 1))))
      found))))

(impl<K,V> HashTable<K,V>
  (pub defmethod get (self (k K)) Option<V>
    "The value `k` maps to, or `None`. CL's `gethash`."
    (let* ((hash (hash-function self)) (h (hash k)) (i (%internal::hashtable-bucket-index self h k)))
      (if (< i 0) (Option::None) (Option::Some (bucket-value self h i)))))
  (pub defmethod set (self (k K) (v V)) ()
    "Maps `k` to `v`, replacing whatever it mapped to before. CL's
   `(setf (gethash k table) v)`."
    (let* ((hash (hash-function self)) (h (hash k)) (i (%internal::hashtable-bucket-index self h k)))
      (bucket-put self h (if (< i 0) (bucket-count self h) i) k v)))
  (pub defmethod remove (self (k K)) Option<V>
    "Removes `k` and answers the value it held, or `None`. CL's `remhash`
   answers a boolean; answering the value says that and more."
    (let* ((hash (hash-function self)) (h (hash k)) (i (%internal::hashtable-bucket-index self h k)))
      (if (< i 0)
          (Option::None)
          (let ((v (bucket-value self h i)))
            (progn (bucket-delete self h i) (Option::Some v)))))))

;; ---------------------------------------------------------------------
;; The arithmetic traits.
;;
;; These exist for *generic* code. A call whose receiver type is known
;; goes on using the built-in operators, which lower to single LLVM
;; instructions and are not touched here. What was missing is the other
;; case: a `defun` whose parameter is a type variable had no way to ask
;; that the variable be a type you can add, so no generic function could
;; add two of its own arguments.
;;
;; The methods are the operators themselves: `Add` declares `+`, and a
;; primitive type's impl has no body, since its built-in `+` already has
;; the trait's signature and is the trait's method (as with `Equal`). On a
;; receiver whose type is a `where`-bounded type variable, `(+ a b)`
;; resolves to the bound's `+` (`typeck::bounds`).
;;
;; There is no `Neg`: `(- x)` desugars to `(- (- x x) x)`
;; (`check_unary_negate_or_invert`), so negation on a type variable needs
;; `Sub` and nothing more.
(module ops
(pub deftrait Add ()
  (defmethod + (self (other Self)) Self))
(pub deftrait Sub ()
  (defmethod - (self (other Self)) Self))
(pub deftrait Mul ()
  (defmethod * (self (other Self)) Self))
;; `Div` names its result type: CL's `/` on two integers is a `rational`, so
;; `int`'s `Output` is `rational` while every other number divides into
;; itself. The others name it `Self`'s own type.
(pub deftrait Div ()
  (:type Output)
  (defmethod / (self (other Self)) Output))
(pub deftrait Rem ()
  (defmethod rem (self (other Self)) Self))
;; The bitwise catalog.
(pub deftrait Bits ()
  (defmethod logand (self (other Self)) Self)
  (defmethod logior (self (other Self)) Self)
  (defmethod logxor (self (other Self)) Self)
  (defmethod lognot (self) Self)
  ;; `ash` is the only member whose second parameter is not `Self`: a shift
  ;; distance measures bits, so the receiver's width and signedness have
  ;; nothing to say about it. Positive is left, negative is right.
  (defmethod ash (self (count int)) Self))
;; What "a number" means as a bound: arithmetic and an ordering, with no
;; methods of its own — a name for the conjunction, so `(:where (Number T))`
;; says in one bound what five would. `Div` is not among them: its `Output`
;; differs between the numbers (an `int` divides into a `rational`), and a
;; supertrait must pin every associated type. Generic code that divides adds
;; `(Div T)`, or `(Div T (Output T))` to divide within `T`.
(pub deftrait Number (Add Sub Mul Rem Ord)))

;; `mod`/`rem` for `f32`, the same bodies `f64`'s above carry — floored for
;; `mod`, truncated for `rem`. The integer widths get both from the built-in
;; table.
(impl f32
  (pub defmethod mod (self (b f32)) f32 (- self (* b (floor (/ self b)))))
  (pub defmethod rem (self (b f32)) f32 (- self (* b (truncate (/ self b))))))

;; The impls. A primitive type's built-in operator is the trait's method.
(impl Add i32)
(impl Add i8)
(impl Add i16)
(impl Add u8)
(impl Add u16)
(impl Add u32)
(impl Add f64)
(impl Add f32)
(impl Add int)
(impl Add ratio)
(impl Add rational)

(impl Sub i32)
(impl Sub i8)
(impl Sub i16)
(impl Sub u8)
(impl Sub u16)
(impl Sub u32)
(impl Sub f64)
(impl Sub f32)
(impl Sub int)
(impl Sub ratio)
(impl Sub rational)

(impl Mul i32)
(impl Mul i8)
(impl Mul i16)
(impl Mul u8)
(impl Mul u16)
(impl Mul u32)
(impl Mul f64)
(impl Mul f32)
(impl Mul int)
(impl Mul ratio)
(impl Mul rational)

(impl Div i32 (:type Output i32))
(impl Div i8 (:type Output i8))
(impl Div i16 (:type Output i16))
(impl Div u8 (:type Output u8))
(impl Div u16 (:type Output u16))
(impl Div u32 (:type Output u32))
(impl Div f64 (:type Output f64))
(impl Div f32 (:type Output f32))
(impl Div int (:type Output rational))
(impl Div ratio (:type Output ratio))
(impl Div rational (:type Output rational))

(impl Rem i32)
(impl Rem i8)
(impl Rem i16)
(impl Rem u8)
(impl Rem u16)
(impl Rem u32)
(impl Rem f64)
(impl Rem f32)
(impl Rem int)
(impl Rem ratio)
(impl Rem rational)

(impl Bits i32)
(impl Bits i8)
(impl Bits i16)
(impl Bits u8)
(impl Bits u16)
(impl Bits u32)
(impl Bits int)

;; `Number` has no methods, so its impls are the bare conjunction: this
;; type has all five.
(impl Number i32)
(impl Number i8)
(impl Number i16)
(impl Number u8)
(impl Number u16)
(impl Number u32)
(impl Number f64)
(impl Number f32)
(impl Number int)
(impl Number ratio)
(impl Number rational)

;; CL's byte-specifier mini-API (CLHS 22.1.3): `(byte size position)` builds
;; an opaque specifier consumed by `ldb`/`dpb`/`mask-field`/`deposit-field`/
;; `ldb-test`. No dedicated struct type is worth introducing for two `i32`s —
;; `cons-cell<i32,i32>` (the generic pair already used throughout this file,
;; e.g. `floor-div` above) *is* the byte specifier: `car` the size, `cdr` the
;; position. A size and a position are counts of bits, so both are `i32`
;; whatever width the integer being taken apart happens to be.
;;
;; **The integer comes first, unlike CL.** CL writes `(ldb bytespec integer)`,
;; which in this language would put the *specifier* in the receiver slot —
;; and a specifier's type is `cons-cell<i32,i32>` no matter what it is
;; applied to, so a single-dispatch method keyed on it could serve exactly
;; one integer type and `ldb` was stuck at `i32` for as long as that order
;; held. Every other bit operation here already reads `(op integer ...)`
;; (`(logand a b)`, `(ash x count)`, `(lognot x)`); `ldb` and `logbitp` were
;; the two that did not, and they now do. The other operands keep CL's
;; relative order, so `(dpb newbyte spec n)` becomes `(dpb n newbyte spec)`.
;;
;; These are generic free functions rather than one method per width:
;; the bodies below are identical text at every width, so eight copies of
;; each of five definitions would be forty definitions saying one thing.
(impl cons-cell<int,int>
  (pub defmethod byte-size (self) int (car self))
  (pub defmethod byte-position (self) int (cdr self)))
(module num
(pub defun byte ((size int) (position int)) cons-cell<int,int> (cons size position)))

;; The low `size` bits set, in `sample`'s own type.
;;
;; Written from `sample` rather than from a literal because a literal has to
;; have a type, and there is no way to spell "1 of type T" for an open `T`.
;; `(logxor sample sample)` is `T`'s zero whatever `T` is, its complement is
;; all ones, and shifting those left by `size` and complementing again leaves
;; exactly the low `size` bits. At a width where `size` reaches the width
;; itself the shift is `0` (`ash` past the width) and the complement is the
;; whole word, which is the right answer there too.
(module %internal (pub defun bits-mask<T> ((sample T) (size int)) T
  (:where (Bits T))
  (lognot (ash (lognot (logxor sample sample)) size))))

;; `(ldb integer bytespec)`: extract the `size`-bit field starting at
;; `position`, right-justified.
(module num
(pub defun ldb<T> ((n T) (spec cons-cell<int,int>)) T
  (:where (Bits T))
  (logand (ash n (* -1 (byte-position spec))) (std::%internal::bits-mask n (byte-size spec))))
;; `(ldb-test integer bytespec)`: does that field have any 1 bits?
(pub defun ldb-test<T> ((n T) (spec cons-cell<int,int>)) bool
  (:where (Bits T) (Equal T))
  (not (equal (ldb n spec) (logxor n n))))
;; `(mask-field integer bytespec)`: like `ldb`, but left in place rather than
;; right-justified.
(pub defun mask-field<T> ((n T) (spec cons-cell<int,int>)) T
  (:where (Bits T))
  (logand n (ash (std::%internal::bits-mask n (byte-size spec)) (byte-position spec))))
;; `(dpb integer newbyte bytespec)`: deposit `newbyte`'s low `size` bits into
;; that field of `integer`, leaving every other bit of `integer` untouched.
(pub defun dpb<T> ((n T) (newbyte T) (spec cons-cell<int,int>)) T
  (:where (Bits T))
  (let ((mask (ash (std::%internal::bits-mask n (byte-size spec)) (byte-position spec))))
    (logior (logand n (lognot mask))
            (logand (ash newbyte (byte-position spec)) mask))))
;; `(deposit-field integer newbyte bytespec)`: like `dpb`, but `newbyte` is
;; already positioned (only its bits inside the field matter) rather than
;; right-justified.
(pub defun deposit-field<T> ((n T) (newbyte T) (spec cons-cell<int,int>)) T
  (:where (Bits T))
  (let ((mask (ash (std::%internal::bits-mask n (byte-size spec)) (byte-position spec))))
    (logior (logand n (lognot mask)) (logand newbyte mask))))

;; `(boole op a b)`: CL's 16-way generic bitwise-op selector. `op` is one of
;; the 16 `boole-*` constants below (an `i32` code, not a keyword — this
;; language has no keyword-symbol type for CL's `boole-and` etc to be).
;; `op` stays first, unlike the byte-specifier family above: a free function
;; dispatches on nothing, so there is no receiver slot to compete for and
;; CL's own order costs nothing to keep.
(pub defconstant (boole-clr int) 0 "boole: always 0.")
(pub defconstant (boole-set int) 1 "boole: always -1 (all bits set).")
(pub defconstant (boole-1 int) 2 "boole: a, unchanged.")
(pub defconstant (boole-2 int) 3 "boole: b, unchanged.")
(pub defconstant (boole-c1 int) 4 "boole: (lognot a).")
(pub defconstant (boole-c2 int) 5 "boole: (lognot b).")
(pub defconstant (boole-and int) 6 "boole: (logand a b).")
(pub defconstant (boole-ior int) 7 "boole: (logior a b).")
(pub defconstant (boole-xor int) 8 "boole: (logxor a b).")
(pub defconstant (boole-eqv int) 9 "boole: (logeqv a b).")
(pub defconstant (boole-nand int) 10 "boole: (lognand a b).")
(pub defconstant (boole-nor int) 11 "boole: (lognor a b).")
(pub defconstant (boole-andc1 int) 12 "boole: (logandc1 a b).")
(pub defconstant (boole-andc2 int) 13 "boole: (logandc2 a b).")
(pub defconstant (boole-orc1 int) 14 "boole: (logorc1 a b).")
(pub defconstant (boole-orc2 int) 15 "boole: (logorc2 a b).")
;; The sixteen are written in `Bits` operations rather than in the derived
;; `logeqv`/`lognand`/... methods: those are defined per type earlier in this
;; file and only for `i32`/`int`, so reaching for them would have pinned
;; `boole` to the same two types the byte-specifier family just escaped.
;; `boole-clr`/`boole-set` need `T`'s zero and all-ones, which come from the
;; operand the same way `bits-mask` gets them.
(pub defun boole<T> ((op int) (a T) (b T)) T
  (:where (Bits T))
  (if (= op boole-clr) (logxor a a)
  (if (= op boole-set) (lognot (logxor a a))
  (if (= op boole-1) a
  (if (= op boole-2) b
  (if (= op boole-c1) (lognot a)
  (if (= op boole-c2) (lognot b)
  (if (= op boole-and) (logand a b)
  (if (= op boole-ior) (logior a b)
  (if (= op boole-xor) (logxor a b)
  (if (= op boole-eqv) (lognot (logxor a b))
  (if (= op boole-nand) (lognot (logand a b))
  (if (= op boole-nor) (lognot (logior a b))
  (if (= op boole-andc1) (logand (lognot a) b)
  (if (= op boole-andc2) (logand a (lognot b))
  (if (= op boole-orc1) (logior (lognot a) b)
  (if (= op boole-orc2) (logior a (lognot b))
      (panic "boole: unknown op code")))))))))))))))))))

;; `cons-cell<A,B>`'s Equal/Ord: recursive (structural) comparison. The field
;; comparisons go through the methods' own `where` bounds — checked as
;; diagnostics-only `TraitCall`s while `A`/`B` are open, then resolved to the
;; field types' real `equal`/`<` when the owner monomorphizes (nesting,
;; e.g. `cons-cell<cons-cell<i32,i32>,i32>`, just recurses one level per
;; instantiation). Note the bound names must be the *owner's* declared type
;; parameters (`A`/`B`, exactly as written on the `defstruct`) — a method's
;; signature can only be generic through them.
(impl<A,B> Equal cons-cell<A,B> (:where (Equal A) (Equal B))
  (defmethod equal (self (other Self)) bool
    (if (equal self::car other::car)
        (equal self::cdr other::cdr)
        false)))

;; Ord: lexicographic, `car` first, then `cdr`. The double-`<` form (car
;; strictly less → true; car strictly greater → false; otherwise cars are
;; equivalent, compare cdrs) keeps `<`'s own body free of any appeal to
;; equality, so the recursion needs `(Ord A)`/`(Ord B)` and nothing more.
;; `Ord` inheriting `Equal` does oblige the *impl as a whole* to have an
;; `impl Equal cons-cell<A,B>` — which is right above.
;; `<=`/`>`/`>=` come from `Ord`'s default bodies.
(impl<A,B> Ord cons-cell<A,B> (:where (Ord A) (Ord B))
  (defmethod < (self (other Self)) bool
    (if (< self::car other::car)
        true
        (if (< other::car self::car)
            false
            (< self::cdr other::cdr)))))

;; The `Error` trait — what every error type implements, modeled on Rust's
;; `std::error::Error`. `Error` is a *trait*, never a type: there is no
;; general-purpose concrete error value in this language. Each fallible
;; built-in returns its own concrete type (`ParseIntError`/`ParseFloatError`/
;; `ReadError`/`EvalError`, `registry::builtin_error_defs`), a user's error
;; type is an ordinary `defstruct`/`defenum`, and code that must hold any of
;; them uniformly writes `Result<T, :dyn Error>` — the counterpart of Rust's
;; `Box<dyn Error>`. Types and traits share one name space per module
;; (`typeck::define`), which is exactly why the concrete
;; types could not also be called `Error`.
;;
;; `source` is Rust's `Error::source`: the error this one wraps, or `None` at
;; the root of the chain. Its return type mentions a trait object of the very
;; trait being declared, which is why `deftrait` pre-registers the trait
;; before parsing its own method signatures.
(module error
(pub deftrait Error ()
  (defmethod message (self) string)
  (defmethod source (self) Option<:dyn Error>
    "The error this one wraps, if any. Defaults to `None` — most error types
     are leaves, so only a wrapping type needs to override this."
    (Option::None)))

;; The built-in error types' impls. Each carries one message string in its
;; single variant (type name and variant name coincide), and none of them
;; wraps another error, so `source` is uniformly `None` — a built-in error is
;; always the root cause. Nothing here is privileged: these read exactly like
;; the impl a user writes for their own error type.
(impl Error ParseIntError
  (defmethod message (self) string (match self ((ParseIntError m) m))))
(impl Error ParseFloatError
  (defmethod message (self) string (match self ((ParseFloatError m) m))))
(impl Error ReadError
  (defmethod message (self) string (match self ((ReadError m) m))))
(impl Error EvalError
  (defmethod message (self) string (match self ((EvalError m) m))))

;; Widen a `Result`'s concrete error type to `:dyn Error`, so results from
;; different fallible operations can flow into one `Result<T, :dyn Error>` —
;; what Rust's `?` does through `From` for `Box<dyn Error>`, spelled as an
;; ordinary call since this language has no `?` (§7.3). The `(Error E)` bound
;; is what admits the boxing while `E` is still open: the checker leaves an
;; erased-generic placeholder here and lays out the real vtable when the call
;; site's concrete `E` specializes this body (`typeck::dyn_trait`).
(pub defun as-dyn-error<T,E> ((r Result<T,E>)) Result<T, :dyn Error> (:where (Error E))
  (match r
    ((Ok v) (Result::Ok v))
    ((Err e) (Result::Err (as :dyn Error e))))))

;; Sequence operations over `Iter` (redesign Phase 6.5) — the typed rebuild
;; of the `Sexpr` list library removed in Phase 5 (`length`/`append`/`nth`/
;; `elt`/`take`/`subseq`/`last`/`butlast`/`member`/`every`/`any`/`sort`/
;; `assoc`). Same shape as the combinators above: generic `defun`s over any
;; `Iter`, called as `(length (iter coll))`, collection results materialized
;; into a fresh `Vector`. Not reintroduced: destructive `nconc`/`nreverse`
;; and the cons-chain-only `nthcdr`/`copy-list` (`reverse` above covers the
;; non-destructive reversal).
;;
;; Deliberate departures from CL, forced by the iterator shape:
;; - `member` returns `bool`, not the tail (an iterator has no tail cons);
;; - `last` returns the last *element* (`Option<A>`), not the last cons;
;; - `nth`/`elt` return `Option<A>` on out-of-range instead of `nil`
;;   (matching `find`/`position` above), and keep their CL argument orders
;;   (`(nth n it)` vs `(elt it n)`);
;; - `subseq` clamps `end` past the input's length instead of erroring.
;;
;; Delegating to a sibling bounded generic *is* allowed — `elt` below is
;; `(nth n it)`, not a second copy of `nth`'s loop, and the Phase 3 catalog
;; further down leans on it throughout. This comment used to claim the
;; opposite, and the code right below it was already the counterexample.
;;
;; What was true until 2026-08-20: `validate_where_bounds` compared the
;; callee's declared associated-type pin against the caller's *raw*, each
;; written in its own type parameters, so the check only passed when the two
;; happened to spell the item variable with the same letter. `elt`/`nth` both
;; say `A` and worked; the same shape spelled `B` did not, and a structured
;; pin (`(Item cons-cell<K,V>)`) never matched at all. The callee's side is
;; now resolved through the call's own substitution first.
(module seq
(pub defun length<I,A> ((it I)) int (:where (Iter I (Item A)))
  (let ((n 0))
    (doiter (x it) (setf n (+ n 1)))
    n))
;; `append` is the generic two-iterator concatenation (replacing Phase 3's
;; `vector-append`): two independent `Iter` bounds pinned to one `Item`.
(pub defun append<I,J,A> ((a I) (b J)) Vector<A>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((out (the Vector<A> (Vector::new))))
    (doiter (x a) (push out x))
    (doiter (x b) (push out x))
    out))
(pub defun nth<I,A> ((n int) (it I)) Option<A> (:where (Iter I (Item A)))
  (let ((i 0) (result (the Option<A> (Option::None))))
    (doiter (x it)
      (if (= i n)
          (progn (setf result (Option::Some x)) (break))
          (progn (setf i (+ i 1)) ())))
    result))
(pub defun elt<I,A> ((it I) (n int)) Option<A> (:where (Iter I (Item A)))
  (nth n it))
(pub defun take<I,A> ((it I) (n int)) Vector<A> (:where (Iter I (Item A)))
  (let ((out (the Vector<A> (Vector::new))))
    (doiter (x it) (if (< (len out) n) (push out x) (break)))
    out))
(pub defun subseq<I,A> ((it I) (start int) (end int)) Vector<A> (:where (Iter I (Item A)))
  (let ((i 0) (out (the Vector<A> (Vector::new))))
    (doiter (x it)
      (if (>= i end)
          (break)
          (progn (when (>= i start) (push out x)) (setf i (+ i 1)) ())))
    out))
(pub defun last<I,A> ((it I)) Option<A> (:where (Iter I (Item A)))
  (let ((result (the Option<A> (Option::None))))
    (doiter (x it) (setf result (Option::Some x)))
    result))
(pub defun butlast<I,A> ((it I)) Vector<A> (:where (Iter I (Item A)))
  (let ((buf (the Vector<A> (Vector::new))))
    (doiter (x it) (push buf x))
    (let ((out (the Vector<A> (Vector::new))) (i 0))
      (while (< i (- (len buf) 1))
        (push out (get buf i))
        (setf i (+ i 1)))
      out)))
;; The item-based searches. Without `:test`/`:test-not` they compare by
;; `eql`, CL's default, which every type has; `:test equal` compares by
;; content. `:key` projects the *element* before the comparison — never the
;; item being searched for, which is CL's rule for this family.
;;
;; `same` is built as a local closure rather than a shared helper because a
;; helper would have to declare `Option<(fn (A A) bool)>`, which is not
;; writable (see the Phase 3e note above the cores).
(pub defun member<I,A> ((x A) (it I)
                    &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool)))
    bool
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f p (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g p (proj q))))
                              ((None) (eql p (proj q)))))))))
      (is-some (std::%internal::seq-find-core it (lambda ((i int) (y A)) bool (same x y)) false)))))
(pub defun find<I,A> ((x A) (it I)
                  &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool))
                       (start int) (end int) (from-end bool))
    Option<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f p (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g p (proj q))))
                              ((None) (eql p (proj q)))))))))
      (std::%internal::seq-find-core it
        (lambda ((i int) (y A)) bool
          (if (std::%internal::seq-in-bounds i start end) (same x y) false))
        (std::%internal::seq-flag from-end)))))
(pub defun position<I,A> ((x A) (it I)
                      &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool))
                           (start int) (end int) (from-end bool))
    Option<int>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f p (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g p (proj q))))
                              ((None) (eql p (proj q)))))))))
      (std::%internal::seq-position-core it
        (lambda ((i int) (y A)) bool
          (if (std::%internal::seq-in-bounds i start end) (same x y) false))
        (std::%internal::seq-flag from-end)))))
(pub defun count<I,A> ((x A) (it I)
                   &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool))
                        (start int) (end int))
    int
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f p (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g p (proj q))))
                              ((None) (eql p (proj q)))))))))
      (std::%internal::seq-count-core it
        (lambda ((i int) (y A)) bool
          (if (std::%internal::seq-in-bounds i start end) (same x y) false))))))
(pub defun every<I,A> ((it I) (pred (fn (A) bool))) bool (:where (Iter I (Item A)))
  (let ((result true))
    (doiter (x it)
      (if (pred x) () (progn (setf result false) (break))))
    result))
(pub defun any<I,A> ((it I) (pred (fn (A) bool))) bool (:where (Iter I (Item A)))
  (let ((result false))
    (doiter (x it)
      (if (pred x) (progn (setf result true) (break)) ()))
    result))
(pub defun sort<I,A> ((it I) (cmp (fn (A A) bool)) &key (key (fn (A) A))) Vector<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-sort-core it cmp proj)))
;; `assoc` works over any iterator whose `Item` is a `cons-cell<K,V>` pair —
;; an alist (`Vector<cons-cell<K,V>>`) and a `HashTable<K,V>` (whose `iter`'s
;; `Item` is exactly `cons-cell<K,V>`) both qualify. Returns the whole
;; matching pair, CL-style; project the value with `(cdr p)`.
(pub defun assoc<I,K,V> ((k K) (it I)
                     &key (key (fn (K) K)) (test (fn (K K) bool)) (test-not (fn (K K) bool)))
    Option<cons-cell<K,V>>
  (:where (Iter I (Item cons-cell<K,V>)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y K)) K y)))))
    (let ((same (lambda ((p K) (q K)) bool
                  (match test
                    ((Some f) (f p (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g p (proj q))))
                              ((None) (eql p (proj q)))))))))
      (std::%internal::seq-find-core it (lambda ((i int) (p cons-cell<K,V>)) bool (same k (car p))) false))))
;; ---------------------------------------------------------------------------
;; The rest of CL's list/sequence catalog — cl-parity-plan.md Phase 3a/3b/3c.
;;
;; Same shape as the `Iter` library above and for the same reason: these are
;; generic `defun`s over `(:where (Iter I (Item A)))`, not methods, because
;; a method resolves by the receiver's *exact* type and would have to be
;; written once per collection. `Vector<T>` reaches them through `(iter v)`,
;; exactly as `map`/`filter` are already reached.
;;
;; The departures from CL that the `Iter` shape forces (documented above and in
;; `docs/ja/reference/functions/sequences.md` §4) carry over unchanged: a search reports `bool`/`Option`
;; rather than the tail cons, and everything that CL returns as a fresh list
;; comes back as a `Vector<A>`.

;; --- Phase 3a: positional accessors and copying ---
;; CL's `first`..`tenth`. `nth` already does the work; these are the named
;; arities, and they delegate rather than duplicating the loop (which
;; `validate_where_bounds` now permits for any pin, not only one that happens
;; to spell its item variable `A` — see the plan's Phase 3 notes).
(pub defun first<I,A>   ((it I)) Option<A> (:where (Iter I (Item A))) (nth 0 it))
(pub defun second<I,A>  ((it I)) Option<A> (:where (Iter I (Item A))) (nth 1 it))
(pub defun third<I,A>   ((it I)) Option<A> (:where (Iter I (Item A))) (nth 2 it))
(pub defun fourth<I,A>  ((it I)) Option<A> (:where (Iter I (Item A))) (nth 3 it))
(pub defun fifth<I,A>   ((it I)) Option<A> (:where (Iter I (Item A))) (nth 4 it))
(pub defun sixth<I,A>   ((it I)) Option<A> (:where (Iter I (Item A))) (nth 5 it))
(pub defun seventh<I,A> ((it I)) Option<A> (:where (Iter I (Item A))) (nth 6 it))
(pub defun eighth<I,A>  ((it I)) Option<A> (:where (Iter I (Item A))) (nth 7 it))
(pub defun ninth<I,A>   ((it I)) Option<A> (:where (Iter I (Item A))) (nth 8 it))
(pub defun tenth<I,A>   ((it I)) Option<A> (:where (Iter I (Item A))) (nth 9 it))
;; CL's `rest`: everything but the first element. A fresh `Vector`, not a tail
;; cons — an iterator has no tail to share.
(pub defun rest<I,A> ((it I)) Vector<A> (:where (Iter I (Item A)))
  (let ((out (the Vector<A> (Vector::new))) (skipped false))
    (progn
      (doiter (x it) (if skipped (push out x) (progn (setf skipped true) ())))
      out)))
;; CL's `copy-seq`/`copy-list`: materialize an iterator into a fresh `Vector`.
;; Used throughout this section wherever a sequence has to be walked twice —
;; an `Iter` is a one-shot cursor.
(pub defun copy-seq<I,A> ((it I)) Vector<A> (:where (Iter I (Item A)))
  (let ((out (the Vector<A> (Vector::new))))
    (progn (doiter (x it) (push out x)) out))))

;; `search`/`mismatch` over any two sequences -- the `string` methods'
;; generalisation, with the same keywords and the same receiver-first order
;; (see the note above `string`'s `search` for why its window keywords are
;; named rather than numbered). A `string` receiver still reaches the method:
;; a type's own method is tried before a free function of the same name.
;;
;; Whether `n` elements of `a` from `ai` and of `b` from `bi` all satisfy
;; `same`, called with `b`'s element first -- `string-window-equal` over
;; `Vector<A>`.
(module %internal (pub defun vector-window-equal<A> ((a Vector<A>) (ai int) (b Vector<A>) (bi int) (n int)
                               (same (fn (A A) bool)))
    bool
  (let ((k 0) (ok true))
    (progn
      (while (if ok (< k n) false)
        (progn
          (unless (same (get b (+ bi k)) (get a (+ ai k))) (setf ok false))
          (setf k (+ k 1))))
      ok))))
(module seq
(pub defun search<I,J,A> ((it I) (sub J)
                      &key (key (fn (A) A)) (test (fn (A A) bool))
                           (test-not (fn (A A) bool)) (from-end bool)
                           (start int) (end int) (sub-start int) (sub-end int))
    Option<int>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q))))))))
          (hay (copy-seq it))
          (pat (copy-seq sub)))
      (let ((e (std::%internal::seq-window-end end (len hay)))
            (ps (std::%internal::seq-window-start sub-start))
            (last (std::%internal::seq-flag from-end))
            (found (the Option<int> (Option::None)))
            (i (std::%internal::seq-window-start start)))
        (let ((m (- (std::%internal::seq-window-end sub-end (len pat)) ps)))
          (progn
            (while (if (<= (+ i m) e) (if last true (is-none found)) false)
              (progn
                (when (std::%internal::vector-window-equal hay i pat ps m same)
                  (setf found (Option::Some i)))
                (setf i (+ i 1))))
            found))))))
(pub defun mismatch<I,J,A> ((it I) (other J)
                        &key (key (fn (A) A)) (test (fn (A A) bool))
                             (test-not (fn (A A) bool)) (from-end bool)
                             (start1 int) (end1 int) (start2 int) (end2 int))
    Option<int>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q))))))))
          (a (copy-seq it))
          (b (copy-seq other)))
      (let ((s1 (std::%internal::seq-window-start start1)) (e1 (std::%internal::seq-window-end end1 (len a)))
            (s2 (std::%internal::seq-window-start start2)) (e2 (std::%internal::seq-window-end end2 (len b))))
        (let ((n (min (- e1 s1) (- e2 s2)))
              (found (the Option<int> (Option::None)))
              (k 0))
          (if (std::%internal::seq-flag from-end)
              (progn
                (while (if (is-none found) (< k n) false)
                  (progn
                    (setf k (+ k 1))
                    (unless (same (get b (- e2 k)) (get a (- e1 k)))
                      (setf found (Option::Some (+ (- e1 k) 1))))))
                (match found
                  ((Some j) (Option::Some j))
                  ((None) (if (= (- e1 s1) (- e2 s2)) (Option::None) (Option::Some (- e1 n))))))
              (progn
                (while (if (is-none found) (< k n) false)
                  (progn
                    (unless (same (get b (+ s2 k)) (get a (+ s1 k)))
                      (setf found (Option::Some (+ s1 k))))
                    (setf k (+ k 1))))
                (match found
                  ((Some j) (Option::Some j))
                  ((None) (if (= (- e1 s1) (- e2 s2)) (Option::None) (Option::Some (+ s1 n))))))))))))
;; CL's `revappend`: `a` reversed, then `b`.
(pub defun revappend<I,J,A> ((a I) (b J)) Vector<A>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (append (iter (reverse a)) b)))
;; CL's `make-list`/`make-sequence`: `n` copies of `x`. A static method, so it
;; reads like `Vector::new` — and, like `Vector::new`, its type argument comes
;; from the surrounding expected type, so a bare `let` binding needs `the`.
(impl<T> Vector<T>
  (pub defmethod filled ((n int) (x T)) Vector<T>
    (let ((out (the Vector<T> (Vector::new))) (i 0))
      (progn (while (< i n) (progn (push out x) (setf i (+ i 1)))) out))))

;; CL's `caar`..`cddddr`, over *nested pairs* rather than lists: `cadr` wants a
;; `cons-cell<A,cons-cell<B,C>>`, which is what `(cons 1 (cons 2 3))` builds.
;; Free `defun`s rather than methods on `cons-cell` — the receiver of a
;; method only binds type variables that sit at the *top level* of its
;; type arguments (`check_defmethod_in_form`'s `written_vars`), so `((self
;; cons-cell<A,cons-cell<B,C>>))` leaves `B`/`C` unbound and `car` stops
;; resolving on it. Generated mechanically; the type of `cXr` is read
;; right-to-left, one `cons-cell` nesting per letter.
(module sexpr
(pub defun caar<A,B,C> ((x cons-cell<cons-cell<A,B>,C>)) A (car (car x)))
(pub defun cadr<A,B,C> ((x cons-cell<A,cons-cell<B,C>>)) B (car (cdr x)))
(pub defun cdar<A,B,C> ((x cons-cell<cons-cell<A,B>,C>)) B (cdr (car x)))
(pub defun cddr<A,B,C> ((x cons-cell<A,cons-cell<B,C>>)) C (cdr (cdr x)))
(pub defun caaar<A,B,C,D> ((x cons-cell<cons-cell<cons-cell<A,B>,C>,D>)) A (car (car (car x))))
(pub defun caadr<A,B,C,D> ((x cons-cell<A,cons-cell<cons-cell<B,C>,D>>)) B (car (car (cdr x))))
(pub defun cadar<A,B,C,D> ((x cons-cell<cons-cell<A,cons-cell<B,C>>,D>)) B (car (cdr (car x))))
(pub defun caddr<A,B,C,D> ((x cons-cell<A,cons-cell<B,cons-cell<C,D>>>)) C (car (cdr (cdr x))))
(pub defun cdaar<A,B,C,D> ((x cons-cell<cons-cell<cons-cell<A,B>,C>,D>)) B (cdr (car (car x))))
(pub defun cdadr<A,B,C,D> ((x cons-cell<A,cons-cell<cons-cell<B,C>,D>>)) C (cdr (car (cdr x))))
(pub defun cddar<A,B,C,D> ((x cons-cell<cons-cell<A,cons-cell<B,C>>,D>)) C (cdr (cdr (car x))))
(pub defun cdddr<A,B,C,D> ((x cons-cell<A,cons-cell<B,cons-cell<C,D>>>)) D (cdr (cdr (cdr x))))
(pub defun caaaar<A,B,C,D,E> ((x cons-cell<cons-cell<cons-cell<cons-cell<A,B>,C>,D>,E>)) A (car (car (car (car x)))))
(pub defun caaadr<A,B,C,D,E> ((x cons-cell<A,cons-cell<cons-cell<cons-cell<B,C>,D>,E>>)) B (car (car (car (cdr x)))))
(pub defun caadar<A,B,C,D,E> ((x cons-cell<cons-cell<A,cons-cell<cons-cell<B,C>,D>>,E>)) B (car (car (cdr (car x)))))
(pub defun caaddr<A,B,C,D,E> ((x cons-cell<A,cons-cell<B,cons-cell<cons-cell<C,D>,E>>>)) C (car (car (cdr (cdr x)))))
(pub defun cadaar<A,B,C,D,E> ((x cons-cell<cons-cell<cons-cell<A,cons-cell<B,C>>,D>,E>)) B (car (cdr (car (car x)))))
(pub defun cadadr<A,B,C,D,E> ((x cons-cell<A,cons-cell<cons-cell<B,cons-cell<C,D>>,E>>)) C (car (cdr (car (cdr x)))))
(pub defun caddar<A,B,C,D,E> ((x cons-cell<cons-cell<A,cons-cell<B,cons-cell<C,D>>>,E>)) C (car (cdr (cdr (car x)))))
(pub defun cadddr<A,B,C,D,E> ((x cons-cell<A,cons-cell<B,cons-cell<C,cons-cell<D,E>>>>)) D (car (cdr (cdr (cdr x)))))
(pub defun cdaaar<A,B,C,D,E> ((x cons-cell<cons-cell<cons-cell<cons-cell<A,B>,C>,D>,E>)) B (cdr (car (car (car x)))))
(pub defun cdaadr<A,B,C,D,E> ((x cons-cell<A,cons-cell<cons-cell<cons-cell<B,C>,D>,E>>)) C (cdr (car (car (cdr x)))))
(pub defun cdadar<A,B,C,D,E> ((x cons-cell<cons-cell<A,cons-cell<cons-cell<B,C>,D>>,E>)) C (cdr (car (cdr (car x)))))
(pub defun cdaddr<A,B,C,D,E> ((x cons-cell<A,cons-cell<B,cons-cell<cons-cell<C,D>,E>>>)) D (cdr (car (cdr (cdr x)))))
(pub defun cddaar<A,B,C,D,E> ((x cons-cell<cons-cell<cons-cell<A,cons-cell<B,C>>,D>,E>)) C (cdr (cdr (car (car x)))))
(pub defun cddadr<A,B,C,D,E> ((x cons-cell<A,cons-cell<cons-cell<B,cons-cell<C,D>>,E>>)) D (cdr (cdr (car (cdr x)))))
(pub defun cdddar<A,B,C,D,E> ((x cons-cell<cons-cell<A,cons-cell<B,cons-cell<C,D>>>,E>)) D (cdr (cdr (cdr (car x)))))
(pub defun cddddr<A,B,C,D,E> ((x cons-cell<A,cons-cell<B,cons-cell<C,cons-cell<D,E>>>>)) E (cdr (cdr (cdr (cdr x))))))

;; --- Phase 3b: predicate, negated and mapping variants ---
;; The `-if`/`-if-not` pairs CL has for every search. `member-if` reports
;; `bool` like `member` does, the same deliberate departure (an iterator has no
;; tail cons to return).
(module seq
(pub defun member-if<I,A> ((it I) (pred (fn (A) bool)) &key (key (fn (A) A))) bool
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (is-some (std::%internal::seq-find-core it (lambda ((i int) (y A)) bool (pred (proj y))) false))))
(pub defun member-if-not<I,A> ((it I) (pred (fn (A) bool)) &key (key (fn (A) A))) bool
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (is-some (std::%internal::seq-find-core it (lambda ((i int) (y A)) bool (not (pred (proj y)))) false))))
(pub defun notany<I,A> ((it I) (pred (fn (A) bool))) bool (:where (Iter I (Item A)))
  (not (any it pred)))
(pub defun notevery<I,A> ((it I) (pred (fn (A) bool))) bool (:where (Iter I (Item A)))
  (not (every it pred)))
(pub defun find-if-not<I,A> ((it I) (pred (fn (A) bool))
                         &key (key (fn (A) A)) (start int) (end int) (from-end bool))
    Option<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-find-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (not (pred (proj y))) false))
      (std::%internal::seq-flag from-end))))
(pub defun count-if-not<I,A> ((it I) (pred (fn (A) bool))
                          &key (key (fn (A) A)) (start int) (end int))
    int
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-count-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (not (pred (proj y))) false)))))
(pub defun remove-if-not<I,A> ((it I) (pred (fn (A) bool))
                           &key (key (fn (A) A)) (start int) (end int) (from-end bool) (count int))
    Vector<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-edit-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (not (pred (proj y))) false))
      (lambda ((y A)) Option<A> (Option::None))
      (std::%internal::seq-limit count) (std::%internal::seq-flag from-end))))
(pub defun remove<I,A> ((x A) (it I)
                    &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool))
                         (start int) (end int) (from-end bool) (count int))
    Vector<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f p (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g p (proj q))))
                              ((None) (eql p (proj q)))))))))
      (std::%internal::seq-edit-core it
        (lambda ((i int) (y A)) bool
          (if (std::%internal::seq-in-bounds i start end) (same x y) false))
        (lambda ((y A)) Option<A> (Option::None))
        (std::%internal::seq-limit count) (std::%internal::seq-flag from-end)))))
;; `remove-duplicates`: **CL's rule, which is not what this used to do.**
;; The default keeps the *last* of each group of equals; `:from-end t` keeps
;; the first (the order-preserving dedup this function used to be
;; unconditionally). Elements outside `:start`/`:end` are neither removed nor
;; compared against.
(pub defun remove-duplicates<I,A> ((it I)
                               &key (key (fn (A) A)) (test (fn (A A) bool))
                                    (test-not (fn (A A) bool))
                                    (start int) (end int) (from-end bool))
    Vector<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q)))))))))
      (std::%internal::seq-dedup-core it same start end (std::%internal::seq-flag from-end)))))
(pub defun substitute<I,A> ((new A) (old A) (it I)
                        &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool))
                             (start int) (end int) (from-end bool) (count int))
    Vector<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f p (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g p (proj q))))
                              ((None) (eql p (proj q)))))))))
      (std::%internal::seq-edit-core it
        (lambda ((i int) (y A)) bool
          (if (std::%internal::seq-in-bounds i start end) (same old y) false))
        (lambda ((y A)) Option<A> (Option::Some new))
        (std::%internal::seq-limit count) (std::%internal::seq-flag from-end)))))
(pub defun substitute-if<I,A> ((new A) (pred (fn (A) bool)) (it I)
                           &key (key (fn (A) A)) (start int) (end int) (from-end bool) (count int))
    Vector<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-edit-core it
      (lambda ((i int) (y A)) bool
        (if (std::%internal::seq-in-bounds i start end) (pred (proj y)) false))
      (lambda ((y A)) Option<A> (Option::Some new))
      (std::%internal::seq-limit count) (std::%internal::seq-flag from-end))))
;; The association-list catalog around the existing `assoc`.
(pub defun assoc-if<I,K,V> ((it I) (pred (fn (K) bool)) &key (key (fn (K) K)))
    Option<cons-cell<K,V>>
  (:where (Iter I (Item cons-cell<K,V>)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y K)) K y)))))
    (std::%internal::seq-find-core it (lambda ((i int) (p cons-cell<K,V>)) bool (pred (proj (car p)))) false)))
(pub defun rassoc<I,K,V> ((v V) (it I)
                      &key (key (fn (V) V)) (test (fn (V V) bool)) (test-not (fn (V V) bool)))
    Option<cons-cell<K,V>>
  (:where (Iter I (Item cons-cell<K,V>)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y V)) V y)))))
    (let ((same (lambda ((p V) (q V)) bool
                  (match test
                    ((Some f) (f p (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g p (proj q))))
                              ((None) (eql p (proj q)))))))))
      (std::%internal::seq-find-core it (lambda ((i int) (p cons-cell<K,V>)) bool (same v (cdr p))) false))))
(pub defun rassoc-if<I,K,V> ((it I) (pred (fn (V) bool)) &key (key (fn (V) V)))
    Option<cons-cell<K,V>>
  (:where (Iter I (Item cons-cell<K,V>)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y V)) V y)))))
    (std::%internal::seq-find-core it (lambda ((i int) (p cons-cell<K,V>)) bool (pred (proj (cdr p)))) false)))
(pub defun acons<I,K,V> ((k K) (v V) (it I)) Vector<cons-cell<K,V>>
  (:where (Iter I (Item cons-cell<K,V>)))
  (let ((out (the Vector<cons-cell<K,V>> (Vector::new))))
    (progn (push out (cons k v)) (doiter (p it) (push out p)) out)))
(pub defun pairlis<I,J,K,V> ((ks I) (vs J)) Vector<cons-cell<K,V>>
  (:where (Iter I (Item K)) (Iter J (Item V)))
  (let ((kv (copy-seq ks)) (vv (copy-seq vs)))
    (let ((out (the Vector<cons-cell<K,V>> (Vector::new))) (i 0) (n (min (len kv) (len vv))))
      (progn
        (while (< i n) (progn (push out (cons (get kv i) (get vv i))) (setf i (+ i 1))))
        out))))
;; CL's multi-sequence `mapcar`, at the arity that covers nearly every use:
;; two sequences walked in step, stopping at the shorter. (`map` above is the
;; one-sequence form.)
(pub defun map2<I,J,A,B,U> ((a I) (b J) (f (fn (A B) U))) Vector<U>
  (:where (Iter I (Item A)) (Iter J (Item B)))
  (let ((av (copy-seq a)) (bv (copy-seq b)))
    (let ((out (the Vector<U> (Vector::new))) (i 0) (n (min (len av) (len bv))))
      (progn
        (while (< i n) (progn (push out (f (get av i) (get bv i))) (setf i (+ i 1))))
        out))))
;; CL's `mapc` (map for effect), `mapcan` (map then concatenate) and `maplist`
;; (map over successive *tails*).
(pub defun mapc<I,A> ((it I) (f (fn (A) ()))) () (:where (Iter I (Item A)))
  (doiter (x it) (f x)))
(pub defun mapcan<I,A,U> ((it I) (f (fn (A) Vector<U>))) Vector<U> (:where (Iter I (Item A)))
  (let ((out (the Vector<U> (Vector::new))))
    (progn (doiter (x it) (doiter (y (iter (f x))) (push out y))) out)))
(pub defun maplist<I,A,U> ((it I) (f (fn (Vector<A>) U))) Vector<U> (:where (Iter I (Item A)))
  (let ((v (copy-seq it)))
    (let ((out (the Vector<U> (Vector::new))) (i 0) (n (len v)))
      (progn
        (while (< i n) (progn (push out (f (subseq (iter v) i n))) (setf i (+ i 1))))
        out))))
;; CL's `mapl` (`maplist` for effect) and `mapcon` (`maplist` then
;; concatenate) -- the tail-walking pair of `mapc`/`mapcan`. Each tail is a
;; fresh `Vector<A>`, as in `maplist`: there is no shared list structure to
;; hand out.
(pub defun mapl<I,A> ((it I) (f (fn (Vector<A>) ()))) () (:where (Iter I (Item A)))
  (let ((v (copy-seq it)))
    (let ((i 0) (n (len v)))
      (while (< i n) (progn (f (subseq (iter v) i n)) (setf i (+ i 1)))))))
(pub defun mapcon<I,A,U> ((it I) (f (fn (Vector<A>) Vector<U>))) Vector<U> (:where (Iter I (Item A)))
  (let ((v (copy-seq it)))
    (let ((out (the Vector<U> (Vector::new))) (i 0) (n (len v)))
      (progn
        (while (< i n)
          (progn (doiter (y (iter (f (subseq (iter v) i n)))) (push out y)) (setf i (+ i 1))))
        out))))
;; CL's `merge`. CL requires both inputs already sorted and merges in linear
;; time; this sorts the concatenation, which agrees on every input CL defines
;; an answer for and is also correct on the ones it does not.
(pub defun merge<I,J,A> ((a I) (b J) (less (fn (A A) bool)) &key (key (fn (A) A))) Vector<A>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (std::%internal::seq-sort-core (iter (append a b)) less proj)))
;; --- Phase 3c: set operations, and the list-tail relations ---
;; All quadratic, like CL's own list-based versions, and `eql` unless told
;; otherwise. `union`
;; and friends return elements in first-appearance order rather than CL's
;; unspecified one — a stable answer is worth more than the freedom.
;;
;; Phase 3e gave them `:key`/`:test`/`:test-not`. Unlike the item searches
;; above, `:key` here projects *both* sides of every comparison: both are
;; sequence elements.
(pub defun seq-equal<A> ((a Vector<A>) (b Vector<A>)) bool (:where (Equal A))
  "Element-wise `equal` of two vectors. `Vector<T>` has no `Equal` impl of its
   own."
  (if (/= (len a) (len b))
      false
      (let ((i 0) (ok true))
        (progn
          (while (and (< i (len a)) ok)
            (progn
              (if (equal (get a i) (get b i)) () (progn (setf ok false) ()))
              (setf i (+ i 1))))
          ok))))
;; CL's `adjoin`: `x` prepended unless it is already there. CL conses onto the
;; front, so the new element leads.
(pub defun adjoin<I,A> ((x A) (it I)
                    &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool)))
    Vector<A>
  (:where (Iter I (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q))))))))
          (v (copy-seq it)))
      (if (std::%internal::seq-any-core v (lambda ((z A)) bool (same x z)))
          v
          (let ((out (the Vector<A> (Vector::new))))
            (progn (push out x) (doiter (y (iter v)) (push out y)) out))))))
(pub defun union<I,J,A> ((a I) (b J)
                     &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool)))
    Vector<A>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q))))))))
          (out (the Vector<A> (Vector::new))))
      (progn
        (doiter (x a)
          (when (not (std::%internal::seq-any-core out (lambda ((z A)) bool (same x z)))) (push out x)))
        (doiter (y b)
          (when (not (std::%internal::seq-any-core out (lambda ((z A)) bool (same y z)))) (push out y)))
        out))))
(pub defun intersection<I,J,A> ((a I) (b J)
                            &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool)))
    Vector<A>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q))))))))
          (bv (copy-seq b)) (out (the Vector<A> (Vector::new))))
      (progn
        (doiter (x a)
          (when (if (std::%internal::seq-any-core bv (lambda ((z A)) bool (same x z)))
                    (not (std::%internal::seq-any-core out (lambda ((z A)) bool (same x z))))
                    false)
            (push out x)))
        out))))
(pub defun set-difference<I,J,A> ((a I) (b J)
                              &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool)))
    Vector<A>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q))))))))
          (bv (copy-seq b)) (out (the Vector<A> (Vector::new))))
      (progn
        (doiter (x a)
          (when (if (std::%internal::seq-any-core bv (lambda ((z A)) bool (same x z)))
                    false
                    (not (std::%internal::seq-any-core out (lambda ((z A)) bool (same x z)))))
            (push out x)))
        out))))
(pub defun set-exclusive-or<I,J,A> ((a I) (b J)
                                &key (key (fn (A) A)) (test (fn (A A) bool))
                                     (test-not (fn (A A) bool)))
    Vector<A>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q))))))))
          (av (copy-seq a)) (bv (copy-seq b)) (out (the Vector<A> (Vector::new))))
      (progn
        (doiter (x (iter av))
          (when (if (std::%internal::seq-any-core bv (lambda ((z A)) bool (same x z)))
                    false
                    (not (std::%internal::seq-any-core out (lambda ((z A)) bool (same x z)))))
            (push out x)))
        (doiter (y (iter bv))
          (when (if (std::%internal::seq-any-core av (lambda ((z A)) bool (same y z)))
                    false
                    (not (std::%internal::seq-any-core out (lambda ((z A)) bool (same y z)))))
            (push out y)))
        out))))
(pub defun subsetp<I,J,A> ((a I) (b J)
                       &key (key (fn (A) A)) (test (fn (A A) bool)) (test-not (fn (A A) bool)))
    bool
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((proj (match key ((Some f) f) ((None) (lambda ((y A)) A y)))))
    (let ((same (lambda ((p A) (q A)) bool
                  (match test
                    ((Some f) (f (proj p) (proj q)))
                    ((None) (match test-not
                              ((Some g) (not (g (proj p) (proj q))))
                              ((None) (eql (proj p) (proj q))))))))
          (bv (copy-seq b)))
      (every a (lambda ((x A)) bool (std::%internal::seq-any-core bv (lambda ((z A)) bool (same x z))))))))
;; CL's `tailp`/`ldiff`. CL asks about shared *structure* (`tail` must be one
;; of `whole`'s own conses); with no shared structure to ask about, this asks
;; the observable question instead — is `tail` a suffix of `whole`, its
;; elements `eql` to the end of `whole`'s.
(pub defun tailp<I,J,A> ((tail I) (whole J)) bool
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((tv (copy-seq tail)) (wv (copy-seq whole)))
    (let ((k (- (len wv) (len tv))))
      (if (< k 0) false (is-none (mismatch (iter (subseq (iter wv) k (len wv))) (iter tv)))))))
(pub defun ldiff<I,J,A> ((whole I) (tail J)) Vector<A>
  (:where (Iter I (Item A)) (Iter J (Item A)))
  (let ((wv (copy-seq whole)) (tv (copy-seq tail)))
    (if (tailp (iter tv) (iter wv))
        (subseq (iter wv) 0 (- (len wv) (len tv)))
        (copy-seq (iter wv))))))

;; --- Phase 3d: the destructive operations ---
;; The original design principle (D4) said destructive operations would not be
;; taken. cl-parity-plan.md §0 revisits that: `Vector<T>` is a *reference* type
;; whose elements live on the heap, so `nreverse` and friends are ordinary
;; in-place mutation with no shared-structure hazard — the thing (D4) was
;; actually protecting against. The one CL operation that really does rewrite
;; shared structure, `nconc` over conses, is not what `nconc` means here (see
;; below).
;;
;; Every one of these mutates the receiver *and* returns it, so `(nreverse v)`
;; reads like the functional `reverse` while `v` itself is also reversed. The
;; naming follows language-design.md §7.3 — no `!` suffix — which is why they
;; keep CL's own `n`/`delete` spellings rather than inventing a marker.
;;
;; `vector-push-extend` and `vector-pop` are the existing `push`/`pop`: a
;; `Vector<T>` has always grown on demand, so CL's distinction between a
;; fill-pointer vector and a simple one has nothing to attach to.
;;
;; The receivers spell `Vector`'s type parameter `T` because that is the name
;; `Vector<T>` itself was declared with — a generic method's registered
;; signature is rewritten into the owner's parameter names, so any name works,
;; but matching keeps the two readable side by side.
(impl<T> Vector<T>
  (pub defmethod set-contents (self (src Vector<T>)) Vector<T>
    "Replaces every element of `self` with `src`'s, in place, changing its
   length. The shared bottom half of the `delete`/`n...` family: each of them
   computes the new contents with the corresponding non-destructive function
   above and then installs the answer here, rather than repeating a
   compaction loop per operation."
    (progn
      (while (> (len self) 0) (progn (pop self) ()))
      (doiter (x (iter src)) (push self x))
      self))
  (pub defmethod nreverse (self) Vector<T>
    (let ((i 0) (j (- (len self) 1)))
      (progn
        (while (< i j)
          (let ((tmp (get self i)))
            (progn
              (set self i (get self j))
              (set self j tmp)
              (setf i (+ i 1))
              (setf j (- j 1))
              ())))
        self))))
;; **The keywords are CL's own set for each operation**, and each one is
;; unpacked here rather than handed on to the non-destructive function above.
;; A keyword parameter arrives as an `Option`, while the callee's keyword
;; wants the bare value — and `Option<(fn (A) A)>` cannot be written as a type
;; at all (the note above `member`), so there is no forwarding to write, in
;; either direction. What the two halves do share is the *core* that does the
;; work (`seq-edit-core`, `seq-dedup-core`), which takes the resolved
;; closures; only the two `let` lines that resolve them repeat.
(impl<T> Vector<T>
  (pub defmethod delete (self (x T)
                     &key (key (fn (T) T)) (test (fn (T T) bool)) (test-not (fn (T T) bool))
                          (start int) (end int) (from-end bool) (count int))
      Vector<T>
    
    (let ((proj (match key ((Some f) f) ((None) (lambda ((y T)) T y)))))
      (let ((same (lambda ((p T) (q T)) bool
                    (match test
                      ((Some f) (f p (proj q)))
                      ((None) (match test-not
                                ((Some g) (not (g p (proj q))))
                                ((None) (eql p (proj q)))))))))
        (set-contents self
          (%internal::seq-edit-core (iter self)
            (lambda ((i int) (y T)) bool
              (if (%internal::seq-in-bounds i start end) (same x y) false))
            (lambda ((y T)) Option<T> (Option::None))
            (%internal::seq-limit count) (%internal::seq-flag from-end))))))
  (pub defmethod delete-if (self (pred (fn (T) bool))
                        &key (key (fn (T) T)) (start int) (end int) (from-end bool) (count int))
      Vector<T>
    (let ((proj (match key ((Some f) f) ((None) (lambda ((y T)) T y)))))
      (set-contents self
        (%internal::seq-edit-core (iter self)
          (lambda ((i int) (y T)) bool
            (if (%internal::seq-in-bounds i start end) (pred (proj y)) false))
          (lambda ((y T)) Option<T> (Option::None))
          (%internal::seq-limit count) (%internal::seq-flag from-end)))))
  (pub defmethod delete-if-not (self (pred (fn (T) bool))
                            &key (key (fn (T) T)) (start int) (end int) (from-end bool) (count int))
      Vector<T>
    (let ((proj (match key ((Some f) f) ((None) (lambda ((y T)) T y)))))
      (set-contents self
        (%internal::seq-edit-core (iter self)
          (lambda ((i int) (y T)) bool
            (if (%internal::seq-in-bounds i start end) (not (pred (proj y))) false))
          (lambda ((y T)) Option<T> (Option::None))
          (%internal::seq-limit count) (%internal::seq-flag from-end)))))
  (pub defmethod delete-duplicates (self
                                &key (key (fn (T) T)) (test (fn (T T) bool))
                                     (test-not (fn (T T) bool))
                                     (start int) (end int) (from-end bool))
      Vector<T>
    
    (let ((proj (match key ((Some f) f) ((None) (lambda ((y T)) T y)))))
      (let ((same (lambda ((p T) (q T)) bool
                    (match test
                      ((Some f) (f (proj p) (proj q)))
                      ((None) (match test-not
                                ((Some g) (not (g (proj p) (proj q))))
                                ((None) (eql (proj p) (proj q)))))))))
        (set-contents self
          (%internal::seq-dedup-core (iter self) same start end (%internal::seq-flag from-end))))))
  (pub defmethod nsubstitute (self (new T) (old T)
                          &key (key (fn (T) T)) (test (fn (T T) bool)) (test-not (fn (T T) bool))
                               (start int) (end int) (from-end bool) (count int))
      Vector<T>
    
    (let ((proj (match key ((Some f) f) ((None) (lambda ((y T)) T y)))))
      (let ((same (lambda ((p T) (q T)) bool
                    (match test
                      ((Some f) (f p (proj q)))
                      ((None) (match test-not
                                ((Some g) (not (g p (proj q))))
                                ((None) (eql p (proj q)))))))))
        (set-contents self
          (%internal::seq-edit-core (iter self)
            (lambda ((i int) (y T)) bool
              (if (%internal::seq-in-bounds i start end) (same old y) false))
            (lambda ((y T)) Option<T> (Option::Some new))
            (%internal::seq-limit count) (%internal::seq-flag from-end))))))
  (pub defmethod nsubstitute-if (self (new T) (pred (fn (T) bool))
                             &key (key (fn (T) T)) (start int) (end int)
                                  (from-end bool) (count int))
      Vector<T>
    (let ((proj (match key ((Some f) f) ((None) (lambda ((y T)) T y)))))
      (set-contents self
        (%internal::seq-edit-core (iter self)
          (lambda ((i int) (y T)) bool
            (if (%internal::seq-in-bounds i start end) (pred (proj y)) false))
          (lambda ((y T)) Option<T> (Option::Some new))
          (%internal::seq-limit count) (%internal::seq-flag from-end)))))
  (pub defmethod nbutlast (self) Vector<T>
    (progn (if (> (len self) 0) (progn (pop self) ()) ()) self)))
;; CL's `fill`/`replace`/`map-into` all write into an existing sequence and
;; leave its length alone, copying `(min (len self) (len src))` elements.
;; `fill` takes CL's `:start`/`:end`, and `replace` CL's four-window set —
;; whose numbering means here exactly what it means in CL, since the receiver
;; is CL's own `sequence-1`.
(impl<T> Vector<T>
  (pub defmethod fill (self (x T) &key (start int) (end int)) Vector<T>
    (let ((i 0))
      (progn
        (while (< i (len self))
          (progn (when (%internal::seq-in-bounds i start end) (set self i x)) (setf i (+ i 1))))
        self)))
  (pub defmethod replace (self (src Vector<T>)
                      &key (start1 int) (end1 int) (start2 int) (end2 int))
      Vector<T>
    (let ((i (%internal::seq-window-start start1)) (j (%internal::seq-window-start start2))
          (stop1 (%internal::seq-window-end end1 (len self))) (stop2 (%internal::seq-window-end end2 (len src))))
      (progn
        (while (if (< i stop1) (< j stop2) false)
          (progn (set self i (get src j)) (setf i (+ i 1)) (setf j (+ j 1))))
        self)))
  (pub defmethod map-into (self (src Vector<T>) (f (fn (T) T))) Vector<T>
    (let ((i 0) (n (min (len self) (len src))))
      (progn (while (< i n) (progn (set self i (f (get src i))) (setf i (+ i 1)))) self))))
;; CL's `nconc` splices by rewriting the last cons of the first list, which is
;; why it is the one destructive operation (D4) genuinely warned about. Here
;; there is no last cons and nothing is shared: `other`'s elements are simply
;; appended into `self`, which `other` neither observes nor is affected by.
(impl<T> Vector<T>
  (pub defmethod nconc (self (other Vector<T>)) Vector<T>
    (progn (doiter (x (iter other)) (push self x)) self))
  (pub defmethod nreconc (self (other Vector<T>)) Vector<T>
    (nconc (nreverse self) other)))
;; CL's `rplaca`/`rplacd`: `cons-cell`'s own field setters, returning the cell
;; rather than `()` so they compose the way CL's do. Deliberately *not*
;; offered for `Sexpr` — beyond §1.2's "no `Sexpr` list methods", a `Sexpr`
;; cons carries its `car`'s source span inline (`value::Cell::car_loc`), and
;; overwriting the `car` would leave the old element's position attached to
;; the new one, quietly misplacing every later diagnostic.
(impl<A,B> cons-cell<A,B>
  (pub defmethod rplaca (self (x A)) cons-cell<A,B>
    (progn (set-car self x) self))
  (pub defmethod rplacd (self (x B)) cons-cell<A,B>
    (progn (set-cdr self x) self)))

;; ---------------------------------------------------------------------------
;; The rest of CL's numeric catalog — cl-parity-plan.md Phase 1c.
;;
;; Everything here is built from the primitives above, so it compiles through
;; the ordinary prelude path.

;; CL's `ffloor`/`fceiling`/`fround`/`ftruncate`: round, but stay a float.
;; This language's `f64` `floor`/`ceiling`/`round`/`truncate` *already* return
;; `f64` (`docs/ja/reference/functions/numbers.md` §4) — CL's undecorated names return an integer, so it is
;; the `f`-prefixed CL names that these match. Thin aliases, kept so ported CL
;; reads unchanged.
(impl f64
  (pub defmethod ffloor (self) f64 (floor self))
  (pub defmethod fceiling (self) f64 (ceiling self))
  (pub defmethod fround (self) f64 (round self))
  (pub defmethod ftruncate (self) f64 (truncate self)))

;; CL's `float`/`rational`, and `numerator`/`denominator` on an integer (CL's
;; integer is a rational whose denominator is 1). `float` answers `f64` for a
;; rational and the float itself for a float; `rational` answers a `rational`
;; — exactly (`float->ratio`) for a float, the value itself for a rational —
;; and so does `rationalize` of a rational.
(impl int
  (pub defmethod numerator (self) int self)
  (pub defmethod denominator (self) int 1)
  (pub defmethod float (self) f64 (int->float self))
  (pub defmethod rational (self) rational self)
  (pub defmethod rationalize (self) rational self))
(impl ratio
  (pub defmethod float (self) f64 (ratio->float self))
  (pub defmethod rational (self) rational self)
  (pub defmethod rationalize (self) rational self))
(impl rational
  (pub defmethod float (self) f64 (rational->float self))
  (pub defmethod rational (self) rational self)
  (pub defmethod rationalize (self) rational self))
(impl f64
  (pub defmethod float (self) f64 self)
  (pub defmethod rational (self) rational (float->ratio self)))
(impl f32
  (pub defmethod float (self) f32 self)
  (pub defmethod rational (self) rational (float->ratio self)))

;; The irrational functions of a rational (an `int` included) answer a
;; float, as in CL (whose `(sqrt 1/4)` is `0.5` and `(sqrt 4)` is `2.0`): the
;; argument is converted to `f64` and the `f64` function does the rest, so a
;; negative argument to `sqrt`/`log` gives what the `f64` one gives.
(impl int
  (pub defmethod sqrt (self) f64 (sqrt (int->float self)))
  (pub defmethod exp (self) f64 (exp (int->float self)))
  (pub defmethod log (self) f64 (log (int->float self)))
  (pub defmethod sin (self) f64 (sin (int->float self)))
  (pub defmethod cos (self) f64 (cos (int->float self)))
  (pub defmethod tan (self) f64 (tan (int->float self)))
  (pub defmethod asin (self) f64 (asin (int->float self)))
  (pub defmethod acos (self) f64 (acos (int->float self)))
  (pub defmethod atan (self) f64 (atan (int->float self)))
  (pub defmethod sinh (self) f64 (sinh (int->float self)))
  (pub defmethod cosh (self) f64 (cosh (int->float self)))
  (pub defmethod tanh (self) f64 (tanh (int->float self)))
  (pub defmethod asinh (self) f64 (asinh (int->float self)))
  (pub defmethod acosh (self) f64 (acosh (int->float self)))
  (pub defmethod atanh (self) f64 (atanh (int->float self))))
(impl ratio
  (pub defmethod sqrt (self) f64 (sqrt (ratio->float self)))
  (pub defmethod exp (self) f64 (exp (ratio->float self)))
  (pub defmethod log (self) f64 (log (ratio->float self)))
  (pub defmethod sin (self) f64 (sin (ratio->float self)))
  (pub defmethod cos (self) f64 (cos (ratio->float self)))
  (pub defmethod tan (self) f64 (tan (ratio->float self)))
  (pub defmethod asin (self) f64 (asin (ratio->float self)))
  (pub defmethod acos (self) f64 (acos (ratio->float self)))
  (pub defmethod atan (self) f64 (atan (ratio->float self)))
  (pub defmethod sinh (self) f64 (sinh (ratio->float self)))
  (pub defmethod cosh (self) f64 (cosh (ratio->float self)))
  (pub defmethod tanh (self) f64 (tanh (ratio->float self)))
  (pub defmethod asinh (self) f64 (asinh (ratio->float self)))
  (pub defmethod acosh (self) f64 (acosh (ratio->float self)))
  (pub defmethod atanh (self) f64 (atanh (ratio->float self))))
(impl rational
  (pub defmethod sqrt (self) f64 (sqrt (rational->float self)))
  (pub defmethod exp (self) f64 (exp (rational->float self)))
  (pub defmethod log (self) f64 (log (rational->float self)))
  (pub defmethod sin (self) f64 (sin (rational->float self)))
  (pub defmethod cos (self) f64 (cos (rational->float self)))
  (pub defmethod tan (self) f64 (tan (rational->float self)))
  (pub defmethod asin (self) f64 (asin (rational->float self)))
  (pub defmethod acos (self) f64 (acos (rational->float self)))
  (pub defmethod atan (self) f64 (atan (rational->float self)))
  (pub defmethod sinh (self) f64 (sinh (rational->float self)))
  (pub defmethod cosh (self) f64 (cosh (rational->float self)))
  (pub defmethod tanh (self) f64 (tanh (rational->float self)))
  (pub defmethod asinh (self) f64 (asinh (rational->float self)))
  (pub defmethod acosh (self) f64 (acosh (rational->float self)))
  (pub defmethod atanh (self) f64 (atanh (rational->float self))))

;; CL's `isqrt`: the greatest integer whose square does not exceed `self`.
;; Integer Newton, keeping the *previous* estimate and stopping when the next
;; one stops decreasing — testing "unchanged" instead loops forever on the
;; inputs where the iteration oscillates between two neighbouring values.
(impl int
  (pub defmethod isqrt (self) int
    (if (< self 0)
        (panic "isqrt: negative argument")
        (if (< self 2)
            self
            (let ((g self) (k (truncate (+ self 1) 2)))
              (progn
                (while (< k g) (progn (setf g k) (setf k (truncate (+ g (truncate self g)) 2)) ()))
                g))))))
(impl i32
  (pub defmethod isqrt (self) i32
    (if (< self 0)
        (panic "isqrt: negative argument")
        (if (< self 2)
            self
            (let ((g self) (k (/ (+ self 1) 2)))
              (progn
                (while (< k g) (progn (setf g k) (setf k (/ (+ g (/ self g)) 2)) ()))
                g))))))

;; CL's integer `expt` at the fixed width, by squaring. CL answers a *ratio*
;; for a negative exponent; an `i32` result cannot hold one, so that case is
;; a panic rather than a silent truncation — convert to `ratio` first if you
;; want it (`int`/`ratio` already have their own `expt` above).
(impl i32
  (pub defmethod expt (self (e i32)) i32
    (if (< e 0)
        (panic "expt: a negative exponent on an integer is not an integer")
        (if (= e 0)
            1
            (let ((half (expt self (/ e 2))))
              (if (evenp e) (* half half) (* self (* half half))))))))

;; CL's float-representation accessors (CLHS 12.1.4.1). `f64` is IEEE-754
;; binary64 here and always will be, so `float-radix`/`float-digits`/
;; `float-precision` are the constants 2/53/53 rather than queries — CL allows
;; an implementation to fix them, and a denormal is the only case where
;; `float-precision` would differ, which this does not track.
(impl f64
  (pub defmethod float-radix (self) int 2)
  (pub defmethod float-digits (self) int 53)
  (pub defmethod float-precision (self) int (if (= self 0.0) 0 53))
  (pub defmethod float-sign (self) f64 (if (< self 0.0) -1.0 1.0)))
;; `(scale-float x n)` = `x * 2^n`. Halving/doubling in a loop rather than
;; `(* self (expt 2.0 (int->float n)))`: `int->float` is one of the builtins
;; the island has no lowering for, and reaching it would make this whole
;; section interpreted-only (the same constraint the character section above
;; works under). Every step here is exact in binary floating point.
(impl f64
  (pub defmethod scale-float (self (n int)) f64
    (let ((r self) (k (abs n)))
      (progn
        (if (>= n 0)
            (while (> k 0) (progn (setf r (* r 2.0)) (setf k (- k 1)) ()))
            (while (> k 0) (progn (setf r (/ r 2.0)) (setf k (- k 1)) ())))
        r))))
;; `decode-float`: the significand scaled into `[1/2,1)` and the exponent that
;; puts it back, as a pair. CL returns three values (significand, exponent,
;; sign); multiple values are not taken (cl-parity-plan.md §0), so the sign
;; is `float-sign` and this pair carries the other two. The significand is
;; unsigned, as CL specifies.
(impl f64
  (pub defmethod decode-float (self) cons-cell<f64,int>
    (if (= self 0.0)
        (cons 0.0 0)
        (let ((m (abs self)) (e 0))
          (progn
            (while (>= m 1.0) (progn (setf m (/ m 2.0)) (setf e (+ e 1)) ()))
            (while (< m 0.5) (progn (setf m (* m 2.0)) (setf e (- e 1)) ()))
            (cons m e))))))
;; `integer-decode-float`: the same split with the significand as an exact
;; integer of `float-digits` bits, so `significand * 2^exponent` is the value
;; exactly. An `int`, since 53 bits do not fit an `i32`.
(impl f64
  (pub defmethod integer-decode-float (self) cons-cell<int,int>
    (let ((d (decode-float self)))
      (cons (float->int (scale-float (car d) 53)) (- (cdr d) 53)))))

;; CL's `rationalize`: the *simplest* rational that reads back as exactly this
;; float — as against `float->ratio` (CL's `rational`), which is the exact
;; binary value. `(rationalize 0.1)` is `1/10`; `(float->ratio 0.1)` is
;; `3602879701896397/36028797018963968`.
;;
;; Continued fractions: successive convergents `h/k`, stopping at the first
;; one that reads back as `self`. The iteration count is capped because a
;; float that no convergent reproduces exactly (an infinity or a NaN) would
;; otherwise spin.
;;
;; The convergents are carried as `f64` holding integral values rather than as
;; integers, for the same reason `scale-float` loops: `int->float` has no
;; island lowering. Every convergent that matters is well under 2^53, so the
;; integers are exact, and `float->ratio` on an integral float is that integer
;; over 1 — which is how the answer is assembled at the end.
(impl f64
  (pub defmethod rationalize (self) rational
    (let ((h1 1.0) (h0 0.0) (k1 0.0) (k0 1.0) (b self)
          (out (int->ratio 0)) (going true) (guard 0))
      (progn
        (while going
          (let ((a (floor b)))
            (let ((h2 (+ (* a h1) h0)) (k2 (+ (* a k1) k0)))
              (progn
                (setf h0 h1) (setf h1 h2)
                (setf k0 k1) (setf k1 k2)
                (setf guard (+ guard 1))
                (if (or (= (/ h2 k2) self) (> guard 40))
                    (progn (setf out (/ (float->ratio h2) (float->ratio k2))) (setf going false) ())
                    (progn (setf b (/ 1.0 (- b a))) ()))))))
        out))))

;; CL's numeric limit constants (CLHS 12.1.4.2 / 12.1.3). A fixnum is an
;; `int` that fits a word of the machine less one bit; past these bounds an
;; `int` is a bignum box (`typelisp-mem`'s `FIXNUM_MAX`/`FIXNUM_MIN`), and
;; the arithmetic goes on unchanged.
(module num
(pub defconstant (most-positive-fixnum int) (%internal::largest-fixnum))
(pub defconstant (most-negative-fixnum int) (- -1 (%internal::largest-fixnum)))
(pub defconstant (most-positive-double-float f64) 1.7976931348623157e308)
(pub defconstant (most-negative-double-float f64) -1.7976931348623157e308)
(pub defconstant (least-positive-double-float f64) 5.0e-324)
(pub defconstant (least-negative-double-float f64) -5.0e-324)
(pub defconstant (least-positive-normalized-double-float f64) 2.2250738585072014e-308)
(pub defconstant (least-negative-normalized-double-float f64) -2.2250738585072014e-308)
;; CL defines `double-float-epsilon` as the smallest positive `e` with
;; `(/= (+ 1 e) 1)`, which is one ULP *above* 2^-53 rather than 2^-53 itself:
;; 2^-53 rounds back to 1.0 under round-to-nearest-even.
(pub defconstant (double-float-epsilon f64) 1.1102230246251568e-16)
(pub defconstant (double-float-negative-epsilon f64) 5.551115123125784e-17))

;; ---------------------------------------------------------------------------
;; The control forms of CL's chapter 5 that need no new machinery —
;; cl-parity-plan.md Phase 4a's macro-expressible half. (`block`/`return-from`,
;; `prog`/`prog*`, `destructuring-bind` and `sleep` are the half that does; see
;; the plan for what each needs. `remf` is in neither half — property lists are
;; out of scope altogether, decided in Phase 3c.)
;;
;; These expand to `setf`, which a `defmacro` may *produce* even though it may
;; not *call* one of the protected builtin forms (analyze.rs's note by
;; `check_setf`): the expansion is handed back to the checker and checked
;; there, which is how `do` above already steps its variables.

;; `prog1`/`prog2`: evaluate everything, answer with the first (or second)
;; form's value. The `gensym` keeps that value from being re-evaluated.
(module control
(pub defmacro prog1 (first &rest rest)
  "`(prog1 form more...)` -- every form runs; the value is `form`'s."
  (let ((tmp (gensym))) `(let ((,tmp ,first)) ,@rest ,tmp)))
(pub defmacro prog2 (first second &rest rest)
  "`(prog2 a b more...)` -- every form runs; the value is `b`'s."
  (let ((tmp (gensym))) `(progn ,first (let ((,tmp ,second)) ,@rest ,tmp))))

;; `do*`: `do` with *sequential* binding and stepping. `do` above evaluates
;; every step against the old values before assigning any; `do*` assigns each
;; as it goes, so a later step sees the earlier ones already updated — which
;; is why this needs no temporaries at all and `do` needs one per binding.
(pub defmacro do* (bindings test-result &rest body)
  "`(do* ((var init step)...) (test result...) body...)` -- `do` with `let*`
   binding and in-order stepping."
  (let ((test (sexpr-car test-result))
        (result (sexpr-cdr test-result)))
    `(let* ,(sexpr-map (lambda ((b Option<Sexpr>)) Option<Sexpr> (list (sexpr-car b) (sexpr-car (sexpr-cdr b)))) bindings)
       (while (not ,test)
         ,@body
         ,@(sexpr-map (lambda ((b Option<Sexpr>)) Option<Sexpr>
                        (list (quote setf) (sexpr-car b) (sexpr-car (sexpr-cdr (sexpr-cdr b)))))
                      bindings))
       ,@result)))

;; `ecase`: `case` that requires a clause to match. CL signals a (correctable)
;; error; with no condition system the answer is a `panic`, which is what
;; `ecase` is *for* — saying "this really is exhaustive".
;;
;; `ccase` is `ecase` plus a restart letting the user supply a new value.
;; Restarts are not taken (language-design.md §9), and with no restart the two
;; are the same form — so `ccase` is defined as the same expansion rather than
;; left out, and `docs/ja/reference/syntax.md` §4 records that they coincide here.

;; `setq`: CL's variable-only assignment, and its multi-pair form. `setf` is
;; the general one here, so this is a spelling rather than a mechanism —
;; kept because ported CL is full of it.
(pub defmacro setq (&rest pairs)
  "`(setq var val ...)` -- CL's assignment. `setf` is the general form."
  (let ((out (quote ())) (rest pairs))
    (progn
      (while (not (sexpr-null rest))
        (progn
          (setf out (sexpr-append out (list (list (quote setf) (sexpr-car rest) (sexpr-car (sexpr-cdr rest))))))
          (setf rest (sexpr-cdr (sexpr-cdr rest)))))
      `(progn ,@out ()))))
;; `psetf`/`psetq`: the *parallel* versions — every value is computed before
;; any assignment happens, so `(psetq a b b a)` swaps. One expansion serves
;; both names, since `setf` already generalizes to places.
(pub defmacro psetf (&rest pairs)
  "`(psetf place val ...)` -- all values computed first, then assigned."
  (let ((tmps (quote ())) (sets (quote ())) (rest pairs))
    (progn
      (while (not (sexpr-null rest))
        (let ((g (gensym)))
          (progn
            (setf tmps (sexpr-append tmps (list (list g (sexpr-car (sexpr-cdr rest))))))
            (setf sets (sexpr-append sets (list (list (quote setf) (sexpr-car rest) g))))
            (setf rest (sexpr-cdr (sexpr-cdr rest))))))
      `(let ,tmps ,@sets ()))))
(pub defmacro psetq (&rest pairs)
  "CL's `psetq`. `psetf` with places restricted to variables; same expansion."
  `(psetf ,@pairs)))

;; `pushnew`: push unless already present. A method rather than a macro —
;; CL needs a macro because its `place` must be re-written, and a `Vector<T>`
;; mutates in place instead.
(impl<T> Vector<T>
  (pub defmethod pushnew (self (x T)) ()
    (if (member x (iter self)) () (push self x))))

;; ---------------------------------------------------------------------------
;; Pretty-printer controls (CLHS 22.1.1 / 22.2 — the `*print-*` variables the
;; pretty printer consults). Defined at the top of this prelude.
;;
;; CL makes these *special* variables, so a caller rebinds them with `let` for
;; the extent of one printing operation. typelisp has no dynamic binding, so
;; they are ordinary assignable globals instead: `(setf *print-pretty* true)`
;; takes effect from the next `print`/`println`/`format` on and stays in
;; effect. The printer reads them fresh at the start of every
;; printing operation, so an assignment is picked up immediately.
;;
;; `*print-pretty*` is `false` by default (CL leaves the initial value
;; implementation-defined): every existing program keeps its exact current
;; output, and pretty printing is something a program opts into. `pprint` and
;; friends pretty-print unconditionally, as CL's do.
;;
;; `*print-miser-width*` has no `nil` here — 0 is "miser style off", the same
;; meaning CL gives `nil`. Likewise a `*print-right-margin*` of 0 means "no
;; right margin", so nothing ever needs to break. A negative value of either
;; is a printing error.
;; `print-object` (CLHS 22.1.4 / the CLOS generic function of the same name):
;; a type's own printed representation. `print`/`println`/`format`/`pprint`
;; consult it for every value they render whose type implements it — including
;; values nested inside a list — so a `defstruct`/`defenum` prints the way its
;; author decided rather than as the built-in `#<name field...>` fallback.
;;
;; CL has two separate mechanisms here and this is the one that fits a
;; statically typed language: `print-object` is a *generic function*, so a
;; class's method is written once, at the class, and type-checked there. (CL's
;; other mechanism, `set-pprint-dispatch`, keys a runtime table by type
;; *specifier* — an unchecked string here, forcing the printer to re-`match`
;; the very type its registration already knew. See implementation-log.md's
;; "print-object トレイト" section, the old TODO T5-b.)
;;
;; `escape` is CL's `*print-escape*`: true under `~s`/`prin1`/`pprint` (reader
;; syntax), false under `~a`/`princ` (human-facing). A printer that doesn't
;; care can ignore it — Rust's `Display` and `Debug` folded into one method.
;;
;; A generic type reaches its own method too: the type key a value carries
;; names its instantiation (`box<i32>`), which is what a lookup needs to find
;; the body monomorphization registered for it. That was not true before
;; 2026-08-31 -- the key said `box`, the registration said `print-object
;; <i32>`, and the impl silently never applied.
;;
;; This is also the *bound* generic code asks for when it has to render a
;; value of a type it does not know: `(impl print-object Array<T> (:where
;; (print-object T)) ...)` below, exactly as Rust's containers ask for
;; `T: Display`. `format`'s `&rest` cannot take a type variable at all
;; (`(defun show<T> ((x T)) string (format false "~a" x))` is refused: a
;; `Sexpr` encoding needs a type), so a bound is the only way to say
;; "renderable" here, and this trait is CL's name for that question.
;;
;; **The scalar types implement it** (right below) for that reason, and
;; because CL's `print-object` likewise has methods on every built-in class.
;; No *output* changes: the printer consults this trait only for a value that
;; carries a type key, which is to say a `defstruct` or `defenum` box --
;; every scalar reaches the printer as an immediate or as an untyped box and
;; never asks. What the impls buy is the bound.
(module fmt
(pub deftrait print-object ()
  (defmethod print-object (self (escape bool)) string)))

;; The scalar impls. Each renders its receiver the way the printer would
;; anyway, `escape` picking `~s` over `~a` -- so `(print-object x escape)` in
;; generic code is the built-in rendering when `x` is a scalar, and the
;; author's when it is a type that wrote its own.
;;
;; A container's element type has to be one of these or a type with its own
;; impl; a bare `defstruct` that never opted in is not renderable *through
;; the bound*, and an `Array` of one prints the built-in `#<array ...>` way.
;; That is the same trade Rust makes with `Display`, and the alternative --
;; a blanket impl -- cannot be written: its body would need to render a `T`
;; it knows nothing about, which is the problem the bound exists to solve.
(impl print-object i8      (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object i16     (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object i32     (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object u8      (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object u16     (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object u32     (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object f32     (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object f64     (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object int  (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object ratio   (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object rational (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object bool    (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object char    (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object string  (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))
(impl print-object symbol  (defmethod print-object (self (escape bool)) string (if escape (format false "~s" self) (format false "~a" self))))

;; How an error prints, the way SBCL prints a condition: `~a` is its report
;; (the message, as CLHS 9.1.3 has a condition print when `*print-escape*`
;; is false), `~s` names the type around it (`#<simpleerror "boom">`).
(module %internal (pub defun error-print-object<E> ((e E) (escape bool) (name string)) string (:where (Error E))
  (if escape (format false "#<~a ~s>" name (message e)) (message e))))

(impl print-object ParseIntError
  (defmethod print-object (self (escape bool)) string (%internal::error-print-object self escape "parseinterror")))
(impl print-object ParseFloatError
  (defmethod print-object (self (escape bool)) string (%internal::error-print-object self escape "parsefloaterror")))
(impl print-object ReadError
  (defmethod print-object (self (escape bool)) string (%internal::error-print-object self escape "readerror")))
(impl print-object EvalError
  (defmethod print-object (self (escape bool)) string (%internal::error-print-object self escape "evalerror")))

;; The tuple types and the `tuple` macro, generated by `tuple_source`.
#%tuples

;; `lazy`: iterator adapters that produce elements only when asked, Rust's
;; `Iterator` methods. Each adapter is a struct implementing `Iter` around its
;; source, so they nest, and an infinite source (`iterate`, `repeat`) is fine
;; as long as something downstream stops (`take`, `take-while`). The eager
;; `map`/`filter` above stay as they are; `collect` ends a chain.
;;
;; A struct's element type `A` appears in no field when the source's own type
;; `I` already carries it; it is a parameter anyway because an `impl`'s
;; `where` can only bound the impl's own parameters. A function stored in a
;; field is bound to a local before the call: `(self::f x)` would read as a
;; path, not a call.
(module lazy
  ;; The eager versions are the standard library's, which every module reads
  ;; these names as; the lazy ones are this module's own.
  (shadow map filter take)
  (pub defstruct map-iter<I,A,U> (src I) (f (fn (A) U)))
  (impl<I,A,U> Iter map-iter<I,A,U> (:where (Iter I (Item A)))
    (:type Item U)
    (defmethod next (self) Option<U>
      (match (next self::src)
        ((Some x) (let ((f self::f)) (Option::Some (f x))))
        ((None) (Option::None)))))
  (pub defun map<I,A,U> ((it I) (f (fn (A) U))) map-iter<I,A,U> (:where (Iter I (Item A)))
    (make-instance 'map-iter :src it :f f))

  (pub defstruct filter-iter<I,A> (src I) (pred (fn (A) bool)))
  (impl<I,A> Iter filter-iter<I,A> (:where (Iter I (Item A)))
    (:type Item A)
    (defmethod next (self) Option<A>
      (let ((p self::pred) (found (the Option<A> (Option::None))))
        (while-let ((Some x) (next self::src))
          (when (p x)
            (setf found (Option::Some x))
            (break)))
        found)))
  (pub defun filter<I,A> ((it I) (pred (fn (A) bool))) filter-iter<I,A> (:where (Iter I (Item A)))
    (make-instance 'filter-iter :src it :pred pred))

  (pub defstruct take-iter<I,A> (src I) (n int))
  (impl<I,A> Iter take-iter<I,A> (:where (Iter I (Item A)))
    (:type Item A)
    (defmethod next (self) Option<A>
      (if (> self::n 0)
          (progn (setf self::n (- self::n 1)) (next self::src))
          (Option::None))))
  (pub defun take<I,A> ((it I) (n int)) take-iter<I,A> (:where (Iter I (Item A)))
    (make-instance 'take-iter :src it :n n))

  (pub defstruct take-while-iter<I,A> (src I) (pred (fn (A) bool)) (done bool))
  (impl<I,A> Iter take-while-iter<I,A> (:where (Iter I (Item A)))
    (:type Item A)
    (defmethod next (self) Option<A>
      (if self::done
          (Option::None)
          (match (next self::src)
            ((Some x) (let ((p self::pred))
                        (if (p x) (Option::Some x) (progn (setf self::done true) (Option::None)))))
            ((None) (setf self::done true) (Option::None))))))
  (pub defun take-while<I,A> ((it I) (pred (fn (A) bool))) take-while-iter<I,A> (:where (Iter I (Item A)))
    (make-instance 'take-while-iter :src it :pred pred :done false))

  (pub defstruct skip-iter<I,A> (src I) (n int))
  (impl<I,A> Iter skip-iter<I,A> (:where (Iter I (Item A)))
    (:type Item A)
    (defmethod next (self) Option<A>
      (while (> self::n 0)
        (setf self::n (- self::n 1))
        (next self::src))
      (next self::src)))
  (pub defun skip<I,A> ((it I) (n int)) skip-iter<I,A> (:where (Iter I (Item A)))
    (make-instance 'skip-iter :src it :n n))

  (pub defstruct enumerate-iter<I,A> (src I) (i int))
  (impl<I,A> Iter enumerate-iter<I,A> (:where (Iter I (Item A)))
    (:type Item #{int A})
    (defmethod next (self) Option<#{int A}>
      (match (next self::src)
        ((Some x) (let ((i self::i)) (setf self::i (+ i 1)) (Option::Some (tuple i x))))
        ((None) (Option::None)))))
  (pub defun enumerate<I,A> ((it I)) enumerate-iter<I,A> (:where (Iter I (Item A)))
    (make-instance 'enumerate-iter :src it :i 0))

  (pub defstruct zip-iter<I,J,A,B> (left I) (right J))
  (impl<I,J,A,B> Iter zip-iter<I,J,A,B> (:where (Iter I (Item A)) (Iter J (Item B)))
    (:type Item #{A B})
    (defmethod next (self) Option<#{A B}>
      (match (next self::left)
        ((Some x) (match (next self::right)
                    ((Some y) (Option::Some (tuple x y)))
                    ((None) (Option::None))))
        ((None) (Option::None)))))
  (pub defun zip<I,J,A,B> ((a I) (b J)) zip-iter<I,J,A,B> (:where (Iter I (Item A)) (Iter J (Item B)))
    (make-instance 'zip-iter :left a :right b))

  (pub defstruct chain-iter<I,J,A> (left I) (right J) (left-done bool))
  (impl<I,J,A> Iter chain-iter<I,J,A> (:where (Iter I (Item A)) (Iter J (Item A)))
    (:type Item A)
    (defmethod next (self) Option<A>
      (if self::left-done
          (next self::right)
          (match (next self::left)
            ((Some x) (Option::Some x))
            ((None) (setf self::left-done true) (next self::right))))))
  (pub defun chain<I,J,A> ((a I) (b J)) chain-iter<I,J,A> (:where (Iter I (Item A)) (Iter J (Item A)))
    (make-instance 'chain-iter :left a :right b :left-done false))

  (pub defstruct flat-map-iter<I,A,J,B> (src I) (f (fn (A) J)) (cur Option<J>))
  (impl<I,A,J,B> Iter flat-map-iter<I,A,J,B> (:where (Iter I (Item A)) (Iter J (Item B)))
    (:type Item B)
    (defmethod next (self) Option<B>
      (let ((out (the Option<B> (Option::None))))
        (loop
          (match self::cur
            ((Some inner)
             (match (next inner)
               ((Some y) (setf out (Option::Some y)) (break))
               ((None) (setf self::cur (the Option<J> (Option::None))))))
            ((None)
             (match (next self::src)
               ((Some x) (let ((f self::f)) (setf self::cur (Option::Some (f x)))))
               ((None) (break))))))
        out)))
  (pub defun flat-map<I,A,J,B> ((it I) (f (fn (A) J))) flat-map-iter<I,A,J,B>
    (:where (Iter I (Item A)) (Iter J (Item B)))
    (make-instance 'flat-map-iter :src it :f f :cur (the Option<J> (Option::None))))

  (pub defstruct iterate-iter<A> (cur A) (f (fn (A) A)) (started bool))
  (impl<A> Iter iterate-iter<A>
    (:type Item A)
    (defmethod next (self) Option<A>
      (when self::started
        (let ((f self::f)) (setf self::cur (f self::cur))))
      (setf self::started true)
      (Option::Some self::cur)))
  (pub defun iterate<A> ((seed A) (f (fn (A) A))) iterate-iter<A>
    (make-instance 'iterate-iter :cur seed :f f :started false))

  (pub defstruct repeat-iter<A> (elem A))
  (impl<A> Iter repeat-iter<A>
    (:type Item A)
    (defmethod next (self) Option<A> (Option::Some self::elem)))
  (pub defun repeat<A> ((x A)) repeat-iter<A> (make-instance 'repeat-iter :elem x)))

;; ---------------------------------------------------------------------------
;; `HashSet<T>`, `SortedTable<K,V>`, `Deque<T>`: Rust's `HashSet`, `BTreeMap`
;; and `VecDeque`, each created with `new`. The method names follow `HashTable` (`get` `set` `remove`
;; `count` `clear`); a set's add is `insert`, as in Rust.
;; `iter` walks a snapshot, as `HashTable`'s does, so changing the collection
;; inside a `doiter` over it is not seen by that loop.

;; A set is a table whose values are `()`. `(HashSet::new :test 'equal)` is
;; `(HashSet::with-table (%internal::hashtable-equal))` (`typeck::path_call`),
;; and `(HashSet::new)` an `eql` set.
(module collections
(pub defstruct HashSet<T> (table HashTable<T,()>))
(impl<T> HashSet<T>
  (pub defmethod new () HashSet<T> (make-instance 'HashSet :table (the HashTable<T,()> (HashTable::new))))
  (defmethod with-table ((table HashTable<T,()>)) HashSet<T> (make-instance 'HashSet :table table))
  (pub defmethod insert (self (x T)) bool
    (if (is-some (get self::table x)) false (progn (set self::table x ()) true)))
  (pub defmethod contains (self (x T)) bool
    (is-some (get self::table x)))
  (pub defmethod remove (self (x T)) bool
    (is-some (remove self::table x)))
  (pub defmethod count (self) int (count self::table))
  (pub defmethod clear (self) () (clear self::table))
  (pub defmethod iter (self) vector-iter<T> (iter (keys self::table))))
;; `insert`, without its answer of whether `x` was new.
(impl<T> Push HashSet<T>
  (:type Item T)
  (defmethod push (self (x T)) () (insert self x) ()))
(impl<T> print-object HashSet<T> (:where (print-object T))
  (defmethod print-object (self (escape bool)) string
    (let ((out "#<hashset"))
      (doiter (x (iter self))
        (setf out (append (append out " ") (print-object x escape))))
      (append out ">")))))

;; The sets `(HashSet::new :test ...)` makes (`typeck::path_call`).
(module %internal
(pub defun hashset-eq<T> () std::collections::HashSet<T> (std::collections::HashSet::with-table (std::%internal::hashtable-eq)))
(pub defun hashset-eql<T> () std::collections::HashSet<T> (std::collections::HashSet::with-table (std::%internal::hashtable-eql)))
(pub defun hashset-equal<T> () std::collections::HashSet<T> (:where (Hash T)) (std::collections::HashSet::with-table (std::%internal::hashtable-equal)))
(pub defun hashset-equalp<T> () std::collections::HashSet<T> (std::collections::HashSet::with-table (std::%internal::hashtable-equalp))))

;; Sorted parallel vectors of keys and values, found by binary search on
;; `<`. Lookup is a binary search; `set` of a new key and `remove` shift the
;; elements after it. Iterating gives `#{key value}` tuples in key order.
(module %internal (pub defun sorted-position<K> ((ks Vector<K>) (k K)) int (:where (Ord K))
  (let ((lo 0) (hi (len ks)))
    (while (< lo hi)
      (let ((mid (truncate (+ lo hi) 2)))
        (if (< (get ks mid) k) (setf lo (+ mid 1)) (setf hi mid))))
    lo)))
(module %internal (pub defun vector-insert-at<T> ((v Vector<T>) (i int) (x T)) ()
  (push v x)
  (let ((j (- (len v) 1)))
    (while (> j i)
      (set v j (get v (- j 1)))
      (setf j (- j 1)))
    (set v i x))))
(module %internal (pub defun vector-remove-at<T> ((v Vector<T>) (i int)) T
  (let ((x (get v i)) (j i) (n (- (len v) 1)))
    (while (< j n)
      (set v j (get v (+ j 1)))
      (setf j (+ j 1)))
    (pop v)
    x)))
(module collections
(pub defstruct SortedTable<K,V> (ks Vector<K>) (vs Vector<V>))
(impl<K,V> SortedTable<K,V>
  (pub defmethod new () SortedTable<K,V>
    (make-instance 'SortedTable :ks (the Vector<K> (Vector::new)) :vs (the Vector<V> (Vector::new))))
  (pub defmethod get (self (k K)) Option<V> (:where (Ord K))
    (let ((i (std::%internal::sorted-position self::ks k)))
      (if (and (< i (len self::ks)) (equal (get self::ks i) k))
          (Option::Some (get self::vs i))
          (Option::None))))
  (pub defmethod set (self (k K) (v V)) () (:where (Ord K))
    (let ((i (std::%internal::sorted-position self::ks k)))
      (if (and (< i (len self::ks)) (equal (get self::ks i) k))
          (set self::vs i v)
          (progn (std::%internal::vector-insert-at self::ks i k)
                 (std::%internal::vector-insert-at self::vs i v)))))
  (pub defmethod remove (self (k K)) Option<V> (:where (Ord K))
    (let ((i (std::%internal::sorted-position self::ks k)))
      (if (and (< i (len self::ks)) (equal (get self::ks i) k))
          (progn (std::%internal::vector-remove-at self::ks i)
                 (Option::Some (std::%internal::vector-remove-at self::vs i)))
          (Option::None))))
  (pub defmethod count (self) int (len self::ks))
  (pub defmethod clear (self) ()
    (while (> (len self::ks) 0) (pop self::ks) (pop self::vs)))
  (pub defmethod keys (self) Vector<K> (collect (iter self::ks)))
  (pub defmethod values (self) Vector<V> (collect (iter self::vs)))
  (pub defmethod iter (self) vector-iter<#{K V}>
    (let ((out (the Vector<#{K V}> (Vector::new))) (i 0))
      (while (< i (len self::ks))
        (push out (tuple (get self::ks i) (get self::vs i)))
        (setf i (+ i 1)))
      (iter out))))
(impl<K,V> print-object SortedTable<K,V> (:where (print-object K) (print-object V))
  (defmethod print-object (self (escape bool)) string
    (let ((out "#<sortedtable"))
      (doiter (#{k v} (iter self))
        (setf out (append (append (append (append out " ") (print-object k escape)) " ") (print-object v escape))))
      (append out ">")))))


;; Two stacks back to back: `before` holds the front half reversed (its top
;; is the first element), `after` the back half in order. A pop from an empty
;; side moves half of the other side across, so a run of pops from one end
;; costs a constant amount per element.
(module collections
(pub defstruct Deque<T> (before Vector<T>) (after Vector<T>))
(impl<T> Deque<T>
  (pub defmethod new () Deque<T>
    (make-instance 'Deque :before (the Vector<T> (Vector::new)) :after (the Vector<T> (Vector::new))))
  (pub defmethod count (self) int (+ (len self::before) (len self::after)))
  (pub defmethod push-front (self (x T)) () (push self::before x))
  (pub defmethod push-back (self (x T)) () (push self::after x))))
(module %internal (pub defun deque-refill<T> ((into Vector<T>) (from Vector<T>)) ()
  (let ((n (len from)) (h (truncate (+ (len from) 1) 2)) (rest (the Vector<T> (Vector::new))))
    (let ((i (- h 1)))
      (while (>= i 0) (push into (get from i)) (setf i (- i 1))))
    (let ((i h)) (while (< i n) (push rest (get from i)) (setf i (+ i 1))))
    (while (> (len from) 0) (pop from))
    (doiter (x (iter rest)) (push from x)))))
(module collections
(impl<T> Deque<T>
  (pub defmethod pop-front (self) Option<T>
    (when (= 0 (len self::before)) (std::%internal::deque-refill self::before self::after))
    (pop self::before))
  (pub defmethod pop-back (self) Option<T>
    (when (= 0 (len self::after)) (std::%internal::deque-refill self::after self::before))
    (pop self::after))
  (pub defmethod get (self (i int)) Option<T>
    (let ((nf (len self::before)))
      (cond ((or (< i 0) (>= i (count self))) (Option::None))
            ((< i nf) (Option::Some (get self::before (- nf 1 i))))
            (true (Option::Some (get self::after (- i nf)))))))
  (pub defmethod set (self (i int) (x T)) ()
    (let ((nf (len self::before)))
      (cond ((or (< i 0) (>= i (count self)))
             (panic (format false "Deque::set: index ~a is out of range for count ~a" i (count self))))
            ((< i nf) (set self::before (- nf 1 i) x))
            (true (set self::after (- i nf) x)))))
  (pub defmethod front (self) Option<T> (get self 0))
  (pub defmethod back (self) Option<T> (get self (- (count self) 1)))
  (pub defmethod clear (self) ()
    (while (> (len self::before) 0) (pop self::before))
    (while (> (len self::after) 0) (pop self::after)))
  (pub defmethod iter (self) vector-iter<T>
    (let ((out (the Vector<T> (Vector::new))) (i (- (len self::before) 1)))
      (while (>= i 0) (push out (get self::before i)) (setf i (- i 1)))
      (doiter (x (iter self::after)) (push out x))
      (iter out))))
(impl<T> Push Deque<T>
  (:type Item T)
  (defmethod push (self (x T)) () (push-back self x)))
;; The back, where `push` adds.
(impl<T> Pop Deque<T>
  (:type Item T)
  (defmethod pop (self) Option<T> (pop-back self)))
(impl<T> print-object Deque<T> (:where (print-object T))
  (defmethod print-object (self (escape bool)) string
    (let ((out "#<deque"))
      (doiter (x (iter self))
        (setf out (append (append out " ") (print-object x escape))))
      (append out ">")))))

;; `pprint-exit-if-list-exhausted` (CLHS): leave the enclosing
;; `pprint-logical-block` when its list is used up. CL implements this as a
;; non-local exit from the block; typelisp has no general escape, so it exits
;; the enclosing `loop` instead — which is exactly where CL's own idiom always
;; puts it:
;;
;;   (pprint-logical-block (xs :prefix "(" :suffix ")")
;;     (loop (pprint-exit-if-list-exhausted)
;;           (print "~w" (pprint-pop))
;;           (if (pprint-list-exhausted) () (progn (print " ") (pprint-newline :fill)))))
(module fmt
(pub defmacro pprint-exit-if-list-exhausted ()
  `(if (pprint-list-exhausted) (break) ())))

;; The "what to print" controls (CLHS 22.1.1), read by the printer
;; on every printing operation just like the layout controls. All of the printer
;; control variables are defined at the top of this prelude.
;;
;; `*print-level*`/`*print-length*` bound how much of a nested structure is
;; shown: an object at `*print-level*` or deeper prints as `#`, and only the
;; first `*print-length*` elements of a list (or fields of a `defstruct`/
;; `defenum` value) print, the rest as `...`. CL spells "no limit" `nil`;
;; here 0 means no limit, the same convention `*print-right-margin*` uses, and
;; a negative value is a printing error. Both default to unlimited, as CL's do.
;;
;; `*print-circle*` makes the printer walk the value first and label whatever
;; it reaches twice: the first occurrence prints as `#n=<object>` and every
;; later one as `#n#`. **This is what makes a circular structure printable at
;; all** — with it false (CL's default, kept here so existing output is
;; unchanged) printing a value that points back at itself recurses until the
;; process dies. A structure can only become circular through `setf` of a
;; field, e.g.
;;
;;   (defstruct node (val i32) (next Option<node>))
;;   (let ((a (node::new 1 (Option::None))))
;;     (setf a::next (Option::Some a))
;;     (setf *print-circle* true)
;;     (println "~a" a))            ; => #1=#<node 1 (Some #1#)>

;; The rest of CLHS 22.1.1's "what to print" controls (cl-parity-plan.md
;; Phase 7b). Rebind them for one printing operation with `dlet`, which is
;; what CL's `let` on a special variable does.
;;
;; `*print-base*` is the radix integers (`i32` and `int`) print in, 2..36;
;; anything else is a printing error, as CL says it is. `*print-radix*` adds
;; the marker that makes the result read back as the same number whatever
;; `*read-base*` is: `#b`/`#o`/`#x` or `#NNr` before the sign, and a trailing
;; `.` in base 10.

;; `*print-readably*` prints so the result reads back as an equal object:
;; escapes on whatever the caller asked for, and the `*print-level*`/
;; `*print-length*` cuts off. **CL's other half is missing on purpose**: CL
;; signals `print-not-readable` for a value with no readable form, and this
;; language has no condition to signal and no way to decide the question for
;; a type whose `print-object` may print anything at all.

;; `*print-lines*` caps how many lines one pretty-printed value may take,
;; marking the cut with CL's `..`. A layout control like
;; `*print-right-margin*`, so it only bites while `*print-pretty*` is on; 0 is
;; CL's `nil` (no limit), and a negative value is a printing error.

;; `*print-array*` (defined with the other printer variables at the top)
;; chooses whether a `Vector<T>` or an `Array<T>` shows its contents. True
;; (CL's default) prints CL's own array syntax -- `#(1 2 3)` for a vector or a
;; rank-1 array, `#2A((1 2) (3 4))` for any other rank; false prints just the
;; type and shape, `#<Vector<int> 3>` and `#<array 2x3>`, which is what CL's
;; "in a way that does not reveal the contents" comes to here. A vector is
;; printed by the built-in printer, an array by `Array<T>`'s own
;; `print-object` method below, because the array is a prelude type and its
;; rendering is written in typelisp like any other.
;;
;; CL counts a bit vector as an array and lets this variable suppress that
;; too, but `BitVector` here has no `print-object` of its own to suppress --
;; it prints the built-in `#<bitvector ...>` way, and giving it CL's `#*1011`
;; syntax is a separate piece of work this one does not need.

;; `*print-escape*` is the default `prin1`-vs-`princ` choice, and the one
;; thing `write`/`write-to-string` consult that the other printers do not.
;; CL says the same: `~s`/`prin1`/`pprint` bind it to true and `~a`/`princ` to
;; false for the extent of their own call, so it is only *read* where nobody
;; bound it — which is exactly `write`.
;;
;; A `print-object` method should read its own `escape` parameter rather than
;; this global: the parameter carries the per-call value the directive picked,
;; and this one only says what `write` starts from.
(module fmt
(pub defvar (*print-escape* bool) true))

;; ---------------------------------------------------------------------------
;; `random-state` (CLHS 12.1.6): a mutable PRNG stream. The actual
;; bit-twiddling (a fixed-width xorshift step) lives in Rust — see
;; `typelisp_rt::xorshift64_step` — since typelisp has no bitwise operators
;; to write it in directly; `make-random-state-fresh`/`random-state-copy`/
;; `random-state-next` (defined in `typeck::builtins`) are the three native primitives everything below builds on.
;;
;; `*random-state*` is CL's own special variable holding the "current"
;; default stream `random` draws from when no state is given; typelisp has no
;; dynamic binding, so — like every other `*...*` global in this prelude —
;; it's an ordinary assignable one instead, seeded fresh once at prelude load.
(module random
(pub defvar (*random-state* random-state) (std::%internal::make-random-state-fresh))

;; CL's `random`: `(random limit &optional random-state)`. Omitting the state
;; draws from (and advances) `*random-state*`; passing one draws from (and
;; advances) that instead.
(pub defun random ((n int) &optional (state random-state)) int
  (match state
    ((Some s) (std::%internal::random-state-next s n))
    ((None) (std::%internal::random-state-next *random-state* n))))

;; CL's `random-state-p`: always `true` for any argument that type-checks at
;; all — unlike CL, a statically typed `random-state` parameter already rules
;; out every non-`random-state` argument at compile time, so there is nothing
;; left for this to test at run time. Kept only for the CL name/signature.
(pub defun random-state-p ((x random-state)) bool true)

;; CL's `make-random-state`: `(make-random-state &optional state)`. A
;; deliberate simplification of CL's three-way `nil`/`t`/`random-state`
;; argument (a static type can't express that union cleanly) — omitting the
;; argument here means "fresh, entropy-seeded" (CL's `t` case, and the one
;; that's actually useful in practice), not "copy of `*random-state*`" (CL's
;; `nil` case); passing an explicit state still copies it, same as CL.
(pub defun make-random-state (&optional (state random-state)) random-state
  (match state
    ((Some s) (std::%internal::random-state-copy s))
    ((None) (std::%internal::make-random-state-fresh)))))

;; ---------------------------------------------------------------------------
;; Time (CLHS 25.1). `internal-time-units-per-second` is CL's own constant of
;; that name — the unit `get-internal-real-time` counts in; the value is this
;; implementation's choice (microseconds), not something CL fixes, matching
;; every real CL implementation's own "implementation-defined granularity"
;; latitude.
(module time
(pub defvar (internal-time-units-per-second int) 1000000)

;; The two clock readings, as structs rather than numbers.
;;
;; Neither count fits an `i32`, and `i32` is the widest fixed-width integer
;; type there is (`types::Type::is_integer`): a universal time passed 2^31
;; seconds in 1968, and a microsecond count does so in about 35 minutes. So
;; each is split along the seam its own domain already has — a universal time
;; into days and the second within the day, an internal time into seconds and
;; the microsecond within the second. `decode-universal-time`'s first step
;; used to be exactly that division, so the split costs nothing and removes
;; one.
;;
;; `Heap`'s builtin type-key table names both (`TypeId::UNIVERSAL_TIME` /
;; `INTERNAL_TIME`): `get-universal-time`, `get-internal-real-time` and
;; `file-modified-date` build them from Rust, below the checker.
(pub defstruct universal-time
  "A CL universal time: whole days since 1900-01-01 UTC, and the second
   within that day (0..86399)."
  (pub day int) (pub second int))

(pub defstruct internal-time
  "A `get-internal-real-time` reading: whole seconds since the process's
   reference point, and the microsecond within that second (0..999999)."
  (pub second int) (pub microsecond int))

;; Both print as the integer CL has for them (SBCL's `get-universal-time` and
;; `get-internal-real-time` return plain integers): seconds since 1900 for a
;; universal time, `internal-time-units-per-second` ticks for an internal one.
(impl print-object universal-time
  (defmethod print-object (self (escape bool)) string
    (format false "~d" (+ (* self::day 86400) self::second))))
(impl print-object internal-time
  (defmethod print-object (self (escape bool)) string
    (format false "~d" (+ (* self::second internal-time-units-per-second) self::microsecond))))

(pub defun internal-time-seconds ((it internal-time)) f64
  "`it` as a number of seconds — what a difference of two readings is
   reported in."
  (+ (int->float it::second)
     (/ (int->float it::microsecond) (int->float internal-time-units-per-second)))))



;; ---------------------------------------------------------------------------
;; Pathnames (CLHS 19).
;;
;; A pathname is a file name taken apart: the directory components, the name,
;; the type (what most systems call the extension), and whether it starts at
;; the root. Taking it apart and putting it back together is pure string work,
;; so this whole layer is typelisp -- the native side never sees a pathname,
;; only the string `namestring` renders.
;;
;; Where CL accepts a *pathname designator* -- a string or a pathname --
;; wherever a file is named, this accepts any `Pathish`. Both types implement
;; it and every file operation below is generic over it, so `(open-input
;; "log/today.txt")` and `(open-input p)` are the same ordinary call with no
;; run-time test between them, and a `string` still costs no parse.
;;
;; Deliberately not all of CL's model: no host, device or version component,
;; no wild pathnames or `directory` matching, and no logical pathnames. Those
;; answer to filesystems this does not run on. The separator is `/`.

;; ---------------------------------------------------------------------------
;; Complex numbers (CL parity Phase 1d).
;;
;; **A prelude type, not a built-in one.** The plan called for the
;; treatment `int`'s bignum box and `ratio` get — a heap-boxed `TAG_BOXED`
;; pointer with Rust arithmetic behind it — "following the precedent". The
;; precedent does not reach here: those two are in Rust because `BigInt`/`BigRational`
;; arithmetic is not expressible in this language, and a complex over two
;; `f64`s is nothing but `f64` arithmetic. Written as a `defstruct` it needs no
;; new `Repr`, no `rt_*` shim, no island lowering and no artifact surgery, and
;; it compiles through the ordinary path the day it is written.
;;
;; **Two departures from CL, both forced by static typing:**
;;
;; 1. The components are `f64`. CL's complex can hold rationals, and
;;    `(complex 1 2)` is a *different type* from `(complex 1.0 2.0)`; a static
;;    type has to pick one, and the one the transcendental functions all
;;    produce is the float one.
;; 2. `(sqrt -1.0)` is still a real `sqrt` of a negative — NaN, as before. CL
;;    can return a complex from a real function because its `sqrt` answers a
;;    union type; here `sqrt` on `f64` has to return `f64`. Complex results
;;    come from complex arguments: `(sqrt (complex::new -1.0 0.0))` is `i`.
;;
;; The struct's fields are `pub` so `z::re` reads like `z::x` on any other
;; struct; `realpart`/`imagpart` are the CL spellings of the same reads.
(module num
(pub defstruct complex (pub re f64) (pub im f64))

;; CL's two-argument `atan`, which `phase` is built on. `(atan y x)` is sugar
;; for this (`typeck::expr`, the same arity dispatch two-argument `log`
;; uses) — a method cannot overload on arity, and `atan` is a built-in `f64`
;; method already.
(pub defun atan2 ((y f64) (x f64)) f64
  "The angle of the vector `(x,y)`, in (-pi,pi]. CL's `(atan y x)`."
  (if (> x 0.0)
      (atan (/ y x))
      (if (< x 0.0)
          (if (>= y 0.0) (+ (atan (/ y x)) pi) (- (atan (/ y x)) pi))
          (if (> y 0.0)
              (/ pi 2.0)
              (if (< y 0.0) (* (/ pi 2.0) -1.0) 0.0)))))

;; CL's `complex` constructor. `complex::new` is the same thing spelled the way
;; every other struct is built.
(pub defun complex ((re f64) (im f64)) complex (make-instance 'complex :re re :im im))

;; `realpart`/`imagpart` answer for reals too, exactly as in CL: every real is
;; a complex whose imaginary part is zero. That is what lets a caller take the
;; real part of something without knowing which it has.
(impl complex
  (pub defmethod realpart (self) f64 self::re)
  (pub defmethod imagpart (self) f64 self::im))
(impl f64
  (pub defmethod realpart (self) f64 self)
  (pub defmethod imagpart (self) f64 0.0))

(impl complex
  (pub defmethod conjugate (self) complex (make-instance 'complex :re self::re :im (* self::im -1.0))))
(impl f64
  (pub defmethod conjugate (self) f64 self))

(impl complex
  (pub defmethod phase (self) f64
    "The angle of `self` in the complex plane, in (-pi,pi]."
    (atan2 self::im self::re)))
(impl f64
  (pub defmethod phase (self) f64 (if (< self 0.0) pi 0.0)))

(pub defun cis ((theta f64)) complex
  "`e^(i*theta)` — the unit complex at angle `theta`."
  (make-instance 'complex :re (cos theta) :im (sin theta)))

;; Arithmetic. These are methods named for the operators, which is allowed
;; because `complex` is not a primitive with a built-in table of its own —
;; the reason `impl Add i32` cannot name its method `+` (see the arithmetic
;; traits above) does not apply here.
(impl complex
  (pub defmethod + (self (other complex)) complex
    (make-instance 'complex :re (+ self::re other::re) :im (+ self::im other::im)))
  (pub defmethod - (self (other complex)) complex
    (make-instance 'complex :re (- self::re other::re) :im (- self::im other::im)))
  (pub defmethod * (self (other complex)) complex
    (make-instance 'complex :re (- (* self::re other::re) (* self::im other::im))
                  :im (+ (* self::re other::im) (* self::im other::re))))
  (pub defmethod / (self (other complex)) complex
    (let ((d (+ (* other::re other::re) (* other::im other::im))))
      (make-instance 'complex :re (/ (+ (* self::re other::re) (* self::im other::im)) d)
                    :im (/ (- (* self::im other::re) (* self::re other::im)) d))))
  (pub defmethod = (self (other complex)) bool
    (if (= self::re other::re) (= self::im other::im) false))
  (pub defmethod /= (self (other complex)) bool (not (= self other))))
(impl Equal complex (defmethod equal (self (other Self)) bool (= self other)))
;; No `Ord`: the complex numbers are not ordered, and CL's `<` rejects them
;; for the same reason.

(impl complex
  (pub defmethod abs (self) f64
    "The modulus. A *real*, as in CL — the one `abs` whose result is not the
   receiver's own type."
    (sqrt (+ (* self::re self::re) (* self::im self::im))))
  (pub defmethod zerop (self) bool
    (if (= self::re 0.0) (= self::im 0.0) false))
  (pub defmethod exp (self) complex
    (let ((m (exp self::re)))
      (make-instance 'complex :re (* m (cos self::im)) :im (* m (sin self::im)))))
  (pub defmethod log (self) complex
    "The principal branch: `log|z| + i*phase(z)`."
    (make-instance 'complex :re (log (abs self)) :im (phase self)))
  (pub defmethod sqrt (self) complex
    "The principal square root, from the half-angle form."
    (let ((m (sqrt (abs self))) (h (/ (phase self) 2.0)))
      (make-instance 'complex :re (* m (cos h)) :im (* m (sin h)))))
  (pub defmethod expt (self (power complex)) complex
    "`z^w` as `exp(w * log z)`. `(expt 0 0)` is 1, as in CL."
    (if (zerop self)
        (if (zerop power) (make-instance 'complex :re 1.0 :im 0.0) (make-instance 'complex :re 0.0 :im 0.0))
        (exp (* power (log self))))))

;; CL prints a complex as `#C(re im)`, and reads it back the same way — the
;; reader half is not here (this language has no `#C` syntax), so `escape`
;; changes nothing.
(impl print-object complex
  (defmethod print-object (self (escape bool)) string
    (format false "#C(~a ~a)" self::re self::im))))

(module path
(pub defstruct pathname
  (directory Vector<string>)
  (name Option<string>)
  ;; CL's "type". Named `extension` here to keep the field out of the way of
  ;; `(:type ...)`, which is `impl` syntax; `pathname-type` is the reader.
  (extension Option<string>)
  (absolutep bool)))

(module %internal (pub defun split-on-slash ((s string)) Vector<string>
  "Every `/`-separated piece, empty ones included -- so a leading `/` yields a
   leading empty piece, and a trailing one a trailing empty piece."
  (let ((out (the Vector<string> (Vector::new))) (cur "") (i 0) (n (length s)))
    (progn
      (while (< i n)
        (let ((c (ref s i)))
          (progn
            (if (equal c #\/)
                (progn (push out cur) (setf cur "") ())
                (progn (setf cur (append cur (char->string c))) ()))
            (setf i (+ i 1))
            ())))
      (push out cur)
      out))))

(module %internal (pub defun name-type-dot ((file string)) int
  "Where the `.` separating name from type is, or -1. The *last* dot, and
   never the first character: `archive.tar.gz` is `archive.tar` of type `gz`,
   while `.gitignore` is all name, as in CL."
  (let ((at -1) (i 1) (n (length file)))
    (progn
      (while (< i n)
        (progn
          (if (equal (ref file i) #\.) (progn (setf at i) ()) ())
          (setf i (+ i 1))
          ()))
      at))))

(module path
(pub defun parse-namestring ((s string)) pathname
  "Take a file name apart. A trailing `/` (or an empty name) means a pathname
   with no name -- a directory."
  (let ((parts (std::%internal::split-on-slash s))
        (dirs (the Vector<string> (Vector::new)))
        (file "")
        (i 0))
    (progn
      (let ((n (len parts)))
        (while (< i n)
          (let ((seg (get parts i)))
            (progn
              (if (= i (- n 1))
                  (progn (setf file seg) ())
                  ;; Empty pieces are the leading `/` and any doubled one:
                  ;; both say something about the shape, nothing about a
                  ;; directory name.
                  (if (equal seg "") () (progn (push dirs seg) ())))
              (setf i (+ i 1))
              ()))))
      (make-instance 'pathname
        :directory dirs
        :name (if (equal file "")
            (Option::None)
            (let ((at (std::%internal::name-type-dot file)))
              (if (< at 0) (Option::Some file) (Option::Some (substring file 0 at)))))
        :extension (let ((at (std::%internal::name-type-dot file)))
          (if (< at 0) (Option::None) (Option::Some (substring file (+ at 1) (length file)))))
        :absolutep (and (> (length s) 0) (equal (ref s 0) #\/)))))))

(module %internal (pub defun pathname-file-part ((p pathname)) string
  "`name.type`, as text -- \"\" for a pathname naming only a directory."
  (append
    (match p::name ((Some x) x) ((None) ""))
    (match p::extension ((Some x) (append "." x)) ((None) "")))))

(module %internal (pub defun pathname-directory-part ((p pathname)) string
  "The directory components, each with its `/`, after a leading `/` if the
   pathname is absolute."
  (let ((out (if p::absolutep "/" "")) (i 0) (n (len p::directory)))
    (progn
      (while (< i n)
        (progn
          (setf out (append (append out (get p::directory i)) "/"))
          (setf i (+ i 1))
          ()))
      out))))

;; The pathname designator. Two implementations, and no more are expected:
;; the point is that a file operation can take either without asking which.
(module path
(pub deftrait Pathish ()
  "What can name a file: a `string` or a `pathname`."
  (defmethod namestring (self) string)
  (defmethod to-pathname (self) pathname))

(impl Pathish string
  ;; A string is already its own namestring -- the whole reason file
  ;; operations take `Pathish` rather than `pathname` is that this case costs
  ;; nothing.
  (defmethod namestring (self) string self)
  (defmethod to-pathname (self) pathname (parse-namestring self)))

(impl Pathish pathname
  (defmethod namestring (self) string (append (std::%internal::pathname-directory-part self) (std::%internal::pathname-file-part self)))
  (defmethod to-pathname (self) pathname self))

;; CL's `#P"..."` (CLHS 22.1.3.11) when it has to read back, the namestring
;; otherwise — SBCL's two answers.
(impl print-object pathname
  (defmethod print-object (self (escape bool)) string
    (if escape (format false "#P~s" (namestring self)) (namestring self))))

(pub defun make-pathname (&key (directory Vector<string> (Vector::new))
                               (name string)
                               (type string)
                               (absolute bool false)) pathname
  "Build a pathname from the components you have. Omitted `name`/`type` stay
   absent, which is what `merge-pathnames` fills in."
  (make-instance 'pathname :directory directory :name name :extension type :absolutep absolute))

(pub defun pathname-directory<P> ((p P)) Vector<string> (:where (Pathish P))
  "The directory components, outermost first."
  (let ((q (to-pathname p))) q::directory))

(pub defun pathname-name<P> ((p P)) Option<string> (:where (Pathish P))
  "The name, without the type. `None` for a pathname naming a directory."
  (let ((q (to-pathname p))) q::name))

(pub defun pathname-type<P> ((p P)) Option<string> (:where (Pathish P))
  "The type -- the extension after the last dot."
  (let ((q (to-pathname p))) q::extension))

(pub defun pathname-absolute-p<P> ((p P)) bool (:where (Pathish P))
  "Whether it starts at the root."
  (let ((q (to-pathname p))) q::absolutep))

(pub defun directory-namestring<P> ((p P)) string (:where (Pathish P))
  "Everything up to and including the last `/`."
  (std::%internal::pathname-directory-part (to-pathname p)))

(pub defun file-namestring<P> ((p P)) string (:where (Pathish P))
  "The `name.type` part alone."
  (std::%internal::pathname-file-part (to-pathname p)))

(pub defun merge-pathnames<P,D> ((p P) (default D)) pathname (:where (Pathish P) (Pathish D))
  "Fill in whatever `p` leaves out from `default`, as CL's does: a missing
   name or type is taken over, and a *relative* `p` is placed under
   `default`'s directory. An absolute `p` keeps its own directory."
  (let ((a (to-pathname p)) (b (to-pathname default)))
    (make-instance 'pathname
      :directory (if a::absolutep
          a::directory
          (let ((dirs (the Vector<string> (Vector::new))))
            (progn
              (doiter (d (iter b::directory)) (push dirs d))
              (doiter (d (iter a::directory)) (push dirs d))
              dirs)))
      :name (match a::name ((Some x) (Option::Some x)) ((None) b::name))
      :extension (match a::extension ((Some x) (Option::Some x)) ((None) b::extension))
      :absolutep (if a::absolutep true b::absolutep))))

(pub defun enough-namestring<P,D> ((p P) (default D)) string (:where (Pathish P) (Pathish D))
  "As much of `p` as it takes to name it relative to `default` -- `p` with
   `default`'s directory prefix removed, or all of `p` when it does not start
   there."
  (let ((full (namestring p)) (prefix (directory-namestring default)))
    (if (and (> (length prefix) 0)
             (<= (length prefix) (length full))
             (equal (substring full 0 (length prefix)) prefix))
        (substring full (length prefix) (length full))
        full))))

;; ---------------------------------------------------------------------------
;; Streams (CLHS 21) and files (CLHS 20).
;;
;; Where CL has a class hierarchy this has a *trait* hierarchy, which is the
;; same idea without needing subtyping: `Stream` for what every stream can do,
;; `InputStream`/`OutputStream` for direction, and `CharInput`/`CharOutput`
;; for the character-specific operations. A function that reads characters
;; takes `(:where (CharInput S))` or a `:dyn CharInput`, and every stream type
;; -- built-in or user-defined -- fits.
;;
;; Two things this buys that a single `stream` type could not:
;;
;;   * Composite streams are ordinary structs *here*, not variants of a native
;;     enum. `broadcast-stream` below is eight lines and needs no support from
;;     Rust at all, because it just holds `Vector<:dyn CharOutput>`.
;;   * User types are streams. Implement `CharOutput` for your own type and
;;     every function below works on it.
;;
;; The native layer (`typelisp_rt::stream`) knows only about leaf backends -- files,
;; strings, the three standard streams -- addressed by an opaque `i32` handle.
;; A concrete stream type is a struct holding one, and the field is not `pub`,
;; so handles cannot be forged.
;;
;; NOTE: closing is explicit. A stream is not closed when it becomes garbage
;; (the collector only runs when the cons arena fills, so a finalizer would
;; fire unpredictably or never). Prefer `with-open-file`, which closes for you.

(module io
(pub deftrait Stream ()
  "What every stream can do, whatever it carries and whichever way it goes."
  (defmethod open-stream-p (self) bool)
  (defmethod close (self) ()))

;; Direction. `Item` is left open so a byte stream can pin it to `i32` later
;; without a parallel trait hierarchy; the character layers below pin it.
(pub deftrait InputStream (Stream)
  "A stream that yields items."
  (:type Item)
  ;; `read-item` yields the next item, or `None` at end of input. Said in a
  ;; comment because a bodyless signature cannot carry a docstring: a trailing
  ;; string *is* the default body (`docs/ja/reference/syntax.md` §3.9), and one typed
  ;; `string` where `Option<Item>` is declared -- which is exactly what this
  ;; docstring used to be, unnoticed until `deftrait` began checking its
  ;; default bodies at the declaration.
  (defmethod read-item (self) Option<Item>)
  ;; Whether the next `read-item` can answer without waiting.
  ;;
  ;; The default is `false`, and it is the same choice `at-line-start` makes
  ;; below and for the same reason: only the stream itself knows, so the
  ;; default has to be the answer that is never a lie. `false` says "nothing
  ;; is known to be ready", which is always true; `true` would be a guess,
  ;; and a wrong one makes `read-char-no-hang` block -- the one thing its
  ;; name promises it will not do. Every built-in stream overrides this. A
  ;; user stream that can tell should too: with the default it never reports
  ;; anything ready, so `read-char-no-hang` on it always answers `None`.
  (defmethod listen (self) bool false))

(pub deftrait OutputStream (Stream)
  "A stream that accepts items."
  (:type Item)
  (defmethod write-item (self (x Item)) ()))

;; The character layers. Pinning `Item` to `char` in the supertrait list is
;; what lets these carry default bodies written in terms of characters --
;; every method below is a default, so implementing `CharInput` for a type
;; that already implements `InputStream` with `Item = char` costs one line.
(pub deftrait CharInput ((InputStream (Item char)))
  "A character input stream. Every method has a default body."
  (defmethod read-char (self) Option<char>
    "The next character, or `None` at end of input."
    (read-item self))
  (defmethod read-char-no-hang (self) Option<char>
    "The next character, but only if it is already there: `None` rather than
     a wait. Answers `None` for a stream whose `listen` is the default."
    (if (listen self) (read-char self) (Option::None)))
  (defmethod read-sequence (self (into Vector<char>) (n int)) int
    "Read up to `n` characters, pushing each onto `into`; the count actually
     read, which is short of `n` only at end of input. CL's `read-sequence`
     fills an existing sequence between `:start` and `:end` and answers the
     index it stopped at; a `Vector` grows, so this appends and answers the
     count -- the same fact without the index arithmetic."
    (let ((got 0) (going true))
      (while going
        (if (>= got n)
            (progn (setf going false) ())
            (match (read-char self)
              ((Some c) (progn (push into c) (setf got (+ got 1)) ()))
              ((None) (progn (setf going false) ())))))
      got))
  (defmethod read-line (self) Option<string>
    "Up to (and consuming) the next newline. `None` only at end of input, so
     a final line with no newline is still returned."
    (match (read-item self)
      ((None) (Option::None))
      ((Some first)
       (let ((out "") (c first) (going true))
         (while going
           (if (equal c #\newline)
               (progn (setf going false) ())
               (progn
                 (setf out (append out (char->string c)))
                 (match (read-item self)
                   ((None) (progn (setf going false) ()))
                   ((Some next) (progn (setf c next) ()))))))
         (Option::Some out)))))
  (defmethod read-all (self) string
    "Everything left, as one string."
    (let ((out ""))
      (loop
        (match (read-item self)
          ((None) (break))
          ((Some c) (setf out (append out (char->string c))))))
      out)))

;; Pushback. Separate from `CharInput` because it is the one input operation
;; that cannot have a default body: putting a character back needs somewhere
;; to put it, and only the stream has that. The native-backed streams keep
;; theirs in the native layer; anything else gets pushback by wrapping
;; (`make-peek-stream`, below).
;;
;; This is what `read-sexpr` needs and `read-char`/`read-line` do not: finding
;; where an atom ends means looking at the character *after* it, which the
;; next read must still see.
(pub deftrait PeekInput (CharInput)
  "A character input stream that can put a character back. One is enough --
   that is all CL's `unread-char` promises."
  (defmethod unread-char (self (c char)) ())
  (defmethod peek-char (self) Option<char>
    "The next character, without consuming it."
    (match (read-char self)
      ((None) (Option::None))
      ((Some c) (progn (unread-char self c) (Option::Some c))))))

(pub deftrait CharOutput ((OutputStream (Item char)))
  "A character output stream. Every method has a default body."
  (defmethod write-char (self (c char)) ()
    (write-item self c))
  (defmethod write-string (self (s string)) ()
    "Write every character of `s`."
    (let ((i 0) (n (length s)))
      (while (< i n)
        (write-item self (ref s i))
        (setf i (+ i 1)))))
  (defmethod terpri (self) ()
    "Write a newline. CL's name for it."
    (write-item self #\newline))
  (defmethod write-sequence (self (from Vector<char>)) ()
    "Every character of `from`, in order. CL's `write-sequence` takes
     `:start`/`:end`; slice the vector instead."
    (doiter (c (iter from)) (write-char self c)))
  (defmethod write-line (self (s string)) ()
    "Write `s` followed by a newline."
    (progn (write-string self s) (write-item self #\newline)))
  (defmethod at-line-start (self) bool
    "Whether the next character written would begin a line. Answering this
     needs a memory of what was written last, which only the stream itself
     has -- so the default is `false`, the answer that makes `fresh-line`
     write its newline. A stream that would rather not have that newline
     overrides this (every built-in one does)."
    false)
  (defmethod fresh-line (self) ()
    "A newline, unless the stream is already at the start of a line."
    (if (at-line-start self) () (write-item self #\newline)))
  (defmethod finish-output (self) ()
    "Push buffered output to its destination. A no-op unless overridden."
    ()))

;; The byte layers, the other half of what `InputStream`/`OutputStream` left
;; `Item` open for. CL reaches these by opening a file with
;; `:element-type '(unsigned-byte 8)`; here the element type is the stream's
;; type, so a byte file is its own type and the question is settled where the
;; value is bound.
;;
;; `Item` is `i32` rather than a byte type this language does not have. The
;; value is always 0..255 -- `write-byte` refuses anything else, as CL's does.
(pub deftrait ByteInput ((InputStream (Item int)))
  "A byte input stream. Every method has a default body."
  (defmethod read-byte (self) Option<int>
    "The next byte, or `None` at end of input."
    (read-item self))
  (defmethod read-sequence (self (into Vector<int>) (n int)) int
    "`CharInput`'s, over bytes."
    (let ((got 0) (going true))
      (while going
        (if (>= got n)
            (progn (setf going false) ())
            (match (read-byte self)
              ((Some b) (progn (push into b) (setf got (+ got 1)) ()))
              ((None) (progn (setf going false) ())))))
      got)))

(pub deftrait ByteOutput ((OutputStream (Item int)))
  "A byte output stream. Every method has a default body."
  (defmethod write-byte (self (b int)) ()
    "Write one byte. `b` outside 0..255 is an error."
    (write-item self b))
  (defmethod write-sequence (self (from Vector<int>)) ()
    "Every byte of `from`, in order."
    (doiter (b (iter from)) (write-byte self b)))
  (defmethod finish-output (self) ()
    "Push buffered output to its destination. A no-op unless overridden."
    ()))

;; ---------------------------------------------------------------------------
;; The native-backed stream types. Each is a struct around one handle; the
;; field is deliberately not `pub`.

(pub defstruct file-stream (h i32))
(pub defstruct binary-file-stream (h i32))
(pub defstruct string-input-stream (h i32))
(pub defstruct string-output-stream (h i32))
(pub defstruct standard-stream (h i32)))
;; A stream's handle is the library's own: a program reaches a stream through
;; its functions. These two are for a test that looks at the layer under them
;; — the output a standard stream sends to a capture, the position a string
;; stream's handle is at.
(module %internal
(pub defun standard-stream-of ((h i32)) standard-stream (make-instance 'standard-stream :h h))
(pub defun string-input-handle ((s string-input-stream)) i32 s::h))

;; A stream prints the way SBCL prints one: its type, what it is attached to
;; (`for "file /tmp/a.txt"`, `for "standard output"`, a socket's addresses)
;; and its identity in braces — the handle, where SBCL shows an address.
;; SBCL drops only the package prefix for `~a`, and there is none here, so
;; `escape` changes nothing.
(module %internal (pub defun stream-print-object ((type string) (h i32)) string
  (let ((d (%internal::stream-describe h)))
    (if (equal d "")
        (format false "#<~a {~d}>" type h)
        (format false "#<~a ~a {~d}>" type d h)))))
(module io
(impl print-object file-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "file-stream" self::h)))
(impl print-object binary-file-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "binary-file-stream" self::h)))
(impl print-object string-input-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "string-input-stream" self::h)))
(impl print-object string-output-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "string-output-stream" self::h)))
(impl print-object standard-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "standard-stream" self::h))))

(module fs
(impl Error FileError
  (defmethod message (self) string (match self ((FileError m) m))))
(impl print-object FileError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "fileerror"))))

;; `unwrap-io` turns the native layer's `Result` into a panic, for the
;; operations whose failure means the program is already broken (writing to a
;; closed stream, a handle that is not what it claims). Operations whose
;; failure is ordinary -- opening a file, deleting one -- return `Result` to
;; the caller instead and never come through here.
(module %internal (pub defun unwrap-io<T> ((r Result<T, FileError>)) T
  (match r
    ((Ok v) v)
    ((Err e) (panic (message e))))))

(module io
(impl Stream file-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::unwrap-io (std::%internal::stream-close self::h))))
(impl InputStream file-stream
  (:type Item char)
  (defmethod read-item (self) Option<char> (std::%internal::unwrap-io (std::%internal::stream-read-char self::h)))
  (defmethod listen (self) bool (std::%internal::unwrap-io (std::%internal::stream-listen self::h))))
(impl OutputStream file-stream
  (:type Item char)
  (defmethod write-item (self (c char)) ()
    (std::%internal::unwrap-io (std::%internal::stream-write-string self::h (char->string c)))))
(impl CharInput file-stream)
(impl PeekInput file-stream
  (defmethod unread-char (self (c char)) () (std::%internal::unwrap-io (std::%internal::stream-unread-char self::h c))))
(impl CharOutput file-stream
  ;; Overridden: one native call per string beats one per character, and this
  ;; is the stream people write bulk output to.
  (defmethod write-string (self (s string)) ()
    (std::%internal::unwrap-io (std::%internal::stream-write-string self::h s)))
  (defmethod at-line-start (self) bool (std::%internal::unwrap-io (std::%internal::stream-at-line-start self::h)))
  (defmethod finish-output (self) () (std::%internal::unwrap-io (std::%internal::stream-finish-output self::h))))

(impl Stream binary-file-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::unwrap-io (std::%internal::stream-close self::h))))
(impl InputStream binary-file-stream
  (:type Item int)
  (defmethod read-item (self) Option<int> (std::%internal::unwrap-io (std::%internal::stream-read-byte self::h)))
  (defmethod listen (self) bool (std::%internal::unwrap-io (std::%internal::stream-listen self::h))))
(impl OutputStream binary-file-stream
  (:type Item int)
  (defmethod write-item (self (b int)) () (std::%internal::unwrap-io (std::%internal::stream-write-byte self::h b))))
(impl ByteInput binary-file-stream)
(impl ByteOutput binary-file-stream
  (defmethod finish-output (self) () (std::%internal::unwrap-io (std::%internal::stream-finish-output self::h))))

(impl Stream string-input-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::unwrap-io (std::%internal::stream-close self::h))))
(impl InputStream string-input-stream
  (:type Item char)
  (defmethod read-item (self) Option<char> (std::%internal::unwrap-io (std::%internal::stream-read-char self::h)))
  ;; The one kind that can honestly say `true`: the whole text is in memory.
  (defmethod listen (self) bool (std::%internal::unwrap-io (std::%internal::stream-listen self::h))))
(impl CharInput string-input-stream)
(impl PeekInput string-input-stream
  (defmethod unread-char (self (c char)) () (std::%internal::unwrap-io (std::%internal::stream-unread-char self::h c))))

(impl Stream string-output-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::unwrap-io (std::%internal::stream-close self::h))))
(impl OutputStream string-output-stream
  (:type Item char)
  (defmethod write-item (self (c char)) ()
    (std::%internal::unwrap-io (std::%internal::stream-write-string self::h (char->string c)))))
(impl CharOutput string-output-stream
  (defmethod write-string (self (s string)) ()
    (std::%internal::unwrap-io (std::%internal::stream-write-string self::h s)))
  (defmethod at-line-start (self) bool (std::%internal::unwrap-io (std::%internal::stream-at-line-start self::h))))

(impl Stream standard-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::unwrap-io (std::%internal::stream-close self::h))))
(impl InputStream standard-stream
  (:type Item char)
  (defmethod read-item (self) Option<char> (std::%internal::unwrap-io (std::%internal::stream-read-char self::h)))
  (defmethod listen (self) bool (std::%internal::unwrap-io (std::%internal::stream-listen self::h))))
(impl OutputStream standard-stream
  (:type Item char)
  (defmethod write-item (self (c char)) ()
    (std::%internal::unwrap-io (std::%internal::stream-write-string self::h (char->string c)))))
(impl CharInput standard-stream)
(impl PeekInput standard-stream
  (defmethod unread-char (self (c char)) () (std::%internal::unwrap-io (std::%internal::stream-unread-char self::h c))))
(impl CharOutput standard-stream
  (defmethod write-string (self (s string)) ()
    (std::%internal::unwrap-io (std::%internal::stream-write-string self::h s)))
  (defmethod at-line-start (self) bool (std::%internal::unwrap-io (std::%internal::stream-at-line-start self::h)))
  (defmethod finish-output (self) () (std::%internal::unwrap-io (std::%internal::stream-finish-output self::h)))))

;; ---------------------------------------------------------------------------
;; Sockets. Three structs over one more kind of handle in the same native
;; table: a connected stream socket, seen as characters (`socket-stream`) or
;; as bytes (`socket-byte-stream`) -- two views of the *same* handle, since
;; `InputStream` pins `Item` per type -- and a listening socket
;; (`socket-listener`). One type for TCP, TLS-over-TCP and Unix-domain alike,
;; the way Go has one `net.Conn`: once connected they read and write the same
;; way, and only the way they are made differs (`tcp-connect`/`tls-connect`/
;; `unix-connect`, `tcp-listen`/`tls-listen`/`unix-listen`).
;;
;; Every native `net-*` call below does only what can be done right now: the
;; socket is non-blocking, and "nothing yet" comes back as an answer
;; (`None` from `net-fill`/`net-accept`, `some interest` from `net-flush`).
;; The waiting is written *here*, as a loop that calls `(net-wait h interest)`
;; when it gets that answer. `net-wait` parks the **task** -- like `sleep`
;; and `recv` -- until the scheduler's `poll` says the socket is ready, and
;; every other task keeps running meanwhile. Nothing in a socket operation can
;; stop the thread, which is what lets a server `task` one task per connection.
;;
;; `net-wait`'s interest: 0 readable, 1 writable.
;;
;; What the peer does to a connection is not this program's error. A reset,
;; a TLS alert, a socket closed under a write: none of these panics. The
;; native layer records the first of them, reading then says end of input
;; and writing goes nowhere, and `socket-error` says what happened -- the
;; shape of Go's `bufio.Scanner.Err`, since `read-item` is an `Option` and
;; has no other way to say it. A server keeps serving its other clients.

(module %internal (pub defconstant (net-readable int) 0))
(module %internal (pub defconstant (net-writable int) 1))

(module net
(pub defstruct socket-stream (h i32))
(pub defstruct socket-byte-stream (h i32))
(pub defstruct socket-listener (h i32))
(impl print-object socket-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "socket-stream" self::h)))
(impl print-object socket-byte-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "socket-byte-stream" self::h)))
(impl print-object socket-listener
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "socket-listener" self::h)))

(impl Error NetError
  (defmethod message (self) string (match self ((NetError m) m))))
(impl print-object NetError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "neterror"))))

;; `unwrap-io`'s twin: the socket operations whose failure means the program
;; is already broken (a closed handle) panic; the ordinary failures -- a
;; refused connect, a peer that went away mid-write -- come back as `Result`.
(module %internal (pub defun unwrap-net<T> ((r Result<T, NetError>)) T
  (match r
    ((Ok v) v)
    ((Err e) (panic (message e))))))

;; The three loops every socket operation is made of. Each takes the handle,
;; so the character and byte views share them.

;; Send everything buffered, waiting for the socket whenever it is full --
;; or, on a TLS connection whose handshake is not done, for the peer's next
;; handshake message (readable), since nothing can be encrypted before it.
(module %internal (pub defun tcp-drain ((h i32)) ()
  (loop
    (match (%internal::unwrap-net (%internal::net-flush h))
      ((None) (return))
      ((Some interest) (%internal::net-wait h interest))))))

;; The next character, or `None` at end of input. `net-pop-char` says `None`
;; when the buffer holds no whole character; `net-fill` then either adds bytes
;; (try again), reports end of input (`some 0`), or has nothing yet -- wait.
(module %internal (pub defun tcp-read-char ((h i32)) Option<char>
  (loop
    (match (%internal::unwrap-net (%internal::net-pop-char h))
      ((Some c) (return (Option::Some c)))
      ((None)
       (match (%internal::unwrap-net (%internal::net-fill h))
         ((Some n) (when (eq n 0) (return (Option::None))))
         ((None) (%internal::net-wait h %internal::net-readable))))))))

(module %internal (pub defun tcp-read-byte ((h i32)) Option<int>
  (loop
    (match (%internal::unwrap-net (%internal::net-pop-byte h))
      ((Some b) (return (Option::Some b)))
      ((None)
       (match (%internal::unwrap-net (%internal::net-fill h))
         ((Some n) (when (eq n 0) (return (Option::None))))
         ((None) (%internal::net-wait h %internal::net-readable))))))))

;; Closing drains first: what was written must reach the peer before the
;; socket goes. (`unwind-protect` is not needed here -- if the drain fails the
;; connection is already gone and `stream-close` on it is the right thing
;; to do next, which the panic from `unwrap-net` skips only by ending the
;; program.)
(module %internal (pub defun tcp-close ((h i32)) ()
  (when (%internal::stream-open-p h) (%internal::tcp-drain h))
  (%internal::unwrap-io (%internal::stream-close h))))

(module net
(impl Stream socket-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::tcp-close self::h)))
(impl InputStream socket-stream
  (:type Item char)
  (defmethod read-item (self) Option<char> (std::%internal::tcp-read-char self::h))
  ;; True when something is already buffered: the one honest `true` a socket
  ;; can give, and what makes `read-char-no-hang` on it mean what it says.
  (defmethod listen (self) bool (std::%internal::unwrap-net (std::%internal::net-buffered-p self::h))))
(impl OutputStream socket-stream
  (:type Item char)
  (defmethod write-item (self (c char)) ()
    (std::%internal::unwrap-net (std::%internal::net-push-string self::h (char->string c)))
    (std::%internal::tcp-drain self::h)))
(impl CharInput socket-stream)
(impl PeekInput socket-stream
  (defmethod unread-char (self (c char)) () (std::%internal::unwrap-io (std::%internal::stream-unread-char self::h c))))
(impl CharOutput socket-stream
  ;; Write-through: each `write-string` reaches the peer before it returns,
  ;; as Go's `net.Conn.Write` does. A caller sending many small pieces can
  ;; batch them in a `string-output-stream` first.
  (defmethod write-string (self (s string)) ()
    (std::%internal::unwrap-net (std::%internal::net-push-string self::h s))
    (std::%internal::tcp-drain self::h))
  (defmethod at-line-start (self) bool (std::%internal::unwrap-io (std::%internal::stream-at-line-start self::h)))
  (defmethod finish-output (self) () (std::%internal::tcp-drain self::h)))

(impl Stream socket-byte-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::tcp-close self::h)))
(impl InputStream socket-byte-stream
  (:type Item int)
  (defmethod read-item (self) Option<int> (std::%internal::tcp-read-byte self::h))
  (defmethod listen (self) bool (std::%internal::unwrap-net (std::%internal::net-buffered-p self::h))))
(impl OutputStream socket-byte-stream
  (:type Item int)
  (defmethod write-item (self (b int)) ()
    (std::%internal::unwrap-net (std::%internal::net-push-byte self::h b))
    (std::%internal::tcp-drain self::h)))
(impl ByteInput socket-byte-stream)
(impl ByteOutput socket-byte-stream
  (defmethod finish-output (self) () (std::%internal::tcp-drain self::h)))

(impl Stream socket-listener
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::unwrap-io (std::%internal::stream-close self::h)))))

;; Waiting with a clock. `net-wait-for` answers `false` when `secs` ran out
;; first; the operations that take a timeout turn that into a `NetError`, so
;; a caller sees one kind of failure whether the name did not resolve, the
;; host refused, or nobody answered in time.
(module %internal (pub defun tcp-wait-within ((h i32) (interest int) (timeout Option<f64>) (what string)) Result<(), NetError>
  (match timeout
    ((None) (progn (%internal::net-wait h interest) (Result::Ok ())))
    ((Some secs)
     (if (%internal::net-wait-for h interest secs)
         (Result::Ok ())
         (Result::Err (NetError::NetError (append what ": timed out"))))))))

;; The two steps every connect starts with: resolve the name on its thread,
;; then wait for the answer -- every address the name has, in the resolver's
;; order. A resolution handle is used once and closes itself when read.
(module %internal (pub defun tcp-resolve ((host string) (port int) (timeout Option<f64>)) Result<Vector<string>, NetError>
  (match (%internal::net-resolve-begin host port)
    ((Err e) (Result::Err e))
    ((Ok r)
     (loop
       (match (%internal::tcp-wait-within r %internal::net-readable timeout "resolve")
         ;; `the` on the first `return` the checker meets: a loop's type is
         ;; the join of its returns, and this one would fix `T` as `!`.
         ((Err e) (progn (%internal::unwrap-io (%internal::stream-close r)) (return (the Result<Vector<string>, NetError> (Result::Err e)))))
         ((Ok _)
          (match (%internal::net-resolve-finish r)
            ((Ok (Some addrs)) (return (Result::Ok addrs)))
            ((Ok (None)) ())
            ((Err e) (return (Result::Err e)))))))))))

(module %internal (pub defun tcp-connect-one ((addr string) (timeout Option<f64>)) Result<i32, NetError>
  (match (%internal::net-connect-begin addr)
    ((Err e) (Result::Err e))
    ((Ok h)
     (match (%internal::tcp-wait-within h %internal::net-writable timeout "tcp-connect")
       ((Err e) (progn (%internal::unwrap-io (%internal::stream-close h)) (Result::Err e)))
       ((Ok _)
        (match (%internal::net-connect-finish h)
          ((Ok _) (Result::Ok h))
          ((Err e)
           (%internal::unwrap-io (%internal::stream-close h))
           (Result::Err e)))))))))

;; Each address in turn until one answers -- `localhost` is `::1` before
;; `127.0.0.1` on most machines, and a server listening on only one of them
;; is not a failure to connect. The error reported is the last one.
(module %internal (pub defun tcp-connect-addr ((addrs Vector<string>) (timeout Option<f64>)) Result<i32, NetError>
  (let ((i 0) (n (len addrs)))
    (loop
      (match (%internal::tcp-connect-one (get addrs i) timeout)
        ((Ok h) (return (the Result<i32, NetError> (Result::Ok h))))
        ((Err e)
         (setf i (+ i 1))
         (when (>= i n) (return (Result::Err e)))))))))

(module net
(pub defun tcp-connect ((host string) (port int) &key (timeout f64)) Result<socket-stream, NetError>
  "Connect to `host` (a name or an address) on `port`. `Err` if the name does
   not resolve, the connection is refused, or -- with `:timeout` seconds
   given -- nobody answers in time: ordinary outcomes, not panics. The task
   waits for the name and the handshake; other tasks keep running."
  (match (std::%internal::tcp-resolve host port timeout)
    ((Err e) (Result::Err e))
    ((Ok addrs)
     (match (std::%internal::tcp-connect-addr addrs timeout)
       ((Ok h) (Result::Ok (make-instance 'socket-stream :h h)))
       ((Err e) (Result::Err e))))))

(pub defun tls-connect ((host string) (port int)
                        &key (timeout f64) (ca-file string) (cert-file string) (key-file string) (server-name string))
    Result<socket-stream, NetError>
  "`tcp-connect`, then TLS on the connection. The server's certificate must
   be for `host` -- or for `:server-name`, when the address to dial and the
   name to check differ -- and is checked against Mozilla's root store, or
   against only the certificates in `:ca-file` (PEM) when one is given: a
   private CA, or the very certificate a `tls-listen` of your own presents.
   `:cert-file` and `:key-file` (both or neither) are the certificate this
   side presents when the server asks for one. The result is an ordinary
   `socket-stream`; what crosses the socket is ciphertext. The handshake is
   done here, so a certificate that does not check out is this call's `Err`."
  (match (std::%internal::tcp-resolve host port timeout)
    ((Err e) (Result::Err e))
    ((Ok addrs)
     (match (std::%internal::tcp-connect-addr addrs timeout)
       ((Err e) (Result::Err e))
       ((Ok h)
        (match (std::%internal::net-tls-start h (match server-name ((Some n) n) ((None) host)) ca-file cert-file key-file)
          ((Err e) (progn (std::%internal::unwrap-io (std::%internal::stream-close h)) (Result::Err e)))
          ((Ok _)
           (loop
             (match (std::%internal::net-tls-handshake h)
               ((Ok (None)) (return (the Result<socket-stream, NetError> (Result::Ok (make-instance 'socket-stream :h h)))))
               ((Ok (Some interest))
                (match (std::%internal::tcp-wait-within h interest timeout "tls-connect")
                  ((Ok _) ())
                  ((Err e) (progn (std::%internal::unwrap-io (std::%internal::stream-close h)) (return (Result::Err e))))))
               ((Err e) (progn (std::%internal::unwrap-io (std::%internal::stream-close h)) (return (Result::Err e)))))))))))))

(pub defun unix-connect ((path string)) Result<socket-stream, NetError>
  "Connect to the Unix-domain socket at `path`. A local connect completes
   at once or is refused -- there is nothing to wait for -- so no timeout."
  (match (std::%internal::net-unix-connect path)
    ((Ok h) (Result::Ok (make-instance 'socket-stream :h h)))
    ((Err e) (Result::Err e))))

(pub defun unix-listen ((path string)) Result<socket-listener, NetError>
  "Listen on a Unix-domain socket at `path`, which must not exist yet; a
   leftover file is refused rather than replaced. `close` removes the file."
  (match (std::%internal::net-unix-listen path)
    ((Ok h) (Result::Ok (make-instance 'socket-listener :h h)))
    ((Err e) (Result::Err e))))

(pub defun tcp-listen ((host string) (port int)) Result<socket-listener, NetError>
  "Listen on `host`:`port` -- 127.0.0.1 for this machine only, 0.0.0.0 for
   every interface. Port `0` lets the OS pick a free one; `local-address`
   says which."
  (match (std::%internal::net-listen host port)
    ((Ok h) (Result::Ok (make-instance 'socket-listener :h h)))
    ((Err e) (Result::Err e))))

(pub defun tls-listen ((host string) (port int) (cert-file string) (key-file string) &key (client-ca string))
    Result<socket-listener, NetError>
  "`tcp-listen`, with every accepted connection speaking TLS: `cert-file`
   holds the certificate chain (PEM, the server's own first) and `key-file`
   its private key. Both are read and checked here, so a key that does not
   match is this call's `Err` and not the first client's. `accept` returns
   each connection before its handshake -- the task serving it completes
   that in its first read or write, so a client slow to shake hands delays
   nobody else; and a client that fails it (rejecting the certificate, or
   speaking no TLS) is seen by that task alone, as end of input with
   `socket-error` saying why. With `:client-ca` (PEM) every client must
   present a certificate issued by one in that file, and one that does not
   fails the same way; without it, clients are not asked for one."
  (match (std::%internal::net-tls-listen host port cert-file key-file client-ca)
    ((Ok h) (Result::Ok (make-instance 'socket-listener :h h)))
    ((Err e) (Result::Err e))))

(impl socket-listener
  (pub defmethod tls-add-certificate (self (name string) (cert-file string) (key-file string)) Result<(), NetError>
    "One more certificate for a `tls-listen` listener, presented to clients
   that ask for `name` (SNI) -- one listener serving several sites, each
   with its own certificate. The chain is checked to be for `name` here, so
   a mismatch is this call's `Err` and not some client's failed handshake.
   Clients asking for a name nobody added, or sending none, get the
   certificate `tls-listen` was given. Takes effect for the next handshake;
   `requested-server-name` on a connection says which name it asked for."
    (std::%internal::net-tls-add-certificate self::h name cert-file key-file))
  (pub defmethod accept (self &key (timeout f64)) Result<socket-stream, NetError>
    "The next connection, waiting for one -- at most `:timeout` seconds if
   given, after which the `Err` says so. The usual shape of a server is
   `(loop (match (accept l) ((Ok c) (task (serve c))) ((Err e) ...)))`: one task
   per connection, each free to wait on its own socket."
    (loop
      (match (std::%internal::net-accept self::h)
        ;; `the`: a loop's type is the join of its `return`s, and this one is
        ;; seen first with its `E` still a hole.
        ((Ok (Some h)) (return (the Result<socket-stream, NetError> (Result::Ok (make-instance 'socket-stream :h h)))))
        ((Ok (None))
         (match (std::%internal::tcp-wait-within self::h std::%internal::net-readable timeout "accept")
           ((Ok _) ())
           ((Err e) (return (Result::Err e)))))
        ((Err e) (return (Result::Err e)))))))

(impl socket-stream
  (pub defmethod wait-readable (self (secs f64)) bool
    "Wait until something can be read without waiting, or `secs` run out:
   `true` if the former. Something buffered counts. The way to put a clock
   on a read: `(if (wait-readable c 5.0) (read-line c) ...)`. What it
   promises is that the *next* read will not park; a `read-line` may still
   wait for the rest of its line."
    (if (std::%internal::unwrap-net (std::%internal::net-buffered-p self::h))
        true
        (std::%internal::net-wait-for self::h std::%internal::net-readable secs)))
  (pub defmethod wait-writable (self (secs f64)) bool
    "Wait until the socket will take output, or `secs` run out: `true` if the
   former."
    (std::%internal::net-wait-for self::h std::%internal::net-writable secs))
  (pub defmethod socket-error (self) Option<NetError>
    "Why the peer's side of this connection is gone, if it is: the first
   failure the peer caused (a reset, a TLS alert, a close under a write).
   `None` while the connection is sound -- including after a clean end of
   input, which is not a failure. Reads on a failed connection say `None`
   and writes go nowhere, so this is how to tell a client that finished
   from one that broke off, the way Go's `bufio.Scanner.Err` is."
    (match (std::%internal::unwrap-net (std::%internal::net-socket-error self::h))
      ((Some m) (Option::Some (NetError::NetError m)))
      ((None) (Option::None)))))

(impl socket-byte-stream
  (pub defmethod socket-error (self) Option<NetError>
    "`socket-error` of the same connection, seen as bytes."
    (match (std::%internal::unwrap-net (std::%internal::net-socket-error self::h))
      ((Some m) (Option::Some (NetError::NetError m)))
      ((None) (Option::None)))))

(impl socket-stream
  (pub defmethod peer-subject (self) Option<string>
    "Who the peer is, by the certificate it presented: the subject in the
   form `CN=client,O=Example,C=JP` (RFC 4514, most specific first). What a
   mutual-TLS server asks after the first read has completed the handshake;
   on the client it is the name the server's certificate was issued to.
   `None` on a plain connection, before the handshake, or when the peer sent
   no certificate (a server that did not ask for one)."
    (std::%internal::unwrap-net (std::%internal::net-peer-subject self::h)))
  (pub defmethod requested-server-name (self) Option<string>
    "On a server-side TLS connection, the name the client asked for (SNI),
   once the handshake has read it: how a server holding certificates for
   several names -- `tls-add-certificate` -- knows which site this is.
   `None` on a plain or client-side connection, or when the client sent no
   name (it connected by address)."
    (std::%internal::unwrap-net (std::%internal::net-server-name self::h)))
  (pub defmethod set-nodelay (self (on bool)) ()
    "Whether small writes go out at once (Nagle's algorithm off). Each
   `write-string` reaches the socket before it returns, so with Nagle on a
   reply sent as two writes -- a header, then a body -- can wait for the
   peer's delayed ACK before the second leaves; a request/response protocol
   wants this `true`. A Unix-domain socket has no Nagle and accepts this as
   already so."
    (std::%internal::unwrap-net (std::%internal::net-set-nodelay self::h on)))
  (pub defmethod set-keepalive (self (on bool)) ()
    "Whether the OS probes this connection while it is idle, so that a peer
   that vanished without closing -- a pulled cable, a crashed host -- is
   noticed and the connection reset, instead of staying open forever. The
   OS default period is long (two hours on most systems);
   `set-keepalive-period` shortens it. A Unix-domain socket has no
   keepalive; asking is an error."
    (std::%internal::unwrap-net (std::%internal::net-set-keepalive self::h on)))
  (pub defmethod set-keepalive-period (self (secs int)) ()
    "How long the connection must be idle before the first keepalive probe,
   and then how long between probes -- whole seconds, at least 1, the way
   Go's `SetKeepAlivePeriod` sets both. Takes effect with `set-keepalive`
   on."
    (std::%internal::unwrap-net (std::%internal::net-set-keepalive-period self::h secs))))

(pub defun byte-stream-of ((s socket-stream)) socket-byte-stream
  "The same connection as a byte stream. Both views share one buffer, so a
   protocol can read its header as text and its body as bytes."
  (make-instance 'socket-byte-stream :h s::h))

(pub defun char-stream-of ((s socket-byte-stream)) socket-stream
  "The same connection as a character stream."
  (make-instance 'socket-stream :h s::h))

(impl socket-stream
  (pub defmethod shutdown-output (self) ()
    "Send what is buffered and close the sending side only: the peer reads end
   of input, and this side can still read the reply. What a request/response
   exchange says with -- the whole request has been sent."
    (std::%internal::tcp-drain self::h)
    (std::%internal::unwrap-net (std::%internal::net-shutdown-write self::h)))
  (pub defmethod local-address (self) string
    "This side's address as `host:port`."
    (std::%internal::unwrap-net (std::%internal::net-local-address self::h))))
(impl socket-listener
  (pub defmethod local-address (self) string
    "The address being listened on, as `host:port`. After `(tcp-listen host 0)`
   this is how the chosen port is learned."
    (std::%internal::unwrap-net (std::%internal::net-local-address self::h))))
(impl socket-stream
  (pub defmethod peer-address (self) string
    "The other side's address as `host:port`."
    (std::%internal::unwrap-net (std::%internal::net-peer-address self::h))))

(pub defmacro with-connection (spec &rest body)
  "`(with-connection (var host port) body...)` -- connect, run the body,
   close. Yields `Result<body-value, NetError>`, `with-open-file`'s shape."
  (let ((var (sexpr-car spec))
        (host (sexpr-car (sexpr-cdr spec)))
        (port (sexpr-car (sexpr-cdr (sexpr-cdr spec))))
        (s (gensym))
        (e (gensym))
        (result (gensym)))
    `(match (tcp-connect ,host ,port)
       ((Ok ,s)
        (let ((,var ,s))
          (let ((,result (progn ,@body)))
            (progn (close ,var) (Result::Ok ,result)))))
       ((Err ,e) (Result::Err ,e)))))

;; ---- UDP -------------------------------------------------------------------
;;
;; Datagrams are not a stream: a message arrives whole, from somebody, or
;; not at all. So `udp-socket` implements none of the stream traits, and its
;; two operations move a `datagram` -- the bytes and who sent them -- at a
;; time. Bytes rather than text, since a datagram may carry anything;
;; `string->utf8`/`utf8->string` below convert.

(pub defstruct udp-socket (h i32))
(impl print-object udp-socket
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "udp-socket" self::h)))
(pub defstruct datagram (pub bytes Vector<int>) (pub from string))

(pub defun udp-bind ((host string) (port int)) Result<udp-socket, NetError>
  "A UDP socket on `host`:`port` (`0`: any free port; `local-address` says
   which). Sending needs one too -- bind to port `0`."
  (match (std::%internal::net-udp-bind host port)
    ((Ok h) (Result::Ok (make-instance 'udp-socket :h h)))
    ((Err e) (Result::Err e))))

(impl Stream udp-socket
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::unwrap-io (std::%internal::stream-close self::h))))

(impl udp-socket
  (pub defmethod local-address (self) string
    "This socket's address as `host:port`."
    (std::%internal::unwrap-net (std::%internal::net-local-address self::h)))
  (pub defmethod send-to (self (host string) (port int) (bytes Vector<int>)) Result<(), NetError>
    "Send `bytes` as one datagram to `host`:`port`. Resolves the name (waiting
   for it), then sends -- waiting only if the socket's own buffer is full.
   Delivery is not confirmed; that is UDP."
    (match (std::%internal::tcp-resolve host port (Option::None))
      ((Err e) (Result::Err e))
      ((Ok addrs)
       (loop
         (match (std::%internal::net-udp-send-to self::h (get addrs 0) bytes)
           ((Ok sent) (if sent (return (the Result<(), NetError> (Result::Ok ()))) (std::%internal::net-wait self::h std::%internal::net-writable)))
           ((Err e) (return (Result::Err e))))))))
  (pub defmethod recv-from (self &key (timeout f64)) Result<datagram, NetError>
    "The next datagram, waiting for one -- at most `:timeout` seconds if given.
   `from` is the sender as `ip:port`, which `send-to` accepts back."
    (loop
      (match (std::%internal::net-udp-recv self::h)
        ((Ok (Some bytes))
         (return (the Result<datagram, NetError>
                      (Result::Ok (make-instance 'datagram :bytes bytes :from (std::%internal::unwrap-net (std::%internal::net-udp-last-sender self::h)))))))
        ((Ok (None))
         (match (std::%internal::tcp-wait-within self::h std::%internal::net-readable timeout "recv-from")
           ((Ok _) ())
           ((Err e) (return (Result::Err e)))))
        ((Err e) (return (Result::Err e))))))))

;; ---- Bytes and text ----------------------------------------------------------

(module string
(pub defun string->utf8 ((s string)) Vector<int>
  "The UTF-8 encoding of `s`, one byte (0..255) per element."
  (let ((out (the Vector<int> (Vector::new))) (i 0) (n-chars (length s)))
    (while (< i n-chars)
      (let ((n (char->int (ref s i))))
        (setf i (+ i 1))
        (cond
          ((< n 128) (push out n))
          ((< n 2048)
           (push out (+ 192 (ash n -6)))
           (push out (+ 128 (logand n 63))))
          ((< n 65536)
           (push out (+ 224 (ash n -12)))
           (push out (+ 128 (logand (ash n -6) 63)))
           (push out (+ 128 (logand n 63))))
          (:else
           (push out (+ 240 (ash n -18)))
           (push out (+ 128 (logand (ash n -12) 63)))
           (push out (+ 128 (logand (ash n -6) 63)))
           (push out (+ 128 (logand n 63)))))))
    out))

(pub defun utf8->string ((bytes Vector<int>)) Option<string>
  "The text `bytes` encode, or `None` if they are not well-formed UTF-8."
  (let ((out "") (i 0) (n (len bytes)) (bad false))
    (while (and (< i n) (not bad))
      (let ((b (get bytes i)))
        (let ((width (cond ((< b 128) 1)
                           ((and (>= b 194) (< b 224)) 2)
                           ((and (>= b 224) (< b 240)) 3)
                           ((and (>= b 240) (< b 245)) 4)
                           (:else 0))))
          (if (or (eq width 0) (> (+ i width) n))
              (progn (setf bad true) ())
              (let ((code (cond ((eq width 1) b)
                                ((eq width 2) (logand b 31))
                                ((eq width 3) (logand b 15))
                                (:else (logand b 7))))
                    (k 1))
                (while (and (< k width) (not bad))
                  (let ((cont (get bytes (+ i k))))
                    (if (and (>= cont 128) (< cont 192))
                        (progn (setf code (+ (ash code 6) (logand cont 63))) ())
                        (progn (setf bad true) ())))
                  (setf k (+ k 1)))
                (unless bad
                  (match (try-int->char code)
                    ((Some c) (progn (setf out (append out (char->string c))) ()))
                    ((None) (progn (setf bad true) ()))))
                (setf i (+ i width))
                ())))))
    (if bad (Option::None) (Option::Some out)))))

;; CL's standard streams. Ordinary assignable globals rather than dynamically
;; bound specials — `(setf *standard-output* s)` does globally what CL's
;; `(let ((*standard-output* s)) ...)` does locally, and `dlet` (Phase 7b) does
;; the scoped version.
;;
;; **Concretely typed, so a rebinding can only be another `standard-stream`.**
;; Typing them `:dyn CharOutput` — which is what would let a program redirect
;; output into a string stream for the extent of one form, the thing CL
;; programs use dynamic binding for — does not work *yet*, and the obstacle is
;; not in the type system: a prelude global's initializer is a compiled body,
;; and a compiled body in the shipped artifact may not *create* a trait object.
;; `dyn-new` bakes a vtable id and `dyn-upcast` a trait id, both assigned per
;; site during translation, and the artifact has no startup sequence to replay
;; that numbering or publish the vtable addresses (see the check at the end of
;; `compile::prelude_bootstrap::build_dump`). Dispatching on an already-boxed
;; `:dyn` is fine, which is why the composed streams below work.
(module io
(pub defvar (*standard-input*  standard-stream) (make-instance 'standard-stream :h (std::%internal::stream-stdin)))
(pub defvar (*standard-output* standard-stream) (make-instance 'standard-stream :h (std::%internal::stream-stdout)))
(pub defvar (*error-output*    standard-stream) (make-instance 'standard-stream :h (std::%internal::stream-stderr)))

;; CL's `*trace-output*`: where a program's own progress reporting goes, as
;; opposed to its output (`*standard-output*`) or its errors (`*error-output*`).
;; `time` writes its report here, which is what CL specifies.
;;
;; CL's other three stream variables — `*terminal-io*`, `*query-io*` and
;; `*debug-io*` — are *two-way* streams, and a `two-way-stream` is built by
;; upcasting its two halves to `:dyn CharInput`/`:dyn CharOutput`. That is
;; exactly the trait-object creation a prelude body may not do (see the note
;; above), so those three are not here. A program can build its own
;; `(make-two-way-stream ...)` and pass it around; only the *prelude* is
;; barred from holding one in a global.
(pub defvar (*trace-output* standard-stream) (make-instance 'standard-stream :h (std::%internal::stream-stdout))))

(module time
;; CL's `time` macro: run `form`, print how long it took to standard output,
;; and return `form`'s own value unchanged. CL doesn't specify the report's
;; format, so this prints the two figures that mean different things: elapsed
;; time, and the CPU time `get-internal-run-time` reads out of `getrusage`.
;; A form that is mostly waiting on I/O shows a large gap between them, which
;; is exactly what a single "real time" line hid until 2026-09-05. (Still no
;; multiple-value `values` — see docs/dev/cl-missing-classes-and-methods.md
;; §3.4 for that standing rule.)
(pub defmacro time (form)
  (let ((t0 (gensym)) (r0 (gensym)) (result (gensym)))
    `(let ((,t0 (internal-time-seconds (get-internal-real-time)))
           (,r0 (internal-time-seconds (get-internal-run-time))))
       (let ((,result ,form))
         (progn
           (format *trace-output* "Real time: ~,3f seconds~%"
                   (- (internal-time-seconds (get-internal-real-time)) ,t0))
           (format *trace-output* "Run time: ~,3f seconds~%"
                   (- (internal-time-seconds (get-internal-run-time)) ,r0))
           ,result))))))

;; ---------------------------------------------------------------------------
;; Composite streams. These are the whole argument for the trait design: each
;; is a struct and one method, with no native support whatsoever.

(module io
(pub defstruct broadcast-stream (parts Vector<:dyn CharOutput>))
;; The composites print as SBCL's do: a broadcast stream by name alone, the
;; others with the streams they are made of, under SBCL's own labels. They
;; hold no handle, so there is no identity to show in braces.
(impl print-object broadcast-stream
  (defmethod print-object (self (escape bool)) string "#<broadcast-stream>"))
(impl Stream broadcast-stream
  (defmethod open-stream-p (self) bool true)
  (defmethod close (self) () (doiter (p (iter self::parts)) (close p))))
(impl OutputStream broadcast-stream
  (:type Item char)
  (defmethod write-item (self (c char)) ()
    (doiter (p (iter self::parts)) (write-char p c))))
(impl CharOutput broadcast-stream
  (defmethod write-string (self (s string)) ()
    (doiter (p (iter self::parts)) (write-string p s)))
  ;; Asked of each component separately rather than derived from
  ;; `at-line-start`: the components need not agree, and one newline decided
  ;; for all of them would put a blank line into whichever were already at a
  ;; line start.
  (defmethod fresh-line (self) ()
    (doiter (p (iter self::parts)) (fresh-line p)))
  ;; Only true when every component says so -- a broadcast stream is at the
  ;; start of a line when writing to it would begin a line everywhere.
  (defmethod at-line-start (self) bool
    (let ((all true))
      (progn
        (doiter (p (iter self::parts)) (if (at-line-start p) () (progn (setf all false) ())))
        all)))
  (defmethod finish-output (self) ()
    (doiter (p (iter self::parts)) (finish-output p))))

(pub defstruct two-way-stream (in :dyn CharInput) (out :dyn CharOutput))
(impl print-object two-way-stream
  (defmethod print-object (self (escape bool)) string
    (format false "#<two-way-stream :input-stream ~s :output-stream ~s>" self::in self::out)))
(impl Stream two-way-stream
  (defmethod open-stream-p (self) bool (open-stream-p self::in))
  (defmethod close (self) () (progn (close self::in) (close self::out))))
(impl InputStream two-way-stream
  (:type Item char)
  (defmethod read-item (self) Option<char> (read-char self::in))
  (defmethod listen (self) bool (listen self::in)))
(impl OutputStream two-way-stream
  (:type Item char)
  (defmethod write-item (self (c char)) () (write-char self::out c)))
(impl CharInput two-way-stream)
(impl CharOutput two-way-stream
  (defmethod write-string (self (s string)) () (write-string self::out s))
  (defmethod at-line-start (self) bool (at-line-start self::out))
  (defmethod finish-output (self) () (finish-output self::out)))

;; Reads from `in`, echoing every character actually read to `out`.
(pub defstruct echo-stream (in :dyn CharInput) (out :dyn CharOutput))
(impl print-object echo-stream
  (defmethod print-object (self (escape bool)) string
    (format false "#<echo-stream :input-stream ~s :output-stream ~s>" self::in self::out)))
(impl Stream echo-stream
  (defmethod open-stream-p (self) bool (open-stream-p self::in))
  (defmethod close (self) () (progn (close self::in) (close self::out))))
(impl InputStream echo-stream
  (:type Item char)
  (defmethod read-item (self) Option<char>
    (match (read-char self::in)
      ((Some c) (progn (write-char self::out c) (Option::Some c)))
      ((None) (Option::None))))
  (defmethod listen (self) bool (listen self::in)))
(impl CharInput echo-stream)

;; Reads through the components in order; each one's end of input advances to
;; the next rather than ending the stream.
(pub defstruct concatenated-stream (parts Vector<:dyn CharInput>) (at int))
(impl Stream concatenated-stream
  (defmethod open-stream-p (self) bool true)
  (defmethod close (self) () (doiter (p (iter self::parts)) (close p))))
(impl InputStream concatenated-stream
  (:type Item char)
  (defmethod read-item (self) Option<char>
    (let ((answer (the Option<char> (Option::None))) (going true))
      (while going
        (if (>= self::at (len self::parts))
            (progn (setf going false) ())
            (match (read-char (get self::parts self::at))
              ((Some c) (progn (setf answer (Option::Some c)) (setf going false) ()))
              ((None) (progn (setf self::at (+ self::at 1)) ())))))
      answer))
  ;; Only about the component being read now: whether a *later* one is ready
  ;; says nothing about the next character, and finding out would consume
  ;; this one's end of input.
  (defmethod listen (self) bool
    (if (>= self::at (len self::parts)) false (listen (get self::parts self::at)))))
(impl CharInput concatenated-stream)
;; SBCL shows the streams still to be read, which is where `at` points.
(impl print-object concatenated-stream
  (defmethod print-object (self (escape bool)) string
    (let ((out "") (i self::at))
      (while (< i (len self::parts))
        (setf out (if (equal out "")
                      (format false "~s" (get self::parts i))
                      (format false "~a ~s" out (get self::parts i))))
        (setf i (+ i 1)))
      (format false "#<concatenated-stream :streams (~a)>" out))))

;; Gives any input stream one character of pushback, so that a stream without
;; pushback of its own (a composite, or a user type) can still be `read` from.
;; A composite like every other: a struct, one field of state, no native
;; support.
(pub defstruct peek-stream (inner :dyn CharInput) (pending Option<char>))
(impl print-object peek-stream
  (defmethod print-object (self (escape bool)) string
    (format false "#<peek-stream :stream ~s>" self::inner)))
(impl Stream peek-stream
  (defmethod open-stream-p (self) bool (open-stream-p self::inner))
  (defmethod close (self) () (close self::inner)))
(impl InputStream peek-stream
  (:type Item char)
  (defmethod read-item (self) Option<char>
    (match self::pending
      ((Some c) (progn (setf self::pending (Option::None)) (Option::Some c)))
      ((None) (read-char self::inner))))
  ;; A pushed-back character is already in hand.
  (defmethod listen (self) bool
    (match self::pending ((Some c) true) ((None) (listen self::inner)))))
(impl CharInput peek-stream)
(impl PeekInput peek-stream
  ;; A second `unread-char` without a read in between overwrites the first --
  ;; the one-character promise, and what a program that keeps to it never
  ;; notices.
  (defmethod unread-char (self (c char)) () (progn (setf self::pending (Option::Some c)) ())))

;; ---------------------------------------------------------------------------
;; Constructors and the CL-shaped surface.

(pub defun make-string-input-stream ((s string)) string-input-stream
  "A stream that yields the characters of `s`."
  (make-instance 'string-input-stream :h (std::%internal::stream-string-input s)))

(pub defun make-string-output-stream () string-output-stream
  "A stream that accumulates what is written to it; drain it with
   `get-output-stream-string`."
  (make-instance 'string-output-stream :h (std::%internal::stream-string-output)))

(pub defun get-output-stream-string ((s string-output-stream)) string
  "Everything written to `s` since the last call, clearing it."
  (std::%internal::unwrap-io (std::%internal::stream-take-output-string s::h)))

(pub defun make-broadcast-stream ((parts Vector<:dyn CharOutput>)) broadcast-stream
  "A stream that writes to every component, in order."
  (make-instance 'broadcast-stream :parts parts))

(pub defun make-two-way-stream ((in :dyn CharInput) (out :dyn CharOutput)) two-way-stream
  (make-instance 'two-way-stream :in in :out out))

(pub defun make-echo-stream ((in :dyn CharInput) (out :dyn CharOutput)) echo-stream
  (make-instance 'echo-stream :in in :out out))

(pub defun make-concatenated-stream ((parts Vector<:dyn CharInput>)) concatenated-stream
  (make-instance 'concatenated-stream :parts parts :at 0))

(pub defun make-peek-stream ((in :dyn CharInput)) peek-stream
  "`in` with one character of pushback added, so it can be `read-sexpr`-ed.
   The built-in leaf streams already have pushback and need no wrapping."
  (make-instance 'peek-stream :inner in :pending (Option::None))))

;; `open`'s direction, as named constants rather than as CL's `:direction`
;; keyword argument: the direction is required, and three constants read at
;; least as well as `:direction :output` when there is nothing to default.
;; (`&key` does exist -- `make-pathname` uses it, where most components are
;; genuinely optional.)
(module fs
(pub defconstant (direction-input int) 0)
(pub defconstant (direction-output int) 1)
(pub defconstant (direction-append int) 2)

(pub defun open-file<P> ((name P) (direction int)) Result<file-stream, FileError> (:where (Pathish P))
  "Open `name` -- a string or a `pathname` -- in one of `direction-input` /
   `direction-output` / `direction-append`. `Err` if the file cannot be
   opened: a missing file is an ordinary outcome, not a panic."
  (match (std::%internal::stream-open-file (namestring name) direction)
    ((Ok h) (Result::Ok (make-instance 'file-stream :h h)))
    ((Err e) (Result::Err e))))

(pub defun open-input<P> ((name P)) Result<file-stream, FileError> (:where (Pathish P))
  (open-file name direction-input))

;; The byte-stream openers. CL writes these as `open` with
;; `:element-type '(unsigned-byte 8)`; the difference here is the *type* of
;; what comes back, so it is the opener that differs.
(pub defun open-binary<P> ((name P) (direction int)) Result<binary-file-stream, FileError> (:where (Pathish P))
  "Open `name` for byte I/O in one of `direction-input` / `direction-output` /
   `direction-append`."
  (match (std::%internal::stream-open-file (namestring name) direction)
    ((Ok h) (Result::Ok (make-instance 'binary-file-stream :h h)))
    ((Err e) (Result::Err e))))

(pub defun open-binary-input<P> ((name P)) Result<binary-file-stream, FileError> (:where (Pathish P))
  (open-binary name direction-input))

(pub defun open-binary-output<P> ((name P)) Result<binary-file-stream, FileError> (:where (Pathish P))
  (open-binary name direction-output))

(pub defun open-output<P> ((name P)) Result<file-stream, FileError> (:where (Pathish P))
  (open-file name direction-output)))

;; CL's `input-stream-p`/`output-stream-p` have no counterpart here, and do
;; not need one: direction is part of the type. A value that can be read from
;; implements `CharInput`, so the question is settled where the value is
;; bound, not asked again at run time.

;; `fresh-line` is a `CharOutput` method (with `at-line-start`), not a
;; function over one concrete type: the memory of what was written last
;; belongs to the stream, so the stream is what answers. The native-backed
;; ones answer from the native layer's `last_written`, the composites ask
;; their components, and a stream that cannot tell takes the default `false`
;; and gets its newline.

;; ---------------------------------------------------------------------------
;; Convenience over the traits. These are ordinary generic functions -- the
;; point of the trait layer is that they need no cases.

(module io
(pub defun write-lines<S,I> ((s S) (lines I)) () (:where (CharOutput S) (Iter I (Item string)))
  "Write each of `lines`, one per line."
  (doiter (l lines) (write-line s l)))

(pub defun copy-stream<I,O> ((from I) (to O)) () (:where (CharInput I) (CharOutput O))
  "Drain `from` into `to`."
  (loop
    (match (read-item from)
      ((None) (break))
      ((Some c) (write-char to c)))))

(pub defun read-lines<S> ((s S)) Vector<string> (:where (CharInput S))
  "Every remaining line of `s`."
  (let ((out (the Vector<string> (Vector::new))))
    (loop
      (match (read-line s)
        ((None) (break))
        ((Some l) (push out l))))
    out)))

;; ---------------------------------------------------------------------------
;; The one-object printers (CLHS 22.1.3) -- cl-parity-plan.md Phase 8a.
;;
;; `prin1` writes reader syntax (`~s`), `princ` writes it for a person (`~a`),
;; and `write` picks between the two by `*print-escape*`. The `-to-string`
;; three are the same choices with the string kept instead of written. Each of
;; the first three returns its object, as CL's do, so a call can sit inside a
;; larger expression.
;;
;; **`print`/`println` are not these.** They take a control string and are this
;; language's `format` shorthand -- a different job from CL's `print` (fresh
;; line, `prin1`, space). Both stay under the names they already have, so CL's
;; one-argument `print` has no spelling here; write `prin1`, which is what it
;; prints with.
;;
;; Macros rather than functions because the object's type has to be concrete
;; where the formatting happens: `format`'s `&rest` rejects a type variable
;; outright (the same reason `to-string` above is a method per scalar type
;; rather than one generic `defun`), and a macro is checked at the call site,
;; where the type is known. The stream is optional, as in CL, and defaults to
;; `*standard-output*`.

(module fmt
(pub defmacro prin1 (x &rest stream)
  "Write `x` in reader syntax to `stream` (default `*standard-output*`) and
   return it. CL's `prin1`; `~s` is the same rendering."
  (let ((v (gensym)))
    (if (sexpr-null stream)
        `(let ((,v ,x)) (progn (format *standard-output* "~s" ,v) ,v))
        `(let ((,v ,x)) (progn (format ,(sexpr-car stream) "~s" ,v) ,v)))))

(pub defmacro princ (x &rest stream)
  "Write `x` for a person to `stream` (default `*standard-output*`) and return
   it. CL's `princ`; `~a` is the same rendering."
  (let ((v (gensym)))
    (if (sexpr-null stream)
        `(let ((,v ,x)) (progn (format *standard-output* "~a" ,v) ,v))
        `(let ((,v ,x)) (progn (format ,(sexpr-car stream) "~a" ,v) ,v)))))

(pub defmacro write (x &rest stream)
  "Write `x` to `stream` (default `*standard-output*`) the way
   `*print-escape*` says, and return it. CL's `write`, minus its keyword
   arguments -- rebind the control variables with `dlet` instead, which is
   what those keywords are shorthand for."
  (let ((v (gensym)))
    (if (sexpr-null stream)
        `(let ((,v ,x))
           (progn (if *print-escape*
                      (format *standard-output* "~s" ,v)
                      (format *standard-output* "~a" ,v))
                  ,v))
        `(let ((,v ,x))
           (progn (if *print-escape*
                      (format ,(sexpr-car stream) "~s" ,v)
                      (format ,(sexpr-car stream) "~a" ,v))
                  ,v)))))

(pub defmacro prin1-to-string (x)
  "`x` in reader syntax, as a string. CL's `prin1-to-string`."
  `(format false "~s" ,x))

(pub defmacro princ-to-string (x)
  "`x` rendered for a person, as a string. CL's `princ-to-string`. The
   receiver-first spelling of the same thing is `to-string`."
  `(format false "~a" ,x))

(pub defmacro write-to-string (x)
  "`x` as a string, the way `*print-escape*` says. CL's `write-to-string`."
  (let ((v (gensym)))
    `(let ((,v ,x))
       (if *print-escape* (format false "~s" ,v) (format false "~a" ,v))))))

;; ---------------------------------------------------------------------------
;; `read` over a stream (CL's `read`; typelisp's own `read` takes a string,
;; which is CL's `read-from-string`).
;;
;; The parsing is not repeated here: these functions only find where the next
;; datum *ends* -- consuming its exact text, character by character -- and
;; hand that text to `read`. That split is the whole design. A second reader
;; written in typelisp would be a second grammar to keep in step with
;; `src/read/reader.rs`; a scanner only has to know which characters close
;; what they opened, which is far less to get wrong, and it reports every
;; syntax error in the one voice the reader already speaks.
;;
;; Text is accumulated *verbatim*, whitespace and comments included, so what
;; `read` parses is what was written -- including the spellings whose meaning
;; depends on their exact spacing (a `Vector<:dyn CharOutput>` type token
;; reads as one symbol only while it stays on one line).

(module %internal (pub defun reader-whitespacep ((c char)) bool
  (or (equal c #\space) (equal c #\newline) (equal c #\tab) (equal c #\return) (equal c #\page))))

;; The reader's own token terminators (`is_delimiter` in `src/read/reader.rs`).
;; `,` is deliberately absent from both: it stays usable inside a token so
;; that `Pair<K,V>` reads as one symbol.
(module %internal (pub defun reader-delimiterp ((c char)) bool
  (or (%internal::reader-whitespacep c)
      (equal c #\() (equal c #\)) (equal c #\") (equal c #\') (equal c #\`) (equal c #\;))))

(module %internal (pub defun reader-skip-one<S> ((s S)) () (:where (CharInput S))
  "Consume one character, discarding it -- always used where it has just been
   peeked at, so there is nothing to report."
  (match (read-char s) (_ ()))))

(module %internal (pub defun reader-stopp ((stop Option<char>) (c char)) bool
  "Whether `c` is the caller-supplied extra delimiter. `read-delimited-list`
   is the only caller that has one: CL gets the same effect by making the
   terminator a *terminating macro character* in the readtable, and without
   readtables (Phase 8c) the scanner has to be told directly. Without it,
   `(read-delimited-list #\\] s)` over `1]x` scans `1]x` as one atom."
  (match stop
    ((None) false)
    ((Some x) (equal c x)))))

(module %internal (pub defun reader-scan-atom-until<S> ((s S) (stop Option<char>)) string (:where (PeekInput S))
  "An atom's characters, up to (not including) whatever ends it. The
   terminator is put back -- that, and only that, is why `read-sexpr` needs
   `PeekInput` rather than plain `CharInput`."
  (let ((out ""))
    (loop
      (match (peek-char s)
        ((None) (break))
        ((Some c)
         (if (or (%internal::reader-delimiterp c) (%internal::reader-stopp stop c))
             (break)
             (progn (%internal::reader-skip-one s) (setf out (append out (char->string c))) ())))))
    out)))

(module %internal (pub defun reader-scan-atom<S> ((s S)) string (:where (PeekInput S))
  "An atom's characters, with only the reader's own delimiters ending it."
  (%internal::reader-scan-atom-until s (the Option<char> (Option::None)))))

(module %internal (pub defun reader-scan-name<S> ((s S)) string (:where (PeekInput S))
  "The rest of a `#\\newline`-style character name: alphanumerics and `-`."
  (let ((out ""))
    (loop
      (match (peek-char s)
        ((None) (break))
        ((Some c)
         (if (or (alphap c) (digitp c) (equal c #\-))
             (progn (%internal::reader-skip-one s) (setf out (append out (char->string c))) ())
             (break)))))
    out)))

(module %internal (pub defun reader-scan-string<S> ((s S)) string (:where (PeekInput S))
  "A string literal, from just after the opening quote through the closing
   one (which is returned with it). An unterminated one runs to end of input
   and `read` reports it."
  (let ((out "\""))
    (loop
      (match (read-char s)
        ((None) (break))
        ((Some c)
         (progn
           (setf out (append out (char->string c)))
           (cond
             ((equal c #\") (break))
             ;; An escaped character is taken verbatim, so an escaped quote
             ;; does not end the literal.
             ((equal c #\\)
              (match (read-char s)
                ((None) (break))
                ((Some e) (progn (setf out (append out (char->string e))) ()))))
             (:else ()))))))
    out)))

(module %internal (pub defun reader-skip-block-comment<S> ((s S)) () (:where (PeekInput S))
  "A `#| ... |#` comment, from just after the opening `#|`. Nests, as the
   reader's does."
  (let ((depth 1))
    (loop
      (if (= depth 0) (break) ())
      (match (read-char s)
        ((None) (break))
        ((Some c)
         (cond
           ((equal c #\#)
            (match (peek-char s)
              ((Some n) (if (equal n #\|) (progn (%internal::reader-skip-one s) (setf depth (+ depth 1)) ()) ()))
              ((None) ())))
           ((equal c #\|)
            (match (peek-char s)
              ((Some n) (if (equal n #\#) (progn (%internal::reader-skip-one s) (setf depth (- depth 1)) ()) ()))
              ((None) ())))
           (:else ()))))))))

(module %internal (pub defun reader-scan-atmosphere<S> ((s S)) string (:where (PeekInput S))
  "Whitespace and `;` line comments, verbatim. Stops at `#|`, which
   `reader-scan-datum` handles: telling `#|` from `#\\(` takes the `#`
   consumed first, and there is only one character of pushback."
  (let ((out ""))
    (loop
      (match (peek-char s)
        ((None) (break))
        ((Some c)
         (cond
           ((%internal::reader-whitespacep c)
            (progn (%internal::reader-skip-one s) (setf out (append out (char->string c))) ()))
           ((equal c #\;)
            (loop
              (match (read-char s)
                ((None) (break))
                ((Some d)
                 (progn
                   (setf out (append out (char->string d)))
                   (if (equal d #\newline) (break) ()))))))
           (:else (break))))))
    out)))

(module %internal (pub defun reader-scan-hash<S> ((s S) (stop Option<char>)) string (:where (PeekInput S))
  "A `#`-token, from a peeked `#`. Returns \"\" for `#| ... |#`, which is a
   comment rather than a datum -- the caller keeps scanning."
  (progn
    (%internal::reader-skip-one s)
    (match (peek-char s)
      ((None) "#")
      ((Some c)
       (cond
         ((equal c #\|) (progn (%internal::reader-skip-one s) (%internal::reader-skip-block-comment s) ""))
         ((equal c #\\)
          (progn
            (%internal::reader-skip-one s)
            (match (read-char s)
              ((None) "#\\")
              ((Some first)
               (let ((out (append "#\\" (char->string first))))
                 ;; A multi-letter name only when it starts alphabetic --
                 ;; the reader's own rule, and what makes `#\(` end here.
                 (if (alphap first) (append out (%internal::reader-scan-name s)) out))))))
         ;; Any other `#` syntax is not one the reader has; scan it as a token
         ;; and let `read` say so.
         (:else (append "#" (%internal::reader-scan-atom-until s stop)))))))))

(module %internal (pub defun reader-scan-datum-until<S> ((s S) (stop Option<char>)) string (:where (PeekInput S))
  "The exact text of the next datum on `s`, or \"\" at end of input.
   Consumes the datum and the whitespace/comments before it, and nothing
   after it but the one character that ends an atom, which is put back."
  (let ((out "") (depth 0) (wanted true) (going true))
    ;; `depth` counts open parens; `wanted` says a datum is still owed -- true
    ;; at the start and after a `'`/`` ` ``/`,` prefix, which is what keeps
    ;; `'(1 2)` from stopping at the quote. The scan ends when a datum has
    ;; been taken at depth 0.
    (while going
      (progn
        (let ((skipped (%internal::reader-scan-atmosphere s)))
          ;; Leading atmosphere is dropped, interior atmosphere kept: the text
          ;; handed to `read` starts at the datum but is otherwise as written.
          (if (equal out "") () (progn (setf out (append out skipped)) ())))
        (match (peek-char s)
          ((None) (progn (setf going false) ()))
          ((Some c)
           (cond
             ;; The caller's extra delimiter ends the scan without being
             ;; consumed -- but only where a datum could start, so a `]`
             ;; inside `(1 2]` still belongs to the list's own text and is
             ;; reported by `read` as the malformed list it is.
             ((and (%internal::reader-stopp stop c) (= depth 0))
              (progn (setf going false) ()))
             ((equal c #\()
              (progn (%internal::reader-skip-one s) (setf out (append out "(")) (setf depth (+ depth 1)) (setf wanted false) ()))
             ((equal c #\))
              (progn (%internal::reader-skip-one s) (setf out (append out ")")) (setf depth (- depth 1)) (setf wanted false) ()))
             ((equal c #\")
              (progn (%internal::reader-skip-one s) (setf out (append out (%internal::reader-scan-string s))) (setf wanted false) ()))
             ((or (equal c #\') (equal c #\`))
              (progn (%internal::reader-skip-one s) (setf out (append out (char->string c))) (setf wanted true) ()))
             ((equal c #\,)
              (progn
                (%internal::reader-skip-one s)
                (setf out (append out ","))
                ;; `,@` is one prefix, not `,` followed by an `@` atom.
                (match (peek-char s)
                  ((Some n) (if (equal n #\@) (progn (%internal::reader-skip-one s) (setf out (append out "@")) ()) ()))
                  ((None) ()))
                (setf wanted true)
                ()))
             ((equal c #\#)
              (let ((text (%internal::reader-scan-hash s stop)))
                (if (equal text "")
                    ()                                  ; a block comment: no datum yet
                    (progn (setf out (append out text)) (setf wanted false) ()))))
             (:else (progn (setf out (append out (%internal::reader-scan-atom-until s stop))) (setf wanted false) ())))))
        (if (and (= depth 0) (not wanted)) (progn (setf going false) ()) ())))
    out)))

(module %internal (pub defun reader-scan-datum<S> ((s S)) string (:where (PeekInput S))
  "The next datum's text, with only the reader's own delimiters ending it."
  (%internal::reader-scan-datum-until s (the Option<char> (Option::None)))))

;; `read-sexpr` とその仲間は「データが無かった」を `Ok(None)` ではなく専用の
;; バリアントで報告する。S 式リーダはデータ `()` を返せなければならず、空リストが
;; `Option` の `None` になった時点(docs/dev/null-elimination-plan.md)で `Ok(None)` は
;; 「入力終端」と「空リストを読んだ」の両方を同じ場所で意味してしまう。今のうちに
;; 二つを分けておけば、その変更が呼び出し側全部に波及せずに済む。
(module reader
(pub defenum ReadOutcome
  "What one `read-sexpr` produced: a datum, or nothing because the input ended."
  (Eof)
  (Datum Option<Sexpr>))

(pub defun read-sexpr-preserving-whitespace<S> ((s S)) Result<ReadOutcome, ReadError> (:where (PeekInput S))
  "Read one datum from `s`, leaving everything after it untouched -- CL's
   `read-preserving-whitespace`. `Ok(Eof)` at end of input (so a read loop
   ends on a value rather than an error), `Err` if what is there is not a
   datum."
  (let ((text (std::%internal::reader-scan-datum s)))
    (if (equal text "")
        (Result::Ok (ReadOutcome::Eof))
        (match (read text)
          ((Ok v) (Result::Ok (ReadOutcome::Datum v)))
          ((Err e) (Result::Err e)))))))

(module %internal (pub defun reader-read-one-until<S> ((s S) (stop Option<char>)) Result<ReadOutcome, ReadError> (:where (PeekInput S))
  "`read-sexpr-preserving-whitespace` with an extra delimiter -- what
   `read-delimited-list` reads each element with."
  (let ((text (%internal::reader-scan-datum-until s stop)))
    (if (equal text "")
        (Result::Ok (ReadOutcome::Eof))
        (match (read text)
          ((Ok v) (Result::Ok (ReadOutcome::Datum v)))
          ((Err e) (Result::Err e)))))))

(module reader
(pub defun read-sexpr<S> ((s S)) Result<ReadOutcome, ReadError> (:where (PeekInput S))
  "Read one datum from `s` -- CL's `read`. `Ok(Eof)` at end of input (so a
   read loop ends on a value rather than an error), `Err` if what is there is
   not a datum. Reads exactly one, so the next call gets the next one.

   Consumes the one whitespace character that ended the datum, as CL's `read`
   does -- which is what makes a form typed at a terminal take its newline
   with it. `read-sexpr-preserving-whitespace` is the same read without that
   step."
  (let ((v (read-sexpr-preserving-whitespace s)))
    (progn
      ;; Only whitespace, and only one: a `)` or a `"` that ended the datum
      ;; belongs to whatever comes next.
      (match (peek-char s)
        ((None) ())
        ((Some c) (if (std::%internal::reader-whitespacep c) (std::%internal::reader-skip-one s) ())))
      v)))

;; CL's `read-from-string`, whose *second* return value is where reading
;; stopped. This language has no multiple values, so the two come back as one
;; `cons-cell` -- `(car r)` is the datum, `(cdr r)` the character index to read
;; from next, which is what makes reading a string datum by datum a loop
;; rather than a re-scan.
;;
;; `read` (the builtin) is the same read without the index: CL's
;; `read-from-string` used for its first value only, which is the common case.
(pub defun read-from-string ((s string) &optional (start int 0)) Result<cons-cell<Option<Sexpr>, int>, ReadError>
  "One datum from `s` beginning at character index `start`, paired with the
   index reading stopped at. Consumes the whitespace character that ended the
   datum, as CL's `read-from-string` does."
  (std::%internal::read-datum-at s start false))

(pub defun read-from-string-preserving-whitespace ((s string) &optional (start int 0))
    Result<cons-cell<Option<Sexpr>, int>, ReadError>
  "`read-from-string` without consuming the whitespace that ended the datum --
   CL's `read-from-string` with `:preserve-whitespace t`. The difference shows
   in the returned index, and so in what the next read sees."
  (std::%internal::read-datum-at s start true))

;; CL's `*read-eval*`: whether a `#.` in text the program *reads* -- with
;; `read` and its relatives -- runs. `false` by default, unlike CL: text a
;; program reads usually came from outside it, and running code from there
;; must be asked for. The program's own source is not affected; its `#.`s
;; always run. `read-data` never runs one, whatever this says. Read by the
;; evaluator's side of the reader hook (`Interp::read_eval_allowed`) at each
;; `#.`, so a `setf` takes effect on the next read.
(pub defvar (*read-eval* bool) false))


;; ---------------------------------------------------------------------------
;; Reader macros.
;;
;; `set-macro-character` stores a function; the *reader* -- Rust, one crate
;; below this one -- is what calls it. It cannot make that call itself: a
;; reader macro takes a stream, and turning the text it has not read yet into
;; one is work with a type on it. So the reader hands the pieces here.
;;
;; The answer has to say how far the macro got as well as what it produced,
;; because the macro read from a stream of its own and the reader's cursor has
;; to be moved to match. That is what the `cons-cell` carries -- the same
;; shape, and for the same reason, as `read-from-string`'s.

(module %internal (pub defun call-reader-macro ((f (fn (string-input-stream char) Option<Sexpr>)) (c char) (rest string))
    cons-cell<Option<Sexpr>, int>
  "Run the reader macro `f` on the character `c` that triggered it and the
   text after it, answering what it read and how much of `rest` it consumed."
  (let ((in (make-string-input-stream rest)))
    (let ((v (f in c)))
      (cons v (%internal::unwrap-io (%internal::stream-position in::h)))))))

(module %internal (pub defun sexpr-list-from ((v Vector<Option<Sexpr>>)) Option<Sexpr>
  "The elements of `v` as a list, front to back."
  (let ((out (quote ())) (i (- (len v) 1)))
    (progn
      (while (>= i 0)
        (progn (setf out (sexpr-cons (get v i) out)) (setf i (- i 1)) ()))
      out))))

;; CL's `read-delimited-list`: every datum up to `terminator`, which is
;; consumed. Unterminated input is an error rather than a short list --
;; a missing `)` is a mistake, and CL signals it too.
;;
;; CL's third argument (`recursive-p`) has nothing to correspond to here: it
;; exists to tell CL's reader whether the call is nested inside another read,
;; which decides how `#n=` labels and the like are scoped. This reader has no
;; such cross-call state, so a reader macro calling this is not a different
;; kind of call from a program doing it.
(module reader
(pub defun read-delimited-list<S> ((terminator char) (s S)) Result<Option<Sexpr>, ReadError> (:where (PeekInput S))
  "Every datum on `s` up to `terminator`, as a list. The terminator is
   consumed; reaching end of input first is an `Err`."
  (let ((acc (the Vector<Option<Sexpr>> (Vector::new))) (failed (the Option<ReadError> (Option::None))) (going true))
    (progn
      (while going
        (progn
          (std::%internal::reader-scan-atmosphere s)
          (match (peek-char s)
            ((None)
             (progn
               (setf failed (Option::Some (ReadError::ReadError
                 (format false "read-delimited-list: end of input before the closing ~a" terminator))))
               (setf going false)
               ()))
            ((Some c)
             (if (equal c terminator)
                 (progn (std::%internal::reader-skip-one s) (setf going false) ())
                 (match (std::%internal::reader-read-one-until s (Option::Some terminator))
                   ((Err e) (progn (setf failed (Option::Some e)) (setf going false) ()))
                   ((Ok found)
                    (match found
                      ((Eof)
                       (progn
                         (setf failed (Option::Some (ReadError::ReadError
                           (format false "read-delimited-list: end of input before the closing ~a" terminator))))
                         (setf going false)
                         ()))
                      ((Datum v) (progn (push acc v) ()))))))))))
      (match failed
        ((Some e) (Result::Err e))
        ((None) (Result::Ok (std::%internal::sexpr-list-from acc))))))))

;; ---------------------------------------------------------------------------
;; The `with-...` macros, which are the reason `close` rarely appears in user
;; code. Each binds the stream, runs the body, then closes -- note the body's
;; value is produced *before* the close, so `(with-open-file ...)` still
;; returns something useful.

(module fs
(pub defmacro with-open-file (spec &rest body)
  "`(with-open-file (var name direction) body...)` -- open, run the body, close.
   Yields `Result<body-value, FileError>`: opening can fail, and the body's
   value is produced before the close so it is still useful."
  (let ((var (sexpr-car spec))
        (name (sexpr-car (sexpr-cdr spec)))
        (direction (sexpr-car (sexpr-cdr (sexpr-cdr spec))))
        (s (gensym))
        (e (gensym))
        (result (gensym)))
    `(match (open-file ,name ,direction)
       ((Ok ,s)
        (let ((,var ,s))
          (let ((,result (progn ,@body)))
            (progn (close ,var) (Result::Ok ,result)))))
       ((Err ,e) (Result::Err ,e))))))

(module io
(pub defmacro with-input-from-string (spec &rest body)
  "`(with-input-from-string (var string) body...)`."
  (let ((var (sexpr-car spec)) (text (sexpr-car (sexpr-cdr spec))))
    `(let ((,var (make-string-input-stream ,text)))
       (let ((r (progn ,@body)))
         (progn (close ,var) r)))))

(pub defmacro with-output-to-string (spec &rest body)
  "`(with-output-to-string (var) body...)` -- returns everything written."
  (let ((var (sexpr-car spec)))
    `(let ((,var (make-string-output-stream)))
       (progn ,@body (get-output-stream-string ,var))))))

;; ---------------------------------------------------------------------------
;; Whole-file convenience. `name` is any `Pathish` here as everywhere else, so
;; a string and a `pathname` are equally ordinary arguments.

(module fs
(pub defun read-file-string<P> ((name P)) Result<string, FileError> (:where (Pathish P))
  "The entire contents of `name`."
  (match (open-input name)
    ((Ok s) (let ((text (read-all s))) (progn (close s) (Result::Ok text))))
    ((Err e) (Result::Err e))))

(pub defun read-file-lines<P> ((name P)) Result<Vector<string>, FileError> (:where (Pathish P))
  (match (open-input name)
    ((Ok s) (let ((ls (read-lines s))) (progn (close s) (Result::Ok ls))))
    ((Err e) (Result::Err e))))

(pub defun write-file-string<P> ((name P) (text string)) Result<(), FileError> (:where (Pathish P))
  "Write `text` to `name`, replacing it. `Ok(())` on success -- the write is
   done for its effect, so there is no value to carry back."
  (match (open-output name)
    ((Ok s) (progn (write-string s text) (close s) (Result::Ok ())))
    ((Err e) (Result::Err e))))

(pub defun probe-file<P> ((name P)) bool (:where (Pathish P))
  "Whether `name` exists."
  (std::%internal::file-exists-p (namestring name)))

(pub defun delete-file<P> ((name P)) Result<(), FileError> (:where (Pathish P))
  "Remove `name`. `Ok(())` on success."
  (match (std::%internal::file-delete (namestring name))
    ((Ok _) (Result::Ok ()))
    ((Err e) (Result::Err e))))

(pub defun rename-file<P,Q> ((from P) (to Q)) Result<(), FileError> (:where (Pathish P) (Pathish Q))
  "Rename `from` to `to`. `Ok(())` on success."
  (match (std::%internal::file-rename (namestring from) (namestring to))
    ((Ok _) (Result::Ok ()))
    ((Err e) (Result::Err e))))

;; The rest of CLHS 20.1: questions about a file that need no open stream.
;; Each is one call to the `file-*` primitive, with `Pathish` in front so a
;; string and a `pathname` are equally ordinary arguments -- the same shape
;; `probe-file`/`delete-file`/`rename-file` above already have.

(pub defun truename<P> ((name P)) Result<string, FileError> (:where (Pathish P))
  "`name` with symlinks resolved and `.`/`..` removed, as an absolute path.
   `Err` if it does not exist -- resolving a path means looking at it."
  (std::%internal::file-truename (namestring name)))

(pub defun file-write-date<P> ((name P)) Result<universal-time, FileError> (:where (Pathish P))
  "When `name` was last modified, as a universal time -- the same scale
   `get-universal-time` counts on, so `decode-universal-time` reads it."
  (std::%internal::file-modified-date (namestring name)))

(pub defun file-author<P> ((name P)) Result<Option<string>, FileError> (:where (Pathish P))
  "Who owns file `name` (CLHS 20.1). `None` -- not an error -- when the
   owning user id has no entry in the password database: CL separates the
   two, saying `NIL` when the author cannot be determined and signalling
   only when the file itself is not there."
  (std::%internal::file-owner-name (namestring name)))

(pub defun directory-p<P> ((name P)) bool (:where (Pathish P))
  "Whether `name` is a directory. `false` for a plain file and for something
   that is not there at all; `probe-file` is what separates those two."
  (std::%internal::file-directory-p (namestring name)))

(pub defun directory<P> ((name P)) Result<Vector<string>, FileError> (:where (Pathish P))
  "The entries of directory `name`, as truenames: absolute, with symlinks
   resolved, as `truename` would give them (CL's `directory` returns
   truenames). A symlink whose target is missing is not an entry.

   Narrower than CL's `directory`, which matches a wildcard pathname: there
   are no wildcards in this language's pathnames, so there is nothing to
   match and the argument simply names the directory to list. `.` and `..`
   are not entries. The order is the operating system's -- sort it if you
   need a stable one."
  (std::%internal::file-list-directory (namestring name)))

(pub defun ensure-directories-exist<P> ((name P)) Result<(), FileError> (:where (Pathish P))
  "Create directory `name` and any missing parent. `Ok(())` if it already
   exists -- that is what `ensure` means."
  (match (std::%internal::file-create-directories (namestring name))
    ((Ok _) (Result::Ok ()))
    ((Err e) (Result::Err e)))))

;; ---------------------------------------------------------------------------
;; The environment the program is running in (CLHS 25.1), plus the two things
;; CL has no equivalent of and a script cannot do without.

(module env
(pub defun lisp-implementation-type () string
  "The name of this implementation. A constant, so it is written here rather
   than spent on a builtin."
  "typelisp")

(pub defun short-site-name () Option<string>
  "The site's short name (CLHS 25.1), or `None`.

   Always `None`: nothing on a POSIX system records a site name, and CL
   explicitly permits `NIL` -- which is what SBCL answers too. It is here so
   that a program asking gets CL's answer rather than `no such function`,
   and it is `None` rather than an invented constant because there is no
   fact to report."
  (Option::None))

(pub defun long-site-name () Option<string>
  "The site's long name (CLHS 25.1), or `None`. `None` for the same reason
   `short-site-name` is."
  (Option::None))

(pub defun user-homedir-pathname () Option<pathname>
  "The user's home directory, or `None` when `$HOME` is unset. CL allows
   `NIL` here for exactly this case, so the `Option` is not an extra."
  (match (home-directory)
    ((None) (Option::None))
    ((Some h) (Option::Some (to-pathname h))))))

;; ---------------------------------------------------------------------------
;; The REPL tool layer (CLHS 25.2): `room` and `dribble`.
;;
;; The other five tools -- `trace`, `untrace`, `step`, `disassemble` and `ed`
;; -- are special forms, because each takes the *name* of a definition rather
;; than a value. These two take neither, so they are ordinary functions here.

(module repl
(pub defstruct heap-info
  "What the collector knows about itself: the numbers `room` prints.

   `capacity` is the whole cons arena, `live` and `free` the two halves it is
   divided into at this instant, and they always sum to it. `symbols`,
   `strings` and `boxes` count the other three things the heap holds.

   Every count is an `int`. The cell counts are bounded by the arena; the
   collection counter only ever goes up, and a process that runs for weeks
   really does pass 2^31 -- which is why it must not be a fixed width, and
   an `int` that outgrows a fixnum simply becomes a bignum.

   `growable` is whether the arena may still be extended. The ceiling itself
   is not reported: it is a multiple of the capacity and so the one figure
   here with no bound, and what a reader wants from it is the yes or no."
  (pub capacity int) (pub live int) (pub free int)
  (pub symbols int) (pub strings int) (pub boxes int)
  (pub gc-count int) (pub growable bool))

;; Read at a glance, the way `room` reads: how full the arena is first, then
;; the other counts, each with its unit.
(impl print-object heap-info
  (defmethod print-object (self (escape bool)) string
    (format false "#<heap-info ~d of ~d cells live (~d%), ~d free, ~d symbols, ~d strings, ~d boxes, ~d collections, ~a>"
            self::live self::capacity
            (if (= self::capacity 0) 0 (truncate (* self::live 100) self::capacity))
            self::free self::symbols self::strings self::boxes self::gc-count
            (if self::growable "growable" "fixed size"))))

(pub defun room (&optional (verbose bool)) ()
  "Print what the heap looks like right now (CL's `room`), to
   `*standard-output*`.

   CL's argument chooses how much to print and CL does not say what the
   output looks like; here the argument is a plain `bool` with no default, so
   an omitted one is `None` -- the middle amount CL calls `:default` -- and
   `(room true)` adds the three object counts and the arena's growth policy.

   Returns nothing. The numbers themselves are `(heap-info)`, which is what
   to call when a program wants to *act* on them rather than read them."
  (let ((info (heap-info)))
    (progn
      (format *standard-output* "Cons cells: ~d in use, ~d free, ~d total~%"
              info::live info::free info::capacity)
      (format *standard-output* "Collections: ~d~%" info::gc-count)
      (when (match verbose ((Some v) v) ((None) false))
        (progn
          (format *standard-output* "Symbols:    ~d~%" info::symbols)
          (format *standard-output* "Strings:    ~d~%" info::strings)
          (format *standard-output* "Boxes:      ~d~%" info::boxes)
          (format *standard-output* "Arena:      ~a~%"
                  (if info::growable "growable" "fixed")))))))

(pub defun dribble (&optional (path string)) Result<(), FileError>
  "Start recording this session into `path`, or -- called with nothing --
   stop recording and close the file. CL's `dribble`.

   What gets recorded is everything the session puts on standard output: what
   a program prints, what it writes to a stream backed by standard output,
   and, at the REPL, the lines typed in and the values echoed back. Starting a
   second dribble closes the first.

   `&optional` with no default expression, so the body sees `Option<string>`
   -- this language's shape for CL's supplied-p, and the reason one name can
   mean both `start` and `stop` the way CL's does."
  (match path
    ((Some p) (std::%internal::dribble-start p))
    ((None) (std::%internal::dribble-stop)))))

;; ---------------------------------------------------------------------------
;; Universal time, decomposed (CLHS 25.1).
;;
;; CL returns nine values from `decode-universal-time`; there are no multiple
;; values here, so all nine come back as one struct -- including `daylight-p`
;; and `zone`, which were missing until 2026-09-05 for want of anything that
;; could answer them. `local-zone-west` can now ask the operating system, so
;; the no-zone default decodes into *local* time exactly as CL's does.
;;
;; `zone` is CL's: an offset in hours west of Greenwich, positive going west,
;; so UTC+9 reads as -9. It is an `f64` in the *result* because not every real
;; offset is a whole number of hours -- India is +5:30, Nepal +5:45 -- and
;; rounding the reported zone would be a silent lie. The *argument* stays
;; whole hours, which is what anyone writes by hand and what CL source says.
;;
;; The argument is `&optional (zone i32)` with **no default expression**, so
;; the body sees `Option<i32>`: omitted is `None`, and `(decode-universal-time
;; ut 9)` still passes a bare `9`. That is CL's `&optional time-zone` with its
;; `nil` default, and the static-type shape of CL's supplied-p variable.

(module time
(pub defstruct decoded-time
  (pub second int) (pub minute int) (pub hour int)
  (pub date int) (pub month int) (pub year int) (pub day-of-week int)
  (pub daylight-p bool) (pub zone f64))

;; Read as a date and a clock: `#<decoded-time 2026-09-28 13:40:24 +09:00
;; Mon>`. CL's zone is hours *west* of Greenwich and leaves daylight saving
;; out, so the offset shown is its negation plus the hour daylight saving
;; adds, and a `dst` marks when it does. Day 0 is Monday (CL's numbering).
(impl print-object decoded-time
  (defmethod print-object (self (escape bool)) string
    (let* ((offset (+ (as int (* self::zone -60.0)) (if self::daylight-p 60 0)))
           (sign (if (< offset 0) "-" "+"))
           (mag (abs offset)))
      (format false "#<decoded-time ~4,'0d-~2,'0d-~2,'0d ~2,'0d:~2,'0d:~2,'0d ~a~2,'0d:~2,'0d ~a~a>"
              self::year self::month self::date self::hour self::minute self::second
              sign (truncate mag 60) (mod mag 60)
              (ecase self::day-of-week
                (0 "Mon") (1 "Tue") (2 "Wed") (3 "Thu") (4 "Fri") (5 "Sat") (6 "Sun"))
              (if self::daylight-p " dst" ""))))))

;; The civil-calendar conversions are Howard Hinnant's `civil_from_days` /
;; `days_from_civil`, shifted from the Unix epoch to CL's. They are exact
;; integer arithmetic over the proleptic Gregorian calendar -- no tables, no
;; leap-year special cases beyond the ones the formulas already encode.
;;
;; `days-from-civil` counts days from 1900-01-01, which is why the constant
;; 25567 (the days between the CL and Unix epochs) appears in both.

(module %internal (pub defun days-from-civil ((year int) (month int) (day int)) int
  "Days from 1900-01-01 to this proleptic-Gregorian date. Years before 0 are
   out of range -- a universal time cannot name one."
  (let ((y (if (<= month 2) (- year 1) year))
        (era 0) (yoe 0) (doy 0) (doe 0))
    (progn
      (setf era (truncate y 400))
      (setf yoe (- y (* era 400)))
      (setf doy (+ (truncate (+ (* 153 (+ month (if (> month 2) -3 9))) 2) 5) (- day 1)))
      (setf doe (- (+ (* yoe 365) (truncate yoe 4) doy) (truncate yoe 100)))
      ;; `- 719468` lands on the Unix epoch; `+ 25567` moves from there to
      ;; CL's, which is 25567 days earlier.
      (+ (- (+ (* era 146097) doe) 719468) 25567)))))

(module %internal (pub defun ut-shift ((day int) (second int) (by int)) universal-time
  "`(day, second)` moved `by` seconds, renormalised so the second is back
   inside one day.

   The sum need not be: an hour, minute or second argument may be outside its
   usual range and a zone offset moves it either way. `mod` floors and `/`
   truncates, so they disagree on a negative sum; taking the remainder first
   and dividing the difference makes the division exact, so the two can never
   disagree."
  (let ((s (+ second by)))
    (let ((sec (mod s 86400)))
      (make-instance 'universal-time :day (+ day (truncate (- s sec) 86400)) :second sec)))))

(module %internal (pub defun local-zone-west ((day int) (second int)) int
  "Seconds west of Greenwich in the local zone, at that universal time.

   The offset is a property of the *instant*, not of the machine: the same
   host is 5 hours west in January and 4 in July. Panics when the C library
   cannot represent the instant -- a silent 0 would claim UTC, and there is
   no other answer to give."
  (match (timezone-offset-seconds day second)
    ((Some w) w)
    ((None) (panic "the local time zone at this universal time is unknown")))))

(module %internal (pub defun local-zone-daylight ((day int) (second int)) bool
  "Whether daylight saving time was in force locally at that universal
   time -- CL's eighth returned value. Panics on the same unknown instant
   `local-zone-west` does."
  (match (timezone-daylight-p day second)
    ((Some d) d)
    ((None) (panic "the local time zone at this universal time is unknown")))))

(module time
(pub defun encode-universal-time ((second int) (minute int) (hour int)
                                  (date int) (month int) (year int)
                                  &optional (zone int)) universal-time
  "The universal time for this date and time. `zone` is an offset in hours
   west of Greenwich, as CL's is; omitting it means the arguments are in
   *local* time, which is CL's default too."
  (let ((day0 (std::%internal::days-from-civil year month date))
        (s0 (+ (* hour 3600) (* minute 60) second)))
    (match zone
      ((Some z) (std::%internal::ut-shift day0 s0 (* z 3600)))
      ;; Local time is a guess and one correction, which is what SBCL's
      ;; `encode-universal-time` does. The components name a *local* time,
      ;; but the offset that turns them into a universal time is itself a
      ;; function of the universal time -- so read the offset at the instant
      ;; the components would name in UTC, apply it, and read it again: the
      ;; second reading differs only across a daylight-saving transition, and
      ;; a local time inside one is ambiguous in any case (CL does not say
      ;; which side to pick, and neither does this).
      ((None)
       (let ((utc (std::%internal::ut-shift day0 s0 0)))
         (let ((west0 (std::%internal::local-zone-west utc::day utc::second)))
           (let ((guess (std::%internal::ut-shift utc::day utc::second west0)))
             (let ((west1 (std::%internal::local-zone-west guess::day guess::second)))
               (std::%internal::ut-shift guess::day guess::second (- west1 west0)))))))))))

(module %internal (pub defun decode-at-west ((ut universal-time) (west int) (daylight bool)) decoded-time
  "`ut` broken into calendar components `west` seconds west of Greenwich.
   The shared body of both of `decode-universal-time`'s arms.

   `west` is the whole offset, daylight saving included, because that is
   what moves the clock. The reported `zone` is CL's, which leaves daylight
   saving out (New York is 5 in July too, with `daylight-p` true), so the
   hour daylight saving took off is put back; it is in hours, where a
   half-hour offset survives as a fraction."
  (if (< ut::day 0)
      (panic "decode-universal-time: universal time is never negative")
      (let ((local (- ut::second west))
            (days 0) (secs 0) (z 0)
            (era 0) (doe 0) (yoe 0) (y 0) (doy 0) (mp 0) (d 0) (m 0))
        (progn
          ;; `local` is the second within the day, shifted by the zone, so it
          ;; can fall outside `0..86400` in either direction and carry into
          ;; the day count -- the same flooring `ut-shift` explains.
          (setf secs (mod local 86400))
          (setf days (+ ut::day (truncate (- local secs) 86400)))
          ;; `z` is days since 1970-01-01 shifted by 719468, which restarts
          ;; the era arithmetic below from a March-based year 0000-03-01.
          (setf z (+ (- days 25567) 719468))
          (setf era (truncate z 146097))
          (setf doe (- z (* era 146097)))
          (setf yoe (truncate (- (+ (- doe (truncate doe 1460)) (truncate doe 36524)) (truncate doe 146096)) 365))
          (setf y (+ yoe (* era 400)))
          (setf doy (- doe (- (+ (* 365 yoe) (truncate yoe 4)) (truncate yoe 100))))
          (setf mp (truncate (+ (* 5 doy) 2) 153))
          (setf d (+ (- doy (truncate (+ (* 153 mp) 2) 5)) 1))
          (setf m (+ mp (if (< mp 10) 3 -9)))
          (if (<= m 2) (progn (setf y (+ y 1)) ()) ())
          (make-instance 'decoded-time :second (mod secs 60) :minute (mod (truncate secs 60) 60) :hour (truncate secs 3600)
                             :date d :month m :year y :day-of-week (mod days 7)
                             :daylight-p daylight
                             :zone (/ (int->float (+ west (if daylight 3600 0))) (int->float 3600))))))))

(module time
(pub defun decode-universal-time ((ut universal-time) &optional (zone int)) decoded-time
  "`ut` broken into its calendar components. `zone` is an offset in hours west
   of Greenwich, as CL's is; omitting it decodes into *local* time, which is
   CL's default.

   With a zone supplied, `daylight-p` is `false` and `zone` is the one given
   -- CL says the same (`If a time-zone is supplied, daylight saving time
   information is ignored`).

   `day-of-week` is CL's: 0 is Monday, 6 is Sunday. 1900-01-01 -- universal
   time 0 -- was a Monday, which is what makes it a plain remainder."
  (match zone
    ((Some z) (std::%internal::decode-at-west ut (* z 3600) false))
    ((None) (std::%internal::decode-at-west ut
                            (std::%internal::local-zone-west ut::day ut::second)
                            (std::%internal::local-zone-daylight ut::day ut::second)))))

(pub defun get-decoded-time () decoded-time
  "Now, in local time, broken into its calendar components -- CL's
   `get-decoded-time`, which is exactly this composition."
  (decode-universal-time (get-universal-time))))

;; ---------------------------------------------------------------------------
;; Dates and times as text: `strftime`-style formatting of a `decoded-time`,
;; and RFC 3339 (the profile of ISO 8601 that the internet uses) both ways.
;; Written over the calendar arithmetic above; there is no time zone
;; database, so an offset is a number, as `decode-universal-time`'s is.

(module time
(pub defenum TimeParseError
  "Why a text is not an RFC 3339 date and time."
  (TimeParseError string))
(impl Error TimeParseError
  (defmethod message (self) string (match self ((TimeParseError m) m))))
(impl print-object TimeParseError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "timeparseerror"))))

;; The offset east of Greenwich, in minutes, that the clock of `dt` shows:
;; CL's `zone` is hours west and leaves daylight saving out.
(module %internal (pub defun time-offset-minutes ((dt std::time::decoded-time)) int
  (+ (as int (* dt::zone -60.0)) (if dt::daylight-p 60 0))))

(module %internal (pub defun time-offset-text ((minutes int) (colon bool)) string
  (let ((sign (if (< minutes 0) "-" "+")) (mag (abs minutes)))
    (if colon
        (format false "~a~2,'0d:~2,'0d" sign (truncate mag 60) (mod mag 60))
        (format false "~a~2,'0d~2,'0d" sign (truncate mag 60) (mod mag 60))))))

(module %internal (pub defun time-weekday-name ((d int)) string
  (ecase d (0 "Mon") (1 "Tue") (2 "Wed") (3 "Thu") (4 "Fri") (5 "Sat") (6 "Sun"))))

(module %internal (pub defun time-month-name ((m int)) string
  (ecase m (1 "Jan") (2 "Feb") (3 "Mar") (4 "Apr") (5 "May") (6 "Jun")
           (7 "Jul") (8 "Aug") (9 "Sep") (10 "Oct") (11 "Nov") (12 "Dec"))))

(module %internal (pub defun time-days-in-month ((year int) (month int)) int
  (if (= month 12)
      31
      (- (%internal::days-from-civil year (+ month 1) 1) (%internal::days-from-civil year month 1)))))

(module time
(pub defun format-time ((dt decoded-time) (fmt string)) string
  "`fmt` with each directive replaced by a part of `dt`: `%Y` the year,
   `%m` the month, `%d` the day, `%H` the hour, `%M` the minute, `%S` the
   second (two digits each, the year four), `%j` the day of the year (three
   digits), `%a` the weekday (`Mon`), `%b` the month (`Jan`), `%z` the
   offset (`+0900`), `%:z` the offset with a colon (`+09:00`), `%%` a `%`.
   Any other directive panics."
  (let ((in (make-string-input-stream fmt)) (out (make-string-output-stream)))
    (loop
      (match (read-char in)
        ((None) (return))
        ((Some #\%)
         (match (read-char in)
           ((Some #\Y) (write-string out (format false "~4,'0d" dt::year)))
           ((Some #\m) (write-string out (format false "~2,'0d" dt::month)))
           ((Some #\d) (write-string out (format false "~2,'0d" dt::date)))
           ((Some #\H) (write-string out (format false "~2,'0d" dt::hour)))
           ((Some #\M) (write-string out (format false "~2,'0d" dt::minute)))
           ((Some #\S) (write-string out (format false "~2,'0d" dt::second)))
           ((Some #\j) (write-string out (format false "~3,'0d" (+ 1 (- (std::%internal::days-from-civil dt::year dt::month dt::date)
                                                                         (std::%internal::days-from-civil dt::year 1 1))))))
           ((Some #\a) (write-string out (std::%internal::time-weekday-name dt::day-of-week)))
           ((Some #\b) (write-string out (std::%internal::time-month-name dt::month)))
           ((Some #\z) (write-string out (std::%internal::time-offset-text (std::%internal::time-offset-minutes dt) false)))
           ((Some #\:)
            (if (equal (read-char in) (Option::Some #\z))
                (write-string out (std::%internal::time-offset-text (std::%internal::time-offset-minutes dt) true))
                (panic "format-time: `%:` is followed by `z` alone")))
           ((Some #\%) (write-char out #\%))
           ((Some c) (panic (format false "format-time: unknown directive `%~a`" c)))
           ((None) (panic "format-time: the format ends with a lone `%`"))))
        ((Some c) (write-char out c))))
    (close in)
    (get-output-stream-string out)))

(pub defun format-rfc3339 ((dt decoded-time)) string
  "`dt` as RFC 3339: `2026-11-29T10:00:00Z` at offset 0, and with the offset
   (`2026-11-29T19:00:00+09:00`) at any other."
  (let ((offset (std::%internal::time-offset-minutes dt)))
    (append (format-time dt "%Y-%m-%dT%H:%M:%S")
            (if (= offset 0) "Z" (std::%internal::time-offset-text offset true))))))

(module %internal (pub defun time-fail<T> ((at int) (what string)) Result<T, std::time::TimeParseError>
  (Result::Err (std::time::TimeParseError::TimeParseError (format false "~a at column ~a" what (+ at 1))))))

;; The `n` digits at `at`, as a number.
(module %internal (pub defun time-digits ((s string) (at int) (n int)) Option<int>
  (if (> (+ at n) (length s))
      (Option::None)
      (let ((v 0) (i 0))
        (while (< i n)
          (let ((c (char->int (ref s (+ at i)))))
            (unless (and (>= c 48) (<= c 57)) (return-from time-digits (Option::None)))
            (setf v (+ (* v 10) (- c 48))))
          (setf i (+ i 1)))
        (Option::Some v)))))

(module %internal (pub defun time-char-at ((s string) (at int)) Option<char>
  (if (< at (length s)) (Option::Some (ref s at)) (Option::None))))

(module time
(pub defun parse-rfc3339 ((s string)) Result<universal-time, TimeParseError>
  "The instant `s` names, in RFC 3339's form: `2026-11-29T10:00:00Z`, or with
   an offset (`+09:00`) in place of `Z`. `T` may be `t` or a space, `Z` may
   be `z`. A fraction of a second (`10:00:00.25Z`) is read and dropped, as a
   universal time counts whole seconds."
  (let ((parts (the Vector<int> (Vector::new))) (fields (the Vector<#{int int string}> (Vector::new))))
    ;; The fixed fields: where each starts, its digits, the separator after it.
    (push fields (tuple 0 4 "-")) (push fields (tuple 5 2 "-")) (push fields (tuple 8 2 "T"))
    (push fields (tuple 11 2 ":")) (push fields (tuple 14 2 ":")) (push fields (tuple 17 2 ""))
    (doiter (f (iter fields))
      (match (std::%internal::time-digits s f::0 f::1)
        ((Some v) (push parts v))
        ((None) (return-from parse-rfc3339 (std::%internal::time-fail f::0 (format false "expected ~a digits" f::1)))))
      (let ((at (+ f::0 f::1)) (sep f::2))
        (cond
          ((equal sep "") ())
          ((equal sep "T")
           (match (std::%internal::time-char-at s at)
             ((Some c) (unless (or (equal c #\T) (equal c #\t) (equal c #\space))
                         (return-from parse-rfc3339 (std::%internal::time-fail at "expected `T` between the date and the time"))))
             ((None) (return-from parse-rfc3339 (std::%internal::time-fail at "expected `T` between the date and the time")))))
          (:else
           (unless (equal (std::%internal::time-char-at s at) (Option::Some (ref sep 0)))
             (return-from parse-rfc3339 (std::%internal::time-fail at (format false "expected `~a`" sep))))))))
    (let ((year (get parts 0)) (month (get parts 1)) (day (get parts 2))
          (hour (get parts 3)) (minute (get parts 4)) (second (get parts 5))
          (at 19) (offset 0))
      ;; A fraction of a second.
      (when (equal (std::%internal::time-char-at s at) (Option::Some #\.))
        (setf at (+ at 1))
        (let ((from at))
          (while (match (std::%internal::time-char-at s at) ((Some c) (digitp c)) ((None) false))
            (setf at (+ at 1)))
          (when (= at from) (return-from parse-rfc3339 (std::%internal::time-fail at "expected a digit of the fraction")))))
      ;; The offset.
      (match (std::%internal::time-char-at s at)
        ((Some #\Z) (setf at (+ at 1)))
        ((Some #\z) (setf at (+ at 1)))
        ((Some c)
         (if (or (equal c #\+) (equal c #\-))
             (match (std::%internal::time-digits s (+ at 1) 2)
               ((Some oh)
                (unless (equal (std::%internal::time-char-at s (+ at 3)) (Option::Some #\:))
                  (return-from parse-rfc3339 (std::%internal::time-fail (+ at 3) "expected `:`")))
                (match (std::%internal::time-digits s (+ at 4) 2)
                  ((Some om)
                   (when (or (> oh 23) (> om 59)) (return-from parse-rfc3339 (std::%internal::time-fail at "an offset out of range")))
                   (setf offset (* (if (equal c #\-) -1 1) (+ (* oh 3600) (* om 60))))
                   (setf at (+ at 6)))
                  ((None) (return-from parse-rfc3339 (std::%internal::time-fail (+ at 4) "expected 2 digits")))))
               ((None) (return-from parse-rfc3339 (std::%internal::time-fail (+ at 1) "expected 2 digits"))))
             (return-from parse-rfc3339 (std::%internal::time-fail at "expected `Z` or an offset"))))
        ((None) (return-from parse-rfc3339 (std::%internal::time-fail at "expected `Z` or an offset"))))
      (when (< at (length s)) (return-from parse-rfc3339 (std::%internal::time-fail at "unexpected text after the time")))
      (cond
        ((or (< month 1) (> month 12)) (std::%internal::time-fail 5 "a month out of range"))
        ((or (< day 1) (> day (std::%internal::time-days-in-month year month))) (std::%internal::time-fail 8 "a day out of range for its month"))
        ((> hour 23) (std::%internal::time-fail 11 "an hour out of range"))
        ((> minute 59) (std::%internal::time-fail 14 "a minute out of range"))
        ((= second 60) (std::%internal::time-fail 17 "a leap second, which no universal time names"))
        ((> second 59) (std::%internal::time-fail 17 "a second out of range"))
        (:else
         (let ((ut (std::%internal::ut-shift (std::%internal::days-from-civil year month day)
                                              (+ (* hour 3600) (* minute 60) second)
                                              (- offset))))
           (if (< ut::day 0)
               (std::%internal::time-fail 0 "a time before 1900-01-01T00:00:00Z, which no universal time names")
               (Result::Ok ut)))))))))

;; ---------------------------------------------------------------------------
;; Asking the user a question (CLHS 25.2). Both read from
;; `*standard-input*` and re-ask until the answer is one they accept, which
;; is what CL specifies; end of input is the one thing that can stop them,
;; and it answers `false`.

(module io
(pub defun y-or-n-p ((question string)) bool
  "Ask `question` and accept a single `y` or `n` (in either case)."
  (let ((answer false) (settled false))
    (progn
      (while (not settled)
        (progn
          (print "~a (y/n) " question)
          (match (read-line *standard-input*)
            ((None) (progn (setf settled true) ()))
            ((Some line)
             (let ((a (trim line)))
               (if (equalp a "y")
                   (progn (setf answer true) (setf settled true) ())
                   (if (equalp a "n")
                       (progn (setf settled true) ())
                       ())))))))
      answer)))

(pub defun yes-or-no-p ((question string)) bool
  "Ask `question` and accept a full `yes` or `no` (in either case). The
   deliberate extra typing is CL's: this is the one for questions whose
   wrong answer is expensive."
  (let ((answer false) (settled false))
    (progn
      (while (not settled)
        (progn
          (print "~a (yes/no) " question)
          (match (read-line *standard-input*)
            ((None) (progn (setf settled true) ()))
            ((Some line)
             (let ((a (trim line)))
               (if (equalp a "yes")
                   (progn (setf answer true) (setf settled true) ())
                   (if (equalp a "no")
                       (progn (setf settled true) ())
                       ())))))))
      answer))))

;; ---------------------------------------------------------------------------
;; Multi-dimensional arrays (CLHS 15) — cl-parity-plan.md Phase 6b.
;;
;; **A prelude type, not a built-in one**, for the reason `complex` above is
;; one: an array is a dimension list plus a flat element sequence, and both of
;; those are `Vector`s this language already has. Written as a `defstruct` it
;; needs no new `Repr`, no `rt_*` shim, no island lowering and no artifact
;; surgery — it compiles through the ordinary prelude path the day it is
;; written.
;;
;; Departures from CL, all of them either forced by static typing or already
;; answered by it:
;;
;; 1. The element type is the type parameter `T`. So `array-element-type`,
;;    `simple-vector-p`, `adjustable-array-p` and `array-has-fill-pointer-p`
;;    are questions the static type has already answered and none of them
;;    exists here (see `docs/dev/cl-missing-classes-and-methods.md`).
;; 2. Subscripts are a `Vector<i32>` rather than a `&rest` of integers: a
;;    method resolves by arity, never by a trailing run of same-typed
;;    arguments. The CL-shaped `(aref a i j)` is checker sugar over exactly
;;    these methods — see `typeck::aref`.
;; 3. `Array::new` takes what a caller wants to hand over rather than the
;;    fields, which are the *representation* (dimensions, flat storage, fill
;;    pointer).
;; 4. CL's `make-array` keywords: `:initial-element` is the required `init`
;;    argument, since there are no unbound array cells here; `:fill-pointer`
;;    is a `&key`; and `:adjustable` has no counterpart, because `adjust`
;;    works on every array.
;;
;; Row-major order throughout, as in CL: the last subscript varies fastest.

(module array
(pub defstruct Array<T>
  "A multi-dimensional array of `T`, stored in row-major order."
  (dims Vector<int>)
  (data Vector<T>)
  (pub fill-pointer Option<int>)))

;; The array a `#nA(..)` literal in source evaluates to
;; (`typeck::collection_literal`): its dimensions and its row-major elements
;; already built, no fill pointer. Not `Array::new`, which needs an element
;; to fill with — a literal with a zero dimension has none.
(module %internal (pub defun array-from-row-major<T> ((dims Vector<int>) (data Vector<T>)) Array<T>
  (make-instance 'Array :dims dims :data data :fill-pointer (Option::None))))

;; CL's `make-array`. `dims` is copied, so a later `push` to the caller's own
;; vector cannot change the array's shape behind its back.
(module array
(impl<T> Array<T>
  (pub defmethod new ((dims Vector<int>) (init T) &key (fill-pointer int)) Array<T>
    (let ((d (the Vector<int> (Vector::new))) (n 1))
      (progn
        (doiter (x (iter dims))
          (progn
            (if (< x 0)
                (panic (format false "Array::new: dimension ~a is negative" x))
                ())
            (push d x)
            (setf n (* n x))))
        (match fill-pointer
          ((None) ())
          ((Some f)
           (progn
             (if (/= (len d) 1)
                 (panic "Array::new: :fill-pointer needs a one-dimensional array")
                 ())
             (if (or (< f 0) (> f n))
                 (panic (format false "Array::new: :fill-pointer ~a is not in 0..~a" f n))
                 ()))))
        (make-instance 'Array :dims d :data (Vector::filled n init) :fill-pointer fill-pointer)))))

;; CL's `array-rank` / `array-dimension` / `array-dimensions` /
;; `array-total-size`. The type name is not repeated in the method name:
;; the receiver already says which type is being asked.
(impl<T> Array<T>
  (pub defmethod rank (self) int (len self::dims))
  (pub defmethod dimension (self (n int)) int (get self::dims n))
  (pub defmethod total-size (self) int (len self::data)))
;; A fresh vector, like CL's `array-dimensions` returns a fresh list — the
;; array's own is its representation and handing it out would let a caller
;; reshape the array by mutating what it got back.
(impl<T> Array<T>
  (pub defmethod dimensions (self) Vector<int>
    (let ((out (the Vector<int> (Vector::new))))
      (progn (doiter (x (iter self::dims)) (push out x)) out))))

;; CL's `array-in-bounds-p`: false for the wrong number of subscripts too,
;; which is what CL says (it is not an error to ask).
(impl<T> Array<T>
  (pub defmethod in-bounds (self (idx Vector<int>)) bool
    (if (/= (len idx) (len self::dims))
        false
        (let ((i 0) (ok true) (n (len idx)))
          (progn
            (while (< i n)
              (progn
                (let ((s (get idx i)))
                  (setf ok (and ok (>= s 0) (< s (get self::dims i)))))
                (setf i (+ i 1))))
            ok)))))

;; CL's `array-row-major-index`: the flat offset `idx` names, by the Horner
;; fold that row-major order *is*. Out-of-range subscripts are an error here
;; rather than a wrong-but-in-range offset — without the check `(aref a 0 5)`
;; on a 3x3 would quietly read row 1 rather than say anything.
(impl<T> Array<T>
  (pub defmethod row-major-index (self (idx Vector<int>)) int
    (if (in-bounds self idx)
        (let ((acc 0) (i 0) (r (len self::dims)))
          (progn
            (while (< i r)
              (progn
                (setf acc (+ (* acc (get self::dims i)) (get idx i)))
                (setf i (+ i 1))))
            acc))
        (panic "aref: subscripts are out of range for this array"))))

;; `aref` / `(setf (aref ...))`, spelled the way every other indexed container
;; in this language spells them. `(aref a i j)` is checker sugar for these.
(impl<T> Array<T>
  (pub defmethod get (self (idx Vector<int>)) T
    (get self::data (row-major-index self idx)))
  (pub defmethod set (self (idx Vector<int>) (x T)) ()
    (set self::data (row-major-index self idx) x)))

;; CL's `row-major-aref` and its `setf`: the flat offset directly.
(impl<T> Array<T>
  (pub defmethod row-major-get (self (i int)) T (get self::data i))
  (pub defmethod row-major-set (self (i int) (x T)) () (set self::data i x)))

;; CL's `length` on an array: the fill pointer when there is one, and the
;; whole array when there is not.
(impl<T> Array<T>
  (pub defmethod len (self) int
    (match self::fill-pointer ((Some n) n) ((None) (len self::data)))))

;; `array-iter<T>` is to `Array<T>` what `vector-iter<T>` is to `Vector<T>`:
;; a separate cursor per `(iter a)` call, walking row-major order and stopping
;; at the fill pointer if there is one.
(defstruct array-iter<T> (arr Array<T>) (pos int))
(impl<T> Iter array-iter<T>
  (:type Item T)
  (defmethod next (self) Option<T>
    (if (< self::pos (len self::arr))
        (let ((v (row-major-get self::arr self::pos)))
          (setf self::pos (+ self::pos 1))
          (Option::Some v))
        (Option::None))))
(impl<T> Array<T>
  (pub defmethod iter (self) array-iter<T> (make-instance 'array-iter :arr self :pos 0)))

;; CL's `vector-push-extend`: write at the fill pointer, growing the storage
;; when the pointer has reached the end. A fill-pointer array is
;; one-dimensional by construction (`Array::new` refuses any other rank), so
;; growing it means growing its single dimension.
(impl<T> Array<T>
  (pub defmethod push-extend (self (x T)) ()
    (match self::fill-pointer
      ((None) (panic "push-extend: this array has no fill pointer"))
      ((Some n)
       (progn
         (if (< n (len self::data)) (set self::data n x) (push self::data x))
         (set self::dims 0 (len self::data))
         (setf self::fill-pointer (Option::Some (+ n 1))))))))
(impl<T> Push Array<T>
  (:type Item T)
  (defmethod push (self (x T)) () (push-extend self x)))

;; CL's `vector-pop`. `Option<T>` on an empty array rather than an error, the
;; same answer `Vector<T>`'s own `pop` gives.
(impl<T> Array<T>
  (pub defmethod pop (self) Option<T>
    (match self::fill-pointer
      ((None) (panic "pop: this array has no fill pointer"))
      ((Some n)
       (if (<= n 0)
           (Option::None)
           (let ((v (get self::data (- n 1))))
             (setf self::fill-pointer (Option::Some (- n 1)))
             (Option::Some v))))))))
(impl<T> Pop Array<T> (:type Item T))

;; Decode a row-major offset back into subscripts, into `out` (which must
;; already have one slot per dimension). The inverse of `row-major-index`'s
;; fold, so it runs the dimensions backwards: the last one varies fastest.
(module %internal (pub defun array-decode ((dims Vector<int>) (flat int) (out Vector<int>)) ()
  (let ((k (- (len dims) 1)) (rest flat))
    (while (>= k 0)
      (progn
        (let ((d (get dims k)))
          (progn
            (set out k (mod rest d))
            (setf rest (truncate rest d))))
        (setf k (- k 1)))))))

(module %internal (pub defun array-subs-in-bounds ((sub Vector<int>) (dims Vector<int>)) bool
  (let ((i 0) (ok true) (n (len sub)))
    (progn
      (while (< i n)
        (progn
          (setf ok (and ok (< (get sub i) (get dims i))))
          (setf i (+ i 1))))
      ok))))

;; CL's `adjust-array`: reshape in place, keeping every element whose
;; subscripts still name a cell. CL requires the new rank to match the old
;; one, and so does this. New cells get `init` — CL's `:initial-element`,
;; required here for the same reason `Array::new` requires it.
;;
;; Mutates and returns `()`, where CL returns the array; CL has to, because a
;; non-adjustable CL array may come back as a *different* array. Every array
;; here is adjustable, so there is never a second one to return.
(module array
(impl<T> Array<T>
  (pub defmethod adjust (self (newdims Vector<int>) (init T)) ()
    (let ((nd (the Vector<int> (Vector::new))) (n 1))
      (progn
        (if (/= (len newdims) (len self::dims))
            (panic (format false "adjust: expected ~a dimension(s), got ~a"
                           (len self::dims) (len newdims)))
            ())
        (doiter (x (iter newdims))
          (progn
            (if (< x 0)
                (panic (format false "adjust: dimension ~a is negative" x))
                ())
            (push nd x)
            (setf n (* n x))))
        (let ((moved (Vector::filled n init))
              (sub (Vector::filled (len nd) 0))
              (i 0))
          (progn
            (while (< i n)
              (progn
                (%internal::array-decode nd i sub)
                (if (%internal::array-subs-in-bounds sub self::dims)
                    (set moved i (get self::data (row-major-index self sub)))
                    ())
                (setf i (+ i 1))))
            (setf self::dims nd)
            (setf self::data moved)
            (match self::fill-pointer
              ((None) ())
              ((Some f) (setf self::fill-pointer (Option::Some (min f n))))))))))))


;; CL's array syntax (CLHS 22.1.3.4), written as the type's own
;; `print-object` rather than in the built-in printer -- `Array<T>` is a
;; prelude type, so its rendering belongs in the prelude beside the rest of
;; it.
;;
;; Rank 1 is `#(a b c)`, any other rank is `#nA` followed by one level of
;; parentheses per dimension (`#2A((1 2 3) (4 5 6))`), and rank 0 is `#0Ax`
;; -- all three fall out of the same recursion, which is why the special
;; cases here are only about where the `#` goes.
;;
;; A fill pointer cuts the rank-1 case at `(len self)`, as CL's printer does:
;; the elements past it are storage rather than contents.
;;
;; `(:where (print-object T))` is what an element of an unknown type costs.
;; Every scalar implements the trait, so `Array<i32>` and friends print this
;; way with nothing further asked of the caller; an array whose elements are
;; a `defstruct` that never implemented it falls back to the built-in
;; `#<array<...> ...>` rendering, since the impl does not apply at all.

;; How far apart two neighbours along dimension `d` are in row-major storage:
;; the product of every dimension after it.
(module %internal (pub defun array-print-stride<T> ((a Array<T>) (d int)) int
  (let ((s 1) (i (+ d 1)) (r (len a::dims)))
    (progn
      (while (< i r)
        (progn (setf s (* s (get a::dims i))) (setf i (+ i 1))))
      s))))


;; The sub-array rooted at depth `d`, whose first element is at flat index
;; `off`. At `d` = the rank there is no dimension left to walk and the flat
;; index names an element, which is where the recursion bottoms out.
(module %internal (pub defun array-print-sub<T> ((a Array<T>) (d int) (off int) (escape bool)) string
  (:where (print-object T))
  (if (>= d (len a::dims))
      (print-object (row-major-get a off) escape)
      ;; `(len a)` is the fill pointer when there is one, and only a rank-1
      ;; array can have one — which is also the only rank where `d` can be
      ;; nothing but 0 here, so the depth needs no test of its own.
      (let ((n (if (= (len a::dims) 1) (len a) (get a::dims d)))
            (stride (%internal::array-print-stride a d))
            (out "(")
            (i 0))
        (progn
          (while (< i n)
            (progn
              (setf out (append out (if (> i 0) " " "")))
              (setf out (append out (%internal::array-print-sub a (+ d 1) (+ off (* i stride)) escape)))
              (setf i (+ i 1))))
          (append out ")"))))))

;; The shape alone, `2x3`, for the `*print-array*`-is-false rendering.
(module %internal (pub defun array-print-dims<T> ((a Array<T>)) string
  (let ((out "") (i 0) (r (len a::dims)))
    (progn
      (while (< i r)
        (progn
          (setf out (append out (if (> i 0) "x" "")))
          (setf out (append out (to-string (get a::dims i))))
          (setf i (+ i 1))))
      out))))

(module array
(impl<T> print-object Array<T> (:where (print-object T))
  (defmethod print-object (self (escape bool)) string
    (if *print-array*
        (let ((r (len self::dims)))
          (if (= r 1)
              (append "#" (%internal::array-print-sub self 0 0 escape))
              (format false "#~aA~a" r (%internal::array-print-sub self 0 0 escape))))
        (if (= (len self::dims) 0)
            "#<array>"
            (format false "#<array ~a>" (%internal::array-print-dims self))))))

;; ---------------------------------------------------------------------------
;; Bit vectors (CLHS 15.2) — cl-parity-plan.md Phase 6c.
;;
;; A prelude type for the same reason `Array<T>` above is one: a bit vector is
;; a packed word sequence and a length, and `Vector<i32>` plus the integer
;; bit operations (§11 of `docs/ja/reference/functions/numbers.md`) are all that takes.
;;
;; **31 bits to a word, not 32.** The word type is `i32` — the widest
;; fixed-width integer there is — and its 32nd bit is the sign. Packing 31
;; leaves the sign bit permanently clear, so a word is always a non-negative
;; number, `(ash 1 30)` is the widest shift any of this needs, and the
;; last-word mask `(- (ash 1 used) 1)` (with `used` at most 30) never reaches
;; the bit that would make it negative. Packing 32 would need `(ash 1 31)`,
;; which is `i32`'s minimum rather than a mask.
;;
;; The bits past the length in the final word are kept clear
;; (`bitvector-trim`), so the representation of a given bit vector is unique
;; and `lognot` cannot leave phantom set bits behind it.
;;
;; As with `Array<T>`, `BitVector::new` takes a length, not the packed
;; representation the fields hold.
;; `bit-vector-p` does not exist — the static type has already answered it.

(pub defstruct BitVector
  "A fixed-length sequence of bits, packed 31 to an `int` word."
  (words Vector<int>)
  (nbits int))

;; CL's `(make-array n :element-type 'bit)`. Every bit starts at 0, which is
;; what CL's `:initial-element` defaults to for a bit array.
(impl BitVector
  (pub defmethod new ((n int)) BitVector
    (if (< n 0)
        (panic (format false "BitVector::new: length ~a is negative" n))
        (make-instance 'BitVector :words (Vector::filled (truncate (+ n 30) 31) (the int 0)) :nbits n)))
  (pub defmethod len (self) int self::nbits))

;; CL's `bit` / `sbit` and their `setf`s are `get`/`set` here, the way every
;; other indexed container in this language spells them; the CL names are
;; kept as aliases below.
(impl BitVector
  (pub defmethod get (self (i int)) bool
    (if (or (< i 0) (>= i self::nbits))
        (panic (format false "bit: index ~a is out of range for a bit vector of ~a" i self::nbits))
        (logbitp (get self::words (truncate i 31)) (mod i 31))))
  (pub defmethod set (self (i int) (b bool)) ()
    (if (or (< i 0) (>= i self::nbits))
        (panic (format false "bit: index ~a is out of range for a bit vector of ~a" i self::nbits))
        (let ((w (truncate i 31)) (mask (ash (the int 1) (mod i 31))))
          (set self::words w
               (if b
                   (logior (get self::words w) mask)
                   (logand (get self::words w) (lognot mask)))))))
  (pub defmethod bit (self (i int)) bool (get self i))
  (pub defmethod set-bit (self (i int) (b bool)) () (set self i b)))
;; CL's `sbit` differs from `bit` only in requiring a *simple* bit vector,
;; a distinction this language's single bit-vector type does not have.
(impl BitVector
  (pub defmethod sbit (self (i int)) bool (get self i))
  (pub defmethod set-sbit (self (i int) (b bool)) () (set self i b))))

;; Put the words back in canonical form. Two things can put them out of it,
;; and both have to be undone or two bit vectors holding the same bits stop
;; being the same value (`equalp` compares the words):
;;
;; 1. `lognot` sets all 32 bits of a word, not just the 31 this packing uses
;;    — including the sign bit, which would make the word negative.
;; 2. The last word reaches past the length.
;;
;; Every operation that can do either ends here.
(module %internal (pub defconstant (*bitvector-word-mask* int) 2147483647))
(module %internal (pub defun bitvector-trim ((v BitVector)) ()
  (let ((n (len v::words)) (i 0))
    (progn
      (while (< i n)
        (progn
          (set v::words i (logand (get v::words i) %internal::*bitvector-word-mask*))
          (setf i (+ i 1))))
      (let ((used (mod v::nbits 31)))
        (if (= used 0)
            ()
            (set v::words (- n 1)
                 (logand (get v::words (- n 1))
                         (- (ash (the int 1) used) (the int 1))))))))))

;; The shared body of CL's `bit-and` family: same length in, a fresh bit
;; vector out, one word at a time. `who` is only for the length-mismatch
;; message. CL's optional third argument (write into an existing vector, or
;; into the first one when it is `t`) is not offered — the caller writes
;; `(setf a (bit-and a b))`, and the aliasing question never comes up.
(module %internal (pub defun bitvector-zip ((a BitVector) (b BitVector) (who string) (f (fn (int int) int))) BitVector
  (if (/= a::nbits b::nbits)
      (panic (format false "~a: bit vectors differ in length (~a and ~a)" who a::nbits b::nbits))
      (let ((out (BitVector::new a::nbits)) (i 0) (n (len a::words)))
        (progn
          (while (< i n)
            (progn
              (set out::words i (f (get a::words i) (get b::words i)))
              (setf i (+ i 1))))
          (%internal::bitvector-trim out)
          out)))))

(module array
(impl BitVector
  (pub defmethod bit-and (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-and" (lambda ((x int) (y int)) int (logand x y))))
  (pub defmethod bit-ior (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-ior" (lambda ((x int) (y int)) int (logior x y))))
  (pub defmethod bit-xor (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-xor" (lambda ((x int) (y int)) int (logxor x y)))))
;; The rest of CL's family. Nothing new is needed for any of them: each is
;; the same word-wise walk over the integer operation of the same name.
(impl BitVector
  (pub defmethod bit-eqv (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-eqv" (lambda ((x int) (y int)) int (logeqv x y))))
  (pub defmethod bit-nand (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-nand" (lambda ((x int) (y int)) int (lognand x y))))
  (pub defmethod bit-nor (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-nor" (lambda ((x int) (y int)) int (lognor x y))))
  (pub defmethod bit-andc1 (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-andc1" (lambda ((x int) (y int)) int (logandc1 x y))))
  (pub defmethod bit-andc2 (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-andc2" (lambda ((x int) (y int)) int (logandc2 x y))))
  (pub defmethod bit-orc1 (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-orc1" (lambda ((x int) (y int)) int (logorc1 x y))))
  (pub defmethod bit-orc2 (self (other BitVector)) BitVector
    (%internal::bitvector-zip self other "bit-orc2" (lambda ((x int) (y int)) int (logorc2 x y))))
  (pub defmethod bit-not (self) BitVector
    (let ((out (BitVector::new self::nbits)) (i 0) (n (len self::words)))
      (progn
        (while (< i n)
          (progn
            (set out::words i (lognot (get self::words i)))
            (setf i (+ i 1))))
        (%internal::bitvector-trim out)
        out)))))

;; ---------------------------------------------------------------------------
;; Errors: the general-purpose type, wrapping, and the two things CL had that
;; this language did not — cl-parity-plan.md Phase 7a.
;;
;; The condition *system* is not adopted (the plan's §0, and
;; language-design.md §9). There is no way to catch a `panic` and continue.
;; What is here is the mapping of CL's condition *types* onto the `Error`
;; trait, plus the two holes that mapping left open:
;;
;; - `SimpleError` — CL's `simple-error`, the type a program reaches for when
;;   it just wants to say what went wrong. Every other concrete error type
;;   here belongs to some particular fallible operation.
;; - `warn` — CL's warning path. Everything else that goes wrong in this
;;   language either returns a `Result` or panics; there was no way to say
;;   something and *continue*.
;;
;; CL's `type-error`, `unbound-variable`, `unbound-slot`,
;; `undefined-function`, `control-error` and `program-error` have no
;; counterpart on purpose: type checking, all-slots-required construction,
;; name resolution and the static escape analysis turn every one of them into
;; a compile-time error, so there is nothing left to signal at run time.

(module error
(pub defstruct SimpleError
  "An error that carries nothing but its message — CL's `simple-error`."
  (text string))
(impl SimpleError
  (pub defmethod new ((text string)) SimpleError (make-instance 'SimpleError :text text)))
(impl Error SimpleError
  (defmethod message (self) string self::text))
(impl print-object SimpleError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "simpleerror")))

;; CL's `simple-error` is what `(error "...")` signals; the same
;; convenience here is a constructor that formats, since a `Result` is
;; returned rather than signalled.
(pub defun simple-error ((msg string)) SimpleError (make-instance 'SimpleError :text msg))

;; An error that wraps another, so a low-level cause can travel with the
;; context that makes it readable. This is the one error type whose `source`
;; is not `None`, and the reason the `Error` trait has `source` at all.
(pub defstruct WrappedError
  "An error carrying both its own message and the error that caused it."
  (text string)
  (cause :dyn Error))
(impl Error WrappedError
  (defmethod message (self) string self::text)
  (defmethod source (self) Option<:dyn Error> (Option::Some self::cause)))
(impl print-object WrappedError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "wrappederror")))

;; `(wrap-error "reading the config" e)` — the same widening `as-dyn-error`
;; does, with a sentence attached. Generic over the cause's concrete type for
;; the same reason `as-dyn-error` is: the boxing happens where the call site
;; specializes this body.
(pub defun wrap-error<E> ((msg string) (cause E)) WrappedError (:where (Error E))
  (make-instance 'WrappedError :text msg :cause (as :dyn Error cause)))

;; The whole chain, one cause per line. CL has no counterpart (its condition
;; report is a single line); this is Rust's "caused by" chain, and it is the
;; only thing that makes `source` observable.
(pub defun describe-error<E> ((e E)) string (:where (Error E))
  (let ((out (message e)) (cur (source e)) (going true))
    (progn
      (while going
        (match cur
          ((None) (progn (setf going false) ()))
          ((Some c)
           (progn
             (setf out (append out (append "\n  caused by: " (message c))))
             (setf cur (source c))
             ()))))
      out)))

;; CL's `assert`. Without a condition system there are no restarts to offer,
;; so a false test is a `panic` — which is what CL's `assert` does too when
;; every restart is declined. A macro rather than a function so the failure
;; message can name the test *as written*; with a second argument, that is
;; the message instead.
(pub defmacro assert (c &rest msg)
  (if (sexpr-null msg)
      `(if ,c () (panic (format false "assertion failed: ~s" (quote ,c))))
      `(if ,c () (panic ,(sexpr-car msg))))))

;; Rust's `assert_eq!`, for `#[test]` functions above all: when the two sides
;; differ, the panic shows both. The comparison and the printing are a generic
;; function's, so a type with no `Equal` or no `print-object` is refused where
;; the assertion is written. The macro only supplies the first line of the
;; message -- the assertion as written, or the second argument.
(module %internal (pub defun check-assert-equal<T> ((left T) (right T) (header string)) ()
  (:where (Equal T) (print-object T))
  (if (equal left right)
      ()
      (panic (format false "~a~%  left: ~a~% right: ~a" header (print-object left true) (print-object right true))))))
(module error
(pub defmacro assert-equal (left right &rest msg)
  (if (sexpr-null msg)
      `(std::%internal::check-assert-equal ,left ,right ,(format false "assertion failed: ~s" `(assert-equal ,left ,right)))
      `(std::%internal::check-assert-equal ,left ,right ,(sexpr-car msg))))

;; CL's `warn`: say something on `*error-output*` and carry on. The only
;; thing in this language that reports without either returning a `Result` or
;; ending the program. Takes a control string like `print`/`println`, and
;; prefixes the line the way CL's warning report does.
(pub defmacro warn (control &rest args)
  `(progn
     (format *error-output* "WARNING: ")
     (format *error-output* ,control ,@args)
     (format *error-output* "~%"))))

;; ---------------------------------------------------------------------------
;; Scoped rebinding of a global — cl-parity-plan.md Phase 7b.
;;
;; CL writes this as `let`, because a CL `let` on a special variable *is* a
;; dynamic binding. This language's `let` is always lexical and always will
;; be (language-design.md §3), so `(let ((*print-base* 16)) ...)` would quietly
;; bind a fresh local named `*print-base*` that nothing reads. The dynamic one
;; therefore needs a name of its own: `dlet`, after Emacs Lisp's macro of the
;; same name and the same job.
;;
;; It is not a binding at all, underneath — it saves the global, assigns, and
;; restores in an `unwind-protect` cleanup. That is enough to be indistinguishable
;; from a dynamic binding for single-threaded code, because the cleanup runs
;; however the body is left: normally, by `throw`, by `panic`, or by
;; `break`/`return` (`docs/ja/reference/syntax.md` §8).
;;
;; What it is *not*: per-thread. A real special variable has one binding per
;; thread; this has one global that a body borrows and gives back.

(module %internal (pub defmacro dlet1 (place value &rest body)
  (let ((saved (gensym)))
    `(let ((,saved ,place))
       (progn
         (setf ,place ,value)
         (unwind-protect (progn ,@body) (setf ,place ,saved)))))))

(module control
(pub defmacro dlet (bindings &rest body)
  "Assign each global for the extent of `body`, restoring it on the way out
   however `body` is left. CL spells this `let`; this language's `let` is
   lexical, so the dynamic one has its own name."
  (if (sexpr-null bindings)
      (sexpr-cons (quote progn) body)
      (let ((b (sexpr-car bindings)))
        `(std::%internal::dlet1 ,(sexpr-car b) ,(sexpr-car (sexpr-cdr b))
                (dlet ,(sexpr-cdr bindings) ,@body))))))


;; CL's `with-standard-io-syntax`: run `body` with every printer control
;; variable at its standard value, so what is printed does not depend on what
;; the surrounding program happened to `setf`. Nothing but a `dlet` over the
;; whole set.
;;
;; Three departures from CL's list. There is no `*print-case*`: symbol names
;; are case-sensitive and print as spelled. `*read-eval*` is bound to
;; `false`, this language's standard value for it, where CL binds `t`. And the reader
;; variables CL also binds are not in this language except `*read-eval*`
;; (`*read-base*`, `*read-default-float-format*` and `*read-suppress*` are
;; not), so that is the one reader variable here; `*package*` and
;; `*readtable*` are not values either.
(module fmt
(pub defmacro with-standard-io-syntax (&rest body)
  `(dlet ((*read-eval* false)
          (*print-base* 10)
          (*print-radix* false)
          (*print-circle* false)
          (*print-level* 0)
          (*print-length* 0)
          (*print-pretty* false)
          (*print-readably* true)
          (*print-right-margin* 0)
          (*print-miser-width* 0))
     ,@body)))


;; ---- Channels -----------------------------------------------------------

;; `Chan<T>` is its own iterator, which makes `(doiter (v ch) ...)` Go's
;; `for v := range ch`: receive until the channel is closed *and* drained.
;;
;; One line rather than a cursor struct because `recv` already answers
;; `Option<T>`, which is `next`'s type exactly — the shape was chosen for
;; this. Unlike `Vector<T>`, a channel really is its own cursor: receiving
;; consumes, so there is no second cursor to keep.
(module sync
(impl<T> Iter Chan<T>
  (:type Item T)
  (defmethod next (self) Option<T> (recv self))))

;; The body of `after`, split out because `task` takes a call form.
(module %internal (pub defun sleep-then-send ((sec f64) (ch Chan<()>)) ()
  (sleep sec)
  (send ch ())))

;; `(recv (after 0.5))` is Go's `<-time.After(d)`: a channel that receives one
;; value `sec` seconds from now, and nothing after that. What makes a timeout
;; writable as one more arm of a `select`.
;;
;; Capacity 1 so the sending task can finish even if nobody ever receives —
;; the reason Go's own `time.After` buffers one.
(module sync
(pub defun after ((sec f64)) Chan<()>
  (let ((ch (the Chan<()> (Chan::new 1))))
    (task (std::%internal::sleep-then-send sec ch))
    ch))


;; ---- WaitGroup ----------------------------------------------------------

;; Go's `sync.WaitGroup`: wait for N things to finish without holding a handle
;; on each of them.
;;
;; `Task<T>` covers most of what Go needs this for — `(doiter (t tasks) (wait
;; t))` waits for a vector of them — so this is the tool for work that is
;; created dynamically, or where the handles are not worth keeping.
;;
;; The counter is a capacity-1 channel holding one `int`: taking it out is
;; the read, putting the new value back is the write, and a second changer
;; parks in `recv` until it comes back. That is what keeps `add`/`done` a
;; whole read-modify-write when tasks run on different OS threads — a plain
;; `int` field would lose updates, the same way a program of the user's would.
;;
;; The gate is an unbuffered channel nobody ever sends on: waiting is
;; `(recv gate)`, which parks, and reaching zero is `(close gate)`, which
;; releases *everyone* parked on it at once. A `wait` after the group has
;; already finished receives `None` from the closed channel and returns, which
;; is why the counter is tested first rather than the channel.
;;
;; Leaving zero puts a fresh gate in place, so a group can be counted up again
;; once it has finished, as Go's can. The gate is only ever read or replaced
;; while the counter's token is held, so a waiter sees the gate belonging to
;; the count it saw.
(pub defstruct WaitGroup (count Chan<int>) (gate Chan<()>))

(impl WaitGroup
  (pub defmethod new () WaitGroup
    "A wait group with nothing outstanding."
    (let ((c (the Chan<int> (Chan::new 1))))
      (send c 0)
      (make-instance 'WaitGroup :count c :gate (the Chan<()> (Chan::new 0)))))))

;; The body of `add` and `done`: move the counter by `n` while holding its
;; token. Closing the gate before the token goes back means whoever next
;; reads zero also finds the gate closed.
(module %internal (pub defun wait-group-shift ((wg WaitGroup) (n int) (below-zero string)) ()
  (let* ((old (unwrap (recv wg::count)))
         (new (+ old n)))
    (if (< new 0)
        (progn (send wg::count old) (panic below-zero))
        (progn
          (if (and (eq old 0) (> new 0))
              (setf wg::gate (the Chan<()> (Chan::new 0)))
              ())
          (if (and (> old 0) (eq new 0)) (close wg::gate) ())
          (send wg::count new))))))

(module sync
(impl WaitGroup
  (pub defmethod add (self (n int)) ()
    "Add `n` to the counter, before starting the work it counts."
    (std::%internal::wait-group-shift self n "add: a wait group's counter went below zero"))
  (pub defmethod done (self) ()
    "One of the counted things finished. At zero, every waiter is released."
    (std::%internal::wait-group-shift self -1 "done: a wait group's counter went below zero"))
  (pub defmethod wait (self) ()
    "Wait until the counter reaches zero. Any number of tasks may."
    (let* ((c (unwrap (recv self::count)))
           (g self::gate))
      (send self::count c)
      (if (eq c 0)
          ()
          (progn (recv g) ()))))))


;; ---- Thread ---------------------------------------------------------------

;; Rust's `std::thread::spawn`: run `f` on an OS thread of its own, and get
;; the `Thread<T>` whose `join` answers with what it returned. `(thread (f))`
;; spelled as a function, for a body that is a closure already.
(module thread
(impl<T> Thread<T>
  (pub defmethod spawn ((f (fn () T))) Thread<T>
    "Run `f` on an OS thread of its own. `(join th)` waits for its result."
    (thread (f)))))


;; ---- Mutex --------------------------------------------------------------

;; Go's `sync.Mutex`, holding the thing it protects.
;;
;; The lock is a capacity-1 channel with one token in it: taking the token is
;; locking, putting it back is unlocking, and a second locker parks in `recv`
;; until it comes back. Nothing else is needed — a channel already is a
;; queue of waiters.
;;
;; **Re-entering deadlocks; it does not panic.** The plan asked for a panic on
;; the grounds that a deadlock is worse for being silent, and here it is not
;; silent: a task parked on its own lock is a task the scheduler eventually
;; finds nothing can wake, and it says so. Telling *which* kind of deadlock it
;; is would need a task to be able to name itself, and Go withholds that
;; name from its own tasks on purpose.
;;
;; `unlock` puts the token back with a `select` that has an `else`: if the
;; channel is already full, nobody held the lock. Asking `(len gate)` first and
;; sending second would be two steps another thread can come between.
;;
;; `v` is `pub`, so the value can be read without the lock. That is Go's
;; position too (a `sync.Mutex` guards by convention), and there is no static
;; guarantee to be had in a language with neither ownership nor borrowing.
;; Reading it outside `with-lock` is undefined in the sense that matters:
;; another task may be halfway through changing it.
(module sync
(pub defstruct Mutex<T> (pub v T) (gate Chan<()>))

(impl<T> Mutex<T>
  (pub defmethod new ((v T)) Mutex<T>
    "A mutex holding `v`, unlocked."
    (let ((g (the Chan<()> (Chan::new 1))))
      (send g ())
      (make-instance 'Mutex :v v :gate g)))
  (pub defmethod lock (self) ()
    "Take the lock, waiting for it."
    (progn (recv self::gate) ()))
  (pub defmethod unlock (self) ()
    "Give the lock back. Unlocking one that is not locked is a panic."
    (select
      ((send self::gate ()) ())
      (:else (panic "unlock: the mutex is not locked")))))

;; `(with-lock (x m) body...)` — lock `m`, run `body` with `x` naming what it
;; holds, and release however the body is left.
;;
;; `x` is a `symbol-macrolet` alias for the *place*, not a copy, so
;; `(setf x 42)` replaces the value inside the mutex — which is the reason CL
;; has symbol macros at all. `g::v` for a `gensym`-fresh `g` is written as
;; the list the reader makes of `p::x`, `(%value-member ,g v)`: a `,g::v`
;; inside the template would read as the member `v` of the literal name `g`.
(pub defmacro with-lock (spec &rest body)
  "`(with-lock (x m) body...)` -- lock `m`, bind `x` to what it holds, and
   unlock however the body is left. `x` is a place: `(setf x v)` writes
   through to the mutex."
  (let* ((var (sexpr-car spec))
         (m (sexpr-car (sexpr-cdr spec)))
         (g (gensym)))
    `(let ((,g ,m))
       (lock ,g)
       (unwind-protect
           (symbol-macrolet ((,var (%value-member ,g v))) (progn ,@body))
         (unlock ,g)))))


;; ---------------------------------------------------------------------------
;; `Context`: Go's `context.Context`, for cancelling work cooperatively. A
;; context is cancelled once, by `cancel` or by its timeout; its `done`
;; channel is then closed, so a receive on it — in a `select` arm, typically —
;; returns. Cancelling a context cancels everything made from it with
;; `with-cancel`/`with-timeout`, and the cancelled child drops out of its
;; parent's list. Nothing is interrupted: a task or thread notices by asking
;; `is-cancelled` or by receiving on `done`.
;;
;; `cancelled` guards `children` as well as itself. Locks are never nested
;; except parent then child, when a cancelled child has its parent sweep out
;; every cancelled child (structs have no identity to look one up by), and
;; `cancel` releases its own lock before taking any other.
;;
;; Each `(Context::background)` is a fresh root, so cancelling one reaches
;; only what was made from it — Go's single shared background, which cannot
;; be cancelled, has no counterpart.
(pub defstruct Context (done-ch Chan<()>) (cancelled Mutex<bool>) (children Vector<Context>) (parent Option<Context>)))
(module %internal (pub defun context-child ((parent Option<Context>)) Context
  (make-instance 'Context :done-ch (the Chan<()> (Chan::new 0)) :cancelled (Mutex::new false) :children (the Vector<Context> (Vector::new)) :parent parent)))
;; How many contexts made from `c` are still attached to it: a cancelled one
;; leaves its parent, so the list does not grow with every child ever made.
;; Nothing outside the library reads `children`; a test of that leaving does.
(module %internal (pub defun context-child-count ((c Context)) int (len c::children)))
(module sync
(impl Context
  (pub defmethod background () Context (std::%internal::context-child (Option::None)))
  (pub defmethod done (self) Chan<()> self::done-ch)
  (pub defmethod is-cancelled (self) bool
    (with-lock (c self::cancelled) c))
  (pub defmethod cancel (self) ()
    (let ((kids (the Vector<Context> (Vector::new))) (first false))
      (with-lock (c self::cancelled)
        (unless c
          (setf c true)
          (setf first true)
          (close self::done-ch)
          (doiter (k (iter self::children)) (push kids k))
          (while (> (len self::children) 0) (pop self::children))))
      (when first
        (doiter (k (iter kids)) (cancel k))
        (match self::parent
          ((Some p) (with-lock (pc p::cancelled)
                      (let ((rest (the Vector<Context> (Vector::new))))
                        (doiter (k (iter p::children)) (unless (is-cancelled k) (push rest k)))
                        (while (> (len p::children) 0) (pop p::children))
                        (doiter (k (iter rest)) (push p::children k)))))
          ((None) ())))))
  (pub defmethod with-cancel ((parent Context)) Context
    (let ((child (std::%internal::context-child (Option::Some parent))) (dead false))
      (with-lock (c parent::cancelled)
        (if c (setf dead true) (progn (push parent::children child) false)))
      (when dead (cancel child))
      child))))
(module %internal (pub defun cancel-after ((ctx Context) (sec f64)) ()
  (select
    ((v (recv (done ctx))) ())
    ((v (recv (after sec))) (cancel ctx)))))
(module sync
(impl Context
  (pub defmethod with-timeout ((parent Context) (sec f64)) Context
    (let ((child (Context::with-cancel parent)))
      (task (std::%internal::cancel-after child sec))
      child)))
(impl print-object Context
  (defmethod print-object (self (escape bool)) string
    (if (is-cancelled self) "#<context cancelled>" "#<context>"))))

;; ---------------------------------------------------------------------------
;; Regular expressions, over the `regex` crate (`typelisp-rt-regex`): its
;; syntax, and its guarantee that matching takes time linear in the text --
;; which is why there are no backreferences and no look-around. A `Regex`
;; holds the handle of its compiled expression; compiling the same pattern
;; again finds the one compiled before. Every position is a character index,
;; the unit `length` and `substring` count in.
(module regex
(pub defstruct Regex (h i32) (groups int) (pattern string))
(pub defstruct RegexMatch (text string) (from int) (to int))
(pub defstruct Captures (h i32) (text string) (pos Vector<int>))
(pub defenum RegexError
  "Why a pattern is not a regular expression."
  (RegexError string))

(impl Error RegexError
  (defmethod message (self) string (match self ((RegexError m) m))))
(impl print-object RegexError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "regexerror")))

(impl RegexMatch
  (pub defmethod start (self) int
    "Where the match starts in the text searched."
    self::from)
  (pub defmethod end (self) int
    "Where the match ends in the text searched: just after its last character."
    self::to)
  (pub defmethod as-str (self) string
    "The text matched."
    (substring self::text self::from self::to)))
(impl print-object RegexMatch
  (defmethod print-object (self (escape bool)) string
    (if escape (format false "#<regex-match ~a..~a ~s>" self::from self::to (as-str self)) (as-str self))))

(impl Captures
  (pub defmethod len (self) int
    "How many groups the expression has, the whole match (group 0) included."
    (truncate (len self::pos) 2))
  (pub defmethod get (self (i int)) Option<RegexMatch>
    "What group `i` matched: group 0 is the whole match. `None` for a group
   that took no part in the match, and for a number no group has."
    (if (or (< i 0) (>= i (len self)))
        (Option::None)
        (let ((from (get self::pos (* 2 i))))
          (if (< from 0)
              (Option::None)
              (Option::Some (make-instance 'RegexMatch :text self::text :from from :to (get self::pos (+ (* 2 i) 1))))))))
  (pub defmethod name (self (group string)) Option<RegexMatch>
    "What the group `(?<group>...)` matched, as `get` answers for its number."
    (match (std::%internal::regex-group-index self::h group)
      ((Some i) (get self i))
      ((None) (Option::None)))))
(impl print-object Captures
  (defmethod print-object (self (escape bool)) string
    (if escape (format false "#<captures ~a>" (len self)) (format false "~a" (get self 0)))))

(impl Regex
  (pub defmethod new ((pattern string)) Result<Regex, RegexError>
    "Compile `pattern`; `Err` says why it is not a regular expression."
    (match (std::%internal::regex-compile pattern)
      ((Ok h) (Result::Ok (make-instance 'Regex :h h :groups (int->int (std::%internal::regex-group-count h)) :pattern pattern)))
      ((Err m) (Result::Err (RegexError::RegexError m)))))
  (pub defmethod as-str (self) string
    "The pattern the expression was compiled from."
    self::pattern)
  (pub defmethod is-match (self (s string)) bool
    "Whether the expression matches anywhere in `s`."
    (std::%internal::regex-is-match self::h s))
  (pub defmethod find (self (s string)) Option<RegexMatch>
    "The leftmost match in `s`."
    (match (std::%internal::regex-match-first self::h s false)
      ((Some p) (Option::Some (make-instance 'RegexMatch :text s :from (get p 0) :to (get p 1))))
      ((None) (Option::None))))
  (pub defmethod find-all (self (s string)) Vector<RegexMatch>
    "Every match in `s`, left to right, none overlapping the one before."
    (let ((p (std::%internal::regex-match-all self::h s false)) (out (the Vector<RegexMatch> (Vector::new))) (i 0))
      (while (< i (len p))
        (push out (make-instance 'RegexMatch :text s :from (get p i) :to (get p (+ i 1))))
        (setf i (+ i 2)))
      out))
  (pub defmethod captures (self (s string)) Option<Captures>
    "The leftmost match in `s`, with what each group matched."
    (match (std::%internal::regex-match-first self::h s true)
      ((Some p) (Option::Some (make-instance 'Captures :h self::h :text s :pos p)))
      ((None) (Option::None))))
  (pub defmethod captures-all (self (s string)) Vector<Captures>
    "Every match in `s`, as `find-all` finds them, with what each group matched."
    (let ((p (std::%internal::regex-match-all self::h s true))
          (stride (* 2 self::groups))
          (out (the Vector<Captures> (Vector::new)))
          (i 0))
      (while (< i (len p))
        (let ((one (the Vector<int> (Vector::new))) (k 0))
          (while (< k stride)
            (push one (get p (+ i k)))
            (setf k (+ k 1)))
          (push out (make-instance 'Captures :h self::h :text s :pos one)))
        (setf i (+ i stride)))
      out))
  (pub defmethod replace (self (s string) (replacement string)) string
    "`s` with its leftmost match replaced by `replacement`, in which `$1` is
   what group 1 matched, `${name}` what a named group matched, and `$$` a `$`."
    (std::%internal::regex-replace self::h s replacement 1))
  (pub defmethod replace-all (self (s string) (replacement string)) string
    "`replace`, for every match `find-all` finds."
    (std::%internal::regex-replace self::h s replacement 0))
  (pub defmethod split (self (s string)) Vector<string>
    "The pieces of `s` between the matches. Adjacent matches leave an empty
   piece between them, as `string`'s `split` does for adjacent separators."
    (let ((out (the Vector<string> (Vector::new))) (last 0))
      (doiter (m (iter (find-all self s)))
        (push out (substring s last (start m)))
        (setf last (end m)))
      (push out (substring s last (length s)))
      out)))
(impl print-object Regex
  (defmethod print-object (self (escape bool)) string
    (if escape (format false "#<regex ~s>" self::pattern) self::pattern))))


;; ---------------------------------------------------------------------------
;; Child processes (`typelisp-rt-posix`'s `process`): Rust's
;; `std::process::Command` and Go's `os/exec` in one shape. A program is run
;; directly, never through a shell, with its arguments as given.
;;
;; A child's piped standard streams are pipe ends in the same native table as
;; the sockets, read and written by the same loops (`tcp-read-char`,
;; `tcp-drain`), so waiting on one parks the task and every other task keeps
;; running. Waiting for the child to exit is `net-wait` on the child's own
;; handle: a thread of the runtime's wakes it when the child has exited.
;; Nothing here stops the thread.
;;
;; A pipe is closed by `close`, never by the collector, as a file is; closing
;; a child's stdin is how the child sees the end of its input. `wait` (and
;; `status`/`output`, which wait) is what lets the runtime let go of a child.

;; A failure of a `process-*` primitive other than starting one means the
;; program used a handle it should not have: a panic, as `unwrap-net` makes
;; of a socket's.
(module %internal (pub defun unwrap-message<T> ((r Result<T, string>)) T
  (match r
    ((Ok v) v)
    ((Err m) (panic m)))))

(module %internal (pub defun process-wait ((h i32)) int
  (loop
    (match (%internal::unwrap-message (%internal::process-wait-finish h))
      ((Some s) (return s))
      ((None) (%internal::net-wait h %internal::net-readable))))))

(module process
(pub defenum Stdio
  "How a child's standard input, output or error is connected: to this
   process's own, to a pipe this process reads or writes, or to nothing."
  (Inherit)
  (Piped)
  (Null))

(pub defenum ProcessError
  "Why a process could not be started: no such program, no permission, no
   such directory."
  (ProcessError string))
(impl Error ProcessError
  (defmethod message (self) string (match self ((ProcessError m) m))))
(impl print-object ProcessError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "processerror")))

(pub defstruct ExitStatus (raw int))
(impl ExitStatus
  (pub defmethod code (self) Option<int>
    "The exit code, or `None` when a signal ended the process."
    (if (>= self::raw 0) (Option::Some self::raw) (Option::None)))
  (pub defmethod signal (self) Option<int>
    "The number of the signal that ended the process, or `None` when it exited."
    (if (< self::raw 0) (Option::Some (- 0 self::raw)) (Option::None)))
  (pub defmethod success (self) bool
    "Whether the process exited with code 0."
    (= self::raw 0)))
(impl print-object ExitStatus
  (defmethod print-object (self (escape bool)) string
    (let ((text (if (>= self::raw 0) (format false "exit code ~a" self::raw) (format false "signal ~a" (- 0 self::raw)))))
      (if escape (format false "#<exit-status ~a>" text) text))))

(pub defstruct pipe-stream (h i32))
(pub defstruct pipe-byte-stream (h i32))
(impl print-object pipe-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "pipe-stream" self::h)))
(impl print-object pipe-byte-stream
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "pipe-byte-stream" self::h)))

(impl Stream pipe-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::tcp-close self::h)))
(impl InputStream pipe-stream
  (:type Item char)
  (defmethod read-item (self) Option<char> (std::%internal::tcp-read-char self::h))
  (defmethod listen (self) bool (std::%internal::unwrap-net (std::%internal::net-buffered-p self::h))))
(impl OutputStream pipe-stream
  (:type Item char)
  (defmethod write-item (self (c char)) ()
    (std::%internal::unwrap-net (std::%internal::net-push-string self::h (char->string c)))
    (std::%internal::tcp-drain self::h)))
(impl CharInput pipe-stream)
(impl PeekInput pipe-stream
  (defmethod unread-char (self (c char)) () (std::%internal::unwrap-io (std::%internal::stream-unread-char self::h c))))
(impl CharOutput pipe-stream
  (defmethod write-string (self (s string)) ()
    (std::%internal::unwrap-net (std::%internal::net-push-string self::h s))
    (std::%internal::tcp-drain self::h))
  (defmethod at-line-start (self) bool (std::%internal::unwrap-io (std::%internal::stream-at-line-start self::h)))
  (defmethod finish-output (self) () (std::%internal::tcp-drain self::h)))

(impl Stream pipe-byte-stream
  (defmethod open-stream-p (self) bool (std::%internal::stream-open-p self::h))
  (defmethod close (self) () (std::%internal::tcp-close self::h)))
(impl InputStream pipe-byte-stream
  (:type Item int)
  (defmethod read-item (self) Option<int> (std::%internal::tcp-read-byte self::h))
  (defmethod listen (self) bool (std::%internal::unwrap-net (std::%internal::net-buffered-p self::h))))
(impl OutputStream pipe-byte-stream
  (:type Item int)
  (defmethod write-item (self (b int)) ()
    (std::%internal::unwrap-net (std::%internal::net-push-byte self::h b))
    (std::%internal::tcp-drain self::h)))
(impl ByteInput pipe-byte-stream)
(impl ByteOutput pipe-byte-stream
  (defmethod finish-output (self) () (std::%internal::tcp-drain self::h)))

(pub defstruct Child (h i32) (in i32) (out i32) (err i32))
(impl Child
  (pub defmethod stdin (self) Option<pipe-stream>
    "The child's standard input, when it is piped. Closing it is how the
   child sees the end of its input."
    (if (< self::in 0) (Option::None) (Option::Some (make-instance 'pipe-stream :h self::in))))
  (pub defmethod stdout (self) Option<pipe-stream>
    "The child's standard output, when it is piped."
    (if (< self::out 0) (Option::None) (Option::Some (make-instance 'pipe-stream :h self::out))))
  (pub defmethod stderr (self) Option<pipe-stream>
    "The child's standard error, when it is piped."
    (if (< self::err 0) (Option::None) (Option::Some (make-instance 'pipe-stream :h self::err))))
  (pub defmethod stdin-bytes (self) Option<pipe-byte-stream>
    "`stdin`, as bytes: the same pipe."
    (if (< self::in 0) (Option::None) (Option::Some (make-instance 'pipe-byte-stream :h self::in))))
  (pub defmethod stdout-bytes (self) Option<pipe-byte-stream>
    "`stdout`, as bytes: the same pipe."
    (if (< self::out 0) (Option::None) (Option::Some (make-instance 'pipe-byte-stream :h self::out))))
  (pub defmethod stderr-bytes (self) Option<pipe-byte-stream>
    "`stderr`, as bytes: the same pipe."
    (if (< self::err 0) (Option::None) (Option::Some (make-instance 'pipe-byte-stream :h self::err))))
  (pub defmethod id (self) int
    "The child's process id."
    (std::%internal::unwrap-message (std::%internal::process-id self::h)))
  (pub defmethod wait (self) ExitStatus
    "Wait for the child to exit, parking this task, and answer how it ended.
   Asking again answers the same."
    (make-instance 'ExitStatus :raw (std::%internal::process-wait self::h)))
  (pub defmethod kill (self) ()
    "End the child (`SIGKILL`). A child that has already exited is left alone;
   `wait` still has to be asked for its status."
    (std::%internal::unwrap-message (std::%internal::process-kill self::h))))
(impl print-object Child
  (defmethod print-object (self (escape bool)) string (std::%internal::stream-print-object "child" self::h)))

(pub defstruct Command (program string) (argv Vector<string>) (vars Vector<string>) (dir Option<string>)
  (in-mode int) (out-mode int) (err-mode int))
(pub defstruct ProcessOutput
  "What `output` collected: how the child ended, and what it wrote."
  (pub status ExitStatus) (pub stdout string) (pub stderr string)))

(module %internal (pub defun stdio-code ((s std::process::Stdio)) int
  (match s ((Inherit) 0) ((Piped) 1) ((Null) 2))))

;; The mode a stream is started with: the one the `Command` was given, or
;; `default` when none was (`-1`).
(module %internal (pub defun stdio-or ((mode int) (default int)) int (if (< mode 0) default mode)))

;; Everything a pipe has to give, then the pipe closed: `output`'s reading of
;; each stream, the standard error on a task of its own.
(module %internal (pub defun read-to-close ((p std::process::pipe-stream)) string
  (let ((text (read-all p))) (close p) text)))
;; What `output` reads from a stream it was not given: nothing. A task so
;; the two branches that start one agree on its type.
(module %internal (pub defun read-to-close-none () string ""))

(module %internal (pub defun process-start ((cmd std::process::Command) (in int) (out int) (err int)) Result<std::process::Child, std::process::ProcessError>
  (let ((modes (the Vector<int> (Vector::new))))
    (push modes (%internal::stdio-or cmd::in-mode in))
    (push modes (%internal::stdio-or cmd::out-mode out))
    (push modes (%internal::stdio-or cmd::err-mode err))
    (match (%internal::process-spawn cmd::program cmd::argv cmd::vars cmd::dir modes)
      ((Ok hs) (Result::Ok (make-instance 'std::process::Child :h (as i32 (get hs 0)) :in (as i32 (get hs 1)) :out (as i32 (get hs 2)) :err (as i32 (get hs 3)))))
      ((Err m) (Result::Err (std::process::ProcessError::ProcessError m)))))))

(module process
(impl Command
  (pub defmethod new ((program string)) Command
    "A command that runs `program`: a path, or a name looked up in `PATH`.
   No arguments, the environment and the directory of this process, and its
   standard streams for `spawn` and `status`."
    (make-instance 'Command :program program :argv (the Vector<string> (Vector::new)) :vars (the Vector<string> (Vector::new))
                   :dir (the Option<string> (Option::None)) :in-mode -1 :out-mode -1 :err-mode -1))
  (pub defmethod arg (self (a string)) Command
    "Add one argument, as it is: no shell splits or expands it."
    (push self::argv a)
    self)
  (pub defmethod args (self (as Vector<string>)) Command
    "Add each of `as` as an argument."
    (doiter (a (iter as)) (push self::argv a))
    self)
  (pub defmethod env (self (name string) (value string)) Command
    "Set the environment variable `name` for the child, on top of this
   process's environment."
    (push self::vars name)
    (push self::vars value)
    self)
  (pub defmethod current-dir (self (dir string)) Command
    "Run the child in `dir`."
    (setf self::dir (Option::Some dir))
    self)
  (pub defmethod stdin (self (s Stdio)) Command
    "How the child's standard input is connected."
    (setf self::in-mode (std::%internal::stdio-code s))
    self)
  (pub defmethod stdout (self (s Stdio)) Command
    "How the child's standard output is connected."
    (setf self::out-mode (std::%internal::stdio-code s))
    self)
  (pub defmethod stderr (self (s Stdio)) Command
    "How the child's standard error is connected."
    (setf self::err-mode (std::%internal::stdio-code s))
    self)
  (pub defmethod spawn (self) Result<Child, ProcessError>
    "Start the child and answer it at once. Each standard stream not set
   otherwise is this process's own."
    (std::%internal::process-start self 0 0 0))
  (pub defmethod status (self) Result<ExitStatus, ProcessError>
    "Run the child to its end and answer how it ended. Each standard stream not
   set otherwise is this process's own."
    (match (std::%internal::process-start self 0 0 0)
      ((Ok c) (Result::Ok (wait c)))
      ((Err e) (Result::Err e))))
  (pub defmethod output (self) Result<ProcessOutput, ProcessError>
    "Run the child to its end and answer how it ended with everything it wrote
   to its standard output and error, as text. Its standard input is nothing
   unless set otherwise. Both outputs are read at once, so a child that
   fills one while this side reads the other does not stall."
    (match (std::%internal::process-start self 2 1 1)
      ((Err e) (Result::Err e))
      ((Ok c)
       (match (stdin c) ((Some i) (close i)) ((None) ()))
       (let ((err-text (match (stderr c)
                         ((Some e) (task (std::%internal::read-to-close e)))
                         ((None) (task (std::%internal::read-to-close-none))))))
         (let ((out-text (match (stdout c) ((Some o) (std::%internal::read-to-close o)) ((None) ""))))
           (let ((err-done (wait err-text)))
             (Result::Ok (make-instance 'ProcessOutput :status (wait c) :stdout out-text :stderr err-done)))))))))

(impl print-object Command
  (defmethod print-object (self (escape bool)) string (format false "#<command ~s>" self::program))))

;; ---------------------------------------------------------------------------
;; JSON (RFC 8259), written here rather than over a crate: it is text in and
;; text out, which the streams already read and write.
;;
;; A number without a fraction or an exponent is an `int`, as long as it is
;; (no rounding through a float); any other is an `f64`. An object keeps its
;; members in the order they were read, a key written twice included, so
;; writing it back gives them in the same order.
;;
;; Reading is one loop over a stack of the containers still open rather than
;; a recursive descent: nesting costs no stack, however deep, and the generic
;; reader needs no mutually recursive generic functions (which a
;; `defsignature` cannot declare).
(module json
(pub defenum Json
  "A JSON value. An object's members are in the order they were read."
  (Null) (Bool bool) (Int int) (Float f64) (Str string) (Array Vector<Json>) (Object Vector<#{string Json}>))
(pub defenum JsonError
  "Why a text is not JSON (with the line and column where it stops being
   it), or why a JSON value is not what a `from-json` asked for."
  (JsonError string))
(impl Error JsonError
  (defmethod message (self) string (match self ((JsonError m) m))))
(impl print-object JsonError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "jsonerror"))))

;; Where the next character is: the place a failure names.
(module %internal (pub defstruct JsonPos (line int) (col int)))
;; A container being read: its elements so far and, in an object, the key
;; the next value belongs to.
(module %internal (pub defstruct JsonFrame (object bool) (items Vector<std::json::Json>) (members Vector<#{string std::json::Json}>) (key string)))

(module %internal (pub defun json-fail<T> ((p JsonPos) (what string)) Result<T, std::json::JsonError>
  (Result::Err (std::json::JsonError::JsonError (format false "~a at line ~a, column ~a" what p::line p::col)))))

(module %internal (pub defun json-unexpected<T> ((p JsonPos) (c Option<char>) (wanted string)) Result<T, std::json::JsonError>
  (match c
    ((Some c) (%internal::json-fail p (format false "expected ~a but found `~a`" wanted c)))
    ((None) (%internal::json-fail p (format false "expected ~a but the input ended" wanted))))))

(module %internal (pub defun json-next<S> ((s S) (p JsonPos)) Option<char> (:where (PeekInput S))
  (let ((c (read-char s)))
    (match c
      ((Some #\newline) (setf p::line (+ p::line 1)) (setf p::col 1))
      ((Some _) (setf p::col (+ p::col 1)))
      ((None) ()))
    c)))

;; The next character after any whitespace, not read.
(module %internal (pub defun json-ws<S> ((s S) (p JsonPos)) Option<char> (:where (PeekInput S))
  (loop
    (match (peek-char s)
      ((Some c) (if (or (equal c #\space) (equal c #\tab) (equal c #\newline) (equal c #\return))
                    (%internal::json-next s p)
                    (return (Option::Some c))))
      ((None) (return (Option::None)))))))

(module %internal (pub defun json-hex4<S> ((s S) (p JsonPos)) Result<int, std::json::JsonError> (:where (PeekInput S))
  (let ((n 0) (i 0))
    (while (< i 4)
      (match (match (peek-char s) ((Some c) (std::char::digit-weight c 16)) ((None) (Option::None)))
        ((Some d) (%internal::json-next s p) (setf n (+ (* n 16) d)))
        ((None) (return-from json-hex4 (%internal::json-unexpected p (peek-char s) "a hexadecimal digit"))))
      (setf i (+ i 1)))
    (Result::Ok n))))

;; `\u` and its four digits (the `\` at `at`), and the low half after it
;; when it is the high half of a surrogate pair: one character.
(module %internal (pub defun json-unicode<S> ((s S) (p JsonPos) (at JsonPos)) Result<char, std::json::JsonError> (:where (PeekInput S))
  (match (%internal::json-hex4 s p)
    ((Err e) (Result::Err e))
    ((Ok hi)
     (cond
       ((and (>= hi #xD800) (< hi #xDC00))
        (if (and (equal (peek-char s) (Option::Some #\\)) (progn (%internal::json-next s p) (equal (%internal::json-next s p) (Option::Some #\u))))
            (match (%internal::json-hex4 s p)
              ((Err e) (Result::Err e))
              ((Ok lo)
               (if (and (>= lo #xDC00) (< lo #xE000))
                   (Result::Ok (int->char (+ #x10000 (* (- hi #xD800) #x400) (- lo #xDC00))))
                   (%internal::json-fail at "a high surrogate escape not followed by a low one"))))
            (%internal::json-fail at "a high surrogate escape not followed by a low one")))
       ((and (>= hi #xDC00) (< hi #xE000)) (%internal::json-fail at "a low surrogate escape with no high one before it"))
       (:else (Result::Ok (int->char hi))))))))

;; A string's characters, the opening quote already read.
(module %internal (pub defun json-string<S> ((s S) (p JsonPos)) Result<string, std::json::JsonError> (:where (PeekInput S))
  (let ((out (make-string-output-stream)))
    (loop
      (match (peek-char s)
        ((None) (return-from json-string (%internal::json-fail p "the input ended inside a string")))
        ((Some #\") (%internal::json-next s p) (return-from json-string (Result::Ok (get-output-stream-string out))))
        ((Some #\\)
         (let ((at (make-instance 'JsonPos :line p::line :col p::col)))
           (%internal::json-next s p)
           (match (peek-char s)
             ((Some #\") (%internal::json-next s p) (write-char out #\"))
             ((Some #\\) (%internal::json-next s p) (write-char out #\\))
             ((Some #\/) (%internal::json-next s p) (write-char out #\/))
             ((Some #\b) (%internal::json-next s p) (write-char out (int->char 8)))
             ((Some #\f) (%internal::json-next s p) (write-char out (int->char 12)))
             ((Some #\n) (%internal::json-next s p) (write-char out #\newline))
             ((Some #\r) (%internal::json-next s p) (write-char out #\return))
             ((Some #\t) (%internal::json-next s p) (write-char out #\tab))
             ((Some #\u)
              (%internal::json-next s p)
              (match (%internal::json-unicode s p at)
                ((Ok c) (write-char out c))
                ((Err e) (return-from json-string (Result::Err e)))))
             (_ (return-from json-string (%internal::json-unexpected p (peek-char s) "an escape character"))))))
        ((Some c)
         (if (< (char->int c) 32)
             (return-from json-string (%internal::json-fail p (format false "a control character (code ~a) inside a string" (char->int c))))
             (progn (%internal::json-next s p) (write-char out c)))))))))

;; The digits from here on, written to `out`; how many.
(module %internal (pub defun json-digits<S> ((s S) (p JsonPos) (out string-output-stream)) int (:where (PeekInput S))
  (let ((n 0))
    (loop
      (match (peek-char s)
        ((Some c) (if (digitp c) (progn (%internal::json-next s p) (write-char out c) (setf n (+ n 1))) (return n)))
        ((None) (return n)))))))

(module %internal (pub defun json-number<S> ((s S) (p JsonPos)) Result<std::json::Json, std::json::JsonError> (:where (PeekInput S))
  (let ((out (make-string-output-stream)) (float false))
    (when (equal (peek-char s) (Option::Some #\-)) (%internal::json-next s p) (write-char out #\-))
    (if (equal (peek-char s) (Option::Some #\0))
        (progn (%internal::json-next s p) (write-char out #\0))
        (let ((c (peek-char s)))
          (when (= (%internal::json-digits s p out) 0) (return-from json-number (%internal::json-unexpected p c "a digit")))))
    (when (equal (peek-char s) (Option::Some #\.))
      (%internal::json-next s p) (write-char out #\.) (setf float true)
      (let ((c (peek-char s)))
        (when (= (%internal::json-digits s p out) 0) (return-from json-number (%internal::json-unexpected p c "a digit")))))
    (when (or (equal (peek-char s) (Option::Some #\e)) (equal (peek-char s) (Option::Some #\E)))
      (%internal::json-next s p) (write-char out #\e) (setf float true)
      (match (peek-char s)
        ((Some #\+) (%internal::json-next s p) ())
        ((Some #\-) (%internal::json-next s p) (write-char out #\-))
        (_ ()))
      (let ((c (peek-char s)))
        (when (= (%internal::json-digits s p out) 0) (return-from json-number (%internal::json-unexpected p c "a digit")))))
    (let ((text (get-output-stream-string out)))
      (if float
          (match (std::num::parse-float text)
            ((Ok x) (Result::Ok (std::json::Json::Float x)))
            ((Err e) (%internal::json-fail p (message e))))
          (match (std::num::parse-int text)
            ((Ok n) (Result::Ok (std::json::Json::Int n)))
            ((Err e) (%internal::json-fail p (message e)))))))))

;; `true`, `false` or `null`: `word`, which is `v`.
(module %internal (pub defun json-word<S> ((s S) (p JsonPos) (word string) (v std::json::Json)) Result<std::json::Json, std::json::JsonError> (:where (PeekInput S))
  (let ((at (make-instance 'JsonPos :line p::line :col p::col)) (i 0))
    (while (< i (length word))
      (if (equal (peek-char s) (Option::Some (ref word i)))
          (%internal::json-next s p)
          (return-from json-word (%internal::json-fail at (format false "expected `~a`" word))))
      (setf i (+ i 1)))
    (Result::Ok v))))

;; A key and the colon after it, the opening quote already read.
(module %internal (pub defun json-key<S> ((s S) (p JsonPos)) Result<string, std::json::JsonError> (:where (PeekInput S))
  (match (%internal::json-string s p)
    ((Err e) (Result::Err e))
    ((Ok k)
     (let ((c (%internal::json-ws s p)))
       (if (equal c (Option::Some #\:))
           (progn (%internal::json-next s p) (Result::Ok k))
           (%internal::json-unexpected p c "`:`")))))))

;; A frame for a container just opened.
(module %internal (pub defun json-frame ((object bool) (key string)) JsonFrame
  (make-instance 'JsonFrame :object object :items (the Vector<std::json::Json> (Vector::new)) :members (the Vector<#{string std::json::Json}> (Vector::new)) :key key)))

;; One value, and nothing after it. Each turn of the outer loop reads a
;; value, or opens a container and pushes its frame; the inner one puts a
;; finished value into the container it is in, and a container that closes
;; with it is a finished value in turn.
(module %internal (pub defun json-read-at<S> ((s S) (p JsonPos)) Result<std::json::Json, std::json::JsonError> (:where (PeekInput S))
  (let ((stack (the Vector<JsonFrame> (Vector::new))))
    (loop
      (let ((done
              (let ((c (%internal::json-ws s p)))
                (match c
                  ((Some #\[)
                   (%internal::json-next s p)
                   (if (equal (%internal::json-ws s p) (Option::Some #\]))
                       (progn (%internal::json-next s p) (Option::Some (std::json::Json::Array (Vector::new))))
                       (progn (push stack (%internal::json-frame false "")) (Option::None))))
                  ((Some #\{)
                   (%internal::json-next s p)
                   (let ((c (%internal::json-ws s p)))
                     (match c
                       ((Some #\}) (%internal::json-next s p) (Option::Some (std::json::Json::Object (Vector::new))))
                       ((Some #\")
                        (%internal::json-next s p)
                        (match (%internal::json-key s p)
                          ((Err e) (return-from json-read-at (Result::Err e)))
                          ((Ok k) (push stack (%internal::json-frame true k)) (Option::None))))
                       (_ (return-from json-read-at (%internal::json-unexpected p c "a string key or `}`"))))))
                  ((Some #\")
                   (%internal::json-next s p)
                   (match (%internal::json-string s p)
                     ((Ok t) (Option::Some (std::json::Json::Str t)))
                     ((Err e) (return-from json-read-at (Result::Err e)))))
                  ((Some #\t)
                   (match (%internal::json-word s p "true" (std::json::Json::Bool true))
                     ((Ok v) (Option::Some v))
                     ((Err e) (return-from json-read-at (Result::Err e)))))
                  ((Some #\f)
                   (match (%internal::json-word s p "false" (std::json::Json::Bool false))
                     ((Ok v) (Option::Some v))
                     ((Err e) (return-from json-read-at (Result::Err e)))))
                  ((Some #\n)
                   (match (%internal::json-word s p "null" (std::json::Json::Null))
                     ((Ok v) (Option::Some v))
                     ((Err e) (return-from json-read-at (Result::Err e)))))
                  ((Some x)
                   (if (or (digitp x) (equal x #\-))
                       (match (%internal::json-number s p)
                         ((Ok v) (Option::Some v))
                         ((Err e) (return-from json-read-at (Result::Err e))))
                       (return-from json-read-at (%internal::json-unexpected p c "a value"))))
                  ((None) (return-from json-read-at (%internal::json-unexpected p c "a value"))))))
            (more true))
        (while more
          (match done
            ((None) (setf more false) ())
            ((Some x)
             (when (= (len stack) 0) (return-from json-read-at (Result::Ok x)))
             (let ((top (get stack (- (len stack) 1))))
               (if top::object (push top::members (tuple top::key x)) (push top::items x))
               (let ((c (%internal::json-ws s p)))
                 (cond
                   ((equal c (Option::Some #\,))
                    (%internal::json-next s p)
                    (when top::object
                      (let ((c (%internal::json-ws s p)))
                        (unless (equal c (Option::Some #\")) (return-from json-read-at (%internal::json-unexpected p c "a string key")))
                        (%internal::json-next s p)
                        (match (%internal::json-key s p)
                          ((Ok k) (setf top::key k) ())
                          ((Err e) (return-from json-read-at (Result::Err e))))))
                    (setf done (Option::None))
                    ())
                   ((and top::object (equal c (Option::Some #\})))
                    (%internal::json-next s p)
                    (pop stack)
                    (setf done (Option::Some (std::json::Json::Object top::members)))
                    ())
                   ((and (not top::object) (equal c (Option::Some #\])))
                    (%internal::json-next s p)
                    (pop stack)
                    (setf done (Option::Some (std::json::Json::Array top::items)))
                    ())
                   (:else (return-from json-read-at (%internal::json-unexpected p c (if top::object "`,` or `}`" "`,` or `]`")))))))))))))))

(module %internal (pub defun json-start () JsonPos (make-instance 'JsonPos :line 1 :col 1)))

(module %internal (pub defun json-write-string ((out string-output-stream) (text string)) ()
  (write-char out #\")
  (let ((in (make-string-input-stream text)))
    (loop
      (match (read-char in)
        ((None) (return))
        ((Some #\") (write-string out "\\\""))
        ((Some #\\) (write-string out "\\\\"))
        ((Some #\newline) (write-string out "\\n"))
        ((Some #\return) (write-string out "\\r"))
        ((Some #\tab) (write-string out "\\t"))
        ((Some c)
         (let ((n (char->int c)))
           (cond
             ((= n 8) (write-string out "\\b"))
             ((= n 12) (write-string out "\\f"))
             ((< n 32) (write-string out (format false "\\u~4,'0x" n)))
             (:else (write-char out c)))))))
    (close in))
  (write-char out #\")))

;; A line break and the indentation of `level`, when the text is laid out.
(module %internal (pub defun json-break ((out string-output-stream) (pretty bool) (level int)) ()
  (when pretty
    (write-char out #\newline)
    (write-string out (string::filled (* 2 level) #\space)))))

(module %internal (pub defun json-emit ((out string-output-stream) (j std::json::Json) (pretty bool) (level int)) ()
  (match j
    ((Null) (write-string out "null"))
    ((Bool b) (write-string out (if b "true" "false")))
    ((Int n) (write-string out (to-string n)))
    ;; Infinity minus itself is NaN, as NaN minus anything is.
    ((Float x)
     (if (= (- x x) 0.0)
         (write-string out (to-string x))
         (panic (format false "JSON has no number ~a" x))))
    ((Str text) (%internal::json-write-string out text))
    ((Array xs)
     (if (= (len xs) 0)
         (write-string out "[]")
         (let ((first true))
           (write-char out #\[)
           (doiter (x (iter xs))
             (unless first (write-char out #\,))
             (setf first false)
             (%internal::json-break out pretty (+ level 1))
             (json-emit out x pretty (+ level 1)))
           (%internal::json-break out pretty level)
           (write-char out #\]))))
    ((Object ms)
     (if (= (len ms) 0)
         (write-string out "{}")
         (let ((first true))
           (write-char out #\{)
           (doiter (m (iter ms))
             (unless first (write-char out #\,))
             (setf first false)
             (%internal::json-break out pretty (+ level 1))
             (%internal::json-write-string out m::0)
             (write-char out #\:)
             (when pretty (write-char out #\space))
             (json-emit out m::1 pretty (+ level 1)))
           (%internal::json-break out pretty level)
           (write-char out #\})))))))

(module %internal (pub defun json-text ((j std::json::Json) (pretty bool)) string
  (let ((out (make-string-output-stream)))
    (%internal::json-emit out j pretty 0)
    (get-output-stream-string out))))

;; What kind of value `j` is, for a `from-json` that wanted another.
(module %internal (pub defun json-kind ((j std::json::Json)) string
  (match j
    ((Null) "null")
    ((Bool _) "a boolean")
    ((Int _) "an integer")
    ((Float _) "a number with a fraction or an exponent")
    ((Str _) "a string")
    ((Array _) "an array")
    ((Object _) "an object"))))

(module %internal (pub defun json-mismatch<T> ((wanted string) (j std::json::Json)) Result<T, std::json::JsonError>
  (Result::Err (std::json::JsonError::JsonError (format false "expected ~a, found ~a" wanted (%internal::json-kind j))))))

;; The error `e` of the element `at` (`[3]`, `.name`), named where it is.
(module %internal (pub defun json-inside<T> ((at string) (e std::json::JsonError)) Result<T, std::json::JsonError>
  (Result::Err (std::json::JsonError::JsonError (format false "~a: ~a" at (message e))))))

(module json
(pub deftrait ToJson ()
  "A type whose values can be written as JSON."
  (defmethod to-json (self) Json))
(pub deftrait FromJson ()
  "A type whose values can be read from JSON: `(T::from-json j)`."
  (defmethod from-json ((j Json)) Result<Self, JsonError>))

(pub defun read-json<S> ((s S)) Result<Json, JsonError> (:where (PeekInput S))
  "Read one JSON value from `s`, leaving what follows it unread: whitespace
   after it, and the character that ended a number at the top."
  (std::%internal::json-read-at s (std::%internal::json-start)))

(impl Json
  (pub defmethod parse ((text string)) Result<Json, JsonError>
    "Read `text`, which is one JSON value with only whitespace around it."
    (let ((s (make-string-input-stream text)) (p (std::%internal::json-start)))
      (let ((r (match (std::%internal::json-read-at s p)
                 ((Err e) (Result::Err e))
                 ((Ok v)
                  (match (std::%internal::json-ws s p)
                    ((None) (Result::Ok v))
                    ((Some c) (std::%internal::json-fail p (format false "unexpected `~a` after the value" c))))))))
        (close s)
        r)))
  (pub defmethod to-string (self) string
    "The JSON text of the value, with no whitespace. Panics on a `Float`
   that is NaN or an infinity, which JSON has no number for."
    (std::%internal::json-text self false))
  (pub defmethod to-string-pretty (self) string
    "`to-string`, laid out: each element of an array or an object on a line
   of its own, indented by two spaces for each level."
    (std::%internal::json-text self true))
  (pub defmethod get (self (key string)) Option<Json>
    "The value of the member `key` of an object (the first, when the key is
   written twice). `None` for a key the object does not have, and for a
   value that is no object."
    (match self
      ((Object ms)
       (doiter (m (iter ms)) (when (equal m::0 key) (return-from get (Option::Some m::1))))
       (Option::None))
      (_ (Option::None))))
  (pub defmethod at (self (i int)) Option<Json>
    "The element `i` of an array. `None` for an index out of its range, and
   for a value that is no array."
    (match self
      ((Array xs) (if (and (>= i 0) (< i (len xs))) (Option::Some (get xs i)) (Option::None)))
      (_ (Option::None))))
  (pub defmethod is-null (self) bool
    "Whether the value is `null`."
    (match self ((Null) true) (_ false)))
  (pub defmethod as-bool (self) Option<bool>
    "The value of a `Bool`."
    (match self ((Bool b) (Option::Some b)) (_ (Option::None))))
  (pub defmethod as-int (self) Option<int>
    "The value of an `Int`."
    (match self ((Int n) (Option::Some n)) (_ (Option::None))))
  (pub defmethod as-f64 (self) Option<f64>
    "The value of a `Float`, or of an `Int` as an `f64`."
    (match self ((Float x) (Option::Some x)) ((Int n) (Option::Some (int->float n))) (_ (Option::None))))
  (pub defmethod as-str (self) Option<string>
    "The value of a `Str`."
    (match self ((Str t) (Option::Some t)) (_ (Option::None))))
  (pub defmethod as-array (self) Option<Vector<Json>>
    "The elements of an `Array`."
    (match self ((Array xs) (Option::Some xs)) (_ (Option::None))))
  (pub defmethod as-object (self) Option<Vector<#{string Json}>>
    "The members of an `Object`, in order."
    (match self ((Object ms) (Option::Some ms)) (_ (Option::None))))
  (pub defmethod field<T> (self (key string)) Result<T, JsonError> (:where (FromJson T))
    "The member `key` of an object, read as a `T`: a `from-json` of a record
   is written with it. A missing member is what `T` makes of `null` (an
   `Option` makes `None` of it), and an error if `T` makes nothing of it."
    (match self
      ((Object _)
       (match (get self key)
         ((Some v)
          (match (T::from-json v)
            ((Ok x) (Result::Ok x))
            ((Err e) (std::%internal::json-inside (format false "~s" key) e))))
         ((None)
          (match (T::from-json (Json::Null))
            ((Ok x) (Result::Ok x))
            ((Err _) (Result::Err (JsonError::JsonError (format false "missing member ~s" key))))))))
      (_ (std::%internal::json-mismatch "an object" self)))))
(impl print-object Json
  (defmethod print-object (self (escape bool)) string (std::%internal::json-text self false)))

(impl ToJson Json (defmethod to-json (self) Json self))
(impl ToJson bool (defmethod to-json (self) Json (Json::Bool self)))
(impl ToJson int (defmethod to-json (self) Json (Json::Int self)))
(impl ToJson f64 (defmethod to-json (self) Json (Json::Float self)))
(impl ToJson string (defmethod to-json (self) Json (Json::Str self)))
(impl<T> ToJson Vector<T> (:where (ToJson T))
  (defmethod to-json (self) Json
    (let ((out (the Vector<Json> (Vector::new))))
      (doiter (x (iter self)) (push out (to-json x)))
      (Json::Array out))))
(impl<T> ToJson Option<T> (:where (ToJson T))
  (defmethod to-json (self) Json
    (match self ((Some x) (to-json x)) ((None) (Json::Null)))))

(impl FromJson Json (defmethod from-json ((j Json)) Result<Json, JsonError> (Result::Ok j)))
(impl FromJson bool
  (defmethod from-json ((j Json)) Result<bool, JsonError>
    (match j ((Bool b) (Result::Ok b)) (_ (std::%internal::json-mismatch "a boolean" j)))))
(impl FromJson int
  (defmethod from-json ((j Json)) Result<int, JsonError>
    (match j ((Int n) (Result::Ok n)) (_ (std::%internal::json-mismatch "an integer" j)))))
(impl FromJson f64
  (defmethod from-json ((j Json)) Result<f64, JsonError>
    (match j
      ((Float x) (Result::Ok x))
      ((Int n) (Result::Ok (int->float n)))
      (_ (std::%internal::json-mismatch "a number" j)))))
(impl FromJson string
  (defmethod from-json ((j Json)) Result<string, JsonError>
    (match j ((Str t) (Result::Ok t)) (_ (std::%internal::json-mismatch "a string" j)))))
(impl<T> FromJson Vector<T> (:where (FromJson T))
  (defmethod from-json ((j Json)) Result<Vector<T>, JsonError>
    (match j
      ((Array xs)
       (let ((out (the Vector<T> (Vector::new))) (i 0))
         (doiter (x (iter xs))
           (match (T::from-json x)
             ((Ok v) (push out v))
             ((Err e) (return-from from-json (std::%internal::json-inside (format false "[~a]" i) e))))
           (setf i (+ i 1)))
         (Result::Ok out)))
      (_ (std::%internal::json-mismatch "an array" j)))))
(impl<T> FromJson Option<T> (:where (FromJson T))
  (defmethod from-json ((j Json)) Result<Option<T>, JsonError>
    (match j
      ((Null) (Result::Ok (Option::None)))
      (_ (match (T::from-json j)
           ((Ok v) (Result::Ok (Option::Some v)))
           ((Err e) (Result::Err e))))))))


;; ---------------------------------------------------------------------------
;; Base64 (RFC 4648): bytes -- a `Vector<int>` of 0..255, the shape
;; `string->utf8` gives -- to text and back. The standard alphabet ends in
;; `+` and `/`, the URL-safe one in `-` and `_`; padding with `=` is on unless
;; turned off. Decoding is strict: a character outside the alphabet, padding
;; in the wrong amount or place, and a last digit whose unused bits are not
;; zero are all errors, so one byte string has one text.

(module encoding
(pub defenum Base64Error
  "Why a text is not Base64."
  (Base64Error string))
(impl Error Base64Error
  (defmethod message (self) string (match self ((Base64Error m) m))))
(impl print-object Base64Error
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "base64error"))))

(module %internal (pub defun base64-digit ((n int) (url bool)) char
  (cond
    ((< n 26) (int->char (+ 65 n)))
    ((< n 52) (int->char (+ 71 n)))
    ((< n 62) (int->char (- n 4)))
    ((= n 62) (if url #\- #\+))
    (:else (if url #\_ #\/)))))

(module %internal (pub defun base64-value ((c char) (url bool)) Option<int>
  (let ((n (char->int c)))
    (cond
      ((and (>= n 65) (<= n 90)) (Option::Some (- n 65)))
      ((and (>= n 97) (<= n 122)) (Option::Some (- n 71)))
      ((and (>= n 48) (<= n 57)) (Option::Some (+ n 4)))
      ((= n (if url 45 43)) (Option::Some 62))
      ((= n (if url 95 47)) (Option::Some 63))
      (:else (Option::None))))))

(module %internal (pub defun base64-fail<T> ((what string)) Result<T, std::encoding::Base64Error>
  (Result::Err (std::encoding::Base64Error::Base64Error what))))

(module encoding
(pub defun base64-encode ((bytes Vector<int>) &key (url bool false) (pad bool true)) string
  "`bytes` as Base64 text. `:url true` uses the URL-safe alphabet (`-` and
   `_` for `+` and `/`); `:pad false` leaves out the `=` that make the length
   a multiple of 4. An element outside 0..255 panics."
  (doiter (b (iter bytes))
    (when (or (< b 0) (> b 255)) (panic (format false "base64-encode: ~a is not a byte (0 to 255)" b))))
  (let ((out (make-string-output-stream)) (n (len bytes)) (i 0))
    (while (< i n)
      (let ((k (if (< (- n i) 3) (- n i) 3)))
        (let ((w (+ (* (get bytes i) 65536)
                    (if (>= k 2) (* (get bytes (+ i 1)) 256) 0)
                    (if (>= k 3) (get bytes (+ i 2)) 0))))
          (write-char out (std::%internal::base64-digit (truncate w 262144) url))
          (write-char out (std::%internal::base64-digit (mod (truncate w 4096) 64) url))
          (if (>= k 2) (write-char out (std::%internal::base64-digit (mod (truncate w 64) 64) url)) (when pad (write-char out #\=)))
          (if (>= k 3) (write-char out (std::%internal::base64-digit (mod w 64) url)) (when pad (write-char out #\=)))))
      (setf i (+ i 3)))
    (get-output-stream-string out)))

(pub defun base64-decode ((text string) &key (url bool false) (pad bool true)) Result<Vector<int>, Base64Error>
  "The bytes the Base64 `text` stands for. `:url` and `:pad` say which form
   is expected, as for `base64-encode`; the other form is an error, and so
   is whitespace."
  (let ((vals (the Vector<int> (Vector::new))) (in (make-string-input-stream text)) (col 0) (pads 0))
    (loop
      (setf col (+ col 1))
      (match (read-char in)
        ((None) (return))
        ((Some #\=) (setf pads (+ pads 1)) ())
        ((Some c)
         (when (> pads 0)
           (close in)
           (return-from base64-decode (std::%internal::base64-fail (format false "`~a` after the padding at column ~a" c col))))
         (match (std::%internal::base64-value c url)
           ((Some v) (push vals v))
           ((None)
            (close in)
            (return-from base64-decode (std::%internal::base64-fail (format false "`~a` is not a Base64 digit at column ~a" c col))))))))
    (close in)
    (let ((n (len vals)))
      (let ((tail (mod n 4)))
        (when (= tail 1) (return-from base64-decode (std::%internal::base64-fail "the text ends one digit into a group of four, which no byte string gives")))
        (if pad
            (let ((wanted (if (= tail 0) 0 (- 4 tail))))
              (unless (= pads wanted)
                (return-from base64-decode (std::%internal::base64-fail (format false "expected ~a `=` at the end, found ~a" wanted pads)))))
            (when (> pads 0) (return-from base64-decode (std::%internal::base64-fail "padding, which `:pad false` does not take"))))
        (let ((out (the Vector<int> (Vector::new))) (i 0))
          (while (< i n)
            (let ((k (if (< (- n i) 4) (- n i) 4)))
              (let ((w (+ (* (get vals i) 262144) (* (get vals (+ i 1)) 4096)
                          (if (>= k 3) (* (get vals (+ i 2)) 64) 0)
                          (if (>= k 4) (get vals (+ i 3)) 0))))
                (push out (truncate w 65536))
                (if (>= k 3)
                    (push out (mod (truncate w 256) 256))
                    (unless (= (mod w 65536) 0) (return-from base64-decode (std::%internal::base64-fail "the last digit has bits no byte uses"))))
                (if (>= k 4)
                    (push out (mod w 256))
                    (when (and (= k 3) (/= (mod w 256) 0)) (return-from base64-decode (std::%internal::base64-fail "the last digit has bits no byte uses"))))))
            (setf i (+ i 4)))
          (Result::Ok out)))))))


;; ---------------------------------------------------------------------------
;; Digests: SHA-256 (FIPS 180-4), SHA-1 and MD5 (RFC 1321), over bytes as
;; `Vector<int>`. Written over `u32`, whose arithmetic wraps at 32 bits (as
;; these algorithms need) and whose right shift is logical.

(module %internal (pub defun hash-pad ((bytes Vector<int>) (big-endian bool) (who string)) Vector<int>
  (let ((m (the Vector<int> (Vector::new))) (bits (* 8 (len bytes))))
    (doiter (b (iter bytes))
      (when (or (< b 0) (> b 255)) (panic (format false "~a: ~a is not a byte (0 to 255)" who b)))
      (push m b))
    (push m 128)
    (while (/= (mod (len m) 64) 56) (push m 0))
    (dotimes (i 8) (push m (mod (ash bits (* -8 (if big-endian (- 7 i) i))) 256)))
    m)))

(module %internal (pub defun hash-word-be ((m Vector<int>) (at int)) u32
  (logior (ash (as u32 (get m at)) 24) (ash (as u32 (get m (+ at 1))) 16) (ash (as u32 (get m (+ at 2))) 8) (as u32 (get m (+ at 3))))))

(module %internal (pub defun hash-word-le ((m Vector<int>) (at int)) u32
  (logior (ash (as u32 (get m (+ at 3))) 24) (ash (as u32 (get m (+ at 2))) 16) (ash (as u32 (get m (+ at 1))) 8) (as u32 (get m at)))))

(module %internal (pub defun u32-rotl ((x u32) (n int)) u32 (logior (ash x n) (ash x (- n 32)))))

(module %internal (pub defun u32-rotr ((x u32) (n int)) u32 (logior (ash x (- n)) (ash x (- 32 n)))))

(module %internal (pub defun hash-words-out ((ws Vector<u32>) (big-endian bool)) Vector<int>
  (let ((out (the Vector<int> (Vector::new))))
    (doiter (w (iter ws))
      (dotimes (i 4)
        (push out (as int (logand (ash w (* -8 (if big-endian (- 3 i) i))) (as u32 255))))))
    out)))

(module %internal (pub defun hash-u32s ((xs Vector<int>)) Vector<u32>
  (let ((out (the Vector<u32> (Vector::new)))) (doiter (x (iter xs)) (push out (as u32 x))) out)))

(module %internal (pub defun sha256-table () Vector<int>
  #(#x428a2f98 #x71374491 #xb5c0fbcf #xe9b5dba5 #x3956c25b #x59f111f1 #x923f82a4 #xab1c5ed5
    #xd807aa98 #x12835b01 #x243185be #x550c7dc3 #x72be5d74 #x80deb1fe #x9bdc06a7 #xc19bf174
    #xe49b69c1 #xefbe4786 #x0fc19dc6 #x240ca1cc #x2de92c6f #x4a7484aa #x5cb0a9dc #x76f988da
    #x983e5152 #xa831c66d #xb00327c8 #xbf597fc7 #xc6e00bf3 #xd5a79147 #x06ca6351 #x14292967
    #x27b70a85 #x2e1b2138 #x4d2c6dfc #x53380d13 #x650a7354 #x766a0abb #x81c2c92e #x92722c85
    #xa2bfe8a1 #xa81a664b #xc24b8b70 #xc76c51a3 #xd192e819 #xd6990624 #xf40e3585 #x106aa070
    #x19a4c116 #x1e376c08 #x2748774c #x34b0bcb5 #x391c0cb3 #x4ed8aa4a #x5b9cca4f #x682e6ff3
    #x748f82ee #x78a5636f #x84c87814 #x8cc70208 #x90befffa #xa4506ceb #xbef9a3f7 #xc67178f2)))

(module hash
(pub defun sha256 ((bytes Vector<int>)) Vector<int>
  "The SHA-256 digest of `bytes`: 32 bytes."
  (let ((m (std::%internal::hash-pad bytes true "sha256")) (k (std::%internal::hash-u32s (std::%internal::sha256-table)))
        (h (std::%internal::hash-u32s #(#x6a09e667 #xbb67ae85 #x3c6ef372 #xa54ff53a #x510e527f #x9b05688c #x1f83d9ab #x5be0cd19)))
        (w (Vector::filled 64 (as u32 0))) (off 0))
    (while (< off (len m))
      (dotimes (t 16) (set w t (std::%internal::hash-word-be m (+ off (* 4 t)))))
      (let ((t 16))
        (while (< t 64)
          (let ((x (get w (- t 15))) (y (get w (- t 2))))
            (set w t (+ (logxor (std::%internal::u32-rotr y 17) (std::%internal::u32-rotr y 19) (ash y -10)) (get w (- t 7))
                        (logxor (std::%internal::u32-rotr x 7) (std::%internal::u32-rotr x 18) (ash x -3)) (get w (- t 16)))))
          (setf t (+ t 1))))
      (let ((a (get h 0)) (b (get h 1)) (c (get h 2)) (d (get h 3)) (e (get h 4)) (f (get h 5)) (g (get h 6)) (hh (get h 7)))
        (dotimes (t 64)
          (let ((t1 (+ hh (logxor (std::%internal::u32-rotr e 6) (std::%internal::u32-rotr e 11) (std::%internal::u32-rotr e 25)) (logxor (logand e f) (logand (lognot e) g)) (get k t) (get w t)))
                (t2 (+ (logxor (std::%internal::u32-rotr a 2) (std::%internal::u32-rotr a 13) (std::%internal::u32-rotr a 22)) (logxor (logand a b) (logand a c) (logand b c)))))
            (setf hh g) (setf g f) (setf f e) (setf e (+ d t1)) (setf d c) (setf c b) (setf b a) (setf a (+ t1 t2))))
        (set h 0 (+ (get h 0) a)) (set h 1 (+ (get h 1) b)) (set h 2 (+ (get h 2) c)) (set h 3 (+ (get h 3) d))
        (set h 4 (+ (get h 4) e)) (set h 5 (+ (get h 5) f)) (set h 6 (+ (get h 6) g)) (set h 7 (+ (get h 7) hh)))
      (setf off (+ off 64)))
    (std::%internal::hash-words-out h true))))

(module hash
(pub defun sha1 ((bytes Vector<int>)) Vector<int>
  "The SHA-1 digest of `bytes`: 20 bytes. SHA-1 is broken for collisions; use it
   only where an existing format asks for it (Git, older protocols)."
  (let ((m (std::%internal::hash-pad bytes true "sha1"))
        (h (std::%internal::hash-u32s #(#x67452301 #xEFCDAB89 #x98BADCFE #x10325476 #xC3D2E1F0)))
        (w (Vector::filled 80 (as u32 0))) (off 0))
    (while (< off (len m))
      (dotimes (t 16) (set w t (std::%internal::hash-word-be m (+ off (* 4 t)))))
      (let ((t 16))
        (while (< t 80)
          (set w t (std::%internal::u32-rotl (logxor (get w (- t 3)) (get w (- t 8)) (get w (- t 14)) (get w (- t 16))) 1))
          (setf t (+ t 1))))
      (let ((a (get h 0)) (b (get h 1)) (c (get h 2)) (d (get h 3)) (e (get h 4)))
        (dotimes (t 80)
          (let ((f (cond ((< t 20) (logior (logand b c) (logand (lognot b) d)))
                         ((< t 40) (logxor b c d))
                         ((< t 60) (logior (logand b c) (logand b d) (logand c d)))
                         (:else (logxor b c d))))
                (k (as u32 (cond ((< t 20) #x5A827999) ((< t 40) #x6ED9EBA1) ((< t 60) #x8F1BBCDC) (:else #xCA62C1D6)))))
            (let ((tmp (+ (std::%internal::u32-rotl a 5) f e k (get w t))))
              (setf e d) (setf d c) (setf c (std::%internal::u32-rotl b 30)) (setf b a) (setf a tmp))))
        (set h 0 (+ (get h 0) a)) (set h 1 (+ (get h 1) b)) (set h 2 (+ (get h 2) c)) (set h 3 (+ (get h 3) d)) (set h 4 (+ (get h 4) e)))
      (setf off (+ off 64)))
    (std::%internal::hash-words-out h true))))

(module %internal (pub defun md5-table () Vector<int>
  #(#xd76aa478 #xe8c7b756 #x242070db #xc1bdceee #xf57c0faf #x4787c62a #xa8304613 #xfd469501
    #x698098d8 #x8b44f7af #xffff5bb1 #x895cd7be #x6b901122 #xfd987193 #xa679438e #x49b40821
    #xf61e2562 #xc040b340 #x265e5a51 #xe9b6c7aa #xd62f105d #x02441453 #xd8a1e681 #xe7d3fbc8
    #x21e1cde6 #xc33707d6 #xf4d50d87 #x455a14ed #xa9e3e905 #xfcefa3f8 #x676f02d9 #x8d2a4c8a
    #xfffa3942 #x8771f681 #x6d9d6122 #xfde5380c #xa4beea44 #x4bdecfa9 #xf6bb4b60 #xbebfbc70
    #x289b7ec6 #xeaa127fa #xd4ef3085 #x04881d05 #xd9d4d039 #xe6db99e5 #x1fa27cf8 #xc4ac5665
    #xf4292244 #x432aff97 #xab9423a7 #xfc93a039 #x655b59c3 #x8f0ccc92 #xffeff47d #x85845dd1
    #x6fa87e4f #xfe2ce6e0 #xa3014314 #x4e0811a1 #xf7537e82 #xbd3af235 #x2ad7d2bb #xeb86d391)))

(module %internal (pub defun md5-shifts () Vector<int>
  #(7 12 17 22 7 12 17 22 7 12 17 22 7 12 17 22 5 9 14 20 5 9 14 20 5 9 14 20 5 9 14 20
    4 11 16 23 4 11 16 23 4 11 16 23 4 11 16 23 6 10 15 21 6 10 15 21 6 10 15 21 6 10 15 21)))

(module hash
(pub defun md5 ((bytes Vector<int>)) Vector<int>
  "The MD5 digest of `bytes`: 16 bytes. MD5 is broken for collisions; use it
   only where an existing format asks for it."
  (let ((m (std::%internal::hash-pad bytes false "md5")) (k (std::%internal::hash-u32s (std::%internal::md5-table))) (s (std::%internal::md5-shifts))
        (h (std::%internal::hash-u32s #(#x67452301 #xefcdab89 #x98badcfe #x10325476)))
        (x (Vector::filled 16 (as u32 0))) (off 0))
    (while (< off (len m))
      (dotimes (t 16) (set x t (std::%internal::hash-word-le m (+ off (* 4 t)))))
      (let ((a (get h 0)) (b (get h 1)) (c (get h 2)) (d (get h 3)))
        (dotimes (i 64)
          (let ((f (cond ((< i 16) (logior (logand b c) (logand (lognot b) d)))
                         ((< i 32) (logior (logand d b) (logand (lognot d) c)))
                         ((< i 48) (logxor b c d))
                         (:else (logxor c (logior b (lognot d))))))
                (g (cond ((< i 16) i) ((< i 32) (mod (+ (* 5 i) 1) 16)) ((< i 48) (mod (+ (* 3 i) 5) 16)) (:else (mod (* 7 i) 16)))))
            (let ((tmp d))
              (setf d c) (setf c b)
              (setf b (+ b (std::%internal::u32-rotl (+ a f (get k i) (get x g)) (get s i))))
              (setf a tmp))))
        (set h 0 (+ (get h 0) a)) (set h 1 (+ (get h 1) b)) (set h 2 (+ (get h 2) c)) (set h 3 (+ (get h 3) d)))
      (setf off (+ off 64)))
    (std::%internal::hash-words-out h false))))

(module encoding
(pub defun hex-encode ((bytes Vector<int>)) string
  "`bytes` as lowercase hexadecimal, two digits a byte (`#(1 171)` is
   `\"01ab\"`). An element outside 0..255 panics."
  (let ((out (make-string-output-stream)))
    (doiter (b (iter bytes))
      (when (or (< b 0) (> b 255)) (panic (format false "hex-encode: ~a is not a byte (0 to 255)" b)))
      (write-string out (format false "~(~2,'0x~)" b)))
    (get-output-stream-string out))))

;; ---------------------------------------------------------------------------
;; HTTP/1.1 (RFC 9110, 9112) over the sockets: a client that follows
;; redirects and reads both sized and chunked bodies, and a server that runs
;; a handler in a task per connection. One exchange per connection: each side
;; sends `Connection: close`, so there is no keep-alive to manage.
;;
;; Everything is read and written through the byte view of the socket. A
;; body is bytes, which is what `Content-Length` counts; a header line is
;; read as Latin-1, one character a byte, which is what HTTP's grammar allows
;; and leaves no line that cannot be read.

(module http
(pub defenum HttpError
  "Why an exchange failed: the connection, or a message that is not HTTP."
  (HttpError string))
(impl Error HttpError
  (defmethod message (self) string (match self ((HttpError m) m))))
(impl print-object HttpError
  (defmethod print-object (self (escape bool)) string (std::%internal::error-print-object self escape "httperror")))
(pub defstruct Request
  "A request: its method, its target (the path and query), its headers in
   the order they were written, and its body."
  (pub method string) (pub target string) (pub headers Vector<#{string string}>) (pub body Vector<int>))
(pub defstruct Response
  "A response: its status, its reason phrase, its headers in the order they
   were written, and its body."
  (pub status int) (pub reason string) (pub headers Vector<#{string string}>) (pub body Vector<int>)))

(module %internal (pub defstruct HttpUrl (tls bool) (host string) (port int) (target string)))

(module %internal (pub defun http-fail<T> ((what string)) Result<T, std::http::HttpError>
  (Result::Err (std::http::HttpError::HttpError what))))

;; The value of the header `name` (names are case-insensitive): the first.
(module %internal (pub defun http-header ((headers Vector<#{string string}>) (name string)) Option<string>
  (doiter (h (iter headers)) (when (equalp h::0 name) (return-from http-header (Option::Some h::1))))
  (Option::None)))

;; A message being read: the connection; when reading it must be done by, in
;; seconds on `get-internal-real-time`'s clock; how many more bytes its start
;; line and headers may take, and how many its body may (chunk-size lines
;; and trailers included); and the status a server answers with if the read
;; fails -- 400, or the one for the limit that stopped it. `None` is no
;; limit. A server reads with all three, so a client can neither hold a
;; connection by sending slowly nor fill the memory by sending without end;
;; a client reads what the server it chose sends, with none.
(module %internal (pub defstruct HttpIn
  (b socket-byte-stream) (deadline Option<f64>) (head-left Option<int>) (body-left Option<int>) (refusal int)))

(module %internal (pub defun http-now () f64
  (std::time::internal-time-seconds (std::time::get-internal-real-time))))

(module %internal (pub defun http-in ((b socket-byte-stream) (timeout Option<f64>) (max-head Option<int>) (max-body Option<int>)) HttpIn
  (make-instance 'HttpIn :b b
                 :deadline (match timeout ((Some secs) (Option::Some (+ (%internal::http-now) secs))) ((None) (Option::None)))
                 :head-left max-head :body-left max-body :refusal 400)))

;; The next byte, `None` at the end of the input, or `Err` when the deadline
;; passed first.
(module %internal (pub defun http-read-byte ((in HttpIn)) Result<Option<int>, std::http::HttpError>
  (match in::deadline
    ((None) (Result::Ok (read-byte in::b)))
    ((Some at)
     (let ((b in::b))
       (let ((h b::h))
         (loop
           (match (%internal::unwrap-net (%internal::net-pop-byte h))
             ((Some x) (return (Result::Ok (Option::Some x))))
             ((None)
              (match (%internal::unwrap-net (%internal::net-fill h))
                ((Some n) (when (eq n 0) (return (Result::Ok (Option::None)))))
                ((None)
                 (let ((left (- at (%internal::http-now))))
                   (when (or (<= left 0.0) (not (%internal::net-wait-for h %internal::net-readable left)))
                     (setf in::refusal 408)
                     (return (%internal::http-fail "the request was not read in time")))))))))))))))

;; Count one byte against the head's limit (`head`) or the body's.
(module %internal (pub defun http-spend ((in HttpIn) (head bool)) Result<(), std::http::HttpError>
  (match (if head in::head-left in::body-left)
    ((None) (Result::Ok ()))
    ((Some n)
     (cond
       ((<= n 0)
        (setf in::refusal (if head 431 413))
        (%internal::http-fail (if head "the start line and headers are larger than the limit" "the body is larger than the limit")))
       (head (setf in::head-left (Option::Some (- n 1))) (Result::Ok ()))
       (:else (setf in::body-left (Option::Some (- n 1))) (Result::Ok ())))))))

;; A line up to its LF, without the LF or the CR before it, one character a
;; byte, counted against the head's limit or the body's (`head`). `None` at
;; the end of the input before any byte of it.
(module %internal (pub defun http-read-line ((in HttpIn) (head bool)) Result<Option<string>, std::http::HttpError>
  (let ((out (make-string-output-stream)) (any false))
    (loop
      (match (%internal::http-read-byte in)
        ((Err e) (return-from http-read-line (Result::Err e)))
        ((Ok got)
         (match got
           ((None) (return))
           ((Some x)
            (match (%internal::http-spend in head)
              ((Err e) (return-from http-read-line (Result::Err e)))
              ((Ok _) ()))
            (setf any true)
            (cond ((= x 10) (return))
                  ((= x 13) ())
                  (:else (write-char out (int->char x)))))))))
    (let ((line (get-output-stream-string out)))
      (Result::Ok (if any (Option::Some line) (Option::None)))))))

(module %internal (pub defun http-read-headers ((in HttpIn) (head bool)) Result<Vector<#{string string}>, std::http::HttpError>
  (let ((headers (the Vector<#{string string}> (Vector::new))))
    (loop
      (match (%internal::http-read-line in head)
        ((Err e) (return-from http-read-headers (Result::Err e)))
        ((Ok got)
         (match got
           ((None) (return-from http-read-headers (%internal::http-fail "the connection closed inside the headers")))
           ((Some line)
            (when (equal line "") (return-from http-read-headers (Result::Ok headers)))
            (match (search line ":")
              ((Some i) (push headers (tuple (std::string::trim (substring line 0 i)) (std::string::trim (substring line (+ i 1) (length line))))))
              ((None) (return-from http-read-headers (%internal::http-fail (format false "a header line without `:`: ~s" line))))))))))))
)
(module %internal (pub defun http-read-exactly ((in HttpIn) (n int) (into Vector<int>)) Result<(), std::http::HttpError>
  (let ((left n))
    (while (> left 0)
      (match (%internal::http-read-byte in)
        ((Err e) (return-from http-read-exactly (Result::Err e)))
        ((Ok got)
         (match got
           ((Some x)
            (match (%internal::http-spend in false)
              ((Err e) (return-from http-read-exactly (Result::Err e)))
              ((Ok _) ()))
            (push into x)
            (setf left (- left 1)))
           ((None) (return-from http-read-exactly (%internal::http-fail (format false "the connection closed ~a byte(s) short of the body" left))))))))
    (Result::Ok ()))))

;; `Transfer-Encoding: chunked`: a hexadecimal size line (an extension after
;; `;` ignored), that many bytes and a line end, again until a size of 0;
;; then trailers, read as headers and dropped. All of it counts against the
;; body's limit.
(module %internal (pub defun http-read-chunked ((in HttpIn)) Result<Vector<int>, std::http::HttpError>
  (let ((out (the Vector<int> (Vector::new))))
    (loop
      (match (%internal::http-read-line in false)
        ((Err e) (return-from http-read-chunked (Result::Err e)))
        ((Ok got)
         (match got
           ((None) (return-from http-read-chunked (%internal::http-fail "the connection closed inside a chunked body")))
           ((Some line)
            (let ((digits (std::string::trim (match (search line ";") ((Some i) (substring line 0 i)) ((None) line)))))
              (match (std::num::parse-int digits :radix 16)
                ((Err _) (return-from http-read-chunked (%internal::http-fail (format false "a chunk size that is not hexadecimal: ~s" line))))
                ((Ok 0)
                 (match (%internal::http-read-headers in false)
                   ((Ok _) (return-from http-read-chunked (Result::Ok out)))
                   ((Err e) (return-from http-read-chunked (Result::Err e)))))
                ((Ok n)
                 (when (< n 0) (return-from http-read-chunked (%internal::http-fail (format false "a negative chunk size: ~s" line))))
                 (match (%internal::http-read-exactly in n out)
                   ((Err e) (return-from http-read-chunked (Result::Err e)))
                   ((Ok _)
                    (match (%internal::http-read-line in false)
                      ((Err e) (return-from http-read-chunked (Result::Err e)))
                      ((Ok _) ())))))))))))))))

;; A body: chunked, sized by `Content-Length`, or (`to-end`, a response
;; that says neither) everything up to the end of the connection.
(module %internal (pub defun http-read-body ((in HttpIn) (headers Vector<#{string string}>) (to-end bool)) Result<Vector<int>, std::http::HttpError>
  (match (%internal::http-header headers "Transfer-Encoding")
    ((Some te)
     (if (equalp (std::string::trim te) "chunked")
         (%internal::http-read-chunked in)
         (%internal::http-fail (format false "a transfer coding this client does not read: ~s" te))))
    ((None)
     (match (%internal::http-header headers "Content-Length")
       ((Some n)
        (match (std::num::parse-int n)
          ((Ok k)
           (cond
             ((< k 0) (%internal::http-fail (format false "a negative Content-Length: ~s" n)))
             ((match in::body-left ((Some m) (> k m)) ((None) false))
              (setf in::refusal 413)
              (%internal::http-fail (format false "a body of ~a bytes, larger than the limit" k)))
             (:else
              (let ((out (the Vector<int> (Vector::new))))
                (match (%internal::http-read-exactly in k out)
                  ((Ok _) (Result::Ok out))
                  ((Err e) (Result::Err e)))))))
          ((Err _) (%internal::http-fail (format false "a Content-Length that is not a number: ~s" n)))))
       ((None)
        (let ((out (the Vector<int> (Vector::new))))
          (when to-end
            (loop
              (match (%internal::http-read-byte in)
                ((Err e) (return-from http-read-body (Result::Err e)))
                ((Ok got)
                 (match got
                   ((Some x)
                    (match (%internal::http-spend in false)
                      ((Err e) (return-from http-read-body (Result::Err e)))
                      ((Ok _) ()))
                    (push out x))
                   ((None) (return)))))))
          (Result::Ok out))))))))

;; What may be written into a message's head. A method and a header name
;; are tokens (RFC 9110 5.6.2). A start line and a header value have no
;; control character but a tab -- above all no CR or LF, which would end the
;; line early and make the rest read as headers of the writer's choosing --
;; and a request target has no space either, which would split its line.
;; Checked on the UTF-8 bytes: every byte of a character past ASCII is 128
;; or more, which is neither a control character nor a token's.
(module %internal (pub defun http-bytes-all ((s string) (ok (fn (int) bool))) bool
  (doiter (x (iter (std::string::string->utf8 s))) (when (not (ok x)) (return-from http-bytes-all false)))
  true))

(module %internal (pub defun http-token-p ((s string)) bool
  (and (> (length s) 0)
       (%internal::http-bytes-all s (lambda ((x int)) bool
                                      (or (and (>= x 48) (<= x 57)) (and (>= x 65) (<= x 90)) (and (>= x 97) (<= x 122))
                                          (and (< x 128) (%internal::char-in-bag (int->char x) "!#$%&'*+-.^_`|~"))))))))

(module %internal (pub defun http-text-p ((s string)) bool
  (%internal::http-bytes-all s (lambda ((x int)) bool (not (or (and (< x 32) (/= x 9)) (= x 127)))))))

(module %internal (pub defun http-target-p ((s string)) bool
  (and (> (length s) 0)
       (%internal::http-bytes-all s (lambda ((x int)) bool (not (or (<= x 32) (= x 127))))))))

(module %internal (pub defun http-check-head ((start string) (headers Vector<#{string string}>)) Result<(), std::http::HttpError>
  (when (not (%internal::http-text-p start))
    (return-from http-check-head (%internal::http-fail (format false "a start line with a control character: ~s" start))))
  (doiter (h (iter headers))
    (when (not (%internal::http-token-p h::0))
      (return-from http-check-head (%internal::http-fail (format false "a header name that is not a token: ~s" h::0))))
    (when (not (%internal::http-text-p h::1))
      (return-from http-check-head (%internal::http-fail (format false "the value of the header ~a has a control character: ~s" h::0 h::1)))))
  (Result::Ok ())))

;; Send `out`, waiting for the socket no later than `at`.
(module %internal (pub defun http-send-within ((b socket-byte-stream) (out Vector<int>) (at f64)) Result<(), std::http::HttpError>
  (let ((h b::h))
    (doiter (x (iter out)) (%internal::unwrap-net (%internal::net-push-byte h x)))
    (loop
      (match (%internal::unwrap-net (%internal::net-flush h))
        ((None) (return (Result::Ok ())))
        ((Some interest)
         (let ((left (- at (%internal::http-now))))
           (when (or (<= left 0.0) (not (%internal::net-wait-for h interest left)))
             (return (%internal::http-fail "the message was not sent in time"))))))))))

;; A start line, the headers, `Content-Length` and `Connection: close`, and
;; the body, sent in one write -- by `deadline` if there is one. Nothing is
;; sent when the head is not one that may be written (`http-check-head`).
(module %internal (pub defun http-write-message ((b socket-byte-stream) (start string) (headers Vector<#{string string}>) (body Vector<int>) (sized bool) (deadline Option<f64>)) Result<(), std::http::HttpError>
  (match (%internal::http-check-head start headers)
    ((Err e) (Result::Err e))
    ((Ok _)
     (let ((head (make-string-output-stream)) (out (the Vector<int> (Vector::new))))
       (write-string head start)
       (write-string head "\r\n")
       (doiter (h (iter headers)) (write-string head (format false "~a: ~a\r\n" h::0 h::1)))
       (when sized (write-string head (format false "Content-Length: ~a\r\n" (len body))))
       (write-string head "Connection: close\r\n\r\n")
       (doiter (x (iter (std::string::string->utf8 (get-output-stream-string head)))) (push out x))
       (doiter (x (iter body)) (push out x))
       (match deadline
         ((None) (write-sequence b out) (finish-output b) (Result::Ok ()))
         ((Some at) (%internal::http-send-within b out at))))))))

(module %internal (pub defun http-reason ((status int)) string
  (case status
    (100 "Continue") (101 "Switching Protocols")
    (200 "OK") (201 "Created") (202 "Accepted") (204 "No Content") (206 "Partial Content")
    (301 "Moved Permanently") (302 "Found") (303 "See Other") (304 "Not Modified") (307 "Temporary Redirect") (308 "Permanent Redirect")
    (400 "Bad Request") (401 "Unauthorized") (403 "Forbidden") (404 "Not Found") (405 "Method Not Allowed") (408 "Request Timeout")
    (409 "Conflict") (410 "Gone") (411 "Length Required") (413 "Content Too Large") (415 "Unsupported Media Type") (429 "Too Many Requests")
    (431 "Request Header Fields Too Large")
    (500 "Internal Server Error") (501 "Not Implemented") (502 "Bad Gateway") (503 "Service Unavailable") (504 "Gateway Timeout")
    (:else ""))))

(module %internal (pub defun http-parse-url ((s string)) Result<HttpUrl, std::http::HttpError>
  (let ((tls (and (>= (length s) 8) (equalp (substring s 0 8) "https://")))
        (plain (and (>= (length s) 7) (equalp (substring s 0 7) "http://"))))
    (if (not (or tls plain))
        (%internal::http-fail (format false "not an http:// or https:// URL: ~s" s))
        (let ((rest (substring s (if tls 8 7) (length s))))
          (let ((slash (match (search rest "/") ((Some i) i) ((None) (length rest)))))
            (let ((authority (substring rest 0 slash))
                  (target (if (= slash (length rest)) "/" (substring rest slash (length rest)))))
              (if (equal authority "")
                  (%internal::http-fail (format false "a URL without a host: ~s" s))
                  (match (search authority ":")
                    ((Some i)
                     (match (std::num::parse-int (substring authority (+ i 1) (length authority)))
                       ((Ok port) (Result::Ok (make-instance 'HttpUrl :tls tls :host (substring authority 0 i) :port port :target target)))
                       ((Err _) (%internal::http-fail (format false "a port that is not a number: ~s" s)))))
                    ((None) (Result::Ok (make-instance 'HttpUrl :tls tls :host authority :port (if tls 443 80) :target target))))))))))))

;; Where a redirect's `Location` leads from `base`: a URL of its own, a path
;; on the same server, or a path relative to `base`'s.
(module %internal (pub defun http-resolve ((base HttpUrl) (location string)) Result<HttpUrl, std::http::HttpError>
  (cond
    ((or (and (>= (length location) 7) (equalp (substring location 0 7) "http://"))
         (and (>= (length location) 8) (equalp (substring location 0 8) "https://")))
     (%internal::http-parse-url location))
    ((and (> (length location) 0) (equal (ref location 0) #\/))
     (Result::Ok (make-instance 'HttpUrl :tls base::tls :host base::host :port base::port :target location)))
    (:else
     (let ((path (match (search base::target "?") ((Some i) (substring base::target 0 i)) ((None) base::target))))
       (let ((dir (let ((last 0) (i 0))
                    (while (< i (length path)) (when (equal (ref path i) #\/) (setf last i)) (setf i (+ i 1)))
                    (substring path 0 (+ last 1)))))
         (Result::Ok (make-instance 'HttpUrl :tls base::tls :host base::host :port base::port :target (append dir location)))))))))

;; The response to `method`, read off `b`.
(module %internal (pub defun http-read-response ((method string) (b socket-byte-stream)) Result<std::http::Response, std::http::HttpError>
  (let ((in (%internal::http-in b (Option::None) (Option::None) (Option::None))))
    (match (%internal::http-read-line in true)
      ((Err e) (Result::Err e))
      ((Ok got)
       (match got
         ((None) (%internal::http-fail "the server closed the connection without a response"))
         ((Some line)
          (let ((parts (split line " ")))
            (match (if (>= (len parts) 2) (std::num::parse-int (get parts 1)) (std::num::parse-int ""))
              ((Err _) (%internal::http-fail (format false "a status line that is not HTTP: ~s" line)))
              ((Ok status)
               (let ((reason (if (> (len parts) 2) (substring line (+ (length (get parts 0)) (length (get parts 1)) 2) (length line)) "")))
                 (match (%internal::http-read-headers in true)
                   ((Err e) (Result::Err e))
                   ((Ok hs)
                    (let ((no-body (or (equal method "HEAD") (= status 204) (= status 304) (< status 200))))
                      (match (if no-body (Result::Ok (the Vector<int> (Vector::new))) (%internal::http-read-body in hs true))
                        ((Err e) (Result::Err e))
                        ((Ok bytes) (Result::Ok (make-instance 'std::http::Response :status status :reason reason :headers hs :body bytes))))))))))))))))))

;; One exchange with `u`. A method that is not a token, a target that
;; would not stay one word of its line, or a head `http-check-head` does
;; not allow is refused before connecting.
(module %internal (pub defun http-exchange ((method string) (u HttpUrl) (headers Vector<#{string string}>) (body Vector<int>) (timeout f64) (ca-file Option<string>)) Result<std::http::Response, std::http::HttpError>
  (let ((start (format false "~a ~a HTTP/1.1" method u::target))
        (all (the Vector<#{string string}> (Vector::new))))
    (push all (tuple "Host" (if (= u::port (if u::tls 443 80)) u::host (format false "~a:~a" u::host u::port))))
    (push all (tuple "User-Agent" "typelisp"))
    (doiter (h (iter headers)) (push all h))
    (cond
      ((not (%internal::http-token-p method))
       (%internal::http-fail (format false "a method that is not a token: ~s" method)))
      ((not (%internal::http-target-p u::target))
       (%internal::http-fail (format false "a request target with a space or a control character: ~s" u::target)))
      (:else
       (match (%internal::http-check-head start all)
         ((Err e) (Result::Err e))
         ((Ok _)
          (let ((connected (if u::tls
                               (match ca-file
                                 ((Some f) (std::net::tls-connect u::host u::port :timeout timeout :ca-file f))
                                 ((None) (std::net::tls-connect u::host u::port :timeout timeout)))
                               (std::net::tcp-connect u::host u::port :timeout timeout))))
            (match connected
              ((Err e) (%internal::http-fail (message e)))
              ((Ok c)
               (let ((b (std::net::byte-stream-of c)))
                 (let ((r (match (%internal::http-write-message b start all body
                                                                (or (> (len body) 0) (equal method "POST") (equal method "PUT") (equal method "PATCH"))
                                                                (Option::None))
                            ((Err e) (Result::Err e))
                            ((Ok _) (%internal::http-read-response method b)))))
                   (close c)
                   r))))))))))))

;; Whether `a` and `b` are one origin: scheme, host and port.
(module %internal (pub defun http-same-origin ((a HttpUrl) (b HttpUrl)) bool
  (and (equal a::tls b::tls) (equalp a::host b::host) (= a::port b::port))))

;; `headers` without the ones that carry credentials, which a redirect to
;; another origin must not take there.
(module %internal (pub defun http-without-credentials ((headers Vector<#{string string}>)) Vector<#{string string}>
  (let ((out (the Vector<#{string string}> (Vector::new))))
    (doiter (h (iter headers))
      (when (not (or (equalp h::0 "Authorization") (equalp h::0 "Cookie") (equalp h::0 "Proxy-Authorization")))
        (push out h)))
    out)))

(module http
(impl Request
  (pub defmethod header (self (name string)) Option<string>
    "The value of the header `name` (in any case); the first, if there are several."
    (std::%internal::http-header self::headers name))
  (pub defmethod text (self) Option<string>
    "The body as UTF-8 text; `None` if it is not UTF-8."
    (std::string::utf8->string self::body))
  (pub defmethod body-json (self) Result<std::json::Json, std::json::JsonError>
    "The body read as JSON."
    (match (std::string::utf8->string self::body)
      ((Some t) (std::json::Json::parse t))
      ((None) (Result::Err (std::json::JsonError::JsonError "the body is not UTF-8"))))))
(impl Response
  (pub defmethod new ((status int) (text string)) Response
    "A response with the `status`, its usual reason phrase, and `text` as a
   `text/plain` body in UTF-8."
    (let ((hs (the Vector<#{string string}> (Vector::new))))
      (push hs (tuple "Content-Type" "text/plain; charset=utf-8"))
      (make-instance 'Response :status status :reason (std::%internal::http-reason status) :headers hs :body (std::string::string->utf8 text))))
  (pub defmethod json ((status int) (value std::json::Json)) Response
    "A response with the `status`, its usual reason phrase, and `value` as an
   `application/json` body."
    (let ((hs (the Vector<#{string string}> (Vector::new))))
      (push hs (tuple "Content-Type" "application/json"))
      (make-instance 'Response :status status :reason (std::%internal::http-reason status) :headers hs :body (std::string::string->utf8 (to-string value)))))
  (pub defmethod add-header (self (name string) (value string)) Response
    "Add the header `name: value`, and answer the response."
    (push self::headers (tuple name value))
    self)
  (pub defmethod header (self (name string)) Option<string>
    "The value of the header `name` (in any case); the first, if there are several."
    (std::%internal::http-header self::headers name))
  (pub defmethod text (self) Option<string>
    "The body as UTF-8 text; `None` if it is not UTF-8."
    (std::string::utf8->string self::body))
  (pub defmethod body-json (self) Result<std::json::Json, std::json::JsonError>
    "The body read as JSON."
    (match (std::string::utf8->string self::body)
      ((Some t) (std::json::Json::parse t))
      ((None) (Result::Err (std::json::JsonError::JsonError "the body is not UTF-8"))))))
(impl print-object Request
  (defmethod print-object (self (escape bool)) string (format false "#<request ~a ~a>" self::method self::target)))
(impl print-object Response
  (defmethod print-object (self (escape bool)) string (format false "#<response ~a ~a>" self::status self::reason)))
)

;; The request on `in`; `None` when the connection closed before any of it.
(module %internal (pub defun http-read-request ((in HttpIn)) Result<Option<std::http::Request>, std::http::HttpError>
  (match (%internal::http-read-line in true)
    ((Err e) (Result::Err e))
    ((Ok got)
     (match got
       ((None) (Result::Ok (Option::None)))
       ((Some line)
        (let ((parts (split line " ")))
          (if (/= (len parts) 3)
              (%internal::http-fail (format false "not an HTTP request line: ~s" line))
              (match (%internal::http-read-headers in true)
                ((Err e) (Result::Err e))
                ((Ok hs)
                 (match (%internal::http-read-body in hs false)
                   ((Err e) (Result::Err e))
                   ((Ok body)
                    (Result::Ok (Option::Some (make-instance 'std::http::Request :method (get parts 0) :target (get parts 1) :headers hs :body body)))))))))))))))

(module %internal (pub defun http-status-line ((r std::http::Response)) string
  (format false "HTTP/1.1 ~a ~a" r::status r::reason)))

;; Whether `r` may be written: a three-digit status, and a head
;; `http-check-head` allows.
(module %internal (pub defun http-check-response ((r std::http::Response)) Result<(), std::http::HttpError>
  (if (or (< r::status 100) (> r::status 999))
      (%internal::http-fail (format false "a status that is not three digits: ~a" r::status))
      (%internal::http-check-head (%internal::http-status-line r) r::headers))))

;; One connection on the server side: a request, the handler's response, and
;; the connection closed. The request must arrive within `timeout` seconds
;; and its head and body within their limits, or it is answered with the
;; status for what went wrong (400, 408, 413 or 431). A response the handler
;; made that may not be written -- a control character in a header, say --
;; is not sent; the client is answered `500` instead. Sending must also be
;; done within `timeout`, or the connection is closed.
(module %internal (pub defun http-serve-connection ((c socket-stream) (handler (fn (std::http::Request) std::http::Response))
                                                    (timeout f64) (max-head int) (max-body int)) ()
  (let ((b (std::net::byte-stream-of c)))
    (let ((in (%internal::http-in b (Option::Some timeout) (Option::Some max-head) (Option::Some max-body))))
      (let ((answer (match (%internal::http-read-request in)
                      ((Err e) (Option::Some (std::http::Response::new in::refusal (format false "~a\n" (message e)))))
                      ((Ok got)
                       (match got
                         ((None) (Option::None))
                         ((Some req) (Option::Some (handler req))))))))
        (match answer
          ((Some r)
           (let ((sent (match (%internal::http-check-response r)
                         ((Ok _) r)
                         ((Err _) (std::http::Response::new 500 "Internal Server Error\n")))))
             ;; A send that ran out of time has nobody to tell: the connection
             ;; is closed below either way.
             (match (%internal::http-write-message b (%internal::http-status-line sent) sent::headers sent::body true
                                                   (Option::Some (+ (%internal::http-now) timeout)))
               ((Ok _) ())
               ((Err _) ()))))
          ((None) ()))
        (close c))))))

(module http

(pub defun http-request ((method string) (url string) &key (headers Vector<#{string string}> (Vector::new)) (body Vector<int> (Vector::new))
                         (timeout f64 30.0) (redirects int 10) (ca-file string)) Result<Response, HttpError>
  "Send a request and answer the response. `url` is `http://` or `https://`.
   A redirect (301, 302, 303, 307, 308) is followed up to `redirects` times;
   after a 303, and after a 301 or 302 of a `POST`, the next request is a
   `GET` without the body, as browsers do. A redirect to another origin
   (scheme, host or port) does not take the headers `Authorization`,
   `Cookie` and `Proxy-Authorization` there, and one from `https` to
   `http` is an error. `timeout` is for connecting. `ca-file` is a PEM file
   of the certificates an `https` server's is checked against, in place of
   the system's. A method that is not a token, or a header name or value or
   target with a control character in it, is an error, and nothing is sent."
  (match (std::%internal::http-parse-url url)
    ((Err e) (Result::Err e))
    ((Ok u)
     (let ((m method) (b body) (at u) (hs headers) (left redirects))
       (loop
         (match (std::%internal::http-exchange m at hs b timeout ca-file)
           ((Err e) (return (Result::Err e)))
           ((Ok r)
            (if (and (or (= r::status 301) (= r::status 302) (= r::status 303) (= r::status 307) (= r::status 308))
                     (is-some (header r "Location")))
                (progn
                  (when (<= left 0) (return (std::%internal::http-fail (format false "more than ~a redirects" redirects))))
                  (setf left (- left 1))
                  (match (std::%internal::http-resolve at (unwrap (header r "Location")))
                    ((Err e) (return (Result::Err e)))
                    ((Ok next)
                     (when (and at::tls (not next::tls))
                       (return (std::%internal::http-fail (format false "a redirect from https to http: ~a" (unwrap (header r "Location"))))))
                     (when (not (std::%internal::http-same-origin at next))
                       (setf hs (std::%internal::http-without-credentials hs)))
                     (setf at next)))
                  (when (or (= r::status 303) (and (equal m "POST") (or (= r::status 301) (= r::status 302))))
                    (setf m "GET")
                    (setf b (Vector::new))))
                (return (Result::Ok r))))))))))

(pub defun http-get ((url string)) Result<Response, HttpError>
  "`GET` `url`, as `http-request` does."
  (http-request "GET" url))

(pub defun http-post ((url string) (text string) &key (content-type string "text/plain; charset=utf-8")) Result<Response, HttpError>
  "`POST` `text` (sent as UTF-8) to `url`, with the header `Content-Type:
   content-type`, as `http-request` does."
  (let ((hs (the Vector<#{string string}> (Vector::new))))
    (push hs (tuple "Content-Type" content-type))
    (http-request "POST" url :headers hs :body (std::string::string->utf8 text))))

(pub defun http-serve-on ((l socket-listener) (handler (fn (Request) Response))
                          &key (timeout f64 30.0) (max-header-bytes int 65536) (max-body-bytes int 10485760)) HttpError
  "Serve on the listener `l`: each connection in a task of its own, one
   request on it answered by `handler`. Answers only when `accept` fails
   (as it does once `l` is closed), with why.

   A request must arrive within `timeout` seconds, its request line and
   headers in `max-header-bytes` bytes and its body in `max-body-bytes`;
   one that does not is answered `408`, `431` or `413` without `handler`
   seeing it. The response must be sent within `timeout` seconds too, or
   the connection is closed. A response `handler` made that cannot be
   written -- a control character in a header value or the reason, a
   header name that is not a token, a status that is not three digits --
   is not sent; the client is answered `500`."
  (loop
    (match (accept l)
      ((Ok c) (task (std::%internal::http-serve-connection c handler timeout max-header-bytes max-body-bytes)))
      ((Err e) (return (HttpError::HttpError (message e)))))))

(pub defun http-serve ((host string) (port int) (handler (fn (Request) Response))
                       &key (timeout f64 30.0) (max-header-bytes int 65536) (max-body-bytes int 10485760)) HttpError
  "`http-serve-on` a listener on `host` and `port` (`tcp-listen`'s), with
   the same limits."
  (match (std::net::tcp-listen host port)
    ((Ok l) (http-serve-on l handler :timeout timeout :max-header-bytes max-header-bytes :max-body-bytes max-body-bytes))
    ((Err e) (HttpError::HttpError (message e))))))
"##;

/// Read, check, and `exec` [`SOURCE`] against `heap`/`chk`/`interp`,
/// registering its definitions exactly as if the caller had typed them first.
///
/// Must be called before any user source that references a prelude name.
///
/// This is the whole of the prelude the *front end* has: source text, read,
/// checked, and tree-walked. Installing the committed native bodies over the
/// result is a separate, backend-side step
/// (`crate::compile::prelude_bootstrap::load`, re-exported as
/// `typelisp::load_prelude`) — which is what lets a build with no LLVM
/// backend at all still bring the prelude into scope.
///
/// [`SOURCE`] being fixed, any failure here is a build/bug condition rather
/// than a user error — hence the panics.
pub fn load_interpreted(heap: &mut Heap, chk: &mut Checker, interp: &mut Interp) {
    load_interpreted_with(heap, chk, interp, &mut |_, _| {}, &mut |_, _| {});
}

/// [`load_interpreted`] with the two points a *generator* needs to look in:
/// `on_read` sees each form as it is read, before that form is checked (the
/// prelude's source hash is taken over exactly these forms, in exactly this
/// order); `on_checked` sees each top-level form after checking and before
/// `exec` (where the artifact's item list is collected from).
///
/// `on_read` is per form rather than "the whole list, once" because the read
/// is interleaved with the check and the `exec` now — form *n+1* is read only
/// after form *n* has run (`Reader::forms`). A generator that wants the whole
/// list still gets it, by accumulating; what it cannot have is the list
/// before anything has been evaluated, because that ordering is precisely
/// what makes read-time evaluation impossible.
///
/// Both are `&mut dyn FnMut` rather than generic parameters so this stays a
/// single, non-inlined function no matter who calls it: it is the one place
/// the prelude's load order is written down, and the compiled-artifact
/// generators must not be able to drift from it.
pub fn load_interpreted_with(
    heap: &mut Heap,
    chk: &mut Checker,
    interp: &mut Interp,
    on_read: &mut dyn FnMut(&mut Heap, Value),
    on_checked: &mut dyn FnMut(&mut Heap, Value),
) {
    // The core macro layer first: `SOURCE` below is written in `when`/`cond`/
    // `and`/`or`, and `,@` desugars to the `sexpr-append` that layer defines.
    // It is a separate layer rather than the top of this file because the
    // compiler island needs the same macros without taking the prelude with
    // them — see `crate::core_macros`'s module comment.
    // Both are written in, and define into, the standard library's module.
    let std_segments = vec![crate::types::STD_MODULE.to_string()];
    chk.enter_file_module(&std_segments).expect("prelude: the standard library's module");
    crate::core_macros::load_with(heap, chk, interp, on_checked);

    let r = Reader::new();
    let mut forms = r.forms_within(crate::LIBRARY_FILE, &SOURCE, crate::NsId::STD);
    while let Some((v, _)) = forms.next_form(heap).expect("prelude: read failed") {
        on_read(heap, v);
        let tl = chk.check_form(heap, &*interp, v).expect("prelude: check failed");
        for w in chk.take_warnings() {
            typelisp_mem::host::eprintln(format_args!("{}", w));
        }
        on_checked(heap, tl);
        interp.exec(heap, tl).expect("prelude: eval failed");
    }
    chk.exit_file_module();
}
