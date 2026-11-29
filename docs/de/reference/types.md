<!-- translated-from: docs/ja/reference/types.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Typen

Die Typen, die typelisp hat, und die Standard-Traits, die jeder Typ implementiert. Wie man Typen schreibt,
steht in [Kapitel 2 der Syntaxreferenz](syntax.md#2-typen-schreiben); die Funktionen und Methoden jedes Typs
stehen unter [Eingebaute Funktionen](functions/README.md).

## 1. Primitive Typen

| Typ | Inhalt | Details |
|---|---|---|
| `int` | Eine Ganzzahl beliebiger Genauigkeit. Wird als Direktwert gehalten, solange sie in 63 Bit passt, und wird darüber hinaus automatisch zu einer Bignum. Der Standardtyp von Ganzzahlliteralen ohne Annotation | [Zahlen, Kapitel 3](functions/numbers.md#3-ganzzahlen-beliebiger-genauigkeit-int) |
| `i8` `i16` `i32` | Vorzeichenbehaftete Ganzzahlen fester Breite | [Zahlen, Kapitel 1](functions/numbers.md#1-ganzzahlen-fester-breite) |
| `u8` `u16` `u32` | Vorzeichenlose Ganzzahlen fester Breite | Wie oben |
| `f32` `f64` | Gleitkommazahlen nach IEEE 754. Dezimalliterale sind standardmäßig `f64` | [Zahlen, Kapitel 4](functions/numbers.md#4-gleitkommazahlen-f64--f32) |
| `ratio` | Eine rationale Zahl in gekürzter Form | [Zahlen, Kapitel 5](functions/numbers.md#5-rationale-zahlen-ratio) |
| `rational` | Ein `int` oder ein `ratio` (CLs rational). Der Typ von `/` auf zwei ganzen Zahlen | [Zahlen, Kapitel 5](functions/numbers.md#5-rationale-zahlen-ratio) |
| `bool` | `true` / `false` | [Zahlen, Kapitel 7](functions/numbers.md#7-wahrheitswerte) |
| `char` | Ein Unicode-Skalarwert | [Zeichen](functions/collections.md#2-zeichen-char) |
| `string` | Eine unveränderliche Zeichenkette | [Zeichenketten](functions/collections.md#1-zeichenketten-string) |
| `symbol` | Ein Symbol. Auch Schlüsselwörter (`:name`) haben diesen Typ | [Symbole](functions/sequences.md#3-symbole) |
| `()` | Der Unit-Typ. Sein Wert ist ebenfalls `()` | |
| `!` | Der Never-Typ. Der Typ von Ausdrücken, die nicht zurückkehren, wie `panic`. Kann überall stehen, wo ein beliebiger Typ erwartet wird | |
| `ptr` `c-long` `c-ulong` | Wörter, die nur dazu dienen, Werte an C zu übergeben und von C zu erhalten. Sie können nur innerhalb von `unsafe` Werte sein, und die Stellen, an denen sie vorkommen dürfen, sind begrenzt | [Zahlen, Kapitel 2](functions/numbers.md#2-rohe-wörter-an-der-c-grenze-ptr--c-long--c-ulong) |
| `random-state` | Der Zustand eines Zufallszahlengenerators | [Zahlen, Kapitel 12](functions/numbers.md#12-zufallszahlen) |

Einen 64-Bit-Ganzzahltyp gibt es nicht. Für Ganzzahlen, deren Breite keine Rolle spielt, verwendet man `int`.

## 2. Eingebaute generische Typen

| Typ | Inhalt | Details |
|---|---|---|
| `Option<T>` | Ein Wert, der da ist oder nicht. `Some` / `None` | [Option und Result](functions/option-result.md) |
| `Result<T,E>` | Erfolg oder Fehlschlag. `Ok` / `Err` | Wie oben |
| `Vector<T>` | Ein wachsendes Array | [Vector](functions/collections.md#3-vectort) |
| `HashTable<K,V>` | Eine Hashtabelle. Wie Schlüssel verglichen werden, bestimmt `:test` beim Anlegen; in einer `equal`-Tabelle muss der Schlüsseltyp `Hash` implementieren | [HashTable](functions/collections.md#4-hashtablekv) |
| `#{T0 T1 ...}` | Tupel (1 bis 12 Elemente). Elemente liest man mit `t::0` | [Syntax Kapitel 2](syntax.md#2-typen-schreiben) |
| `Task<T>` | Ein Handle auf einen Task | [Tasks](functions/concurrency.md#1-taskt--handles-auf-tasks) |
| `Thread<T>` | Ein Handle auf einen Task, der auf einem eigenen OS-Thread läuft | [Thread](functions/concurrency.md#7-threadt--eigene-os-threads) |
| `Chan<T>` | Ein Kanal | [Kanäle](functions/concurrency.md#2-chant--kanäle) |

Funktionstypen schreibt man `(fn (Argumenttypen...) Rückgabetyp)`, Trait-Objekte `:dyn Trait` und
Listentypen `(T U ...)` (derselbe Typ wie `cons-cell<T,cons-cell<U,()>>`) ([Kapitel 2 der Syntaxreferenz](syntax.md#2-typen-schreiben)).

## 3. S-Ausdrucksdaten

| Typ | Inhalt | Details |
|---|---|---|
| `Sexpr` | Ein nicht leerer S-Ausdruck. 19 Varianten: `Int`, `I8` bis `U32`, `F32`, `F64`, `Char`, `Bool`, `Sym`, `Str`, `Cons`, `Ratio`, `Path`, `Vector`, `Array`, `Tuple` | [S-Ausdrucksdaten](functions/sequences.md#2-s-ausdrucksdaten-sexpr) |
| `Option<Sexpr>` | S-Ausdrucksdaten im Allgemeinen. Die leere Liste `()` ist `None` | Wie oben |

## 4. Typen der Standardbibliothek

Typen, die die Standardbibliothek (das Prelude) mit `defstruct` / `defenum` definiert. Sie werden genauso
behandelt wie selbst geschriebene Typen, und alles, was mit einem `defstruct` geht, geht auch mit ihnen.

| Typ | Inhalt | Details |
|---|---|---|
| `cons-cell<A,B>` | Ein Paar. `cons`/`car`/`cdr` | [Paare](functions/sequences.md#1-paare-cons-cellab) |
| `complex` | Eine komplexe Zahl (Komponenten `f64`) | [Zahlen, Kapitel 6](functions/numbers.md#6-komplexe-zahlen-complex) |
| `Array<T>` | Ein mehrdimensionales Array | [Array](functions/collections.md#5-arrayt-mehrdimensionale-arrays) |
| `BitVector` | Eine Bitfolge fester Länge | [BitVector](functions/collections.md#6-bitvector-bitvektoren) |
| `HashSet<T>` | Eine Sammlung von Elementen ohne Duplikate | [HashSet](functions/collections.md#7-hashsett) |
| `SortedTable<K,V>` | Eine nach Schlüsseln geordnete Tabelle | [SortedTable](functions/collections.md#8-sortedtablekv) |
| `Deque<T>` | Eine Folge, an beiden Enden befüllbar und entnehmbar | [Deque](functions/collections.md#9-dequet) |
| `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` | Die Iteratoren, die `iter` der jeweiligen Sammlung zurückgibt | [Iter](functions/traits.md#1-der-trait-iter-und-die-iteration) |
| `lazy::map-iter<I,A,U>` usw. | Die Iteratoren, die die Funktionen des Moduls `lazy` zurückgeben | [Lazy Iteratoren](functions/sequences.md#lazy-iteratoren-das-modul-lazy) |
| `WaitGroup` | Auf den Abschluss von N Dingen warten | [WaitGroup](functions/concurrency.md#4-waitgroup--auf-n-abschlüsse-warten) |
| `Mutex<T>` | Gegenseitiger Ausschluss für geteilte Daten | [Mutex](functions/concurrency.md#6-mutext--gegenseitiger-ausschluss-für-geteilte-daten) |
| `Context` | Kooperativer Abbruch | [Context](functions/concurrency.md#8-context--kooperativer-abbruch) |
| `pathname` | Ein in Teile zerlegter Dateiname | [Pfadnamen](functions/streams-files.md#9-pfadnamen-pathname) |
| `file-stream` `binary-file-stream` `string-input-stream` `string-output-stream` `standard-stream` | Streams | [Streams](functions/streams-files.md#3-konkrete-stream-typen) |
| `broadcast-stream` `two-way-stream` `echo-stream` `concatenated-stream` `peek-stream` | Zusammengesetzte Streams | [Zusammengesetzte Streams](functions/streams-files.md#4-zusammengesetzte-streams) |
| `socket-stream` `socket-byte-stream` `socket-listener` `udp-socket` `datagram` | Netzwerk | [Netzwerk](functions/network.md#1-typen) |
| `Regex` `RegexMatch` `Captures` | Reguläre Ausdrücke | [Reguläre Ausdrücke](functions/regex.md#1-typen) |
| `Command` `Child` `Stdio` `ExitStatus` `ProcessOutput` `pipe-stream` `pipe-byte-stream` | Externe Prozesse | [Externe Prozesse](functions/process.md#1-typen) |
| `Json` | Ein JSON-Wert | [JSON](functions/json.md#1-typen) |
| `Request` `Response` | Eine HTTP-Anfrage und -Antwort | [HTTP](functions/http.md#1-typen) |
| `ReadOutcome` | Das Ergebnis von `read-sexpr`. `Datum` / `Eof` | [Streams](functions/streams-files.md#6-generische-funktionen-und-dateioperationen) |
| `universal-time` `internal-time` `decoded-time` | Zeit | [Zeit](functions/system.md#1-zeit) |
| `heap-info` | Der aktuelle Zustand des Heaps | [Werkzeuge der Implementierung](functions/system.md#51-felder-von-heap-info) |

## 5. Fehlertypen

`Error` ist kein Typ, sondern ein Trait, und die folgenden Typen implementieren ihn. Um Fehler beliebiger Art
zu behandeln, schreibt man `:dyn Error`.

| Typ | Erzeugt von |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | Datei- und Stream-Operationen |
| `NetError` | Netzwerkoperationen |
| `RegexError` | `Regex::new` |
| `ProcessError` | Starten eines externen Prozesses |
| `JsonError` | `Json::parse` / `read-json` / `from-json` |
| `TimeParseError` | `parse-rfc3339` |
| `Base64Error` | `base64-decode` |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve` |
| `SimpleError` | `simple-error` |
| `WrappedError` | `wrap-error` |

Details stehen unter [Fehlertypen und der Trait Error](functions/option-result.md#3-fehlertypen-und-der-trait-error).

## 6. Implementierungen der Standard-Traits

Welche Typen welche Traits implementieren. Die Methoden jedes Traits stehen unter
[Standard-Traits](functions/traits.md) und in den Kapiteln der rechten Spalte.

### 6.1 Vergleich, Hashing und Ausgabe

| Trait | Implementierende Typen | Details |
|---|---|---|
| `Equal` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `Sexpr` `cons-cell<A,B>` `#{..}` `Option<T>` `Result<T,E>` | [Equal / Ord](functions/traits.md#2-equal--ord-vergleich) |
| `Ord` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `char` `string` `cons-cell<A,B>` `#{..}` | Wie oben |
| `Hash` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `ratio` `rational` `bool` `char` `string` `symbol` `#{..}` | [HashTable](functions/collections.md#4-hashtablekv) |
| `print-object` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `#{..}` `Array<T>` `HashSet<T>` `SortedTable<K,V>` `Deque<T>` `Context` `pathname` `universal-time` `internal-time` und alle eingebauten Fehlertypen | [print-object](functions/printing.md#5-print-object-typabhängige-druckdarstellung) |

Die Traits von `cons-cell<A,B>` und von Tupeln `#{..}` sowie das `print-object` der Sammlungen sind
verwendbar, wenn die Elementtypen den jeweiligen Trait implementieren.

### 6.2 Arithmetik

| Trait | Implementierende Typen |
|---|---|
| `Add` `Sub` `Mul` `Div` `Rem` `Number` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` |
| `Bits` | `int` `i8` `i16` `i32` `u8` `u16` `u32` |

Details stehen unter [Arithmetische Traits](functions/traits.md#3-arithmetische-traits-add--sub--mul--div--rem--bits--number).

### 6.3 Iteration und Hinzufügen und Entnehmen von Elementen

| Trait | Implementierende Typen |
|---|---|
| `Iter` | `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` `Chan<T>` die Typen des Moduls `lazy` (`lazy::map-iter<I,A,U>` usw.) |
| `Push` | `Vector<T>` `Deque<T>` `Array<T>` `HashSet<T>` |
| `Pop` | `Vector<T>` `Deque<T>` `Array<T>` |

### 6.4 Streams

| Typ | Implementierte Traits |
|---|---|
| `file-stream` | `CharInput` `PeekInput` `CharOutput` |
| `binary-file-stream` | `ByteInput` `ByteOutput` |
| `string-input-stream` | `CharInput` `PeekInput` |
| `string-output-stream` | `CharOutput` |
| `standard-stream` | `CharInput` `PeekInput` `CharOutput` |
| `socket-stream` | `CharInput` `PeekInput` `CharOutput` |
| `socket-byte-stream` | `ByteInput` `ByteOutput` |
| `broadcast-stream` | `CharOutput` |
| `two-way-stream` | `CharInput` `CharOutput` |
| `echo-stream` | `CharInput` |
| `concatenated-stream` | `CharInput` |
| `peek-stream` | `CharInput` `PeekInput` |

Jeder Stream implementiert `Stream`; Eingabe-Streams implementieren zusätzlich `InputStream`, Ausgabe-Streams
`OutputStream`. `socket-listener` und `udp-socket` implementieren nur `Stream` (`close` /
`open-stream-p`). Details stehen unter [Streams](functions/streams-files.md#1-die-trait-hierarchie).

### 6.5 Sonstiges

| Trait | Implementierende Typen | Details |
|---|---|---|
| `Error` | Alle Fehlertypen aus Kapitel 5 | [Fehlertypen](functions/option-result.md#3-fehlertypen-und-der-trait-error) |
| `Pathish` | `string` `pathname` | [Pfadnamen](functions/streams-files.md#91-der-pfadbezeichner-trait-pathish) |
