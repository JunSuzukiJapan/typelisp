<!-- translated-from: docs/ja/guide/from-common-lisp.md @ 808be64f6e3fba0756a64e462bf4ebacdf632ed7 -->
# För Common Lisp-programmerare

typelisp ärver syntaxen och många av funktionsnamnen från Common Lisp (CL), men är ett statiskt typat
språk. Därför fungerar CL-kod inte alltid som den står. Den här guiden samlar de punkter där den som är
van vid CL tenderar att snubbla, tillsammans med hur man skriver om koden.

## 1. Det finns inget `nil` eller `t`

De booleska värdena är `true` och `false`. `nil` och `t` är inte definierade.

```lisp
(if (> x 0) "pos" "non-pos")
(defvar (debug bool) false)
```

- **Bara en `bool` kan vara villkor.** Att skriva `0` eller en tom lista som villkor är ett typfel. Det
  finns ingen regel om att "allt utom nil är sant".
- **Else-grenen i `if` kan inte utelämnas.** `(if c x)` är ett fel. När ingen else-gren behövs används
  `when` / `unless`.
- **"Inget värde" uttrycks med `Option<T>`.** En funktion som i CL returnerade nil för att betyda "hittades
  inte" returnerar här `(Some x)` eller `None`.

  ```lisp
  (match (position 3 (iter v))
    ((Some i) (println "found at ~a" i))
    ((None) (println "not found")))
  ```

- Den tomma listan `()` är, beroende på sammanhang, antingen värdet av typen Unit (returvärdet från en
  funktion som inte returnerar något) eller den tomma listan av S-uttrycksdata. Det är ett annat värde än
  `false`.

## 2. Att skriva typer

Funktionsargument och returvärden måste ha typer.

```lisp
(defun area ((w i32) (h i32)) i32
  (* w h))

(defun first-or<T> ((v Vector<T>) (default T)) T      ; en generisk funktion
  (unwrap-or (first (iter v)) default))
```

- En definition utan typer, som `(defun f (x) x)`, kan inte skrivas.
- Globala variabler som `defvar` behöver också en typ: `(defvar (count int) 0)`.
- `the` är inte en kontroll vid körning utan en annotering åt typkontrollen.
- **Det går inte att inspektera typer vid körning.** Det finns inget `typep` eller `type-of`, eftersom
  typen på varje värde är fast vid kompileringen. För att ta emot en av flera typer gör man en
  summatyp med `defenum` eller använder ett trait.
- `deftype` definierar ett typalias. En typ som beskriver ett värdeintervall, som
  `(deftype small () '(integer 0 9))`, kan inte göras.

Standardtypen för heltal, `int`, har godtycklig precision; liksom CL:s integer finns det ingen övre gräns
för dess storlek. Typerna med fast bredd `i8` till `i32` och `u8` till `u32` finns också. Det finns ingen
64-bitars heltalstyp med fast bredd.

## 3. Funktioner som värden

typelisp skiljer inte på namnrymderna för funktioner och variabler. En funktions namn kan skickas som ett
värde som det är. Det finns inget `#'` och inget `funcall`. Även makron delar den namnrymden, så inom en modul kan inte två av en funktion,
en global variabel och ett makro ha samma namn (till skillnad från CL kan det inte finnas en funktion `list`
bredvid en variabel `list`).

```lisp
(defun twice ((x int)) int (* 2 x))
(defun apply-to ((f (fn (int) int)) (x int)) int
  (f x))                                  ; anropa den direkt, inte med funcall

(apply-to twice 5)                        ; twice, inte #'twice
```

- Inbyggda funktioner som `+` och `1+` kan också skickas som värden som de är, där argumentets typ är
  fast, som i `(fn (int) int)`. När man skickar en till en generisk funktion som `foldl` eller `map` är
  det inte känt vilken typs `+` som menas, så omslut den i en `lambda`.

  ```lisp
  (apply-to 1+ 5)                                          ; => 6
  (foldl (iter v) (lambda ((acc int) (x int)) int (+ acc x)) 0)
  ```

- Sekvensfunktioner tar **samlingen först och funktionen sedan**: `(map it f)`, `(filter it f)`,
  `(foldl it f init)`. Det är tvärtom mot CL:s `(mapcar f list)`.
- Även `push` tar **samlingen först**: `(push v 3)`. Det kan inte skrivas i CL:s ordning, `(push 3 place)`,
  eftersom en metod väljs bara utifrån typen hos det första argumentet (avsnitt 8).
- `lambda` kan inte använda `&optional` eller `&key` (`&rest` kan användas).
- **En funktion kan inte anropas före sin definition.** I CL kan du anropa en funktion du definierar
  senare, men här ger det `no such function`. För ömsesidigt rekursiva funktioner deklarerar man en av
  dem med `defsignature` först.

  ```lisp
  (defsignature odd2 (i32) bool)
  (defun even2 ((n i32)) bool (if (= n 0) true (odd2 (- n 1))))
  (defun odd2 ((n i32)) bool (if (= n 0) false (even2 (- n 1))))
  ```

## 4. Listor och Vector

Det som motsvarar en CL-lista är **S-uttrycksdata**, vars typ är `Option<Sexpr>` (den tomma listan är
`None`). `(list 1 2 3)` och `'(a b c)` har den här typen. S-uttrycksdata är något som makron och `read`
arbetar med; för en vanlig databehållare används **`Vector<T>`**.

| Vad du vill ha | CL | typelisp |
|---|---|---|
| Huvud och rest av ett S-uttryck | `(car xs)` `(cdr xs)` | `(sexpr-car xs)` `(sexpr-cdr xs)` |
| Gå igenom en lista av S-uttryck | `(dolist (x xs) ...)` | Samma |
| En följd av element av en typ | En lista eller en vektor | `Vector<T>` |
| Ett par | `(cons a b)` | `(cons a b)` (dess typ är `cons-cell<A,B>`) |
| Avbildning | `(mapcar f xs)` | `(map (iter v) f)` |

`car` / `cdr` är accessorerna för paret `cons-cell<A,B>` som skapas med `cons`. De kan inte användas på
listor av S-uttryck.

En `Vector` skrivs med `#(..)`, som en vektor i CL, och skrivs också ut som `#(..)`:

```lisp
(let ((v #(1 2)))
  (push v 3)
  (map (iter v) (lambda ((x int)) int (* x 10))))   ; => #(10 20 30)
```

Det finns tre skillnader mot CL. Alla element måste ha samma typ (`#(1 "a")` är ett typfel). Varje
evaluering skapar en ny vektor, så att ändra den påverkar inte nästa evaluering (i CL är resultatet
av att ändra en literal odefinierat). En tom `#()` behöver sin typ, som i `(the Vector<int> #())`.
En flerdimensionell array skrivs `#2A((1 2) (3 4))`, som i CL.

Sekvensfunktioner som `map`, `filter`, `sort` och `find` fungerar på värden som implementerar traitet
`Iter`. Skicka en `Vector` efter att ha gjort den till en iterator med `(iter v)`.

`eq`, `eql` och `equalp` kan användas på ett värde av vilken typ som helst, som i CL. `equal` är metoden i
traiten `Equal` och kan bara användas på typer som implementerar den. Varje inbyggd typ implementerar den,
och `equal` för en lista är CL:s `equal`. För en egen typ bestämmer man med `(impl Equal typ ...)` hur den
jämförs. Jämförelsen som `member`, `find`, `position`, `remove` och liknande använder som standard är
`eql`, som i CL. För att söka efter strängar eller listor efter innehåll skriver man `:test equal`, som i
CL (inget `#'` behövs):

```lisp
(member "b" (iter #("a" "b")))               ; => false (separat skapade strängar är inte eql)
(member "b" (iter #("a" "b")) :test equal)   ; => true
```

Även `HashTable` väljer, som CL:s `make-hash-table`, med `:test` när den skapas hur nycklar jämförs, och
standard är `eql`. För strängnycklar skriver man `(HashTable::new :test 'equal)`.

## 5. Det finns inga flera värden

Det finns inget `values` och inget `multiple-value-bind`. Funktioner som i CL returnerar flera värden
returnerar ett par eller en struct.

| CL | typelisp |
|---|---|
| `(floor 7 2)` → 3, 1 | `(floor-div 7 2)` → en `cons-cell` vars `car` är 3 och `cdr` är 1 |
| `(decode-universal-time t)` → 9 värden | En `decoded-time`-struct |
| `(read-from-string s)` → värde, position | `(read-from-string s)` returnerar en `cons-cell` av värde och position inuti ett `Result`. För bara värdet, `(read s)` |

## 6. Det finns inga speciella variabler (dynamisk bindning)

`let` binder alltid lexikalt. Om du binder om en variabel som definierats med `defvar` med `let` ser
funktioner som anropas därifrån fortfarande det ursprungliga värdet.

```lisp
(defvar (*depth* int) 1)
(defun show () () (println "~a" *depth*))
(let ((*depth* 2)) (show))       ; 2 i CL, 1 i typelisp
```

För att tillfälligt ändra en kontrollvariabel som `*print-base*` används `dlet`. Det tilldelar värdet och
återställer det ursprungliga hur kroppen än lämnas.

```lisp
(dlet ((*print-base* 16))
  (format false "~a" 255))       ; => "ff"
```

`dlet` skriver om själva den globala variabeln, så det är inte en bindning per tråd.

## 7. Conditionsystemet är inte antaget

Det finns inget `define-condition`, `handler-case`, `handler-bind`, `restart-case`, `error` eller
`signal`. De passar dåligt med statisk typning. I stället används dessa två för olika syften:

- **Återhämtningsbara misslyckanden returnerar `Result<T,E>`.** Anroparen skiljer `Ok` / `Err` med
  `match`. Det finns ingen genväg som Rusts `?`.

  ```lisp
(use std::num::parse-int)
  (match (parse-int "42x")
    ((Ok n) n)
    ((Err e) (progn (println "bad input: ~a" (message e)) 0)))
  ```

- **Icke återhämtningsbara misslyckanden (buggar) är `panic`.** `(panic "message")`, att skicka `None`
  till `unwrap`, division med 0 och ett index utanför intervallet är av det slaget, och programmet
  stoppar. Uppstädningen i `unwind-protect` körs innan det stoppar.

Feltyper förenas av traitet `Error`, och `(message e)` ger meddelandet. Hur man gör en egen feltyp
beskrivs i
[Option, Result och feltyper](../reference/functions/option-result.md#3-feltyper-och-traitet-error).
`assert` och `warn` kan användas som i CL.

`catch` / `throw` / `unwind-protect` finns. Taggen för `catch` är dock begränsad till en icke
evaluerad bokstavlig symbol (`'done`), och en `throw` som når en `catch` med samma tagg som bär en annan
typ är ett fel.

## 8. Det finns inget CLOS

Det finns inget `defclass`, `defgeneric` eller metodkombination.

- Datatyper definieras med `defstruct` (structs) och `defenum` (summatyper).
- `defmethod` finns inte. Metoder skrivs med `defun` och samlas per typ i en `impl` (samma form som Rusts inneboende impl). Målet avgörs bara av **den statiska typen hos det första argumentet**; det finns ingen multipel dispatch.

  ```lisp
  (defstruct point (x i32) (y i32))

  (impl point
    (defun new ((x i32) (y i32)) point (make-instance 'point :x x :y y))   ; statisk metod
    (defun norm2 (self) i32 (+ (* self::x self::x) (* self::y self::y))))  ; metod

  (norm2 (point::new 3 4))   ; => 25
  ```

- En standardmetod specialiserad på `t`, tillsammans med metoder för enskilda klasser, skrivs med ett trait.

  ```lisp
  (deftrait Describe ()
    (defun describe (self) string))
  (impl Describe int
    (defun describe (self) string "an int"))
  (impl<T> Describe T
    (defun describe (self) string "something"))

  (describe 1)     ; => "an int"
  (describe "s")   ; => "something"
  ```

- Vill du ha något som liknar CL:s `defgeneric` / `defmethod` kan du bygga det med makron. `def-method` nedan expanderar till en `impl` av ett trait med samma namn som metoden.

  ```lisp
  (defmacro def-generic (name params ret)
    `(deftrait ,name () (defun ,name (self ,@params) ,ret)))

  (defmacro def-method (name params ret &rest body)
    (match params
      ((Some (Sexpr::Cons (Sexpr::Cons var (Sexpr::Cons ty _)) more))
       `(impl ,name ,ty
          (defun ,name (self ,@more) ,ret
            (let ((,var self)) ,@body))))
      (_ (panic "def-method: the first parameter is (name Type)"))))

  (def-generic label ((prefix string)) string)
  (def-method label ((n int) (prefix string)) string
    (format false "~a: int ~a" prefix n))
  (def-method label ((s string) (prefix string)) string
    (format false "~a: string ~a" prefix s))

  (label 1 "a")     ; => "a: int 1"
  (label "x" "b")   ; => "b: string x"
  ```

  `defmethod` är ett reserverat ord, så makrot behöver ett annat namn. `def-generic` kan inte utelämnas, och metoder med samma namn har alla de parametertyper (utom för den första parametern) och den returtyp som deklareras där. Även här avgörs målet bara av det första argumentets typ.
- För att ge operationer gemensamt över typer används traits (`deftrait` / `impl`). För värden vars
  konkreta typ avgörs vid körning används typen `:dyn Trait`
  ([Syntaxreferens 3.9](../reference/syntax.md#39-deftrait--impl--traits)).

Hur `defstruct` skiljer sig:

- Värden skapas med `make-instance`, som i CLOS: `(make-instance 'point :x 1 :y 2)`. Inget `make-point`
  skapas, och det finns inget alternativ `:constructor`. Vill du ha en namngiven konstruktor skriver du den
  i `impl` som en statisk metod (`point::new` ovan).
- Förutom `(x p)` kan en accessor skrivas `p::x`. Ändra den med `(setf p::x 5)`.
- Inget predikat (`point-p`) skapas. Det finns inget `:conc-name`, `:type` eller `:named`.
- `:include` ärver bara slots; typen blir inte en subtyp till föräldern.

## 9. Moduler i stället för paket

Det finns inga paket. Namnrymder är moduler, och en fil är en modul i sig. I stället för `pkg:symbol`
skriver man `module::name`, och hämtar in namn med `use` ([Moduler och filuppdelning](modules.md)).

Keywords `:foo` finns och, liksom i CL, utvärderas de till sig själva och hör till keyword-namnrymden
`keyword`. `(std::symbol::symbol->string :foo)` returnerar `"foo"` och `(intern "foo" "keyword")` returnerar `:foo`.
Det andra argumentet till `intern` är en modulsökväg i stället för ett paketnamn.

## 10. Skillnader i läsning och syntax

- Versaler och gemener skiljs åt. `foo` och `Foo` är olika symboler och skrivs ut som de lästes.
  CL:s läsare gör om till versaler som standard, men typelisp läser namn som de är skrivna, som CL
  med `readtable-case` satt till `:preserve`. Typnamn börjar med versal (`Option`, `Vector` och så
  vidare).
- Det finns inget `#'` (avsnitt 3). Literaler för komplexa tal, `#c(...)`, kan inte läsas; gör komplexa
  tal med `(complex 1.0 2.0)`.
- Satserna i den utökade `loop` skrivs med keywords: `(loop :for i :from 1 :to 3 :collect i)`. En
  `loop` som inte börjar med ett keyword är en enkel oändlig slinga, som lämnas med `(break)` eller
  `(return value)`. `return` lämnar den innersta slingan (för att lämna en funktion används
  `return-from`).
- Målet för `format` är `false` (returnera en sträng), `true` (standard ut) eller en ström.
  Formatdirektiven är desamma som i CL.
- Att läsa från en sträng är `(read "...")`, och att läsa från en ström är `(read-sexpr s)`. Båda
  returnerar ett `Result`.
- Standardvärdet för `*read-eval*` är `false` (i CL `t`). `#.` i text som läses med `read` och liknande
  evalueras först när det är `true`. `#.` i programmets egen källkod evalueras alltid. För att bara läsa
  data finns `read-data`, som varken använder `#.` eller läsmakron.
- `eval` typkontrollerar det givna uttrycket innan det utvärderas och returnerar ett `Result`.
  Framåtreferenser är inte möjliga, precis som i källkod.
- Det finns inget `eval-when`.
- Funktionsnamn använder inte ändelserna `?` eller `!`. Predikat namnges med `-p` / `p` som i CL
  (`zerop`, `sexpr-null`), eller med `is-` framför (`is-some`).

## 11. Huvudfunktioner med andra namn

| CL | typelisp |
|---|---|
| `string-upcase` / `string-downcase` | `upcase` / `downcase` |
| `read` (från en ström) | `read-sexpr` |
| `pathname` | `to-pathname` |
| Versioner med två argument av `floor` och liknande | `floor-div` `ceiling-div` `round-div` `truncate-div` |
| `mapcar` | `map` (argumentordningen omvänd; avsnitt 4) |
| `length` (för en vektor) | `len` |
| `hash-table-count` | `count` / `size` |

Listan över funktioner finns i [Inbyggda funktioner](../reference/functions/README.md).

## 12. Andra saker som inte finns

- `progv`, `symbol-function`, `symbol-value`
- `*readtable*` och `copy-readtable`, `readtable-case` (själva läsarmakron kan definieras med
  `set-macro-character`)
- Logiska pathnames och pathnames med jokertecken
- `input-stream-p` / `output-stream-p` (en ströms riktning avgörs av dess typ)
