<!-- translated-from: docs/ja/reference/functions/option-result.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Option, Result und Fehlertypen

## 1. `Option<T>` / `Result<T,E>`

Konstruktoren: `Option<T>` hat `(Some T)` / `None`. `Result<T,E>` hat `(Ok T)` / `(Err E)`. `E` kann ein
beliebiger Typ sein: Die eingebauten konkreten Fehlertypen und selbst geschriebene Typen mit
`defstruct`/`defenum` passen gleichermaßen dorthin (Kapitel 3).

| Name | Form | Option | Result | Beschreibung |
|---|---|---|---|---|
| `unwrap` | `(unwrap self)` | `Option<T>→T` | `Result<T,E>→T` | Holt den Wert heraus. Panic bei `None`/`Err` |
| `unwrap-or` | `(unwrap-or self default)` | `(Option<T>,T)→T` | `(Result<T,E>,T)→T` | Der Wert oder der Standardwert |
| `is-some` | `(is-some self)` | `Option<T>→bool` | — | Ob es `Some` ist |
| `is-none` | `(is-none self)` | `Option<T>→bool` | — | Ob es `None` ist |
| `is-ok` | `(is-ok self)` | — | `Result<T,E>→bool` | Ob es `Ok` ist |
| `is-err` | `(is-err self)` | — | `Result<T,E>→bool` | Ob es `Err` ist |
| `expect` | `(expect self msg)` | `(Option<T>,string)→T` | `(Result<T,E>,string)→T` | Nimmt den Wert heraus. Bei `None`/`Err` Panic mit `msg` |
| `unwrap-or-else` | `(unwrap-or-else self f)` | `(Option<T>,fn()→T)→T` | `(Result<T,E>,fn(E)→T)→T` | Der Wert oder das Ergebnis von `f`. `f` wird nur bei `None`/`Err` aufgerufen |
| `map` | `(map self f)` | `(Option<T>,fn(T)→U)→Option<U>` | `(Result<T,E>,fn(T)→U)→Result<U,E>` | Wendet `f` auf den Inhalt von `Some`/`Ok` an |
| `map-err` | `(map-err self f)` | — | `(Result<T,E>,fn(E)→F)→Result<T,F>` | Wendet `f` auf den Inhalt von `Err` an |
| `and-then` | `(and-then self f)` | `(Option<T>,fn(T)→Option<U>)→Option<U>` | `(Result<T,E>,fn(T)→Result<U,E>)→Result<U,E>` | Bei `Some`/`Ok` wird der Inhalt an `f` übergeben und dessen Ergebnis zurückgegeben |
| `or-else` | `(or-else self f)` | `(Option<T>,fn()→Option<T>)→Option<T>` | `(Result<T,E>,fn(E)→Result<T,F>)→Result<T,F>` | Bei `None`/`Err` wird das Ergebnis von `f` zurückgegeben |
| `ok-or` | `(ok-or self e)` | `(Option<T>,E)→Result<T,E>` | — | Macht aus `(Some v)` ein `(Ok v)` und aus `None` ein `(Err e)` |

Die Konstruktoren `Some`/`None`/`Ok`/`Err` sind in jedem Modul ohne `use` als bloße Namen verwendbar.
Man kann sie auch mit dem Typnamen schreiben, etwa `Option::Some`.

Verzweigungen schreibt man ausdrücklich mit `match` oder verkettet sie mit `map`/`and-then` und den
anderen Methoden oben. Eine Syntax, die Rusts `?` entspricht, gibt es nicht.

Das `map` von `Option`/`Result` ist eine Methode und nicht dasselbe wie das `map` der
[Sequenzen](sequences.md). Es wird aufgerufen, wenn der Typ des ersten Arguments `Option`/`Result`
ist.

Das Makro `->` übergibt einen Wert der Reihe nach als erstes Argument an jede folgende Form (wie
Clojures `->`). `(-> x (f a) (g b))` wird zu `(g (f x a) b)`. Ein Name ohne Klammern, `h`, gilt als
`(h x)`. Das erste Argument einer Methode ist ihr Empfänger, daher lassen sich die Kombinatoren
direkt verketten:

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

## 2. Die Laufzeitdarstellung von `Option<T>`

Wie in Rust **erzeugt `Option<T>` normalerweise keine Box**. `Some v` ist `v` selbst, und `None` ist der Wert
der leeren Liste, ohne Speicheranforderung und ohne Indirektion. `Option<Sexpr>` (wo die leere Liste `None`
ist), `Option<int>`, `Option<string>`, `Option<my-struct>`, `Option<f64>` und `Option<(fn ...)>` haben alle
diese Form.

Eine Box wird nur verwendet, wenn sich ein Wert von `T` nicht vom Wert der leeren Liste unterscheiden lässt:

| `T` | Darstellung | Grund |
|---|---|---|
| `Option<U>` (verschachtelt) | Box | Das innere `None` wäre derselbe Wert wie das äußere `None` |
| `()` | Box | Der Wert von `()` ist der Wert der leeren Liste selbst |
| `ptr` / `c-long` / `c-ulong` | Box | Alle Bits sind Wert, es bleibt kein Platz, sie zu unterscheiden |
| Alles andere | Keine Box | — |

Die Darstellung wird allein durch den Typ bestimmt und lässt sich nicht aus einem Wert ablesen. Bei der
Ausgabe wird `(Some ...)`/`None` aus dem statischen Typ wiederhergestellt, daher gibt
`(format false "~a" opt)` `(Some 1)` aus. Es gibt zwei Einschränkungen:

- **Es kann nicht in ein `:dyn Trait` gesteckt werden** (einen Wert von `Option<int>`, für den man
  `(impl Speak Option<int> ...)` geschrieben hat, an ein `:dyn Speak` zu übergeben, ist ein Fehler).
- Ein Downcast `(the Option<T> ...)` aus einem `Sexpr` **nennt einen Konstruktor**:
  `(the Option<int> (Some x))` / `(the Option<int> (None))`. Die Form, die den ganzen Wert bindet,
  `(the Option<int> o)`, ist ein Fehler.

## 3. Fehlertypen und der Trait `Error`

Nach dem Vorbild von Rusts `std::error::Error` ist **`Error` kein Typ, sondern ein Trait**. Die konkreten Typen,
die Fehler darstellen, sind für jeden Zweck eigene, und jeder implementiert `Error`.

| Typ | Erzeugt von |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | Datei- und Stream-Operationen ([Streams und Dateien](streams-files.md)) |
| `NetError` | Netzwerkoperationen ([Netzwerk](network.md)) |
| `RegexError` | `Regex::new` ([Reguläre Ausdrücke](regex.md)) |
| `ProcessError` | Starten eines externen Prozesses ([Externe Prozesse](process.md)) |
| `JsonError` | `Json::parse` / `read-json` / `from-json` ([JSON](json.md)) |
| `TimeParseError` | `parse-rfc3339` ([Datum und Uhrzeit als Text](system.md#21-datum-und-uhrzeit-als-text)) |
| `Base64Error` | `base64-decode` ([Base64](encoding.md)) |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve` ([HTTP](http.md)) |
| `SimpleError` | `(SimpleError::new msg)` / `(simple-error msg)`. CLs `simple-error`: die Standardwahl, wenn man nur sagen will, was passiert ist |
| `WrappedError` | `(wrap-error msg cause)`. Ein Typ, der sowohl die eigene Meldung als auch die Ursache trägt; deshalb hat der Trait `Error` `source` |

`ParseIntError` bis `HttpError` sind jeweils „ein Enum mit einer einzigen Variante, die eine Meldungszeichenkette
hält“, und Typname und Variantenname sind gleich (`(match e ((ParseIntError m) m))`, erzeugt mit
`(ParseIntError::ParseIntError "...")`). An ihnen ist nichts Besonderes: Sie werden genauso behandelt wie
eigene Fehlertypen, die man mit `(defstruct my-err (...))` / `(defenum my-err ...)` schreibt.

| Name | Form | Typ | Beschreibung |
|---|---|---|---|
| `message` | `(message e)` | `Self→string` | Die Fehlermeldung (eine Methode des Traits `Error`) |
| `source` | `(source e)` | `Self→Option<:dyn Error>` | Die Ursache, die dieser Fehler umhüllt, oder `None`, wenn es keine gibt (Rusts `Error::source`) |
| `as-dyn-error` | `(as-dyn-error r)` | `Result<T,E>→Result<T,:dyn Error>` (`E` implementiert `Error`) | Weitet einen konkreten Fehlertyp zum Trait-Objekt |
| `describe-error` | `(describe-error e)` | `E→string` (`E` implementiert `Error`) | Die Meldung und die Kette der Ursachen, die man durch Verfolgen von `source` findet, eine Ursache pro Zeile. In CL gibt es kein Gegenstück (Rusts „caused by“) |

Implementiert man `Error` für den eigenen Fehlertyp, lässt er sich **genauso** behandeln wie die eingebauten
Fehler:

```lisp
(use std::num::ParseIntError)
(defstruct io-err (path string))
(impl Error io-err
  (defmethod message (self) string (append "io failed: " self::path))
  (defmethod source (self) Option<:dyn Error> (Option::None)))

(defun open-it ((p string)) Result<i32, io-err>          ; der konkrete Typ kommt unverändert in E
  (if (equal p "") (Result::Err (make-instance 'io-err :path "<empty>")) (Result::Ok 3)))

(defun describe ((e :dyn Error)) string (message e))     ; jede Art einheitlich behandeln
(describe (make-instance 'io-err :path "/etc/app.conf"))
(describe (ParseIntError::ParseIntError "boom"))
```

Um mehrere Fehlertypen in einem `Result` zu sammeln, verwendet man `Result<T, :dyn Error>` (entspricht Rusts
`Box<dyn Error>`) und weitet konkrete Fehler mit `as-dyn-error`. Da es kein `?` gibt, schreibt man diese
Umwandlung ausdrücklich:

```lisp
(use std::error::as-dyn-error std::num::parse-int)
(defun run ((s string)) Result<i32, :dyn Error>
  (match (as-dyn-error (parse-int s))            ; ParseIntError -> :dyn Error
    ((Ok n) (as-dyn-error (open-it (if (= n 0) "" "f"))))   ; io-err -> :dyn Error
    ((Err e) (Result::Err e))))
```

**Typen und Traits teilen sich einen Namensraum** (wie in Rust). Innerhalb eines Moduls können ein
`defstruct`/`defenum` und ein Trait nicht denselben Namen haben, und einen Trait-Namen an eine Typstelle zu
schreiben, wird als „`error` is a trait, not a type — write `:dyn error`“ gemeldet.

Nicht behebbare Fehlschläge werden mit `panic` ausgedrückt. Zu `panic` und `catch`/`throw` siehe die
[Syntaxreferenz](../syntax.md#8-nichtlokale-ausgänge-catch--throw--unwind-protect); zu den Grundsätzen der
Fehlerbehandlung siehe [Kapitel 9 derselben](../syntax.md#9-grundsätze-der-fehlerbehandlung).
