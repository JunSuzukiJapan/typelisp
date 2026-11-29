<!-- translated-from: docs/ja/reference/types.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Types

De types die typelisp heeft en de standaardtraits die elk type implementeert. Hoe je types schrijft
staat in [Syntaxreferentie hoofdstuk 2](syntax.md#2-types-schrijven); de functies en methoden van elk
type staan in [Ingebouwde functies](functions/README.md).

## 1. Primitieve types

| Type | Inhoud | Details |
|---|---|---|
| `int` | Een geheel getal met willekeurige precisie. Wordt als directe waarde bewaard zolang het in 63 bits past, en wordt daarboven automatisch een bignum. Het standaardtype van gehele literals zonder annotatie | [Getallen hoofdstuk 3](functions/numbers.md#3-gehele-getallen-met-willekeurige-precisie-int) |
| `i8` `i16` `i32` | Gehele getallen met teken en vaste breedte | [Getallen hoofdstuk 1](functions/numbers.md#1-gehele-getallen-met-vaste-breedte) |
| `u8` `u16` `u32` | Gehele getallen zonder teken en met vaste breedte | Idem |
| `f32` `f64` | IEEE-754-drijvendekommagetallen. Decimale literals zijn standaard `f64` | [Getallen hoofdstuk 4](functions/numbers.md#4-drijvendekommagetallen-f64--f32) |
| `ratio` | Een rationaal getal in laagste termen | [Getallen hoofdstuk 5](functions/numbers.md#5-rationale-getallen-ratio) |
| `rational` | Een `int` of een `ratio` (CL's rational). Het type van `/` op twee gehele getallen | [Getallen hoofdstuk 5](functions/numbers.md#5-rationale-getallen-ratio) |
| `bool` | `true` / `false` | [Getallen hoofdstuk 7](functions/numbers.md#7-booleans) |
| `char` | Een Unicode-scalarwaarde | [Tekens](functions/collections.md#2-tekens-char) |
| `string` | Een onveranderlijke string | [Strings](functions/collections.md#1-strings-string) |
| `symbol` | Een symbool. Keywords (`:name`) hebben ook dit type | [Symbolen](functions/sequences.md#3-symbolen) |
| `()` | Het type Unit. Zijn waarde is ook `()` | |
| `!` | Het type Never. Het type van expressies die niet terugkeren, zoals `panic`. Kan worden geplaatst waar een willekeurig type wordt verwacht | |
| `ptr` `c-long` `c-ulong` | Woorden die alleen worden gebruikt om waarden van en naar C door te geven. Ze kunnen alleen binnen `unsafe` waarden zijn, en de plekken waar ze mogen voorkomen zijn beperkt | [Getallen hoofdstuk 2](functions/numbers.md#2-ruwe-woorden-aan-de-c-grens-ptr--c-long--c-ulong) |
| `random-state` | De toestand van een generator voor willekeurige getallen | [Getallen hoofdstuk 12](functions/numbers.md#12-willekeurige-getallen) |

Er is geen 64-bits geheel type. Gebruik voor gehele getallen waarvan de breedte er niet toe doet
`int`.

## 2. Ingebouwde generieke types

| Type | Inhoud | Details |
|---|---|---|
| `Option<T>` | Een waarde die er is of niet. `Some` / `None` | [Option en Result](functions/option-result.md) |
| `Result<T,E>` | Succes of mislukking. `Ok` / `Err` | Idem |
| `Vector<T>` | Een groeibare array | [Vector](functions/collections.md#3-vectort) |
| `HashTable<K,V>` | Een hashtabel. Hoe sleutels vergeleken worden bepaalt `:test` bij het maken, en in een `equal`-tabel moet het sleuteltype `Hash` implementeren | [HashTable](functions/collections.md#4-hashtablekv) |
| `#{T0 T1 ...}` | Tuple (1 tot 12 elementen). Elementen lees je met `t::0` | [Syntaxis hoofdstuk 2](syntax.md#2-types-schrijven) |
| `Task<T>` | Een handle naar een taak | [Taken](functions/concurrency.md#1-taskt--handles-voor-taken) |
| `Thread<T>` | Een handle naar een taak die op een eigen OS-thread draait | [Thread](functions/concurrency.md#7-threadt--eigen-os-threads) |
| `Chan<T>` | Een kanaal | [Kanalen](functions/concurrency.md#2-chant--kanalen) |

Functietypen schrijf je `(fn (argumenttypen...) returntype)`, trait-objecten `:dyn Trait` en lijsttypen
`(T U ...)` (hetzelfde type als `cons-cell<T,cons-cell<U,()>>`) ([Syntaxreferentie hoofdstuk 2](syntax.md#2-types-schrijven)).

## 3. S-expressiedata

| Type | Inhoud | Details |
|---|---|---|
| `Sexpr` | Een niet-lege S-expressie. 19 varianten: `Int`, `I8` tot en met `U32`, `F32`, `F64`, `Char`, `Bool`, `Sym`, `Str`, `Cons`, `Ratio`, `Path`, `Vector`, `Array`, `Tuple` | [S-expressiedata](functions/sequences.md#2-s-expressiedata-sexpr) |
| `Option<Sexpr>` | S-expressiedata in het algemeen. De lege lijst `()` is `None` | Idem |

## 4. Types in de standaardbibliotheek

Types die de standaardbibliotheek (de prelude) met `defstruct` / `defenum` definieert. Ze worden
hetzelfde behandeld als types die je zelf schrijft, en alles wat met een `defstruct` kan, kan ook met
hen.

| Type | Inhoud | Details |
|---|---|---|
| `cons-cell<A,B>` | Een paar. `cons`/`car`/`cdr` | [Paren](functions/sequences.md#1-paren-cons-cellab) |
| `complex` | Een complex getal (componenten van `f64`) | [Getallen hoofdstuk 6](functions/numbers.md#6-complexe-getallen-complex) |
| `Array<T>` | Een meerdimensionale array | [Array](functions/collections.md#5-arrayt-meerdimensionale-arrays) |
| `BitVector` | Een bitreeks met vaste lengte | [BitVector](functions/collections.md#6-bitvector-bitvectoren) |
| `HashSet<T>` | Een verzameling elementen zonder dubbelen | [HashSet](functions/collections.md#7-hashsett) |
| `SortedTable<K,V>` | Een tabel op volgorde van sleutel | [SortedTable](functions/collections.md#8-sortedtablekv) |
| `Deque<T>` | Een reeks waaraan je aan beide kanten toevoegt en uithaalt | [Deque](functions/collections.md#9-dequet) |
| `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` | De iterators die `iter` van elke collectie teruggeeft | [Iter](functions/traits.md#1-de-trait-iter-en-iteratie) |
| `lazy::map-iter<I,A,U>` enz. | De iterators die de functies van de module `lazy` teruggeven | [Luie iterators](functions/sequences.md#luie-iterators-de-module-lazy) |
| `WaitGroup` | Wachten tot N dingen klaar zijn | [WaitGroup](functions/concurrency.md#4-waitgroup--wachten-op-n-voltooiingen) |
| `Mutex<T>` | Wederzijdse uitsluiting voor gedeelde gegevens | [Mutex](functions/concurrency.md#6-mutext--wederzijdse-uitsluiting-voor-gedeelde-gegevens) |
| `Context` | Coöperatief annuleren | [Context](functions/concurrency.md#8-context--coöperatief-annuleren) |
| `pathname` | Een in delen gesplitste bestandsnaam | [Padnamen](functions/streams-files.md#9-padnamen-pathname) |
| `file-stream` `binary-file-stream` `string-input-stream` `string-output-stream` `standard-stream` | Streams | [Streams](functions/streams-files.md#3-concrete-streamtypes) |
| `broadcast-stream` `two-way-stream` `echo-stream` `concatenated-stream` `peek-stream` | Samengestelde streams | [Samengestelde streams](functions/streams-files.md#4-samengestelde-streams) |
| `socket-stream` `socket-byte-stream` `socket-listener` `udp-socket` `datagram` | Netwerk | [Netwerk](functions/network.md#1-types) |
| `Regex` `RegexMatch` `Captures` | Reguliere expressies | [Reguliere expressies](functions/regex.md#1-types) |
| `Command` `Child` `Stdio` `ExitStatus` `ProcessOutput` `pipe-stream` `pipe-byte-stream` | Externe processen | [Externe processen](functions/process.md#1-types) |
| `Json` | Een JSON-waarde | [JSON](functions/json.md#1-types) |
| `Request` `Response` | Een HTTP-verzoek en -antwoord | [HTTP](functions/http.md#1-types) |
| `ReadOutcome` | Het resultaat van `read-sexpr`. `Datum` / `Eof` | [Streams](functions/streams-files.md#6-generieke-functies-en-bestandsbewerkingen) |
| `universal-time` `internal-time` `decoded-time` | Tijd | [Tijd](functions/system.md#1-tijd) |
| `heap-info` | De huidige toestand van de heap | [Implementatiehulpmiddelen](functions/system.md#51-velden-van-heap-info) |

## 5. Foutentypes

`Error` is geen type maar een trait, en de volgende types implementeren hem. Schrijf `:dyn Error`
om fouten van elke soort af te handelen.

| Type | Geproduceerd door |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | Bestands- en streambewerkingen |
| `NetError` | Netwerkbewerkingen |
| `RegexError` | `Regex::new` |
| `ProcessError` | Starten van een extern proces |
| `JsonError` | `Json::parse` / `read-json` / `from-json` |
| `TimeParseError` | `parse-rfc3339` |
| `Base64Error` | `base64-decode` |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve` |
| `SimpleError` | `simple-error` |
| `WrappedError` | `wrap-error` |

Details staan in [Foutentypes en de trait Error](functions/option-result.md#3-foutentypes-en-de-trait-error).

## 6. Implementaties van standaardtraits

Welke types welke traits implementeren. De methoden van elke trait staan in
[Standaardtraits](functions/traits.md) en in de hoofdstukken die in de meest rechtse kolom worden
genoemd.

### 6.1 Vergelijking, hashing en afdrukken

| Trait | Implementerende types | Details |
|---|---|---|
| `Equal` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `Sexpr` `cons-cell<A,B>` `#{..}` `Option<T>` `Result<T,E>` | [Equal / Ord](functions/traits.md#2-equal--ord-vergelijking) |
| `Ord` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `char` `string` `cons-cell<A,B>` `#{..}` | Idem |
| `Hash` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `ratio` `rational` `bool` `char` `string` `symbol` `#{..}` | [HashTable](functions/collections.md#4-hashtablekv) |
| `print-object` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `#{..}` `Array<T>` `HashSet<T>` `SortedTable<K,V>` `Deque<T>` `Context` `pathname` `universal-time` `internal-time` en alle ingebouwde foutentypes | [print-object](functions/printing.md#5-print-object-afgedrukte-weergave-per-type) |

De traits van `cons-cell<A,B>` en van tupels `#{..}`, en de `print-object` van de verzamelingen,
zijn bruikbaar als de elementtypen die trait implementeren.

### 6.2 Rekenkunde

| Trait | Implementerende types |
|---|---|
| `Add` `Sub` `Mul` `Div` `Rem` `Number` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` |
| `Bits` | `int` `i8` `i16` `i32` `u8` `u16` `u32` |

Details staan in [Rekenkundige traits](functions/traits.md#3-rekenkundige-traits-add--sub--mul--div--rem--bits--number).

### 6.3 Iteratie en het toevoegen en uitnemen van elementen

| Trait | Implementerende types |
|---|---|
| `Iter` | `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` `Chan<T>` de typen van de module `lazy` (`lazy::map-iter<I,A,U>` enz.) |
| `Push` | `Vector<T>` `Deque<T>` `Array<T>` `HashSet<T>` |
| `Pop` | `Vector<T>` `Deque<T>` `Array<T>` |

### 6.4 Streams

| Type | Geïmplementeerde traits |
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

Elke stream implementeert `Stream`; invoerstreams implementeren ook `InputStream` en uitvoerstreams
`OutputStream`. `socket-listener` en `udp-socket` implementeren alleen `Stream` (`close` /
`open-stream-p`). Details staan in [Streams](functions/streams-files.md#1-traitstructuur).

### 6.5 Overige

| Trait | Implementerende types | Details |
|---|---|---|
| `Error` | Alle foutentypes uit hoofdstuk 5 | [Foutentypes](functions/option-result.md#3-foutentypes-en-de-trait-error) |
| `Pathish` | `string` `pathname` | [Padnamen](functions/streams-files.md#91-de-pathname-designator-trait-pathish) |
