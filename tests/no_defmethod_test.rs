//! There is no `defmethod`: a method is a `defun` inside an `impl` or a
//! `deftrait`. Common Lisp's form is refused with what to write instead, and
//! that is what these tests run: one name on several types, a method on a
//! standard library type, and a default for every type.

mod common;
use common::{both, check_err};

/// `defmethod` is refused with the same guidance wherever it is written.
#[test]
fn defmethod_is_refused_everywhere() {
    for src in [
        "(defmethod f ((x int)) int 1)",
        "(pub defmethod f ((x int)) int 1)",
        "(module m (defmethod f ((x int)) int 1))",
        "(module m (pub defmethod f ((x int)) int 1))",
        "(defstruct p (x int)) (impl p (defmethod f (self) int 1))",
        "(defstruct p (x int)) (impl p (pub defmethod f (self) int 1))",
        "(deftrait T1 () (defmethod f (self) int))",
        "(deftrait T1 () (pub defmethod f (self) int))",
        "(deftrait T1 () (defun f (self) int)) (impl T1 int (defmethod f (self) int 1))",
        "(deftrait T1 () (defun f (self) int)) (impl<T> T1 T (defmethod f (self) int 1))",
        "(defun g () int (defmethod f ((x int)) int 1))",
    ] {
        let msg = check_err(src);
        assert!(msg.contains("there is no `defmethod`; a method is a `defun` inside an `impl`"), "{}: {}", src, msg);
        assert!(msg.contains("(impl<T> Trait T (defun name (self) ReturnType body...))"), "{}: {}", src, msg);
    }
}

/// One name, a method on each of two standard library types and one of the
/// program's, chosen by the first argument's type.
#[test]
fn one_name_on_several_types_is_a_trait() {
    let defs = r##"
(defstruct dog (pub name string))
(deftrait Combine () (defun combine (self (other Self)) Self))
(impl Combine int (defun combine (self (other int)) int (+ self other)))
(impl Combine f64 (defun combine (self (other f64)) f64 (* self other)))
(impl Combine dog (defun combine (self (other dog)) dog (make-instance 'dog :name (append self::name other::name))))
"##;
    both(
        defs,
        r##"(let ((d (make-instance 'dog :name "po"))) (format false "~a ~a ~a" (combine 2 3) (combine 2.0 3.0) (name (combine d d))))"##,
        "5 6.0 popo",
    );
}

/// A blanket `impl` is the default for every type, and a type's own `impl`
/// comes before it, in either order: called directly, in a generic body and
/// taken as a value.
#[test]
fn a_default_for_every_type_is_a_blanket_impl() {
    let own = "(impl Describe int (defun describe (self) string \"an int\"))\n";
    let default = "(impl<T> Describe T (defun describe (self) string \"something\"))\n";
    for (first, second) in [(own, default), (default, own)] {
        let defs = format!(
            "(deftrait Describe () (defun describe (self) string))\n{}{}\
             (defun via<T> ((x T)) string (:where (Describe T)) (describe x))\n\
             (defun call1<T> ((x T) (h (fn (T) string))) string (h x))\n",
            first, second
        );
        both(
            &defs,
            r##"(format false "~a / ~a / ~a / ~a / ~a / ~a" (describe 1) (describe "s") (via 1) (via "s") (call1 1 describe) (call1 "s" describe))"##,
            "an int / something / an int / something / an int / something",
        );
    }
}

/// A `defun` outside an `impl` is a function, whatever its first parameter's
/// type: it belongs to its module, so two modules can each have one of the
/// same name.
#[test]
fn a_defun_outside_an_impl_belongs_to_its_module() {
    let defs = r##"
(module a (pub defun size-of-it ((s string)) int 1))
(module b (pub defun size-of-it ((s string)) int 2))
"##;
    both(defs, r##"(format false "~a ~a" (a::size-of-it "x") (b::size-of-it "x"))"##, "1 2");
}
