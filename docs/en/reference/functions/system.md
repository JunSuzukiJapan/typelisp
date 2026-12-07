<!-- translated-from: docs/ja/reference/functions/system.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# Time, Environment and Implementation

Functions for time, queries about the runtime environment, implementation tools, parsing and
evaluating text, docstrings, and macros.

## 1. Time

| Name | Form | Type | Description |
|---|---|---|---|
| `universal-time` | — | `defstruct` | Two fields: `day` (days since 1900-01-01) and `second` (the second within that day, 0..86399) |
| `internal-time` | — | `defstruct` | Two fields: `second` and `microsecond` (within that second, 0..999999) |
| `get-universal-time` | `(get-universal-time)` | `()→universal-time` | The time since CL's epoch (1900-01-01 UTC) |
| `get-internal-real-time` | `(get-internal-real-time)` | `()→internal-time` | Elapsed time relative to the process |
| `get-internal-run-time` | `(get-internal-run-time)` | `()→internal-time` | The **CPU time** this process has used (user plus system) |
| `internal-time-seconds` | `(internal-time-seconds it)` | `internal-time→f64` | As a number of seconds. The form for reporting the difference between two readings |
| `internal-time-units-per-second` | — | `int` | `1000000` (microseconds), the unit of the `microsecond` field. As in CL, the value is the implementation's choice |
| `time` | `(time form)` | Macro | Runs `form`, prints the real time and the CPU time on one line each, and returns the value of `form` as it is |

Real time and CPU time tell you different things. For work that mostly waits on I/O, the two differ
widely, and that difference is exactly what you want to know, so `time` shows both.

`sleep`, which stops a task, is in [Tasks and Channels](concurrency.md#3-yield--sleep--giving-way).

## 2. Decoding and encoding dates

| Name | Form | Type | Description |
|---|---|---|---|
| `decoded-time` | — | `defstruct` | **Nine fields**: `second` / `minute` / `hour` / `date` / `month` / `year` / `day-of-week` / `daylight-p` / `zone`. CL's nine return values as one struct (there are no multiple values) |
| `decode-universal-time` | `(decode-universal-time ut &optional zone)` | `(universal-time,int)→decoded-time` | Universal time into calendar components. `zone` is hours west of Greenwich (the same direction as CL). **Left out, it is local time** (as in CL) |
| `encode-universal-time` | `(encode-universal-time sec min hour date month year &optional zone)` | `(int×6,int)→universal-time` | The reverse. Without `zone`, the arguments are read as **local time** |
| `get-decoded-time` | `(get-decoded-time)` | `()→decoded-time` | Now, decoded in local time |
| `timezone-offset-seconds` | `(timezone-offset-seconds day second)` | `(int,int)→Option<int>` | The local time's offset west of Greenwich, in **seconds**, at that universal time |
| `timezone-daylight-p` | `(timezone-daylight-p day second)` | `(int,int)→Option<bool>` | Whether daylight saving time was in effect at that universal time |

As in CL, for `day-of-week` **0 is Monday and 6 is Sunday**.

**Without `zone`, local time is used**, as in CL. The local offset is asked of the OS, so the result
depends on where the machine is. **Giving an explicit zone makes it deterministic**, and `0` is UTC.

The unit of `zone` is, as in CL, "hours west of Greenwich", so UTC+9 reads as `-9`. However, **the
argument is an integer and the `zone` field of the result is an `f64`**. Real offsets are not always
whole hours (India is +5:30, Nepal +5:45), and rounding the reported value would silently tell a lie.
A zone you write by hand is a whole number of hours, so the argument is `int`.

When `zone` is given, `daylight-p` is `false` and `zone` is exactly the value given, as CL specifies
(*If a time-zone is supplied, daylight saving time information is ignored*).
Reading a time inside daylight saving time with `zone` omitted gives `daylight-p` `true` and a `zone` that is the standard offset, without daylight saving (as in CL: New York is `5.0` in July too).

A local time that falls inside a daylight saving transition is not unique to begin with, and CL does
not say which to take. `encode-universal-time` returns one of the two answers for such a time.

### 2.1 Dates and times as text

Functions of `std::time`. They write a date and time as text, and read RFC 3339 text (`2026-11-29T10:00:00Z`).

```lisp
(use std::time::format-time std::time::format-rfc3339 std::time::parse-rfc3339)

(let ((dt (decode-universal-time (encode-universal-time 0 30 10 29 11 2026 0) -9)))
  (println "~a" (format-rfc3339 dt))                  ; 2026-11-29T19:30:00+09:00
  (println "~a" (format-time dt "%Y/%m/%d %H:%M")))   ; 2026/11/29 19:30

(match (parse-rfc3339 "2026-11-29T19:30:00+09:00")
  ((Ok ut) (println "~a" (format-rfc3339 (decode-universal-time ut 0))))   ; 2026-11-29T10:30:00Z
  ((Err e) (println "~a" (message e))))
```

| Name | Form | Type | Description |
|---|---|---|---|
| `format-time` | `(format-time dt fmt)` | `(decoded-time,string)→string` | `fmt` with each directive replaced by a part of `dt`. The directives are in the table below |
| `format-rfc3339` | `(format-rfc3339 dt)` | `(decoded-time)→string` | The RFC 3339 form. It ends in `Z` when the offset is 0, and in an offset such as `+09:00` otherwise |
| `parse-rfc3339` | `(parse-rfc3339 s)` | `(string)→Result<universal-time,TimeParseError>` | The instant an RFC 3339 text names. The offset is taken in, giving a universal time |
| `TimeParseError` | — | `defenum` | The `Err` of `parse-rfc3339`. Implements `Error` |

The directives of `format-time`:

| Directive | Meaning | Example |
|---|---|---|
| `%Y` | Year (4 digits) | `2026` |
| `%m` | Month (2 digits) | `11` |
| `%d` | Day (2 digits) | `29` |
| `%H` | Hour (2 digits, 0 to 23) | `19` |
| `%M` | Minute (2 digits) | `30` |
| `%S` | Second (2 digits) | `00` |
| `%j` | Day of the year (3 digits; January 1 is `001`) | `333` |
| `%a` | Abbreviated weekday | `Sun` |
| `%b` | Abbreviated month | `Nov` |
| `%z` | Offset | `+0900` |
| `%:z` | Offset with a colon | `+09:00` |
| `%%` | A `%` itself | `%` |

Any other directive panics (a format is the mistake of whoever wrote it, not input at run time). The weekday
and month names are English abbreviations only, the same in every language.

The offset is the one `dt` has (the `zone` given to `decode-universal-time`; local time when it is omitted).

`parse-rfc3339` accepts `year-month-dayThour:minute:second` followed by `Z` or an offset `+hours:minutes`/
`-hours:minutes`. `T` may also be `t` or a space, and `Z` may be `z`. A fraction after the seconds (`.25`) is read
and dropped (a universal time counts whole seconds). A date that does not exist (`2023-02-29`), an hour, minute or
second out of range, a leap second (`60`), and a time before 1900-01-01T00:00:00Z are an `Err`. An error's message
includes the column (counted from 1).

## 3. The runtime environment

| Name | Form | Type | Description |
|---|---|---|---|
| `command-line-args` | `(command-line-args)` | `()→Vector<string>` | The command line. **Element 0 is the program name** |
| `getenv` | `(getenv name)` | `string→Option<string>` | An environment variable. `None` if unset or not UTF-8 |
| `home-directory` | `(home-directory)` | `()→Option<string>` | `$HOME`. The basis of `user-homedir-pathname` ([Pathnames](streams-files.md#92-functions)) |
| `lisp-implementation-type` | `(lisp-implementation-type)` | `()→string` | `"typelisp"` |
| `lisp-implementation-version` | `(lisp-implementation-version)` | `()→string` | The implementation's version |
| `machine-type` | `(machine-type)` | `()→string` | The CPU architecture (`x86_64` / `aarch64` …). The value of the **build target** |
| `machine-instance` | `(machine-instance)` | `()→Option<string>` | The host name |
| `machine-version` | `(machine-version)` | `()→Option<string>` | The name of the hardware **running now** (`Apple M1` / `Intel(R) Xeon(R) …`). `None` where it cannot be determined |
| `software-type` | `(software-type)` | `()→string` | The OS (`macos` / `linux` …) |
| `software-version` | `(software-version)` | `()→Option<string>` | The OS release (`uname -r`, for example `24.6.0`) |
| `short-site-name` | `(short-site-name)` | `()→Option<string>` | A short name for the installation site. **Always `None`** |
| `long-site-name` | `(long-site-name)` | `()→Option<string>` | Likewise, a long name. **Always `None`** |

The ones returning `Option` are items for which CL allows `NIL` (*or nil if no such name can be
determined*). POSIX has no place to record site names, so they are always `None`; SBCL returns the
same. Note the difference between `machine-type` and `machine-version`: the former is the architecture
this binary was **built** for, the latter is the chip **running** it now.

Element 0 of `command-line-args` is the script's path for `typl script.typl a b`, and the executable
itself for an AOT executable run as `./prog a b`. **Either way of running it reads the same arguments
at the same indexes** (`typl` removes its own name and options such as `--heap-cells` before passing
them on).

## 4. Asking the user

| Name | Form | Type | Description |
|---|---|---|---|
| `y-or-n-p` | `(y-or-n-p question)` | `string→bool` | Takes a single `y` / `n`. Asks again until it gets one |
| `yes-or-no-p` | `(yes-or-no-p question)` | `string→bool` | Makes the user spell out `yes` / `no`. For questions where a mistake is costly |

Both read from `*standard-input*`. Only the end of input stops the re-asking, and then the result is
`false`.

## 5. Implementation tools (CLHS 25.2)

The layer where the implementation answers questions about itself. `heap-info` / `room` / `dribble`
are ordinary functions; `trace` / `untrace` / `step` / `disassemble` / `ed` are **special forms**
(`trace` / `untrace` / `disassemble` / `ed` take the *name* of a definition, and `step` a *form*, all
unevaluated).

| Name | Form | Type | Description |
|---|---|---|---|
| `heap-info` | `(heap-info)` | `()→heap-info` | The current state of the heap as a struct. The same numbers `room` prints |
| `room` | `(room &optional verbose)` | `(bool)→()` | Reports `heap-info` to `*standard-output*`. `(room true)` gives more detail |
| `dribble` | `(dribble &optional path)` | `(string)→Result<(),FileError>` | Starts recording the session's output to `path` / stops recording when called without an argument |
| `trace` | `(trace name...)` | `Sexpr` | Reports calls of the named definitions to `*trace-output*`. Returns the list of names being traced now |
| `untrace` | `(untrace name...)` | `Sexpr` | Stops reporting. **With no arguments, removes all** |
| `step` | `(step form)` | The type of `form` | Evaluates `form`, stopping at each call to ask |
| `disassemble` | `(disassemble name [llvm])` | `()` | Prints what that definition becomes. The host machine code by default, LLVM IR with `true` |
| `ed` | `(ed)` / `(ed name)` / `(ed "path")` | `Result<(),FileError>` | Starts `$VISUAL` / `$EDITOR`. Given a name, it opens the line where that definition is written |

`trace`/`untrace`/`step`/`disassemble` are interpreter-only, and functions that call them cannot be
compiled ([Syntax Reference chapter 10](../syntax.md#10-compilation)).

### 5.1 Fields of `heap-info`

| Field | Type | Contents |
|---|---|---|
| `capacity` / `live` / `free` | `int` | The whole cons arena and its breakdown. Always `live + free = capacity` |
| `symbols` / `strings` / `boxes` | `int` | The current counts of the heap's three other kinds of object |
| `gc-count` | `int` | The number of collections since the implementation started |
| `growable` | `bool` | Whether the arena can still grow |

The fields are all `int` (except `growable`). The growth limit (see the description of
`typl --heap-cells`) is not reported, because what a reader wants to know is whether it can still grow
(`growable`).

### 5.2 What `trace` / `step` can and cannot see

- **Definitions with compiled bodies are visible too, from call sites being interpreted.**
- **Call sites *inside* compiled code are not visible.** Tracing a name that has a compiled body adds a
  one-line note saying so. The same limitation SBCL describes for local calls.
- **Calls through closure values (`funcall`/`apply`) are not visible.** Closures have no names.
- **Generic definitions are not covered.** A copy for each type is made at each place of use, so there
  is no single body to name (the same reason, and the same wording, as when `compile` refuses).

The commands of `step` are `s` (step into this call; an empty line does the same), `n` (skip this
call), `c` (stop asking from here on) and `q` (abort). **If standard input is not a terminal, `step`
just evaluates `form`**: a degenerate behavior CLHS explicitly allows, so that scripts and tests do not
hang on a prompt no one can answer.

The `$VISUAL` / `$EDITOR` of `ed` is split at whitespace, so `EDITOR="code -w"` works. If neither is
set, the result is `Err`: it does not guess `vi`. The line number is passed first, in the form `+N`.

`dribble` records all three ways the session's output leaves the process: what
`print`/`println`/`format` write, what is written to streams connected to standard output, and the
lines typed into the REPL along with the values the REPL prints back.

## 6. Parsing and evaluation

All of these handle text and data from run time (which the program itself does not control), so on
failure they return the `Err` of a `Result` rather than panicking. The error types are concrete types
per operation ([Error types](option-result.md#3-error-types-and-the-error-trait)).

| Name | Form | Type | Description |
|---|---|---|---|
| `parse-int` | `(parse-int s &key radix junk-allowed)` | `string→Result<int,ParseIntError>` | CL's `parse-integer`. Skips leading and trailing whitespace (the same set as `trim`), reads at most one sign `+`/`-`, then digits in base `radix` (default 10, 2 to 36; digits above 10 in either case). There is no limit on the number of digits (`int`). Any other characters left over give `Err`. With `:junk-allowed true`, it stops at the first non-digit and ignores the rest, but gives `Err` if there is not a single digit (corresponding to CL's `nil`). It does not return CL's second value (the position where reading ended). A `radix` out of range panics (a mistake by the caller, not in the text) |
| `parse-float` | `(parse-float s)` | `string→Result<f64,ParseFloatError>` | A floating-point number. Also accepts `inf`/`nan` |
| `read` | `(read s)` | `string→Result<Option<Sexpr>,ReadError>` | Reads one `Sexpr` from `s` (with the same reader that reads source code). Unbalanced parentheses, unterminated strings and the like give `Err`. Reading from a stream is `read-sexpr` ([Streams](streams-files.md#6-generic-functions-and-file-operations)). `#.` is evaluated only while `*read-eval*` is `true`; by default it gives `Err`. |
| `read-from-string` | `(read-from-string s [start])` | `(string,int)→Result<cons-cell<Option<Sexpr>,int>,ReadError>` | `read` plus **the position where reading ended**. `(car r)` is the value and `(cdr r)` the position of the next character to read. `start` defaults to 0 |
| `read-from-string-preserving-whitespace` | Same as above | Same as above | The same, but does not consume the whitespace that ended the datum. The difference shows in the returned position |
| `read-data` | `(read-data s)` | `string→Result<Option<Sexpr>,ReadError>` | Reads one datum from `s`. Only the standard syntax is read: neither `#.` nor reader macros (those registered with `set-macro-character` and the like) are used. `#.` gives `Err` whatever `*read-eval*` says. It runs nothing, so it is the one to read text that comes from outside. It lives in `std::reader`: `(use std::reader::read-data)` |
| `eval` | `(eval form)` | `Option<Sexpr>→Result<Option<Sexpr>,EvalError>` | Type-checks `form` at run time and evaluates it. Follows CL's `eval` |

CL returns **two values** (the value and the position) from `read-from-string`, but this language has no
multiple values, so it returns one `cons-cell`. Having the position makes reading a string one datum at
a time a loop rather than a rescan:

```lisp
(let ((s "1 2 3") (i 0) (going true))
  (while going
    (match (read-from-string s i)
      ((Ok p) (progn (println "~s" (car p)) (setf i (cdr p))
                     (if (>= i (length s)) (progn (setf going false) ()) ()) ()))
      ((Err e) (progn (setf going false) ())))))
```

The difference made by `preserving-whitespace` is **one whitespace character**: CL's `read` consumes
the whitespace that ended the datum, and `read-preserving-whitespace` leaves it. `(read-from-string "12 34")`
returns position 3, and the preserving version returns 2.

The number syntax the reader accepts is in [Syntax Reference chapter 1](../syntax.md#1-lexical-elements).
What `*print-radix*` ([Printing](printing.md#62-base-and-readability)) prints can be read back as it
is. There is no CL `*read-base*`.

### 6.1 What `eval` means

It follows CLHS `eval`: it evaluates in **the current global environment** (global functions,
variables, types and macros, including definitions added at run time) and in **the null lexical
environment** (the local bindings of the caller's `let`/`lambda` are not visible). Both expressions and
definitions (`defun`/`defvar`/`defstruct`/`defenum`/`defmacro`) can be evaluated, and definitions are
registered in the global environment immediately and permanently.

```lisp
(eval (unwrap (read "(+ 40 2)")))                 ; => (Ok 42)
(defvar (x i32) 10)
(eval (unwrap (read "(+ x 5)")))                  ; => (Ok 15)  ; the global x is visible
(eval (unwrap (read "(defun sq ((n i32)) i32 (* n n))")))  ; => (Ok sq)  ; returns the defined name
(eval (unwrap (read "(sq 9)")))                   ; => (Ok 81)  ; the definition just made is visible
```

- **Return value**: for an expression, the result as an `Option<Sexpr>`; for a definition, the symbol of
  the defined name (as in CL). To use the result, take the `Sexpr` apart with `match`
  (`(Int n)`/`(Str s)`/…).
- **Differences due to static types (important)**: CL returns the actual value of the result, but in
  this language the return type can only be uniformly `Result<Option<Sexpr>,EvalError>`. Also, **code
  written statically cannot refer ahead to names that `eval` defines at run time**: a `(sq 9)` written
  directly in a file is checked before the `eval` that defines `sq` runs, and is "undefined". However,
  **later `eval`s can see it** (their type check runs at run time, after the definition). The REPL checks
  and runs one line at a time, so a name defined with `eval` can be called directly from the next line.
- **Errors**: type errors and syntax errors return `Err` (they do not panic). **Run-time panics** in the
  evaluated code (division by zero and so on) propagate as they would from code written directly. The
  cleanup of any `unwind-protect` in between runs
  ([Syntax Reference chapter 8](../syntax.md#8-non-local-exits-catch--throw--unwind-protect)).
- **Namespace**: when run by `typl file.typl` and inside an AOT executable, `eval` evaluates in the
  namespace of the script's module (the script's own globals are visible). The REPL evaluates in the
  root namespace.
- **Compilation**: both `read` and `eval` can be compiled. How they are handled in AOT executables, and
  the consequences (forms passed to eval are interpreted), are in
  [Syntax Reference 10.2](../syntax.md#102-eval-in-aot-executables).

## 7. Docstrings / `documentation`

`defun`/methods in `impl`/`defmacro`/`defvar`/`defconstant`/`defstruct`/`defenum`/
`deftype`/`deftrait` can carry docstrings. The position follows CL's rule for each:

| Form | Position of the docstring |
|---|---|
| `defun` / methods in `impl` / `defmacro` | At the start of the body (after the return type and the `:where` clause). Only when at least one body form follows; a lone string stays the return value |
| `defvar` / `defconstant` | **After** the initial value: `(defvar (name Type) value "doc")` |
| `defstruct` / `defenum` | **Right after** the name, before the fields/variants |
| `deftype` | **Right after** the name, before the type: `(deftype meters "doc" i32)` |
| `deftrait` | Right after the supertrait list, before the items. One for the whole trait. **Methods with a default implementation** can put their own docstring right before their body |

| Name | Form | Type | Description |
|---|---|---|---|
| `documentation` | `(documentation name)` | (special form; `name` is a bare symbol or `Type::method`)→`Option<string>` | Returns the docstring of `name` |

Like `quote`/`compile`, `documentation` is a special form (it reads `name` as an unevaluated name).
Unlike CL's `(documentation 'name 'function)`, it takes no type argument; instead it resolves a bare
name in the order **variable → function → type → trait → macro** (the same priority as for a bare
identifier evaluated as an expression). The `Type::method` form looks up the docstring of an associated
or static method.

```lisp
(defun square ((n i32)) i32
  "Returns n squared."
  (* n n))

(unwrap-or (documentation square) "no docs")   ; => "Returns n squared."

(defstruct point
  "A 2D point."
  (x i32)
  (y i32))

(unwrap-or (documentation point) "no docs")    ; => "A 2D point."
```

**The value is decided at check time**: if the name does not resolve to any definition, it is a
check-time error (like referring to an undefined variable). If it resolves but there is no docstring,
the result is `Option::None`.

**Not covered**:

- `(setf documentation)` (changing a docstring at run time) does not exist.
- Module-qualified free names (`mod::name`; `Type::method` is supported) are not supported.
- A method declaration in a `deftrait` **without a body** cannot have a docstring. A trailing string
  literal would itself be the body (the return value) of a default implementation, so there is no way
  to tell the two apart.

The hover of the language server (`typl-lsp`) shows docstrings too.

## 8. Macros

How to define macros is in [Syntax Reference 3.14](../syntax.md#314-defmacro--macro-definitions).

| Name | Form | Type | Description |
|---|---|---|---|
| `gensym` | `(gensym)` / `(gensym prefix)` | `(&optional string)→symbol` | A new symbol. Its name is `" <prefix><n>"`, where `n` is `*gensym-counter*`. A leading space cannot be written in source, so the generated bindings never clash with written names |
| `*gensym-counter*` | Variable | `int` | The number `gensym` uses next. As in CL, it can be read and set |
| `macroexpand-1` | `(macroexpand-1 form)` / `(macroexpand-1 form env)` | `(Option<Sexpr> &optional Environment)→Result<Option<Sexpr>,EvalError>` | Expands a macro call or a symbol macro one step. `None` means "neither" |
| `macroexpand` | `(macroexpand form)` / `(macroexpand form env)` | `(Option<Sexpr> &optional Environment)→Result<Option<Sexpr>,EvalError>` | Repeats until it is neither |
| `define-symbol-macro` | `(define-symbol-macro name expansion)` | definition form | A global symbol macro. See below |

`macroexpand-1` returns an `Option`. CL reports "whether it expanded" as a second return value, but
there are no multiple values, so `None` plays that role. **A macro that expands into a call of itself
can never be confused with a non-macro.** One step of expansion is the same one the type checker uses,
so what the program sees and what the checker saw never diverge.

```lisp
(defmacro twice (x) `(+ ,x ,x))
(macroexpand-1 '(twice 5))   ; => (Ok (+ 5 5))
(macroexpand-1 '(+ 1 2))     ; => (Ok ())      ; none shows as the empty list (Option<Sexpr> is transparent)
(macroexpand '(when true 1)) ; => (Ok (if true (progn 1 ()) ()))
```

Without `env`, only the module's definitions are seen (CL's null lexical environment). Given the
environment a macro body received through `&environment` ([Syntax Reference
3.14](../syntax.md#314-defmacro--macro-definitions)), the `macrolet` macros and `symbol-macrolet`
symbol macros around that macro call are expanded too. A local variable around the call hides a
global macro of the same name.

```lisp
(defmacro expanded (form &environment env)
  (match (macroexpand form env)
    ((Ok e) `(quote ,e))
    ((Err _) ''error)))

(macrolet ((sq (x) `(* ,x ,x)))
  (expanded (sq 4)))                 ; => (* 4 4)
(symbol-macrolet ((head (car q)))
  (expanded head))                   ; => (car q)
```

The environment's type is `std::eval::Environment`. The value is usable only while the macro that
received it is running (as in CL); passed later, the result is an `Err`.

`define-symbol-macro` defines a global symbol macro (the global counterpart of `symbol-macrolet`).
The name is replaced by the expansion where it is written, and `setf` writes to the expansion too.
The name is in the same namespace as functions, global variables and macros; with `pub` it can be
used from outside the module as `mm::name`. A local variable binding hides a symbol macro of the
same name. The expansion is checked where the name is written, so it may contain names that do not
exist yet when the definition is made.

```lisp
(defvar (counter int) 0)
(define-symbol-macro c counter)
(setf c 5)                           ; counter becomes 5
(+ c 1)                              ; => 6
(let ((c 1)) c)                      ; => 1
(macroexpand-1 'c)                   ; => (Ok counter)
```

What CL has and this language does not: `eval-when` (`:compile-toplevel`/`:load-toplevel`/`:execute`
always coincide, so there is no distinction to choose), `define-compiler-macro`, `load-time-value`,
`make-symbol`/`copy-symbol`/`gentemp` (uninterned symbols; bindings are looked up by name, so there
would be nothing to gain).

## 9. Local macro bindings (`macrolet` / `symbol-macrolet`)

Both are special forms that bind **names that are not values** lexically. Nothing remains at run time:
what gets compiled is the expanded form of the body.

```lisp
(macrolet ((twice (x) `(+ ,x ,x)))
  (twice 21))                       ; => 42

(let ((v (the Vector<i32> (Vector::new))))
  (progn (push v 7)
    (symbol-macrolet ((head (get v 0)))
      (progn (setf head 42) head))))  ; => 42
```

- A `macrolet` binding hides a global macro of the same name **only during the body**. The lambda list is
  the same as for `defmacro` (`&optional`/`&rest`/`&key`).
- **Siblings of the same `macrolet` cannot see each other from their *bodies*** (as in CL; this is the
  difference from `labels`). Expansions are checked at the place of use, so `earlier` expanding into
  `(later ...)` works: both are visible at that place.
- A `symbol-macrolet` name enters the environment as an ordinary binding. So an inner `let` hides the
  same name, and an outer variable is hidden: CL's rules come out as they are.
- **`setf` writes to the expansion.** `(setf head 42)` is `(setf (get v 0) 42)`.
- Expansions are checked in **the environment of the place of use** (not the place of binding).

## 10. Other

| Name | Form | Type | Description |
|---|---|---|---|
| `assert` | `(assert test)` / `(assert test msg)` | `(bool[,string])→()` | Panics if false. Without a message, `assertion failed: <the test as written>` (it is a macro, so it can name the expression itself). CL's restarts do not exist in this language |
| `assert-equal` | `(assert-equal left right)` / `(assert-equal left right msg)` | `(T,T[,string])→()`, where `T` implements `Equal` and `print-object` | Panics if the two are not equal by `equal`, printing both sides (two lines, `  left: ...` / ` right: ...`). The first line is `assertion failed: <the expression as written>` without a message, and `msg` with one. Used mainly inside `#[test]` functions ([Syntax](../syntax.md)). Rust's `assert_eq!` |
| `warn` | `(warn control args...)` | `(string,...)→()` | Writes one line prefixed with `WARNING: ` to `*error-output*` and **continues**. A way to report something without returning a `Result` and without ending the program |
| `dlet` | `(dlet ((*var* val)...) body...)` | — | Replaces globals only during `body` and restores them on the way out. CL writes this as `let`, but `let` in this language always binds lexically, hence the separate name (the same role as the Emacs Lisp macro of the same name). Restores them however the body is left: normal completion, `throw`, `panic`, `break`/`return`. **Not a per-task binding** |
| `with-standard-io-syntax` | `(with-standard-io-syntax body...)` | — | Runs `body` with every printer control variable at its standard value and `*read-eval*` set to `false` ([Printing](printing.md#6-controlling-how-much-is-printed)) |
| `exit` | `(exit code)` | `int→!` | Ends the process |
| `dump` | `(dump path)` | `string→bool` | Writes the current environment (type information plus compiled bodies) to one file. `typl --image <path>` starts again from it. Interpreter-only ([Syntax Reference 10.1](../syntax.md#101-dumps)) |

## 11. Microcontroller interrupts (`std::board`)

Bring them in with a `use`, as in `(use std::board::enable-interrupt)`. How to write an interrupt handler is in [syntax reference 3.17](../syntax.md#317-interruptn--exceptionname--interrupt-handlers).

| Name | Form | Type | Description |
|---|---|---|---|
| `enable-interrupt` | `(enable-interrupt n)` | `int→()` | Makes the peripheral interrupt `n` (0 to 239) come. Off a microcontroller, a runtime error (a compile error under `typl -c`) |
| `disable-interrupt` | `(disable-interrupt n)` | `int→()` | Makes interrupt `n` stop coming. Off a microcontroller, as for `enable-interrupt` |

## 12. Debugging (`std::dbg`)

Bring it in with a `use`, as in `(use std::dbg::llvm-size-of)`.

| Name | Form | Type | Description |
|---|---|---|---|
| `llvm-size-of` | `(llvm-size-of expr)` | `A→u32` | How many bytes compiled code holds the value of `expr` in. LLVM counts the size of the LLVM type the compiler gave the value, for the target the code runs on. `expr` is evaluated. Run by the interpreter, a runtime error |

`size-of-val` answers the size the type decides, and `llvm-size-of` the size compiled code actually uses. When the two differ, the compiler has the value's width wrong.

```lisp
(use std::dbg::llvm-size-of)
(defun widths ((x i8)) ()
  (println "~a ~a ~a" (llvm-size-of x) (llvm-size-of (as u32 x)) (llvm-size-of (< x 0))))
(compile widths)
(widths 1)                          ; prints 1 4 1
```

A value in the heap (a `string`, a `defstruct` type and so on) and an `int` take one word, which stands for where the value is or for the value itself.
