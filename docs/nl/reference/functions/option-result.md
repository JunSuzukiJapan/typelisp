<!-- translated-from: docs/ja/reference/functions/option-result.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Option, Result en foutentypes

## 1. `Option<T>` / `Result<T,E>`

Constructors: `Option<T>` heeft `(Some T)` / `None`. `Result<T,E>` heeft `(Ok T)` / `(Err E)`. `E` kan
elk type zijn: de ingebouwde concrete foutentypes, en types die je zelf met `defstruct`/`defenum`
schrijft, passen er net zo goed (hoofdstuk 3).

| Naam | Vorm | Option | Result | Beschrijving |
|---|---|---|---|---|
| `unwrap` | `(unwrap self)` | `Option<T>→T` | `Result<T,E>→T` | Haalt de waarde eruit. Geeft een panic bij `None`/`Err` |
| `unwrap-or` | `(unwrap-or self default)` | `(Option<T>,T)→T` | `(Result<T,E>,T)→T` | De waarde, of de standaardwaarde |
| `is-some` | `(is-some self)` | `Option<T>→bool` | — | Of het `Some` is |
| `is-none` | `(is-none self)` | `Option<T>→bool` | — | Of het `None` is |
| `is-ok` | `(is-ok self)` | — | `Result<T,E>→bool` | Of het `Ok` is |
| `is-err` | `(is-err self)` | — | `Result<T,E>→bool` | Of het `Err` is |
| `expect` | `(expect self msg)` | `(Option<T>,string)→T` | `(Result<T,E>,string)→T` | Haalt de waarde eruit. Bij `None`/`Err` een panic met `msg` |
| `unwrap-or-else` | `(unwrap-or-else self f)` | `(Option<T>,fn()→T)→T` | `(Result<T,E>,fn(E)→T)→T` | De waarde, of het resultaat van `f`. `f` wordt alleen bij `None`/`Err` aangeroepen |
| `map` | `(map self f)` | `(Option<T>,fn(T)→U)→Option<U>` | `(Result<T,E>,fn(T)→U)→Result<U,E>` | Past `f` toe op de inhoud van `Some`/`Ok` |
| `map-err` | `(map-err self f)` | — | `(Result<T,E>,fn(E)→F)→Result<T,F>` | Past `f` toe op de inhoud van `Err` |
| `and-then` | `(and-then self f)` | `(Option<T>,fn(T)→Option<U>)→Option<U>` | `(Result<T,E>,fn(T)→Result<U,E>)→Result<U,E>` | Geeft bij `Some`/`Ok` de inhoud aan `f` en levert het resultaat daarvan op |
| `or-else` | `(or-else self f)` | `(Option<T>,fn()→Option<T>)→Option<T>` | `(Result<T,E>,fn(E)→Result<T,F>)→Result<T,F>` | Levert bij `None`/`Err` het resultaat van `f` op |
| `ok-or` | `(ok-or self e)` | `(Option<T>,E)→Result<T,E>` | — | Maakt van `(Some v)` een `(Ok v)` en van `None` een `(Err e)` |

De constructors `Some`/`None`/`Ok`/`Err` zijn in elke module zonder `use` als kale namen te gebruiken.
Ze kunnen ook met de typenaam worden geschreven, zoals `Option::Some`.

Vertakken schrijf je expliciet met `match`, of je ketent met `map`/`and-then` en de andere
hierboven. Er is geen syntaxis die overeenkomt met Rusts `?`.

De `map` van `Option`/`Result` is een methode, los van de `map` van [sequenties](sequences.md). Die
wordt aangeroepen wanneer het type van het eerste argument `Option`/`Result` is.

De macro `->` geeft een waarde achtereenvolgens als eerste argument door aan elke volgende vorm (net
als Clojures `->`). `(-> x (f a) (g b))` wordt `(g (f x a) b)`. Een naam zonder haakjes, `h`, wordt
behandeld als `(h x)`. Het eerste argument van een methode is de ontvanger, dus de combinators
ketenen zoals ze zijn:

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

## 2. De runtime-representatie van `Option<T>`

Net als in Rust **maakt `Option<T>` meestal geen box**. `Some v` is `v` zelf en `None` is de waarde
van de lege lijst, zonder allocatie en zonder indirectie. `Option<Sexpr>` (waarbij de lege lijst
`None` is), `Option<int>`, `Option<string>`, `Option<my-struct>`, `Option<f64>` en
`Option<(fn ...)>` hebben allemaal deze vorm.

Er wordt alleen een box gebruikt wanneer een waarde van `T` niet van de waarde van de lege lijst kan
worden onderscheiden:

| `T` | Representatie | Reden |
|---|---|---|
| `Option<U>` (genest) | Box | De binnenste `None` zou dezelfde waarde zijn als de buitenste `None` |
| `()` | Box | De waarde van `()` is zelf de waarde van de lege lijst |
| `ptr` / `c-long` / `c-ulong` | Box | Alle bits zijn waarde, zodat er geen ruimte is om ze te onderscheiden |
| Al het andere | Geen box | — |

De representatie wordt door het type alleen bepaald en kan niet uit een waarde worden gelezen. Bij het
afdrukken wordt `(Some ...)`/`None` uit het statische type gereconstrueerd, dus
`(format false "~a" opt)` drukt `(Some 1)` af. Er zijn twee beperkingen:

- **Het kan niet in een `:dyn Trait` worden gezet** (een waarde van `Option<int>` waarvoor je
  `(impl Speak Option<int> ...)` schreef doorgeven aan een `:dyn Speak` is een fout).
- Een downcast `(the Option<T> ...)` vanuit een `Sexpr` **noemt een constructor**:
  `(the Option<int> (Some x))` / `(the Option<int> (None))`. De vorm die de hele waarde bindt,
  `(the Option<int> o)`, is een fout.

## 3. Foutentypes en de trait `Error`

Naar het voorbeeld van `std::error::Error` van Rust **is `Error` geen type maar een trait**. De
concrete types die fouten voorstellen zijn per doel gescheiden, en elk implementeert `Error`.

| Type | Geproduceerd door |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | Bestands- en streambewerkingen ([Streams en bestanden](streams-files.md)) |
| `NetError` | Netwerkbewerkingen ([Netwerk](network.md)) |
| `RegexError` | `Regex::new` ([Reguliere expressies](regex.md)) |
| `ProcessError` | Starten van een extern proces ([Externe processen](process.md)) |
| `JsonError` | `Json::parse` / `read-json` / `from-json` ([JSON](json.md)) |
| `TimeParseError` | `parse-rfc3339` ([Datums en tijden als tekst](system.md#21-datums-en-tijden-als-tekst)) |
| `Base64Error` | `base64-decode` ([Base64](encoding.md)) |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve` ([HTTP](http.md)) |
| `SimpleError` | `(SimpleError::new msg)` / `(simple-error msg)`. `simple-error` van CL: de standaardkeuze wanneer je alleen wilt zeggen wat er gebeurde |
| `WrappedError` | `(wrap-error msg cause)`. Een type dat zowel je eigen melding als de oorzaak draagt; het is de reden dat de trait `Error` `source` heeft |

`ParseIntError` tot en met `HttpError` zijn elk "een enum met één enkele variant die één
meldingsstring bevat", en de typenaam en de variantnaam zijn dezelfde
(`(match e ((ParseIntError m) m))`, gebouwd met `(ParseIntError::ParseIntError "...")`). Er is niets
bijzonders aan: ze worden precies zo behandeld als je eigen foutentypes die met
`(defstruct my-err (...))` / `(defenum my-err ...)` zijn geschreven.

| Naam | Vorm | Type | Beschrijving |
|---|---|---|---|
| `message` | `(message e)` | `Self→string` | De foutmelding (een methode van de trait `Error`) |
| `source` | `(source e)` | `Self→Option<:dyn Error>` | De oorzaak die deze fout omhult, of `None` als er geen is (`Error::source` van Rust) |
| `as-dyn-error` | `(as-dyn-error r)` | `Result<T,E>→Result<T,:dyn Error>` (`E` implementeert `Error`) | Verbreedt een concreet foutentype tot het trait-object |
| `describe-error` | `(describe-error e)` | `E→string` (`E` implementeert `Error`) | De melding en de keten van oorzaken die je vindt door `source` te volgen, één oorzaak per regel. CL heeft geen tegenhanger ("caused by" van Rust) |

Als je `Error` voor je eigen foutentype implementeert, kan het **op dezelfde manier** als de
ingebouwde fouten worden behandeld:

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

Om meerdere foutentypes in één `Result` te verzamelen, gebruik je `Result<T, :dyn Error>` (overeenkomend
met `Box<dyn Error>` van Rust), en verbreed je concrete fouten met `as-dyn-error`. Omdat er geen `?`
is, wordt deze conversie expliciet geschreven:

```lisp
(use std::error::as-dyn-error std::num::parse-int)
(defun run ((s string)) Result<i32, :dyn Error>
  (match (as-dyn-error (parse-int s))            ; ParseIntError -> :dyn Error
    ((Ok n) (as-dyn-error (open-it (if (= n 0) "" "f"))))   ; io-err -> :dyn Error
    ((Err e) (Result::Err e))))
```

**Types en traits delen één namespace** (zoals in Rust). Binnen één module kunnen een
`defstruct`/`defenum` en een trait niet dezelfde naam hebben, en een traitnaam op een typeplek
schrijven wordt gemeld als "`error` is a trait, not a type — write `:dyn error`".

Niet-herstelbare fouten worden met `panic` uitgedrukt. Voor `panic` en `catch`/`throw` zie de
[Syntaxreferentie](../syntax.md#8-niet-lokale-uitgangen-catch--throw--unwind-protect); voor het
foutafhandelingsbeleid zie [hoofdstuk 9 daarvan](../syntax.md#9-foutafhandelingsbeleid).
