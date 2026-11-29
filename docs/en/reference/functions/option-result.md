<!-- translated-from: docs/ja/reference/functions/option-result.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Option, Result and Error Types

## 1. `Option<T>` / `Result<T,E>`

Constructors: `Option<T>` has `(Some T)` / `None`. `Result<T,E>` has `(Ok T)` / `(Err E)`. `E` can be any
type: the built-in concrete error types, and types you write yourself with `defstruct`/`defenum`,
fit there just the same (chapter 3).

| Name | Form | Option | Result | Description |
|---|---|---|---|---|
| `unwrap` | `(unwrap self)` | `Option<T>→T` | `Result<T,E>→T` | Takes out the value. Panics on `None`/`Err` |
| `unwrap-or` | `(unwrap-or self default)` | `(Option<T>,T)→T` | `(Result<T,E>,T)→T` | The value, or the default |
| `is-some` | `(is-some self)` | `Option<T>→bool` | — | Whether it is `Some` |
| `is-none` | `(is-none self)` | `Option<T>→bool` | — | Whether it is `None` |
| `is-ok` | `(is-ok self)` | — | `Result<T,E>→bool` | Whether it is `Ok` |
| `is-err` | `(is-err self)` | — | `Result<T,E>→bool` | Whether it is `Err` |
| `expect` | `(expect self msg)` | `(Option<T>,string)→T` | `(Result<T,E>,string)→T` | Takes out the value. Panics with `msg` on `None`/`Err` |
| `unwrap-or-else` | `(unwrap-or-else self f)` | `(Option<T>,fn()→T)→T` | `(Result<T,E>,fn(E)→T)→T` | The value, or the result of `f`. `f` is called only on `None`/`Err` |
| `map` | `(map self f)` | `(Option<T>,fn(T)→U)→Option<U>` | `(Result<T,E>,fn(T)→U)→Result<U,E>` | Applies `f` to the contents of `Some`/`Ok` |
| `map-err` | `(map-err self f)` | — | `(Result<T,E>,fn(E)→F)→Result<T,F>` | Applies `f` to the contents of `Err` |
| `and-then` | `(and-then self f)` | `(Option<T>,fn(T)→Option<U>)→Option<U>` | `(Result<T,E>,fn(T)→Result<U,E>)→Result<U,E>` | On `Some`/`Ok`, passes the contents to `f` and returns its result |
| `or-else` | `(or-else self f)` | `(Option<T>,fn()→Option<T>)→Option<T>` | `(Result<T,E>,fn(E)→Result<T,F>)→Result<T,F>` | On `None`/`Err`, returns the result of `f` |
| `ok-or` | `(ok-or self e)` | `(Option<T>,E)→Result<T,E>` | — | Turns `(Some v)` into `(Ok v)` and `None` into `(Err e)` |

The constructors `Some`/`None`/`Ok`/`Err` can be used as bare names in any module without a `use`.
They can also be written with the type's name, as in `Option::Some`.

Branching is written explicitly with `match`, or chained with `map`/`and-then` and the others above.
There is no syntax corresponding to Rust's `?`.

The `map` of `Option`/`Result` is a method, separate from the `map` of [sequences](sequences.md). It
is the one called when the first argument's type is `Option`/`Result`.

The `->` macro passes a value as the first argument of each following form in turn (the same as
Clojure's `->`). `(-> x (f a) (g b))` becomes `(g (f x a) b)`. A name without parentheses, `h`, is
treated as `(h x)`. A method's first argument is its receiver, so the combinators chain as they are:

```lisp
(use std::num::ParseIntError std::num::parse-int)
(defun half ((n int)) Option<int>
  (if (= 0 (mod n 2)) (Option::Some (truncate n 2)) (Option::None)))

(-> (Option::Some 8)
    (and-then half)                          ; (Some 4)
    (and-then half)                          ; (Some 2)
    (map (lambda ((x int)) int (* x 10)))    ; (Some 20)
    (unwrap-or 0))                           ; => 20

(-> (parse-int "x")
    (map-err (lambda ((e ParseIntError)) string (message e)))
    (unwrap-or-else (lambda ((m string)) int (length m))))
```

## 2. The run-time representation of `Option<T>`

As in Rust, **`Option<T>` usually makes no box**. `Some v` is `v` itself and `None` is the
empty-list value, with no allocation and no indirection. `Option<Sexpr>` (where the empty list is
`None`), `Option<int>`, `Option<string>`, `Option<my-struct>`, `Option<f64>` and `Option<(fn ...)>`
all take this form.

A box is used only when a value of `T` cannot be told apart from the empty-list value:

| `T` | Representation | Reason |
|---|---|---|
| `Option<U>` (nested) | Box | The inner `None` would be the same value as the outer `None` |
| `()` | Box | The value of `()` is the empty-list value itself |
| `ptr` / `c-long` / `c-ulong` | Box | All the bits are value, leaving no room to tell them apart |
| Anything else | No box | — |

The representation is decided by the type alone and cannot be read from a value. When printing,
`(Some ...)`/`None` is reconstructed from the static type, so `(format false "~a" opt)` prints
`(Some 1)`. There are two restrictions:

- **It cannot be put into a `:dyn Trait`** (passing a value of `Option<int>` for which you wrote
  `(impl Speak Option<int> ...)` to a `:dyn Speak` is an error).
- A `(the Option<T> ...)` downcast from an `Sexpr` **names a constructor**:
  `(the Option<int> (Some x))` / `(the Option<int> (None))`. The form that binds the whole value,
  `(the Option<int> o)`, is an error.

## 3. Error types and the `Error` trait

Following Rust's `std::error::Error`, **`Error` is not a type but a trait**. The concrete types that
represent errors are separate for each purpose, and each implements `Error`.

| Type | Produced by |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | File and stream operations ([Streams and Files](streams-files.md)) |
| `NetError` | Network operations ([Networking](network.md)) |
| `RegexError` | `Regex::new` ([Regular expressions](regex.md)) |
| `ProcessError` | Starting an external process ([External processes](process.md)) |
| `JsonError` | `Json::parse` / `read-json` / `from-json` ([JSON](json.md)) |
| `TimeParseError` | `parse-rfc3339` ([Dates and times as text](system.md#21-dates-and-times-as-text)) |
| `Base64Error` | `base64-decode` ([Base64](encoding.md)) |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve` ([HTTP](http.md)) |
| `SimpleError` | `(SimpleError::new msg)` / `(simple-error msg)`. CL's `simple-error`: the default choice when you just want to say what happened |
| `WrappedError` | `(wrap-error msg cause)`. A type carrying both your own message and the cause; it is why the `Error` trait has `source` |

`ParseIntError` through `HttpError` are each "an enum with a single variant holding one message
string", and the type name and variant name are the same (`(match e ((ParseIntError m) m))`, built
with `(ParseIntError::ParseIntError "...")`). There is nothing special about them: they are treated
exactly as your own error types written with `(defstruct my-err (...))` / `(defenum my-err ...)`.

| Name | Form | Type | Description |
|---|---|---|---|
| `message` | `(message e)` | `Self→string` | The error message (a method of the `Error` trait) |
| `source` | `(source e)` | `Self→Option<:dyn Error>` | The cause this error wraps, or `None` if there is none (Rust's `Error::source`) |
| `as-dyn-error` | `(as-dyn-error r)` | `Result<T,E>→Result<T,:dyn Error>` (`E` implements `Error`) | Widens a concrete error type to the trait object |
| `describe-error` | `(describe-error e)` | `E→string` (`E` implements `Error`) | The message and the chain of causes found by following `source`, one cause per line. CL has no counterpart (Rust's "caused by") |

If you implement `Error` for your own error type, it can be handled **the same way** as the built-in
errors:

```lisp
(use std::num::ParseIntError)
(defstruct io-err (path string))
(impl Error io-err
  (defmethod message (self) string (append "io failed: " self::path))
  (defmethod source (self) Option<:dyn Error> (Option::None)))

(defun open-it ((p string)) Result<i32, io-err>          ; the concrete type goes into E as it is
  (if (equal p "") (Result::Err (make-instance 'io-err :path "<empty>")) (Result::Ok 3)))

(defun describe ((e :dyn Error)) string (message e))     ; handle any kind uniformly
(describe (make-instance 'io-err :path "/etc/app.conf"))
(describe (ParseIntError::ParseIntError "boom"))
```

To collect several error types into one `Result`, use `Result<T, :dyn Error>` (corresponding to
Rust's `Box<dyn Error>`), and widen concrete errors with `as-dyn-error`. Since there is no `?`, this
conversion is written explicitly:

```lisp
(use std::error::as-dyn-error std::num::parse-int)
(defun run ((s string)) Result<i32, :dyn Error>
  (match (as-dyn-error (parse-int s))            ; ParseIntError -> :dyn Error
    ((Ok n) (as-dyn-error (open-it (if (= n 0) "" "f"))))   ; io-err -> :dyn Error
    ((Err e) (Result::Err e))))
```

**Types and traits share one namespace** (as in Rust). Within one module, a `defstruct`/`defenum` and
a trait cannot have the same name, and writing a trait name in a type position is reported as
"`error` is a trait, not a type — write `:dyn error`".

Unrecoverable failures are expressed with `panic`. For `panic` and `catch`/`throw`, see the
[Syntax Reference](../syntax.md#8-non-local-exits-catch--throw--unwind-protect); for the error handling
policy, see [chapter 9 of the same](../syntax.md#9-error-handling-policy).
