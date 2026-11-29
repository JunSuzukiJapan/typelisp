//! A trait's static method (one without a `self` receiver) called through a
//! type parameter the trait bounds: `(T::name arg...)`. The specialization's
//! type is the one whose `impl` gives the method.

mod common;
use common::{both, check_err, Load, Session};

const DEFS: &str = r#"
(deftrait FromN ()
  (defmethod from-n ((n int)) Self)
  (defmethod label (self) string))
(defstruct P (a int))
(impl FromN P
  (defmethod from-n ((n int)) P (make-instance 'P :a n))
  (defmethod label (self) string (format false "p~a" self::a)))
(impl FromN int
  (defmethod from-n ((n int)) int (* n 2))
  (defmethod label (self) string (format false "int~a" self)))
(impl<T> FromN Vector<T> (:where (FromN T))
  (defmethod from-n ((n int)) Vector<T>
    (let ((v (the Vector<T> (Vector::new))))
      (dotimes (i n) (push v (T::from-n i)))
      v))
  (defmethod label (self) string (format false "vec~a" (len self))))
(defun conv<T> ((n int)) T (:where (FromN T)) (T::from-n n))
"#;

/// The type the call's result is expected at chooses the `impl`.
#[test]
fn the_expected_type_chooses_the_impl() {
    both(DEFS, r#"(format false "~a ~a" (the int (conv 4)) (label (the P (conv 5))))"#, "8 p5");
}

/// A generic `impl` calls the method of its own parameter's type, nested as
/// deep as the type is.
#[test]
fn a_generic_impl_calls_through_its_parameter() {
    both(DEFS, r#"(format false "~a ~a" (the Vector<int> (conv 3)) (the Vector<Vector<P>> (conv 2)))"#, "#(0 2 4) #(#() #(#<P a: 0>))");
}

/// A default body calls the trait's other static methods through `Self`.
#[test]
fn a_default_body_calls_through_self() {
    both(
        "(deftrait Zero () (defmethod make ((n int)) Self) (defmethod zero () Self (Self::make 0)))
         (impl Zero int (defmethod make ((n int)) int (+ n 10)))
         (defun z<T> () T (:where (Zero T)) (T::zero))",
        r#"(format false "~a ~a" (int::zero) (the int (z)))"#,
        "10 10",
    );
}

#[test]
fn a_method_taking_self_is_not_called_through_the_type() {
    let e = check_err(&format!("{}(defun f<T> ((n int)) string (:where (FromN T)) (T::label n))", DEFS));
    assert!(e.contains("`T::label`") && e.contains("takes `self`"), "{}", e);
}

#[test]
fn a_parameter_without_the_bound_has_no_static_method() {
    let e = check_err(&format!("{}(defun f<T> ((n int)) T (T::from-n n))", DEFS));
    assert!(e.contains("no trait bounding the type parameter `T` has a static method `from-n`"), "{}", e);
}

/// A static method is no method of a value: the receiver's type does not
/// select it.
#[test]
fn a_static_method_is_not_found_on_a_value() {
    let r = Session::new(Load::Prelude).check_all(&format!("{}(defun f<T> ((x T)) T (:where (FromN T)) (from-n x))", DEFS));
    assert!(matches!(&r, Err(typelisp::Error::NoSuchFunction(name)) if name == "from-n"), "{:?}", r);
}

/// A trait with a static method has nothing to dispatch on for it, so it is
/// no trait object.
#[test]
fn a_trait_with_a_static_method_is_no_trait_object() {
    let e = check_err(&format!("{}(let ((d (the :dyn FromN 3))) (label d))", DEFS));
    assert!(e.contains("has no `self` receiver"), "{}", e);
}
