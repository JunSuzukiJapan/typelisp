<!-- translated-from: docs/ja/reference/syntax.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# Syntaxreferens för typelisp

typelisp är ett statiskt typat Lisp, skrivet med S-uttryck. För listan över inbyggda funktioner och
metoder, se [Inbyggda funktioner](functions/README.md); för listan över typer, [types.md](types.md);
och för att läsa felmeddelanden, [errors.md](errors.md).

## 1. Lexikaliska element

- **Skiljer på stora och små bokstäver.** `foo` och `Foo` är olika symboler. Typnamn börjar med versal (`Option`, `Vector` och så vidare; primitiva typer som `int` och `string` skrivs med gemener).
- **Kommentarer**: från `;` till radens slut (radkommentarer). `#| ... |#` (blockkommentarer, som kan
  nästlas).
- **Utvärdering vid läsning**: `#.(expr)` **kör den följande formen under läsningen** och behandlar dess
  värde som det som lästes. Det är det enda stället där läsaren är mer än en funktion av texten. Hur långt
  det når beror på läsvägen, som i CL:
  - `(load ...)` och REPL utvärderar en form i taget, så det kan anropa **funktioner som definierats
    tidigare i samma text** (CL:s `load`).
  - En modulfil kontrolleras som en enhet och körs av den som gör `use` på den, så `#.` når bara
    standardbiblioteket och det sessionen redan har kört. Varken filens egna definitioner eller de i
    modulerna den gör `use` på **har körts än** (precis som CL:s `compile-file` behöver `eval-when`).
  - I text som ett program läser med `read`, `read-from-string` och liknande evalueras `#.` bara så länge
    `*read-eval*` är `true`. Standardvärdet för `*read-eval*` är `false`, så som standard är det ett
    läsfel (i CL är standardvärdet `t`): text som kommer utifrån får inte köra kod. Det läses vid varje
    `#.`, så en `setf` gäller från nästa form som läses. Inuti `with-standard-io-syntax` är det `false`.
  - `#.` i programmets egen källkod (en fil, `load`, REPL:en) evalueras oavsett vad `*read-eval*` säger.
  - Använd `read-data` ([System](functions/system.md#6-tolkning-och-utvärdering
)) för att bara läsa data. Det använder varken `#.` eller
    läsmakron, och kör ingenting.
- **Booleska värden**: `true` / `false`.
- **Heltal**: decimala (`42`, `-7`). Ett tecken `+`/`-` får komma först. Andra baser skrivs med CL:s
  basnotation `#b`/`#o`/`#x`/`#NNr` (tecknet kommer efter markören: `#x-ff`). Prefixet `0x` finns inte i
  CL och är inte antaget: `0xff` läses som en symbol.
  En heltalsliteral utan typannotering är som standard `int` (godtycklig precision,
  [Tal](functions/numbers.md#3-heltal-med-godtycklig-precision-int)), utan övre gräns för dess storlek.
  **Om den förväntade typen är en heltalstyp med fast bredd får literalen den typen, och det kontrolleras
  att typen kan hålla värdet**: `(the u8 300)` är ett typfel (om du vill att den ska kapas, skriv
  `(as u8 300)`). `(the u32 4294967295)` och `(the u32 #xFFFFFFFF)` kan skrivas tack vare den här regeln.
  Om ett `int`-värde ryms i ett omedelbart 63-bitarsvärde eller blir ett bignum avgörs av dess storlek,
  utan särskild syntax (som i CL).
- **Flyttal**: de som innehåller en decimalpunkt eller en exponent (`e`/`E`) (`1.5`, `3.0e10`). `f64` som
  standard (`f32` om det är den förväntade typen).
- **Kvoter (ratio)**: `täljare/nämnare` (till exempel `1/3`; ett basprefix går också, som `#x1/F`). Förkortas vid läsning, som CL
  specificerar (`2/4` är `1/2`). De med heltalsvärde (`4/2` och så vidare) läses som `int`, inte
  `ratio`. En nämnare noll (`1/0`) är ett läsfel.
- **Tecken**: `#\` följt av ett tecken eller ett teckennamn. Till exempel `#\a` `#\Space`
  `#\Newline` `#\Tab` `#\Return` `#\Page` `#\Nul` (även `#\Null`) `#\Backspace`. Namn skiljer inte på
  stora och små bokstäver.
- **Strängar**: `"..."`. Escape-sekvenserna är `\n` `\t` `\r` `\0` `\\` `\"` (varje annat `\x` är bara `x`).
- **Symboler**: vilken token som helst som innehåller bokstäver, siffror och symboler (`+` `<=` `my-func`
  och så vidare).
  `]` och `}` avslutar en token och kan därför inte stå i en symbol; står en sådan i början av ett
  datum är det ett läsfel. `[` och `{` kan stå i en symbol: precis som i CL lämnas de fria så att
  programmeraren kan använda dem i [läsmakron](#11-läsarmakron-readtable).
  Det som står mellan `|` och `|` läses som det är skrivet, avgränsare och kolon inräknade (CL:s multipla
  escape): `|:foo|` är en vanlig symbol vars namn är `:foo`, inte ett keyword.
- **Keywords**: symboler som börjar med ett kolon, som `:name` (som i CL). Vilken modul de än skrivs i är de den
  enda symbolen med det namnet i keyword-namnrymden `keyword` (CL:s paket `KEYWORD`). De utvärderas till sig
  själva: de slår inte upp någon bindning och deras värde är de själva, med statisk typ `symbol`. Keywords med
  samma namn är alltid samma objekt (liksom andra symboler skiljer de på versaler och gemener, så `(eq :foo :FOO)` är falskt).
  Kolonet är inte en del av namnet: `(std::symbol::symbol->string :foo)` är `"foo"`. `~s` skriver ut `:foo` och `~a` skriver
  ut `foo`. Ett keyword är en konstant vars värde är den själv, så det kan varken bindas eller tilldelas som
  variabel eller vara namnet på en definition (ett typfel). Från en sträng skapas det med
  `(intern "foo" "keyword")`. Testa med `keywordp` (om den hör till keyword-namnrymden). Ett ensamt `:` eller
  ett med ytterligare kolon som `:a:b` är ett läsfel. De som börjar med `::` är inte keywords utan absoluta
  sökvägar (nedan).
  Notera att `:dyn` är ett reserverat keyword bara för typpositioner; att skriva det någon annanstans är
  ett fel (se [kapitel 2](#2-hur-typer-skrivs)).
- **Listor**: `(a b c)`. Punktpar `(a . b)` kan också läsas.
- **Vektorer**: `#(1 2 3)` (som i CL). Innehållet består bara av literaler och evalueras inte: `a` i
  `#(a b)` är en symbol, inte en variabel. Elementtypen kommer från sammanhanget
  (`(the Vector<i32> #(1 2))`), eller från det första elementet när sammanhang saknas (`#(1 2 3)` är
  en `Vector<int>`). Alla element måste ha samma typ: `#(1 "a")` är ett typfel, liksom `#()` utan
  element och utan sammanhang. Varje evaluering skapar en ny vektor. Där S-uttrycksdata förväntas
  (`(the Option<Sexpr> #(1 x))`, `'#(..)`, det `read` returnerar) är det en `Vector<Option<Sexpr>>`
  vars element alla är data: varianten `Vector` av `Sexpr`.
- **Arrayer**: `#2A((1 2) (3 4))` (som i CL). Talet mellan `#` och `A` är rangen, och lika många
  första nivåer av listnästling i innehållet är dimensionerna. `#0A x` är en nolldimensionell array
  med ett element. Listor på samma nivå med olika längd är ett läsfel. Typen bestäms som för
  vektorer och är en `Array<T>` (utan element måste sammanhanget ange den, som i
  `(the Array<f64> #2A(()))`). Som S-uttrycksdata är det en `Array<Option<Sexpr>>`: varianten
  `Array` av `Sexpr`.
- **Tupler**: `#{"foo" 123 45.6}`. Innehållet består bara av literaler och evalueras inte (`a` i
  `#{a b}` är en symbol). Varje elements typ bestäms av sammanhanget, position för position
  (`(the #{i32 f64} #{1 2.0})`), och utan sammanhang är den elementets egen typ (`#{"foo" 123}` är
  `#{string int}`). En tupel har 1 till 12 element. Varje evaluering skapar en ny tupel. För att
  bygga en av beräknade värden använder man `(tuple a b)`. Där S-uttrycksdata förväntas är det en
  tupel vars element alla är data: varianten `Tuple` av `Sexpr`.
- **Attribut**: `#[test]` är en markering på nästa form (skriven som i Rust). Det finns tre attribut, `test`, `interrupt(N)` och `exception(NAME)`, som vart och ett sitter på en `defun` ([3.16 `#[test]`](#316-test--testfunktioner), [3.17 avbrottshanterare](#317-interruptn--exceptionname--avbrottshanterare)). Ett attribut med argument skrivs med parentesen direkt efter namnet. Lästa med `read` blir de listorna `(%internal::attribute (test) form)` och `(%internal::attribute ((interrupt 7)) form)`.
- **Den tomma listan `()`**: beroende på sammanhang värdet av typen `Unit` eller `None` i
  `Option<Sexpr>`. **`Sexpr` har ingen variant för den tomma listan**: `Sexpr` betyder "ett icke-tomt
  S-uttryck", och typen för S-uttrycksdata är `Option<Sexpr>` (se "Mönster för `Option<Sexpr>`" i
  [4.3 match](#43-match--mönstermatchning)).
- **quote/quasiquote/unquote**:
  - `'x` → `(quote x)`
  - `` `x `` → `(quasiquote x)`
  - `,x` → `(unquote x)` (meningsfullt bara inuti en quasiquote)
  - `,@x` → `(unquote-splicing x)` (fogas in som listelement vid expansion)
- **Sökvägar `::`**: `foo::bar` läses som en sökväg genom moduler, typer och medlemmar (inte som ett enda
  symbolnamn). En som börjar med `::`, som `::foo`, är en absolut sökväg från roten. Ett `::` inuti
  generiska argument (`Vec<a::b>` och liknande) behandlas inte som sökvägsavgränsare.

## 2. Hur typer skrivs

I källkod skrivs typer som vanliga symboler eller listor.

- **Primitiva typer**: `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `bool` `char` `string`
  `symbol`. `int` är heltalstypen (CL:s integer, som automatiskt växlar mellan omedelbara 63-bitarsvärden
  och bignums; [Tal](functions/numbers.md#3-heltal-med-godtycklig-precision-int)), och de sex typerna med
  fast bredd är uppkallade efter sin bredd och teckenhantering (det finns ingen 64-bitars heltalstyp; se
  [Tal](functions/numbers.md#1-heltal-med-fast-bredd)).
- **De rationella typerna**: `ratio` (förkortade rationella tal) och `rational` (en `int` eller en
  `ratio`, CL:s rational). `/` på två heltal och aritmetik som blandar en `int` med en `ratio` ger en
  `rational`, och `int`/`ratio`-värden kan skickas som de är där en `rational` förväntas. Ingen implicit
  konvertering med heltalen med fast bredd eller `f64` (gör den explicit med `as`/`try-as` eller en
  konverteringsmetod; se [Tal](functions/numbers.md#5-kvoter-ratio)).
- **Råa ord vid C-gränsen**: `ptr` (en ogenomskinlig pekare), `c-long` / `c-ulong`. Bara för FFI: att
  göra en till ett värde kräver `(unsafe ...)`, och de platser där de kan förekomma är begränsade
  ([3.3 defffi](#ptr--c-long--c-ulong--råa-maskinord)). Använd inte dessa där du vill ha ett
  64-bitars heltal: de har ingen aritmetik.
- **Ogenomskinliga föränderliga typer**: `random-state` (tillståndet hos en slumptalsgenerator). Den kan
  inte läggas i `Vector<T>`/`HashTable<K,V>`/`Sexpr` (den kan läggas i `Option<T>`/`Result<T,E>`).
- **Typen Unit**: `()`
- **Typen Never**: `!` (typen på divergerande uttryck som `panic`/`unreachable`/`todo`/en slinga som aldrig
  returnerar. Den passar vilken förväntad typ som helst)
- **Funktionstyper**: `(fn (argumenttyper...) returtyp)`. Typen på en funktion med variadiska argument är
  `(fn (argumenttyper... &rest elementtyp) returtyp)`.
- **Generiska typer**: `Name<T1,T2,...>`. Till exempel `Option<i32>` `Result<i32,ParseIntError>`
  `HashTable<string,i32>` `Vector<T>`. När en typ följer ett `<` direkt efter ett namn läser läsaren
  fram till motsvarande `>` som typargument. Inuti dem får mellanslag och radbrytningar skilja
  delarna åt (`HashTable<string, int>`), och unit-typen `()` (`Result<(), FileError>`), `:dyn Trait`, tupeltyper och typer skrivna inom parentes (`Vector<(int string)>`, `Vector<(fn (i32) i32)>`) kan skrivas. Följer ingen typ efter `<` är det `<` en del av namnet (`<=`,
  `string<`). Typargument som inte stängs med `>`, eller som inte har formen av typer, är ett läsfel
  (även `(a<b c)` är ett fel, i typargumenten `b c`). `()` kan också användas som fälttyp eller
  argumenttyp.
- **Listtyper**: `(T U ...)`. Typen för en lista med två element, ett `T` och ett `U`; samma typ som
  `cons-cell<T,cons-cell<U,()>>`. `(T)` har ett element, och `()` är den tomma listan (unit-typen). Ett
  avslutande `. V` anger typen för den sista cellens `cdr` (`(T . U)` är `cons-cell<T,U>`, och
  `(int . Option<Sexpr>)` är S-uttrycksdata från det andra elementet). En typ inom parentes vars huvud är
  `fn`, `ptr` eller `:dyn` är en funktionstyp, en pekartyp respektive en trait-objekttyp; varje annan typ
  inom parentes läses som en listtyp. En generisk typ skrivs alltid `Name<...>`: `(Vector int)` är typen
  för en lista av `Vector` och `int`, och är ett fel eftersom `Vector` saknar typargument. Värden av en
  listtyp byggs och tas isär med `cons`/`car`/`cdr`, och kan också byggas med `list`, en quote eller en
  quasiquote ([kapitel 7](#7-övriga-specialformer)). Även implementationen visar typer i den här formen.
- **Tupeltyper**: `#{int string}` (samma form som värdena). En tupel har 1 till 12 element, och en
  tupeltyp kan också vara ett typargument (`Vector<#{int string}>`). Element läses med `t::0` `t::1`
  och ändras med `(setf t::0 v)`. `Equal`, `Ord` (jämförelse från första elementet), `Hash` och
  `print-object` finns när alla elementtyper implementerar dem.
- **Kvalificerade typnamn**: kan kvalificeras med `::`, som i `module::Type`.
- **Trait-objekttyper**: `:dyn Trait` (två ord åtskilda av mellanslag som bildar en typ). Representerar ett
  värde vars konkreta typ avgörs vid körning; trait-metodanrop går genom en vtable (dynamisk dispatch).
  För ett trait med associerade typer fastställs de positionellt i deklarationsordning (`:dyn Iter<i32>`
  fastställer `Item` till `i32`). Det kan också skrivas inuti generiska argument: `Vector<:dyn Drawable>`
  `HashTable<string, :dyn Drawable>`. Konkreta värden boxas automatiskt på förväntade positioner;
  den explicita formen är `(as :dyn Trait expr)`.
  Ett värde av `:dyn Sub` kan skickas som det är där en `:dyn Super` krävs för något av dess supertraits
  (allt det ärver, transitivt) (uppkastning). Det kan inte skickas till ett orelaterat trait.
  För villkoren ett trait måste uppfylla för att kunna användas med `:dyn`, se
  [3.9 deftrait / impl](#39-deftrait--impl--traits). Att skriva `:dyn` utanför en typposition är ett fel.
- Inbyggda generiska typer: `Option<T>` (`(Some T)` / `None`), `Result<T,E>` (`(Ok T)` / `(Err E)`),
  `HashTable<K,V>`, `Vector<T>`, och samtidighetstyperna `Task<T>` / `Thread<T>` / `Chan<T>`
  ([kapitel 12](#12-samtidighet-tasks)). Det finns också `Sexpr`, typen för S-uttrycksdata. De
  inbyggda konkreta feltyperna är `ParseIntError` / `ParseFloatError` / `ReadError` / `EvalError` /
  `FileError` / `NetError`, och standardbiblioteket har structs `SimpleError` / `WrappedError`
  (`Error` är inte en typ utan ett trait: använd det som `:dyn Error`). Listan finns i [types.md](types.md).
- **Typer och traits delar en namnrymd** (som i Rust): inom en modul kan en typ
  (`defstruct`/`defenum`) och ett trait (`deftrait`) inte ha samma namn.

## 3. Definitioner på toppnivå

Namnen på specialformer (reserverade ord som `if`, `let` och `step`, som betyder samma sak i varje modul) kan inte vara namnet på en funktion, ett makro, en global variabel, en typ eller ett trait. Att definiera ett sådant är ett fel.

### 3.1 defun — funktionsdefinitioner

```lisp
(defun name ((arg1 Type1) (arg2 Type2) ...) RetType
  body...)
```

- Argumenttyperna och returtypen är obligatoriska.
- En generisk funktion skriver sina typparametrar inom vinkelparenteser efter sitt namn:
  `(defun name<T1,T2...> (params) Ret body...)` (samma vinkelparentessyntax som `Vector<T>` på
  typpositioner).
- `defun`/`lambda`/metoder i `impl` accepterar variadiska argument när `&rest (name Type)` skrivs sist:
  `(defun name ((a Type1) &rest (xs Type2)) Ret body...)` (i kroppen är `xs` alltid bunden som en
  `Option<Sexpr>`, en lista av S-uttryck. Varje faktiskt argument vid anropet typkontrolleras som `Type2`
  individuellt och omsluts sedan i en `Sexpr`).
  `defmacro` har också sitt eget `&rest`, men skiljer sig genom att det alltid är en otypad `Sexpr`
  (`defun`/`lambda` anger elementtypen). En funktionstyp kan också beskriva en variadisk funktion, som
  `(fn (T1... &rest Te) Ret)`.
- **`&optional` / `&key`** (för `defun` och metoder i `impl`; inte för `lambda`/`labels`, av skälet nedan, och
  `defmacro` har en separat implementation, också nedan). Ordningen är CL:s:
  `required &optional &rest &key`. Varje parameter skrivs `(name Type)` eller
  `(name Type default-expr)`:

  ```lisp
  (defun greet ((name string) &optional (suffix string)) string      ; inget standardvärde
    (match suffix ((Some s) (append name s)) ((None) name)))         ; Option<string> i kroppen

  (defun pow ((b i32) &optional (n i32 2)) i32 ...)                  ; med ett standardvärde
  (pow 3)      ; n = 2
  (pow 3 5)    ; n = 5

  (defun mk (&key (a i32 0) (b string "z")) string ...)
  (mk :b "q")  ; anroparen skriver `:name value`, i vilken ordning som helst; utelämnade får sina standardvärden
  ```

  - **En parameter utan standarduttryck har typen `Option<Type>`.** Utelämnad är den `None`; skickad
    omsluts det bara värde anroparen skrev automatiskt i `Some`. Det CL gör med en supplied-p-variabel
    ("angavs den?") visar sig i stället på den statiska typens sida.
  - Med ett standarduttryck förblir typen `Type` som deklarerad. När den utelämnas bäddas det
    **kontrollerade uttrycket** in vid anropet som det är (utvärderas vid varje anrop).
  - **`&key` kan inte blandas med `&optional`/`&rest` i en argumentlista.** Detta undviker en tvetydighet
    som CL självt har (om ett avslutande faktiskt argument tas av ett positionellt `&optional` eller
    matchas med etikett som ett `&key` beror på *värdena*) genom att förbjuda kombinationen. `&optional`
    och `&rest` kan användas tillsammans.
  - De kan användas i generiska funktioner, men **en typparameter som bara förekommer i utelämnade
    argument kan inte härledas och är ett fel** (det finns inget värde att matcha mot).
  - **Metoder i `impl` kan ha samma tre avsnitt** (både instansmetoder och statiska metoder). En
    instansmetod skriver `&optional`/`&rest`/`&key` efter `self`:

    ```lisp
    (defstruct box (w i32) (h i32))
    (impl box
      (defmethod grow (self &key (dw i32 0) (dh i32 0)) i32 ...))
    (grow (make-instance 'box :w 1 :h 2) :dh 10)

    (defstruct point (x i32) (y i32))
    (impl point
      (defmethod origin (&key (x i32 0) (y i32 0)) point (make-instance 'point :x x :y y)))   ; statisk metod
    (point::origin :y 7)
    ```

    De kan användas också i metoder för generiska typer, men **typen på en parameter med ett
    standarduttryck kan inte nämna ägarens typparametrar** (samma begränsning som `defun` har för sina
    egna typparametrar: det som bäddas in när argumentet utelämnas är ett *kontrollerat* uttryck, så dess
    typ kan inte lämnas som en abstrakt variabel).
  - **De kan inte användas i trait-metoder.** Det gäller också metoderna som står i ett traits `impl`. `deftrait` har ingen syntax för dem, och om bara
    `impl`-sidan kunde deklarera avsnitt skulle anrop med en `:dyn`-mottagare (som fyller argument från
    traitets deklaration) och anrop med en konkret mottagare (som fyller dem från `impl`-deklarationen)
    bli olika saker. Aritet för en vtable-plats är fast.
  - **De kan inte användas i `lambda` / `labels`** (`&rest` kan). För att fylla i ett utelämnat argument
    måste anroparen läsa **den anropades kontrollerade standarduttryck**, vilket bara finns tillgängligt
    från en signatur som löses upp efter namn. En `lambda` skickas runt som ett värde, och det enda som
    beskriver det värdet är dess funktionstyp `(fn ...)`: det finns ingen plats i den för ett uttryck, och
    om det fanns skulle "två lambdas med samma signatur men olika standardvärden" bli olika typer.
    `&rest` stannar inom typfrågor, så det kan skrivas i en funktionstyp.
- **Framåtreferenser deklareras med `defsignature`** (nedan). Ett namn som inte har deklarerats kan inte
  anropas före sin definition, eftersom toppnivån kontrolleras och körs en form i taget, i
  källordning.
- För att kräva trait-gränser skriver man en `:where`-sats precis före kroppen:
  `(defun name<T> (params) Ret (:where (Trait T (AssocName ConcreteType)...)) body...)`
  (att fastställa en associerad typ med `(AssocName ConcreteType)` är valfritt).
- **Dokumentationssträngar**: en strängliteral i början av kroppen, direkt efter `:where`-satsen (om den
  finns), blir dokumentationssträngen (som i CL). Dock bara när minst en kroppsform följer efter den: en
  ensam sträng förblir returvärdet och tas inte som dokumentationssträng: `(defun f () string "doc" "value")`
  har en dokumentationssträng och returnerar `"value"`, medan `(defun f () string "value")` inte har någon
  dokumentationssträng och returnerar `"value"`. Den kan hämtas med `(documentation name)`
  ([dokumentationssträngar](functions/system.md#7-dokumentationssträngar--documentation)).

### 3.2 defsignature — framåtdeklarationer

```lisp
(defsignature name (argument-types...) return-type)
(pub defsignature name (argument-types...) return-type)
```

För att anropa en `defun` som är definierad **senare** än du själv deklarerar du den först så här.
Ömsesidig rekursion kan bara skrivas på det här sättet:

```lisp
(defsignature odd2 (i32) bool)
(defun even2 ((n i32)) bool (if (= n 0) true  (odd2 (- n 1))))
(defun odd2  ((n i32)) bool (if (= n 0) false (even2 (- n 1))))
```

Argumenten listas som **bara typer**; det finns ingen kropp, så det finns inget att ge namn åt. `&rest`
kan skrivas sist, som `&rest elementtyp`.

Deklarationer **kontrolleras**:

- Definitionen som följer måste stämma med deklarationen (antalet och typerna på argument, returtypen,
  `&rest` och om den är `pub`). En avvikelse är ett fel vid definitionen.
- Att deklarera utan att definiera är ett fel (rapporteras när filen / modulen har lästs in klart). REPL
  rapporterar det inte efter varje indata, eftersom en deklaration och dess definition ska kunna skrivas på
  separata rader.
- En deklaration som placeras **efter** definitionen är ett fel, eftersom en sådan deklaration inte kunde
  göra något.

Tre saker kan inte deklareras:

- **Generiska funktioner.** Att göra en kopia för varje typ kräver kroppen, och en deklaration har ingen.
  Ett framåtanrop kunde lösas upp men instansieringen skulle misslyckas, så deklarationen avvisas på
  förhand.
- **`&optional`/`&key`.** Deras signatur innehåller det **kontrollerade** uttrycket för varje standardvärde
  (inbäddat vid anropet när argumentet utelämnas), och en deklaration har ingen plats för det.
- **Allt annat än `defun`.** Ett `defmacro` kräver att makrokroppen **redan har körts** för att kunna
  expandera, vilket inte kan ersättas av att registrera en signatur. För typer
  (`defstruct`/`defenum`/`deftrait`) är registreringen "vad koden som registrerar själva typen behöver",
  vilket inte är fristående på det sätt en signatur är. Metoderna i en `impl` registreras på typen som äger dem, så de följer typen.

CL:s motsvarighet är `(declaim (ftype (function (i32) bool) even2))`, men det kommer med ett helt
deklarationssystem och är bara **rådgivande**. Här, med statisk typning, kontrolleras deklarationer.

### 3.3 defffi — deklarera C-funktioner (FFI)

```lisp
(defffi (name "c_symbol") (argument-types...) return-type)
(defffi (name "c_symbol") (argument-types...) return-type :library "name")
(defffi name (argument-types...) return-type)              ; name = C-symbolens namn
(pub defffi ...)
```

Deklarerar en C-funktion så att den kan anropas. Formen är densamma som för `defsignature` (ett namn,
argumenttyper, en returtyp och ingen kropp), men att sakna kropp betyder något annat. `defsignature` är ett
löfte om att "jag definierar den senare", medan `defffi` deklarerar att "någon annan redan har skrivit och
kompilerat kroppen".

```lisp
(defffi (c-abs "abs") (i32) i32)
(defffi (c-sqrt "sqrt") (f64) f64)
(defffi (c-getpid "getpid") () i32)

(unsafe (c-abs -5))                          ; => 5
```

typelisp-namnet och C-symbolens namn kan skrivas separat eftersom typelisp-identifierare vanligtvis
innehåller `-` och C-identifierare inte kan det. Om C-namnet utelämnas används namnet som C-symbolens namn
som det är.

**Anrop kräver `(unsafe ...)`** (även för funktioner som bara tar skalärer). Kompilatorn har inget sätt att
bekräfta att den deklarerade C-signaturen stämmer med den verkliga och kan bara lita på deklarationen;
`unsafe` är märket för att du tar på dig det ansvaret. Det avsedda sättet är att omsluta det en gång och
göra ett säkert omslag:

```lisp
(defun abs-i32 ((n i32)) i32 (unsafe (c-abs n)))
(abs-i32 -3)                                 ; inget unsafe behövs härifrån
```

De typer som kan skrivas är `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `bool` `()` (void)
`string` `ptr` `c-long` `c-ulong`, och typade pekare `(ptr T)`
([nedan](#def-c-struct-och-typade-pekare--allokera-c-structs)).

`string` är `const char *`. typelisp-strängar är inte NUL-terminerade och kan själva innehålla NUL, så
**de kopieras till en C-sträng när de skickas**, och frigörs efter anropet. En NUL i strängen är ett fel:
C skulle bara titta fram till den, så en annan sträng skulle tyst skickas.

**Returnerade strängar kopieras också**, och frigörs inte: det C returnerar tillhör C, och det kan peka in
i en statisk tabell, som med `getenv`. Funktioner som returnerar minne som anroparen måste frigöra
(`strdup` och så vidare) bör tas emot som `ptr` och frigöras av dig själv.

Funktioner vars resultat pekar inuti ett argument (`strchr`, `strstr`) fungerar också korrekt: resultatet
kopieras innan argumentet frigörs.

Om en funktion som deklarerats returnera `string` returnerar NULL är det ett fel, eftersom `string` inte
har något värde som betyder "det fanns ingen". Om NULL är möjligt, ta emot resultatet som `ptr`.

```lisp
(defffi (c-strlen "strlen") (string) i32)
(defffi (c-getenv "getenv") (string) string)

(unsafe (c-strlen "hello"))                  ; => 5
(unsafe (c-getenv "PATH"))                   ; => "/usr/bin:..."
```

Med `:library` öppnas det delade biblioteket och symbolen slås upp i det. Utan det slås symbolen upp i
**själva processen** (allt som redan är länkat, inklusive libc). Ett kort namn som `sqlite3` slås upp som
`libsqlite3.dylib` / `libsqlite3.so` i den ordningen, och ett namn som innehåller `/` behandlas som en
sökväg. Öppnade bibliotek stängs aldrig: kod som pekar på deras funktioner fortsätter köra, så den enda
korrekta livslängden är processens.

#### ptr / c-long / c-ulong — råa maskinord

`ptr` är en ogenomskinlig pekare (`void *`, `FILE *`, vad deklarationen än avsåg). `c-long` / `c-ulong` är
C:s `long` / `unsigned long` (även `size_t` och `intptr_t`).

```lisp
(defffi (c-malloc "malloc") (c-ulong) ptr)
(defffi (c-free "free") (ptr) ())
(defffi (c-strlen "strlen") (string) c-ulong)

(unsafe (let ((p (c-malloc 16))) (c-free p) ()))
```

**Att inte kalla dem `i64` / `u64` är avsiktligt.** Det här språket har ingen 64-bitars heltalstyp, eftersom
ett taggat omedelbart värde bara har 63 bitar ([kapitel 2](#2-hur-typer-skrivs)). Namnet `c-long` säger "det
här är ett ord som korsar gränsen mot C, inte ett heltal i det här språket". Bredden är densamma som för C:s `long` på målet (64 bitar på 64-bitars macOS och Linux, 32 bitar på wasm32 och Cortex-M).

**De har ingen aritmetik.** `(+ x 1)` kan inte skrivas. Det kunde tillhandahållas men gör det inte, så att
ingen beräkning körs på ett värde som inte kan lagras någonstans och har en annan bredd än alla andra tal,
av samma skäl som 64-bitars heltalstypen utelämnades. Det finns **bara konverteringar**:

```lisp
(as i32 (unsafe (c-strlen "hello")))         ; läs det som kom tillbaka
(as int (unsafe (c-strlen s)))               ; den här för att läsa det exakt (int förlorar ingenting av värdet)
(try-as i32 (unsafe (c-strlen s)))           ; fråga om det ryms
(as c-ulong n)                               ; gör ett av ett annat heltal
```

Heltals-**literaler** tar den förväntade typen, så inget `as` behövs bara för att skicka en:

```lisp
(unsafe (c-malloc 16))                       ; 16 läses som en c-ulong
```

Literaler utanför intervallet avvisas som med andra bredder (`(c-malloc -1)` ryms inte i en `c-ulong`).

**De platser där de kan förekomma är begränsade**: bara argumenttyper, returtyper och lokala variabler.
Vart och ett av följande är ett fel:

```lisp
(defstruct handle (p ptr))          ; ett struct-fält
(defenum maybe (None) (Some ptr))   ; ett enum-fält
(defvar (block ptr) ...)            ; en global
(defffi f (Vector<ptr>) i32)        ; inuti ett typargument
```

Det finns ett skäl för alla: **platsen taggar det den håller**. Att tagga skulle tappa pekarens översta
bitar, samma skäl som 64-bitars heltalstypen utelämnades, så det är inte tillåtet ens i `unsafe`. Det är
inte en fråga om tillstånd: den representationen finns inte.

Av samma skäl kan de inte vara lokala variabler som **fångas** av nästlade funktioner (en fångad bindning
hamnar i en cell, och en cell taggar det den håller). Detta är känt vid kompilering och rapporteras av
`(compile f)`.

GC spårar inte `ptr`. Den pekar utanför heapen, så det är korrekt.

Fyra saker kan inte deklareras:

- **Variadiska argument** (`printf`). Den variadiska delen skickas enligt andra regler än de fasta
  argumenten (på stacken på AArch64 Darwin), så den kan inte anropas korrekt från en fast signatur.
  `&rest` avvisas.
- **Att skicka eller returnera structs per värde.** Av samma skäl (det beror på varje plattforms
  anropskonvention). De typer som kan skrivas är begränsade till listan ovan, så det kan inte stavas.
- **Generiska typer.** C har ingen motsvarighet.
- **Samma namn som en inbyggd funktion.** Ett kompilerat anrop skulle lösa upp det namnet till den
  inbyggda, så det avvisas i stället för att tyst bli fel.

#### Callbacks — låta C anropa tillbaka

Att skriva en funktionstyp `(fn (types...) return-type)` som argumenttyp gör det argumentet till en
funktion som C anropar tillbaka (en callback).

```lisp
(defffi (c-qsort "qsort") (ptr c-ulong c-ulong (fn (ptr ptr) i32)) ())

(defun desc ((a ptr) (b ptr)) i32 ...)

(unsafe
  (c-qsort buf n 8 desc)                                 ; en toppnivåfunktion
  (c-qsort buf n 8 (lambda ((a ptr) (b ptr)) i32 ...))   ; en lambda
  (labels ((cmp ((a ptr) (b ptr)) i32 ...))
    (c-qsort buf n 8 cmp)))                              ; en lokal funktion
```

En C-funktionspekare är inget annat än en kodadress, och C anropar den och skickar bara de deklarerade
argumenten. Det finns ingen plats att skicka fångade variabler, så **bara funktioner utan fria variabler
kan skickas**, och detta kontrolleras vid typkontrollen.

- Skriv ett funktionsnamn eller ett `lambda`-uttryck **direkt** som faktiskt argument. En variabel som
  håller en funktion kan inte skickas: vilken funktion den håller, och därmed om den har fria variabler,
  är inte känt förrän vid körning.
- En `lambda` är ett fel om den refererar till lokala variabler utanför sig. Globala variabler och
  toppnivåfunktioner får refereras.
- En lokal funktion (`labels`) får inte ha några fria variabler, inklusive de i syskonfunktionerna den
  anropar. Syskonfunktioner delar platsen där fångade variabler förvaras, så det en anropad syskonfunktion
  fångar fångas också av den här funktionen.
- En generisk funktion får sina typer från den deklarerade funktionstypen.
- De typer som kan skrivas i funktionstypen är desamma som listan ovan. Dock kan `string` inte vara
  returtyp för en callback (det skulle ge C minne som ingen frigör). Ett `string`-argument kopierar
  strängen C skickade till en typelisp-sträng.

C-funktionsanrop kan bara skrivas inuti `unsafe`, så callbacks kan bara skickas inuti `unsafe`.

**Callbacken kan bara anropas medan den C-funktion som typelisp anropade körs.** Om den anropas från någon
annanstans (en tråd som inte kör typelisp, en signalhanterare, en funktion registrerad med `atexit`)
skriver den ut skälet och stoppar processen.

**Misslyckanden fortplantar sig inte genom C.** En `panic` eller `throw` inuti callbacken kan inte vinda
av genom C-ramar (det vore odefinierat beteende), så 0 returneras till C, och misslyckandet kastas om till
anroparen när C-funktionen returnerar. Om callbacken anropas igen mellan misslyckandet och C-funktionens
retur körs den inte och 0 returneras.

En operation som skulle behöva vänta inuti en callback (en `recv` på en tom kanal och så vidare) är ett
fel ([12.6](#126-kompilerad-kod-och-tasks)).

När en funktion omdefinieras anropas den nya definitionen från nästa gång den skickas till C.

Det fungerar på samma sätt med AOT (`compile-file`). De ingångspunkter C anropar byggs in i den körbara
filen.

**De kan inte skickas som värden.** En FFI-deklaration kan inte skrivas som den är för `f` i
`(map f xs)`: ett funktionsvärde är en closure som omsluter kroppen av en definition, och den här
deklarationen har ingen kropp att omsluta. Omslut den i en `lambda`:

```lisp
(run-it (unsafe (lambda ((n i32)) i32 (c-abs n))))
```

`(disassemble c-abs)` avvisas också: det som kunde visas är C:s maskinkod, som den här kompilatorn inte
producerade. `(compile c-abs)` lyckas (och gör ingenting, eftersom den redan är kompilerad).

**Det fungerar också med AOT (`compile-file`).** Länkaren löser upp själva C-funktionerna. Om en
deklaration har `:library` läggs det biblioteket till på länkraden som `-l` (dubbletter slås ihop till
en), så `compile-file` behöver inga extra argument. `compile-file` läser själv källkoden, så den kan
samla dem från deklarationerna.

Symboler slås upp också vid bygget. Om en deklarerad funktion inte finns nämner felet den vid namn före
något länkfel.

Standardbiblioteket (prelude) använder inte `defffi`. Standardbiblioteket går in hela i varje körbar fil,
så en deklaration med `:library` där skulle länka det biblioteket även in i program som inte använder FFI.

#### def-c-struct och typade pekare — allokera C-structs

```lisp
(unsafe
  (def-c-struct name (field type)...)
  ...)
(unsafe (pub def-c-struct ...))
```

Deklarerar en struct med samma layout som i C. Den kan bara skrivas inuti ett `unsafe` på toppnivå (som
inte kan innehålla något annat än `def-c-struct`). En dokumentationssträng kan sättas direkt efter namnet.

De typer som kan skrivas för fält är `i8` `i16` `i32` `u8` `u16` `u32` `c-long` `c-ulong` `f32`
`f64` `bool` `ptr`, typade pekare `(ptr T)` och andra `def-c-struct` (inbäddade per värde). Layouten
(varje fälts offset, samt structens storlek och justering) beräknas enligt C:s regler (bredderna för `c-long` och pekare och justeringen av `f64` följer målets C). Ett fält som pekar på structen själv kan skrivas, men structen kan inte bädda in sig själv.

```lisp
(unsafe
  (def-c-struct point (x i32) (y f64))              ; x vid 0, y vid 8, storlek 16
  (def-c-struct seg (a point) (b point) (next (ptr seg))))
```

Namnet på en `def-c-struct` går in i typnamnrymden (ingen `defstruct` eller liknande med samma namn kan
finnas i samma modul), men **det är inte typen på ett värde**. Du kan inte skriva
`(defun f ((p point)) ...)`; det förekommer bara som det en typad pekare pekar på.

**En typad pekare `(ptr T)`** är en adress som pekar på ett `T`. `T` är en av de typer som kan skrivas för
fält ovan. Det är ett rått maskinord som `ptr`, med samma regler för var det kan förekomma (bara
argument, returtyper och lokala variabler; det kan vara ett värde bara inuti `unsafe`).

Allokering, läsning och skrivning skrivs i följande former. Alla kan användas bara inuti `unsafe`.

| Form | Betydelse |
|---|---|
| `(c-alloc T)` / `(c-alloc T n)` | Allokerar `n` värden av `T` (1 om utelämnat). Innehållet fylls med 0. Returnerar en `(ptr T)` |
| `(c-ref p i)` | En pekare till element `i` från `p`. Ett fel om utanför det allokerade intervallet |
| `(c-deref p)` / `(setf (c-deref p) v)` | Läser / skriver den skalär `p` pekar på |
| `(volatile-read-u32 addr)` / `(volatile-write-u32 addr v)` | Läser eller skriver registret på adressen `addr` (en `int`, eller ett heltal av fast bredd som `u16`), exakt en gång, där den står. Samma för `-u8` och `-u16` |
| `p::field` / `(setf p::field v)` | Läser / skriver ett fält i en struct. Att läsa ett fält som är en inbäddad struct ger dess adress (`(ptr inner-type)`) |
| `(as ptr p)` | Glömmer typen och gör en `ptr` (för att skicka till något som `void *` i `qsort`). Det finns ingen konvertering tillbaka |

```lisp
(defun sum-x ((n int)) int
  (unsafe
    (let ((ps (c-alloc point n)))
      (dotimes (i n)
        (let ((p (c-ref ps i)))
          (setf p::x (as i32 i))))
      (let ((total 0))
        (dotimes (i n)
          (let ((p (c-ref ps i)))
            (setf total (+ total (as int p::x)))))
        total))))
```

**Allokerat minne frigörs när kontrollen lämnar det `unsafe` som allokerade det.** Ägaren är det lexikaliskt
yttersta `unsafe` inom samma funktion. Det frigörs oavsett om koden slutar normalt eller lämnas med
`panic`, `throw` eller `return-from`. `lambda` och `labels`-funktioner är separata funktioner, så en
`c-alloc` i dem behöver ett eget `unsafe` inuti dem.

Därför kan en typad pekare inte lämna det `unsafe` som allokerade den. Vart och ett av följande är ett
typfel:

- Att göra den till värdet av `unsafe`-uttrycket (så den kan inte heller returneras från en funktion)
- Att fånga den i en closure (`lambda`, `labels`)
- Att skicka den till `task` / `thread`
- Att kasta den med `throw`

För att använda värden utanför `unsafe` kopierar man dem till en `defstruct` eller tal inuti `unsafe` och
returnerar de.

**Minne som allokerats på C-sidan hanteras inte.** Värden som kommer in från C som typade pekare
(`defffi`-returvärden, callback-argument, värden lästa från pekartypade fält) kontrolleras vid körning för
att se om de pekar på ett värde av den typen inom en levande `c-alloc`-allokering, och är ett fel om de
inte gör det. NULL är också ett fel. För att ta emot minne som C allokerat, eller NULL, använd den otypade
`ptr` (vars innehåll inte kan läsas).

```lisp
(unsafe (def-c-struct item (key i32) (tag u8)))
(defffi (c-qsort "qsort") (ptr c-ulong c-ulong (fn ((ptr item) (ptr item)) i32)) ())

(unsafe
  (let ((xs (c-alloc item 4)))
    ...
    (c-qsort (as ptr xs) 4 8 (lambda ((a (ptr item)) (b (ptr item))) i32 (- a::key b::key)))
    ...))
```

När en callbacks argument avvisas av kontrollen rapporteras det till anroparen när C-funktionen
returnerar, precis som ett misslyckande inuti en callback.

### 3.4 defvar / defparameter / defconstant — globala variabler

```lisp
(defvar (name Type) init-expr)        ; initierar bara om den inte redan är bunden
(defparameter (name Type) init-expr)  ; tilldelar varje gång
(defconstant (name Type) init-expr)

; med en dokumentationssträng (i samma ordning som CL:s defvar/defparameter/defconstant: efter värdet)
(defvar (name Type) init-expr "doc")
(defconstant (name Type) init-expr "doc")
```

**Skillnaden mellan `defvar` och `defparameter` syns vid omladdning** (som i CL). Om globalen **redan är
bunden utvärderar `defvar` inte ens initieraren**, så när du redigerar en inställningsfil och läser den
igen förblir de värden sessionen ändrade som de är. `defparameter` tilldelar varje gång, så att läsa den
igen för tillbaka värdena till det som står skrivet.

Typannoteringen är obligatorisk (den härleds inte från initieraren). `defvar` kan ändras; `defconstant`
kan inte (`setf` är ett fel).

### 3.5 impl — en typs metoder

```lisp
(impl Type
  (defmethod name ((arg Type2) ...) RetType body...)            ; statisk metod: (Type::name args...)
  (defmethod name (self (arg Type2) ...) RetType body...)       ; instansmetod: (name obj args...)
  (pub defmethod name ...))                                      ; publik även utanför typens modul

; en generisk typ
(impl<T> Type<T> (:where (Trait T)...) item...)

; utanför en impl: en metod hos typen för den första parametern
(defmethod name ((x Type) (arg Type2) ...) RetType body...)
```

Ger metoder till en typ som definierats med `defstruct` (3.6) eller `defenum` (3.7). Motsvarar Rusts
inneboende impl (`impl Point { ... }`).

- En post har formen `(defmethod namn (parametrar...) Returtyp kropp...)`, samma som en post i ett traits `impl`
  (3.9).
  Formen utan `defmethod`, `(namn (parametrar...) ...)`, är ett fel.
- En post vars första parameter är `self` är en **instansmetod**, som anropas som `(name obj args...)`.
  `self` skrivs utan typ (typen är `Self`, måltypen; `(self Type)` accepteras inte).
  Parametrarna efter `self` skrivs med typ.
- En post utan `self` är en **statisk metod**, som anropas som `(Type::name args...)`. En statisk metod
  som skapar ett värde är typens konstruktor. Namnet är fritt; `new` rekommenderas.
- **Synligheten gäller per post.** Endast poster som skrivs `(pub defmethod name ...)` kan användas utanför den modul
  som definierar typen. Utan `pub` kan en post bara användas inom den modulen.
- En typ kan ha hur många `impl` som helst.
- Anroparen avgör metoden utifrån den statiska typen hos `obj` (enkel, statisk dispatch). En metod söks
  **bara utifrån typen hos det första argumentet** (3.10).
- **Docstrings** kan placeras på samma ställe och enligt samma regler som för `defun` (i början av
  kroppen, bara när kroppsformer följer). Hämta dem med `(documentation Type::name)`. Detsamma gäller
  metoderna i ett traits `impl`.
- Bara programmets egna typer kan ha en. En typ från standardbiblioteket som `Vector`, `Option` eller
  `int` kan inte det (felet säger `... is a standard library type`). För att lägga till en metod till en standardtyp, använd en `defmethod` utanför en `impl` (nedan), eller definiera ett trait och skriv dess `impl` för den typen.
- Om det som följer `X` i `(impl X ...)` är en post (en lista), ett `:where` eller ingenting, är det den
  inneboende impl:en; är det ett namn, är det ett traits `impl` (`(impl Trait Type ...)`, 3.9).

```lisp
(defstruct Point (pub x f64) (pub y f64))

(impl Point
  (pub defmethod new ((x f64) (y f64)) Point
    (make-instance 'Point :x x :y y))
  (pub defmethod origin () Point
    (make-instance 'Point :x 0.0 :y 0.0))
  (pub defmethod area (self) f64
    (* self::x self::y)))

(Point::new 1.0 2.0)          ; statisk metod
(area (Point::new 2.0 3.0))   ; instansmetod. => 6.0
```

En metods egna typparametrar skrivs i dess namn med `<...>`, som för `defun`. Måltypens typparametrar (`T`
nedan) bestäms av mottagaren; metodens egna (`U`) härleds ur argumenten i varje anrop.

```lisp
(defstruct Box<T> (v T))

(impl<T> Box<T>
  (defmethod fmap<U> (self (f (fn (T) U))) Box<U>
    (make-instance 'Box :v (f self::v))))

(fmap (make-instance 'Box :v 3) (lambda ((x int)) string (format false "~a" x)))   ; Box<string>
```

- Ge metodens egna typparametrar namn som skiljer sig från måltypens typparametrar som deklareras med
  `impl<T>` (`T`).
- En metod i ett traits `impl` deklarerar lika många typparametrar som traitet deklarerar för den metoden
  (3.9).

`impl` för en generisk typ skriver alla sina typparametrar som variabler (`Box<T>`, gemensam för alla
instansieringar) eller alla som konkreta typer (`Box<int>`, bara för den instansieringen). `impl` för olika
instansieringar är separata implementationer, så `Box<int>` och `Box<string>` kan ha var sin metod med samma
namn.

```lisp
(defstruct Box<T> (v T))

(impl Box<int>
  (defmethod twice (self) int (* 2 self::v))
  (defmethod make () Box<int> (make-instance 'Box :v 7)))
(impl Box<string>
  (defmethod twice (self) string (format false "~a~a" self::v self::v))
  (defmethod make () Box<string> (make-instance 'Box :v "s")))

(twice (make-instance 'Box :v 4))      ; => 8
(twice (make-instance 'Box :v "ab"))   ; => "abab"
(twice (the Box<int> (Box::make)))     ; => 14
```

- En instansmetod väljs efter mottagarens typ. En instansiering utan `impl` (till exempel `Box<f64>`) har inte
  metoden.
- En statisk metod väljs efter den typ anropet förväntas returnera (`(the Box<int> ...)` ovan). Har bara en
  instansiering en statisk metod med det namnet behövs ingen förväntad typ.
  Man kan också skriva instansieringen för att välja, som i `(Box<int>::make)`.
- En metod med ett visst namn kan inte skrivas både i en `impl` med variabler (`Box<T>`) och i en
  instansierings `impl` (`Box<int>`); i vilken ordning som helst är det ett fel. Ett fälts accessor räknas som
  en metod i `impl` med variabler.
- För att nämna en sådan metod i `documentation`, `compile`, `trace` och liknande skriver du instansieringen:
  `Box<int>::twice`. Har bara en instansiering metoden går även `Box::twice`.

#### defmethod utanför en impl

```lisp
(defmethod some-method ((x int) (y int)) int
  (+ x y))
(defmethod some-method ((x f64) (y f64)) f64
  (* x y))

(some-method 2 3)       ; => 5    metod hos int
(some-method 2.0 3.0)   ; => 6.0  metod hos f64
```

En `defmethod` som skrivs utanför en `impl` blir **en metod hos typen för dess första parameter**. Metoder slås bara upp via typen hos det första argumentet, så ett namn kan ha en metod för varje typ av första parameter.

- Den skiljer sig från en `defmethod` inuti en `impl` bara genom att dess första parameter inte kan vara `self`. Den första parametern skrivs `(namn Typ)`, och den typen äger metoden. Att skriva `self` är ett fel.
- **Den kan skrivas för vilken typ som helst.** Metoder kan läggas till typer från standardbiblioteket som `int` och `Vector`, och till typer som definieras i andra moduler (en inneboende `impl` kan bara skrivas av den sida som definierar typen).
- Synligheten är `(pub defmethod ...)`, som inuti en `impl`. Utan `pub` kan metoden bara användas inom den modul som definierar den.
- En mottagare av en generisk typ deklarerar sina typparametrar i metodens namn (`second-elem<T>` och `((v Vector<T>))`). Ett namn som bara skrivs i mottagaren blir ingen typparameter.

```lisp
(defmethod second-elem<T> ((v Vector<T>)) T
  (get v 1))

(second-elem #(10 20 30))   ; => 20
```

När typen på den första parametern är exakt en typparameter som metodens namn deklarerar blir metoden **en metod för alla typer**. Den kan anropas med ett värde av vilken typ som helst som första argument.

```lisp
(defmethod pair-up<T, U> ((t T) (u U)) (T U)
  `(,t ,u))
(defmethod pair-up ((x int) (y int)) (int int)
  `(,(* 10 x) ,(* 10 y)))

(pair-up "a" 1)   ; => ("a" 1)    metod för alla typer
(pair-up 1 2)     ; => (10 20)    metod för int

(defun twice<T> ((x T)) (T T) (pair-up x x))
(twice 4)         ; => (40 40)    metod för int
(twice "s")       ; => ("s" "s")  metod för alla typer
```

- Om typen på det första argumentet har en metod med samma namn har den företräde. Att definiera båda är ingen konflikt, i valfri ordning.
- I en generisk funktion där typen på det första argumentet är en typparameter avgörs valet av den typ som funktionen anropas med. `twice` ovan anropar `int`s metod när den anropas med en `int`. Om en trait i typparameterns `:where`-gränser har en metod med samma namn har den traitens metod företräde.
- Typens egen metod måste då ta och returnera samma typer som metoden för alla typer, vid anropets typer. Om de skiljer sig är det ett fel där funktionen anropas med den typen. Det är också ett fel om någon av dem har `&optional`- eller `&key`-parametrar.
- Synlighet anges också med `(pub defmethod ...)`. Om typens egen metod inte är synlig från modulen där funktionen är skriven anropas metoden för alla typer.

### 3.6 defstruct — structs (användardefinierade typer)

```lisp
(defstruct Name
  (field1 Type1)
  (pub field2 Type2)
  ...)

; generisk (typparametrar inom vinkelparenteser)
(defstruct Name<T1,T2...>
  (field TypeUsingT1)
  ...)
```

- Varje fält är `(name type)` eller `(pub name type)` (synlighet per fält, oberoende av structens eget `pub`).
  Ytterligare ett uttryck i slutet blir platsens **standardvärde** (`(x i32 0)`).
- Värden skapas med `make-instance` (nedan). Ingen konstruktor som tar fälten i ordning genereras. Vill du
  ha en konstruktor, skriv den i `impl` (3.5) som en statisk metod.
- Följande genereras automatiskt:
  - Läsare `(field-name instance)`, med kortformen `instance::field-name`
  - Skrivare `(set-field-name instance value)`, med kortformen `(setf instance::field-name value)`
- För att göra själva structen `pub` sätter man `pub` framför, som i `(pub defstruct ...)`.
- **Definiera en typ innan du namnger den.** Ett fälts typ kan vara själva structen (`(next Option<node>)`),
  men inte en typ som definieras senare: typer har ingen framåtdeklaration som motsvarar `defsignature`.
  Ett namn som ännu inte är definierat ger samma `unknown type`-fel i en `defun`-argumenttyp eller i
  `the`. Så två typer som refererar till varandra kan inte skrivas.
- **Typvariabler är bara de som skrivs i deklarerande positioner.** För `defun`/`defstruct`/`defenum`/`deftype`
  namnets `<T>`; för `impl` `impl<T>`; för en `defmethod` i eller utanför en `impl` `<U>` i metodens namn;
  för `deftrait` `Self`, de associerade typerna i `(:type Item)` och `<U>` i varje metods namn. Ett namn
  som dyker upp första gången någon annanstans (argument, returvärde, `the`/`lambda` i kroppen) blir ingen
  typvariabel; det är `unknown type`.
- **Dokumentationssträngar**: en strängliteral direkt efter namnet, före fälten, blir dokumentationssträngen
  (`(defstruct Name "doc" (field Type)...)`, samma position som CL:s `defstruct`). Ett fält har alltid
  formen `(name Type ...)` och kan aldrig vara en bar sträng, så det finns ingen tvetydighet. Hämta den med
  `(documentation Name)`.

#### make-instance — skapa ett värde

```lisp
(make-instance 'Name :field1 value1 :field2 value2 ...)
```

Ett structvärde skapas med `make-instance`, som i CLOS.

```lisp
(defstruct point (pub x i32) (pub y i32 0))

(make-instance 'point :x 1 :y 2)
(make-instance 'point :y 2 :x 1)      ; i valfri ordning
(make-instance 'point :x 1)           ; y får sitt standardvärde 0
```

- Typnamnet skrivs som en symbol citerad med `'`. Den väljer ingen typ vid körning; typen bestäms vid
  kontrollen (som `'vector` i `concatenate`).
- Fält anges som par `:namn värde`. Värdena evalueras en gång var, i den skrivna ordningen.
- Ett fält som inte anges får sitt standardvärde. Att inte ange ett fält utan standardvärde är ett typfel,
  liksom ett okänt fält och samma fält angivet två gånger.
- En generisk structs typargument härleds ur värdena och den förväntade typen. De kan också skrivas ut,
  som i `'Box<int>`.

  ```lisp
  (defstruct Box<T> (v T))
  (make-instance 'Box :v 1)                    ; Box<int>
  (the Box<f64> (make-instance 'Box :v 1.5))   ; Box<f64>
  (make-instance 'Box<int> :v 7)
  ```

- Utanför den modul som definierar typen kan fält som inte är `pub` inte anges. Har ett sådant fält inget
  standardvärde kan andra moduler inte skapa värdet alls. För att låta dem göra det, skriv en
  `pub`-konstruktor i `impl` (3.5).

#### Alternativlista

En lista `(Name option...)` på namnets plats anger alternativ (samma plats som i CL).

```lisp
(defstruct (point (:copier copy-point))
  (x i32 0)          ; ett tredje element är platsens standardvärde
  (y i32 0))

(copy-point p)       ; en grund kopia (som CL:s copier)
```

- **`:copier`**: genererar en **instansmetod** som returnerar ett nytt värde med samma platsvärden. Grund,
  som CL:s copier.
- **`:include Parent`**: lägger föräldrens platser först (standardvärden ärvs också; föräldern får finnas i
  en annan fil). **Det skapar ingen typrelation**: barnet är inte en subtyp av föräldern, förälderns
  metoder gäller inte barnet, och det finns inget test vid körning som länkar de två. Det här språket har
  ingen subtypning; gemensamma gränssnitt är `deftrait`s uppgift. Bara *listan* över platser förenas.
- Alternativ som utelämnats, och varför:
  - **`:constructor`**: en konstruktor skrivs i `impl` som en statisk metod (3.5). Att skriva det här
    alternativet är ett fel som visar hur man skriver om det.
  - **`:conc-name`**: i CL sätter det ett prefix på accessorer för att undvika krockar i en enda platt
    funktionsnamnrymd. Här är accessorer metoder som dispatchas på mottagarens typ, så krockar uppstår inte,
    och ett prefix skulle bryta `instance::field` (som bara känner till platsnamnet).
  - **`:predicate`**: svarar vid körning på "är detta värde en `point`?". Här bestäms ett värdes typ vid
    kompilering, och ett värde som kan vara en `point` förekommer bara som `Sexpr` eller som trait-objekt
    (`:dyn`). Att fråga efter typen där sköts av `match`s downcast-mönster (`((point :x) ...)`,
    `(the point p)`, [4.3](#43-match--mönstermatchning)), som samtidigt tar ut innehållet. Ett predikat som tar ett argument av
    bestämd typ skulle bara kunna returnera `true`.
  - **`:type` / `:initial-offset` / `:named`**: dessa ersätter värdets representation med en lista eller
    vektor. Representationen tillhör kompilatorn och kan inte observeras från språket.

### 3.7 defenum — enums (summatyper)

```lisp
(defenum Name
  (Variant1 Type1 Type2...)   ; en variant med nyttolast (positionella fält)
  (Variant2)                  ; en variant utan nyttolast
  ...)

; generisk
(defenum Option<T>
  (Some T)
  (None))
```

- Varje variant har formen `(VariantName FieldType...)`. Fält är bara positionella (de har inga namn).
  Minst en variant behövs, och namn kan inte upprepas.
- Värden byggs, som med de inbyggda `Option`/`Result`, kvalificerade eller genom `use`:
  `(Name::Variant1 a b)`, eller `(Variant1 a b)` efter `(use Name)`.
- De kan plockas isär med `match` / `if-let`. `match` kontrollerar uttömmande täckning (den måste täcka
  varje variant eller ha en `_`):
  ```lisp
  (match opt
    ((Some v) v)
    ((None) 0))
  ```
- Metoder och statiska metoder skrivs i `impl` (3.5), som för `defstruct`.
- För att göra själva enumen `pub` skriver man `(pub defenum ...)`.
- **Dokumentationssträngar**: samma position och regler som `defstruct`, direkt efter namnet, före
  varianterna (`(defenum Name "doc" (Variant ...)...)`). Hämta den med `(documentation Name)`.

### 3.8 deftype — typalias

```lisp
(deftype meters i32)
(deftype fallible<T> Result<T,string>)
(deftype pred (fn (i32) bool))

(defun double ((m meters)) meters (* m 2))
(defun parse ((s string)) fallible<i32> ...)
```

CL:s `deftype`, avgränsad till det som är meningsfullt i ett statiskt typat språk: **ett sätt att stava en
typ, inte en typ**.

- Namnpositionen är densamma som för `defun`, och generiska argument skrivs `Name<T,U>`. På
  användningsstället behövs exakt det deklarerade antalet typargument (för många eller för få är ett fel
  på stället).
- Expansionen sker **inuti typtolkaren**. Så ingenting längre ned känner till att aliaset finns:
  monomorfiseringsnycklarna, dumpar, kompileringsvägen och **felmeddelanden** visar alla den expanderade
  formen. Om `(f "x")` misslyckas mot en funktion som kräver `meters` säger meddelandet `i32`.
- **Det är inte en ny typ.** `(deftype meters i32)` gör `meters` och `i32` till samma typ, så att blanda
  ihop dem upptäcks inte. Om du vill hålla dem isär, använd `defstruct`.
- **Det är inte ett predikat.** CL:s `(deftype small () '(integer 0 9))` beskriver en *mängd värden* som
  `typep` testar vid körning, men här är typer en klassificering vid kompilering utan vittne vid körning,
  så ett alias som begränsar värden skulle inte ha något att begränsa.
- **Det kan inte innehålla sig självt.** Ett alias expanderas där det är skrivet, så det finns ingenstans
  för det att rekursera till. Rekursiva datatyper skrivs med `defstruct`/`defenum`.
- Det delar namnrymd med typer och traits (inom en modul kan det inte ha samma namn som en
  `defstruct`/`defenum`/`deftrait`). Gör det publikt med `(pub deftype ...)` och hämta in det med
  `(use m::meters)`.
- **Dokumentationssträngar**: direkt efter namnet, före typen (`(deftype Name "doc" Type)`).

### 3.9 deftrait / impl — traits

```lisp
(deftrait TraitName (SuperTrait...)      ; listan över supertraits är obligatorisk; () om inga
  (:type AssocName)                       ; associerade typer (hur många som helst, valfritt)
  (defmethod method-name (self params...) RetType)          ; ingen kropp = måste implementeras
  (defmethod method-name (self params...) RetType body...)) ; med kropp = standardimplementation

(impl TraitName TargetType
  (:where (Trait A)...)                   ; gränser som gäller hela impl (valfritt)
  (:type AssocName ConcreteType)          ; gör en associerad typ konkret
  (defmethod method-name (self params...) RetType body...))
```

Genom `impl` registreras varje metod som en metod hos `TargetType` och anropas som en metod i en inneboende
`impl` (3.5). Metoderna i ett traits `impl` är alltid publika, utan `pub`. Traits refereras som
traitgränser i `:where`-satserna hos generiska funktioner (se [3.1 defun](#31-defun--funktionsdefinitioner)). Ett traitnamn kan också vara en
`::`-sökväg som `m::Trait`.
Metoddeklarationerna i en `deftrait` och metoderna i ett traits `impl` skrivs med `defmethod`, precis som i en inneboende `impl` (`(method-name (self ...) ...)` utan `defmethod` är ett fel).

**Listan över supertraits (obligatorisk)**: skrivs alltid direkt efter traitnamnet. Varje element är ett
bart traitnamn, eller, om det traitet har associerade typer, `(Trait (Assoc Type))` med **alla dess
associerade typer fastlagda**.

```lisp
(deftrait Equal () ...)                       ; inga supertraits
(deftrait Ord (Equal) ...)                    ; Rusts trait Ord: PartialEq
(deftrait CharSource ((Iter (Item char)))  ; fastlägga en associerad typ
  (defmethod rewind (self) ()))
```

Arv har tre effekter. (1) `impl Ord X` kräver att `impl Equal X` skrivs **först** (en regel om
skrivordning: den enda form som kan avgöras deterministiskt i REPL och med stegvis `load`, och strängare
än Rust). (2) `(:where (Ord T))` ensamt låter dig anropa också `Equal`s metoder. (3) `Equal`s metoder kan
anropas genom en `:dyn Ord`, och ett värde av `:dyn Ord` kan skickas som det är där en `:dyn Equal` krävs
(uppkastning). Att ett subtrait omdeklarerar en metod med samma namn som sin förälder, och att ärva metoder
med samma namn från två föräldrar, är båda fel (en vtable har en plats per namn). Diamantarv slås ihop till
en plats.

**Standardimplementationer**: en kropp efter signaturen används när en `impl` utelämnar metoden. Kroppen
löses upp i **namnrymden för den modul** där traitet är skrivet, så den kan anropa icke-publika funktioner
i den modulen. Metoder med kroppar kan också ha `:where`-satser och dokumentationssträngar. Kroppen
typkontrolleras **en gång, vid deklarationsstället**, med `Self` kvar som en typvariabel (begränsad av
`Self: själva traitet`), som i Rust: fel som skulle misslyckas för varje `impl` och varje implementerande
typ, även i standardvärden som ingen `impl` någonsin utelämnar, fångas där. Anrop på `self` till metoder i
själva traitet eller dess supertraits passerar genom den här gränsen, och associerade typer är fastlagda
till sig själva, så en signatur som returnerar `Item` matchas mot kroppen utan att känna till den konkreta
typen.

**En metods egna typparametrar**: även ett traits metod kan deklarera egna typparametrar genom att skriva
`<U>` i sitt namn. En metod i en `impl` deklarerar lika många (namnen är fria; de motsvarar varandra efter
position), och dess signatur följer traitets med dem insatta. Typparametrarna härleds ur argumenten vid
varje anrop. En metods `:where` begränsar dess egna typparametrar; en metod i en `impl` ärver de begränsningarna och kan inte lägga till fler. Ett trait med en sådan metod kan inte vara en `:dyn` (en vtable-plats har bara en
ingångspunkt).

```lisp
(deftrait Mapper ()
  (defmethod map-it<U> (self (f (fn (int) U))) U))
(defstruct Cell (v int))
(impl Mapper Cell
  (defmethod map-it<W> (self (f (fn (int) W))) W (f self::v)))

(map-it (make-instance 'Cell :v 3) (lambda ((n int)) bool (> n 2)))   ; => true
```

**Implementationer per instansiering**: en generisk typ kan ha en egen `impl` för varje instansiering
(`(impl Show Box<int> ...)` och `(impl Show Box<string> ...)`). `:dyn`, `:where`-gränser, associerade typer
och `print-object` gäller per instansiering, och en instansiering utan `impl` (`Box<f64>`) implementerar inte
traiten. Samma trait kan inte implementeras både för `Box<T>` och för `Box<int>` (samma regel som för metoder
i 3.5). En supertrait behöver bara vara implementerad för den instansieringen (av en `impl` för `Box<int>`
eller för `Box<T>`).

**Generella implementationer (blanket implementations)**: att göra målet till en typvariabel
implementerar traitet på en gång för varje typ som uppfyller gränserna.

```lisp
(deftrait Clamp (Ord)
  (defmethod clamp (self (lo Self) (hi Self)) Self
    (if (< self lo) lo (if (< hi self) hi self))))
(impl<T> Clamp T (:where (Ord T)))          ; ingen kropp alls; allt är standardimplementationen
```

**Ingen kod genereras förrän en konkret typ faktiskt använder det** (en gång per typ, med samma mekanism
som vanlig monomorfisering). Ett trait kan ha högst en generell implementation. Om en typ har en
explicit `impl` har den företräde. Typkontrollen av kroppen är skild från genereringen: den görs en gång på
deklarationsstället, **med målet kvar som en typvariabel** (som i Rust), så även en implementation som
aldrig används får sina fel fångade där om de skulle misslyckas för varje mål under de deklarerade
gränserna. Anrop som motiveras av gränserna (`(< self other)` under `(:where (Ord T))` och så vidare)
passerar, som i kroppen av en generisk `defun`.

**Statiska metoder**: en trait kan ha metoder som inte tar `self` (Rusts associerade funktioner). På en konkret
typ anropas de med `(Type::name args...)`; på en typvariabel som traiten begränsar, med `(T::name args...)`. Vilken
`impl`:s metod det är avgörs när monomorfiseringen bestämmer `T`. I en standardimplementation skriver man
`(Self::name args...)`.

```lisp
(deftrait Zero ()
  (defmethod zero () Self))
(impl Zero int (defmethod zero () int 0))
(impl<T> Zero Vector<T> (defmethod zero () Vector<T> (Vector::new)))

(defun zeros<T> ((n int)) Vector<T> (:where (Zero T))
  (let ((v (the Vector<T> (Vector::new))))
    (dotimes (i n) (push v (T::zero)))
    v))

(the Vector<int> (zeros 3))   ; => #(0 0 0)
```

En statisk metod väljs inte utifrån ett värde (`(zero x)` går inte att skriva). En trait som har en statisk metod
kan inte vara en `:dyn`.

**Dokumentationssträngar**: ett `deftrait` kan ha en dokumentationssträng för hela traitet, som en
strängliteral direkt efter listan över supertraits, före posterna
(`(deftrait Name () "doc" (:type ...) (method ...)...)`). En signatur utan kropp kan inte ha en
dokumentationssträng: en avslutande sträng skulle själv vara returvärdet för en standardimplementation, så
de två kunde inte skiljas åt.

De traits standardbiblioteket tillhandahåller: **`Iter`** (`next` / associerad typ `Item`; grunden för
`doiter` och sekvensfunktionerna), **`Equal`** (den trait som `equal` använder),
**`Ord`** (ärver `Equal`; bara `<` måste implementeras, och `<=` / `>` /
`>=` är standardimplementationer), **`Error`** (`message` / `source`; `:dyn Error` för att
hantera feltyper enhetligt), **`print-object`** (en utskriftsform per typ), **`Pathish`**
(pathname-designatorer: en sträng eller ett `pathname`), och strömhierarkin **`Stream`** →
**`InputStream`** / **`OutputStream`** → **`CharInput`** / **`CharOutput`** → **`PeekInput`**.
Vilka typer som implementerar vilka traits finns i [types.md](types.md); metoderna för varje trait finns i
[Standardtraits](functions/traits.md), [Feltyper](functions/option-result.md#3-feltyper-och-traitet-error),
[print-object](functions/printing.md#5-print-object-utskriftsform-per-typ) och
[Strömmar](functions/streams-files.md). Om du gör `impl` av `Iter` för din egen samlingstyp fungerar
`doiter` (kapitel 5) och `map` / `filter` / `sort` och liknande på den som de är.

Trait-anrop är **statiska** som standard (upplösta efter mottagarens statiska typ). För att hantera värden
vars konkreta typ avgörs vid körning ger trait-objekttypen `:dyn Trait` (kapitel 2) dynamisk dispatch
genom en vtable:

```lisp
(deftrait Drawable () (defmethod draw (self) string))
(defstruct circle (r i32))
(defstruct square (side i32))
(impl Drawable circle (defmethod draw (self) string "circle"))
(impl Drawable square (defmethod draw (self) string "square"))

(defun render-all ((xs Vector<:dyn Drawable>)) ()
  (doiter (d (iter xs)) (println "~a" (draw d))))   ; ett anropsställe, ett svar per implementation
```

Bara traits där "varje metod har en `self`-mottagare, inte använder `Self` någon annanstans än på
mottagaren, och själv varken är generisk eller variadisk" kan göras till `:dyn` (ärvda metoder måste uppfylla
samma villkor).

Bara typer vars värden har en representation på heapen kan läggas i en `:dyn`-ruta:

| Kan läggas in | Kan inte läggas in |
|---|---|
| `defstruct` / `defenum`-typer (inklusive `Vector<T>`, `cons-cell<A,B>`, `Result<T,E>` och standardbibliotekets structs), `HashTable<K,V>`, `Sexpr`, `int`, `ratio`, `f64`, `string`, `random-state` | Heltal med fast bredd (`i8` till `u32`), `f32`, `bool`, `char`, `symbol`, `()`, funktionstyper, och `Option<T>` utan ruta ([körtidsrepresentationen av Option](functions/option-result.md#2-körtidsrepresentationen-av-optiont)) |

Att placera ett värde av en typ som inte kan läggas in där en `:dyn` förväntas är ett typfel. För att
hantera sådana värden genom `:dyn` omsluter man dem i en struct, som i `(defstruct flag (v bool))`.

### 3.10 module / use — namnrymder

```lisp
(module path body...)      ; path är en följd av segment som foo eller foo::bar
(in-module path)           ; härifrån till slutet av den här enheten, inuti path (den platta formen av module)
(use path...)              ; ge funktioner, typer och moduler alias i den aktuella namnrymden
(use Type::member)         ; gör en konstruktor eller statisk metod i en typ användbar under det nakna namnet
(use Type::*)              ; gör alla en typs konstruktorer och publika statiska metoder användbara under nakna namn
(pub use path...)          ; gör det som tas in nåbart även via den här modulens väg
(import path...)           ; samma som use (en CL-kompatibel stavning)
(shadowing-import path...) ; ett use som medvetet tar ett bart namn som redan används
(shadow name...)           ; gör ett namn som standardbiblioteket erbjuder till modulens eget namn
```

- `module` skapar en namnrymd. **Typer är inte namnrymder** (som i Rust har en typ bara statiska metoder och
  metoder).
- `(use Type)` tar bara in typens namn. En enums varianter och statiska metoder skrivs genom typens
  namn, som `Option::Some` eller `Chan::new`. Även efter `(use std::sync::Chan)` är ett naket `(new 1)`
  ett fel, om ingen funktion med namnet `new` är definierad någonstans.
- För att använda en typs konstruktorer och statiska metoder under nakna namn tar man in dem en i taget,
  som `(use std::sync::Chan::new)`, eller tar in alla konstruktorer och publika statiska metoder med
  `(use Type::*)` (en structs konstruktor ingår inte, eftersom en struct skapas med `make-instance`). De
  kan inte återexporteras med `pub use`.
- Samma nakna namn kan inte tas in från två olika typer
  (`(use std::sync::Chan::* std::sync::WaitGroup::*)` är ett fel, eftersom båda har `new`). Att ta in
  ett namn som är detsamma som en funktion, global variabel eller ett makro som modulen definierar är
  också ett fel. För att medvetet ersätta används `shadowing-import`.
- Standardbiblioteket erbjuder alla moduler `Some`/`None` från `Option` och `Ok`/`Err` från `Result`, så
  de kan användas under det nakna namnet utan `use` (på samma sätt som Rusts prelude tar in
  `Some`/`None`/`Ok`/`Err`).
- **Ett namn har en betydelse.** Funktioner, globala variabler, makron och symbolmakron delar en namnrymd, och inom en
  modul kan inte två av dem ha samma namn (ett fel oavsett vilken som definieras först). Funktioner och
  variabler har inte separata namnrymder som i CL. För samma namn i olika moduler är det närmaste synligt.
- Upplösning av ett naket namn `n` (i anropspositionen `(n a ...)`; namn på specialformer bestäms före
  detta):
  1. Lokala (parametrar samt bindningarna i `let`, `labels`, `macrolet` och `symbol-macrolet`)
  2. Om modulnamnet `n` är ett makro, det makrot
  3. Konstruktorer och statiska metoder: de som tagits in med `use`, och konstruktorerna för `Sexpr`
     (`Sym`, `Int` med flera) och för `Option`/`Result` som standardbiblioteket erbjuder
  4. Metoden `n` hos typen för det första argumentet (metoder söks **bara utifrån typen hos det första
     argumentet**)
  5. Om modulnamnet `n` är en funktion eller en global variabel, den (för en global variabel anropas
     funktionen som är dess värde)

  Ett modulnamn söks i den aktuella modulens egna definitioner, sedan i `use`-aliasen, sedan i de namn som
  standardbiblioteket erbjuder, och bestäms av den första träffen. Föräldramoduler genomsöks inte. För att
  använda en föräldramoduls definition skriver man en definition som har `pub` som en sökväg från roten som `::geo::f`,
  eller tar in den med `use`. Samma regel gäller där en funktion skickas som värde; "typen
  för det första argumentet" i steg 4 är då den första parametertypen i den funktionstyp som förväntas där
  (att skriva `norm` där `(fn (pt) int)` förväntas ger metoden `norm` hos `pt`). Är den förväntade typen
  inte bestämd än hoppas steg 4 över.
- **Namnen som standardbiblioteket erbjuder** kan användas i varje modul utan `use`: de primitiva
  typerna, `Option`/`Result`/`Vector`, iteration, S-uttryck och listor, sekvensfunktionerna,
  styrmakrona, jämförelse och de aritmetiska traitsen; varje namn som också är ett namn i Common Lisps
  paket `COMMON-LISP`; och typerna som dessa nämner. Alla andra namn — bland dem hjälpmedlen för
  samtidighet, nätverk och filer — tas in med en `use`, som `(use std::sync::Chan)`, eller skrivs med
  sin väg, `std::sync::Chan` (listan finns i [Namn som behöver en `use`](functions/README.md#namn-som-behöver-en-use) bland de inbyggda
  funktionerna). `use` tar in funktioner, globala variabler, makron, typer, traits, `deftype`-alias
  och moduler. En `use` gäller bara i modulen där den står: för att använda ett namn i en
  `(module ...)` skriver man `use` där inne.
- En kvalificerad sökväg `a::...::n` löses upp till ett modulnamn (makro, funktion eller global variabel) i
  den modul som `a::...` namnger, eller till en variant eller statisk metod hos en typ. `x::f` i en
  värdeposition (där `x` namnger ett värde) är en fältläsning.
- **`use` påverkar formerna efter det.** En fil läses en form i taget, och beroenden löses precis före
  formen kontrolleras, så att skriva `m::f` **ovanför** `(use m)` ger `unresolved path`. Sätt `use` överst i
  filen.
- **`use` kan ta flera sökvägar** (`(use a::f b::g)`). `import` är en CL-kompatibel stavning med samma
  beteende.
- **För att definiera ett namn som standardbiblioteket erbjuder skriver man först `(shadow
  name...)`.** Utan det är `(defun length ...)` ett fel. Från där `shadow` läses är `name` inom den
  modulen (filen, eller kroppen av den omgivande `module`) modulens eget namn, och
  standardbibliotekets definition syns inte längre under det bara namnet. Den kan fortfarande
  användas genom att skriva dess sökväg, som `std::seq::length`. Andra moduler påverkas inte.
  Reserverade ord (namnen på specialformer) kan inte `shadow`as. Det fungerar som CL:s `shadow`.
- **Ett `use` vars bara namn redan är upptaget rapporteras.** Upplösning av ett bart namn tittar på modulens
  egna definitioner före alias, så `(use m::twice)` efter `(defun twice ...)` **gör ingenting**. Om du
  menar det, skriv `shadowing-import` (det kan fortfarande inte slå en definition, eftersom det inte finns
  något sätt att ta bort en; det slår bara tidigare alias).
- **`in-module` är den platta formen av `(module path body...)`.** Att skriva `(in-module geometry)` lägger
  allt därifrån till slutet av enheten (filen, eller kroppen i den omslutande `module`) inuti `geometry`.
  Det hamnar **inuti** filens egen modul (`main::geometry` för `main.typl`). Två i rad nästlas i ordning. Det
  skiljer sig från CL:s `in-package`, och har ett annat namn: i det här systemet är filen redan en modul,
  så det finns inget att "välja", och allt en form kan göra är att nästla.

### 3.11 Filer och moduler (projekt med flera filer)

Filens sökväg relativt källroten är modulens sökväg:
innehållet i `<root>/geo/point.typl` omsluts implicit i modulen `geo::point`
(en katalog är också ett segment, i Rust- / Python-stil). Ett explicit `(module bar ...)` i filen
nästlas **inuti** den (`geo::point::bar`), så den härledda sökvägen och en explicit deklaration krockar
aldrig.

- **Källrot**: lägg en manifestfil `typelisp.toml` i projektets rot (den får vara tom; valfritt kan en rad
  `src = "src"` namnge källkatalogen). Den hittas genom att gå uppåt från katalogen för målfilen. Utan
  manifest är katalogen för ingångsfilen (den aktuella katalogen för REPL) roten.
- **Inläsning vid behov**: när `(use geo::point)` refererar till en modul som inte lästs in än läses den
  matchande filen (`geo/point.typl`) in, typkontrolleras och registreras automatiskt. `use a::b::c` söker
  det längsta prefixet först: `a/b/c.typl` → `a/b.typl` → `a.typl` (eftersom `c` kan vara en post inuti en
  modul). Definitioner som syns från andra moduler behöver `pub` ([3.13 pub](#313-pub--synlighet)).
- **Cirkulära referenser är fel**: kedjan rapporteras i formen
  `circular module dependency: a -> b -> a`.
- **Körning**: `typl <file.typl>` kör en fil (utan argument, REPL). `use` i REPL löser upp filer enligt
  samma regler.
  Definitioner som skrivs i REPL:en hamnar i modulen `user` (`(module m ...)` skrivet i REPL:en är
  `user::m`).
- **Kapacitet för cons-arenan**: `typl --heap-cells N` sätter **startkapaciteten** för cons-cellsarenan
  (standard 65536; formen `--heap-cells=N` fungerar också, både för att köra filer och för REPL). Arenan
  **växer genom att lägga till mer** när den tar slut. Tillväxtgränsen är 256 gånger startkapaciteten,
  och en allokering bortom den ger `heap exhausted`: startkapaciteten betyder "allokera så här mycket från
  början", och gränsen betyder "bortom detta, behandla det som en läcka".

### 3.12 load — platt inläsning

```lisp
(load "path")   ; bara på toppnivå; path är en strängliteral
```

- **Platt inläsning** i CL-stil: läser formerna i målfilen **in i den aktuella namnrymden** som de är (utan
  att omsluta dem i en modul, till skillnad från `use`). Bara på toppnivå (inuti en funktionskropp är det
  ett typfel).
- `path` är relativ till katalogen för den inläsande filen (från REPL, till processens cwd). Om den inte har
  någon filändelse läggs `.typl` till.
- `(load ...)`/`(use ...)` i den inlästa filen bearbetas också rekursivt.
- **Den läser en form i taget och kör den på stället** (som CL:s `load` gör). Form *k* har körts klart
  innan *k+1* läses: även om det finns ett syntax- eller typfel mitt i har formerna före det redan körts.
  Modulfiler som läses in med `use` är annorlunda: de kontrolleras som en enhet och att köra dem överlåts åt
  den som gjorde `use` på dem (motsvarar CL:s `compile-file`).

### 3.13 pub — synlighet

```lisp
(pub defun ...)
(pub defsignature ...)
(pub defffi ...)
(pub defvar ...)
(pub defparameter ...)
(pub defconstant ...)
(pub defmacro ...)
(pub defmethod ...)
(pub defstruct ...)
(pub defenum ...)
(pub deftrait ...)
(pub deftype ...)
```

`pub` kan bara sättas på de tolv sorterna ovan och på `use` (inte på `module`/`impl`).
`(pub use path...)` **återexporterar** det som tas in: andra moduler når det genom en väg via den här
modulen (`m::name`) och tar in det med `(use m::name)`. Bara en definition kan återexporteras, inte en
modul.
Det skrivs med
definitionens nyckelord direkt efter `pub`, inte i formen `(pub (defun ...))` som omsluter definitionen med
parenteser. Ett `pub` gör exakt en definition publik (flera definitioner kan inte markeras på en gång).

Metoderna i en `impl` görs publika post för post, som `(pub defmethod name ...)` (3.5). Structfält skrivs
`(pub x i32)` (3.6).

### 3.14 defmacro — makrodefinitioner

```lisp
(defmacro name (required... &optional opt... &rest rest-name &key key... &environment env) body...)
```

- Alla parametrar och returvärdet är alltid `Sexpr`, så inga typannoteringar skrivs.
- Ohygieniska makron i CL-stil (att undvika krockar med `gensym` är makroförfattarens ansvar).
- Lambdalistan följer CL:s ordning `required &optional &rest &key` (varje markör högst en gång, och bara i
  den här ordningen).
  - `&optional` … valfria argument. `name` eller `(name default-expr)`. Standarduttrycket utvärderas vid
    expansionstillfället (det kan referera till parametrar bundna tidigare) och binds när argumentet
    utelämnas (utan standardvärde, den tomma listan `()`).
  - `&rest name` … tar emot de återstående positionella argumenten tillsammans som en `Sexpr`-lista.
  - `&key` … nyckelordsargument. `name` eller `(name default-expr)`. Anroparen skickar dem som
    `:name value` (i vilken ordning som helst). När de utelämnas används standarduttrycket (den tomma
    listan `()` om det saknas). Okända nyckelord eller en `:key`-följd av udda längd är fel.
- `&environment env` … får stå var som helst i lambdalistan (högst en gång). Den tar inget argument
  från anropet; `env` binds till miljön vid makroanropets plats (av typen `std::eval::Environment`).
  Skickad till `(macroexpand form env)` expanderar den även bindningarna från `macrolet` och
  `symbol-macrolet` runt anropet ([Makron](functions/system.md#8-makron)).
- Exempel: `(defmacro pair (x &optional (y 1)) ...)` / `(defmacro make (&key (a 0) (b 9)) ...)`.

### 3.15 macrolet / symbol-macrolet — lokala makrobindningar

```lisp
(macrolet ((name (lambda-list) body...) ...) body...)   ; makron med lexikal räckvidd
(symbol-macrolet ((name expansion) ...) body...)         ; ett namn står för en form
```

Båda är **uttrycks**-specialformer, och ingenting finns kvar vid körning (det som kompileras är den
expanderade formen av kroppen). Lambdalistan är densamma som för `defmacro`. De detaljerade reglerna och
exemplen finns i
[Lokala makrobindningar](functions/system.md#9-lokala-makrobindningar-macrolet--symbol-macrolet).

Definitionsformen på toppnivå `(define-symbol-macro name expansion)` är den globala motsvarigheten
till `symbol-macrolet` ([Makron](functions/system.md#8-makron)).

### 3.16 `#[test]` — testfunktioner

```lisp
(use std::error::assert-equal)
#[test]
(defun adds () ()
  (assert-equal (+ 1 2) 3))
```

En `defun` märkt med `#[test]` är en testfunktion, som `typl test` anropar en i taget (som Rusts `#[test]`). Den får inte ta några argument och måste returnera `()` eller `Result<(), E>` (den kan inte heller ta typparametrar). Den behöver inte `pub`. Ett test som returnerar ett `Result` misslyckas genom att returnera ett `Err`, och felet visas, så `E` måste implementera `Error` eller `print-object` (precis som Rust kräver `Debug` av ett tests feltyp). Ett `Error` visas med `describe-error` (meddelandet och kedjan av orsaker), allt annat med `print-object`. Även `:dyn Error` är ett `Error`, så ett test kan samla olika fel i en typ och returnera den.

```lisp
(use std::num::ParseIntError std::num::parse-int)
#[test]
(defun parses () Result<(),ParseIntError>
  (match (parse-int "12")
    ((Ok _) (Result::Ok ()))
    ((Err e) (Result::Err e))))
```

- **En vanlig körning och `compile-file` hoppar över den**, utan att ens kontrollera innehållet (precis som Rust bara kompilerar tester med `--test`). Programmet självt kan inte anropa en testfunktion.
- Ett test kan skrivas i vilken fil som helst som innehåller funktioner, inuti vilken `module` som helst. Tester kan också ligga separat i projektets mapp `tests/`.
- Ett test misslyckas genom en `panic`, ett körtidsfel eller genom att returnera ett `Err`. Kontrollera med `assert`, eller med `assert-equal`, som skriver ut båda sidorna ([System](functions/system.md)). När ett test misslyckas körs resten ändå.

```sh
typl test                 # kör alla tester i projektet i den här mappen
typl test parse           # bara de vars namn (hela namnet, som `tests::more::parse-int`) innehåller parse
typl test foo.typl        # testerna i foo.typl (och i filerna den använder)
typl test foo.typl parse  # av dem, de som har parse i namnet
```

I ett projekt (den `typelisp.toml` som hittas genom att gå uppåt i mapparna) laddar `typl test` varje `.typl`-fil under källmappen och varje `.typl`-fil under mappen `tests/` bredvid `typelisp.toml`. Modulen för en fil under `tests/` ges av dess sökväg från mappen med `typelisp.toml` (`tests/parse.typl` är `tests::parse`).

`typl test` **kör inte uttrycken på toppnivå** i filerna den laddar. Det är programmets eget arbete, som en testkörning inte gör (precis som `go test` inte anropar `main`). Definitioner (`defun`, startvärdet för en `defvar` och så vidare) och registreringar av läsarmakron sker som vanligt. Finns det ett typfel någonstans körs inget test alls.

Resultatet är en rad per test, med orsakerna till misslyckandena samlade i slutet. Om ens ett test misslyckas är slutkoden 1.

```text
running 2 tests
test math::adds ... ok
test math::adds-wrong ... FAILED

failures:

---- math::adds-wrong ----
src/math.typl:9:3: panic: assertion failed: (assert-equal (add 1 2) 4)
  left: 3
 right: 4

test result: FAILED. 1 passed; 1 failed; 0 filtered out
```

Det ett test skriver ut med `print` går direkt till standard ut (det fångas inte upp). För utdata avsedda för felsökning skriver `eprint`/`eprintln` ([Utskrift](functions/printing.md)) till standard fel och blandas inte med programmets utdata.

### 3.17 `#[interrupt(N)]` / `#[exception(NAME)]` — avbrottshanterare

```lisp
(use std::board::enable-interrupt)
(defvar (*received* int) 0)

#[interrupt(7)]
(defun on-uart () ()
  (unsafe (volatile-write-u32 #x4000400C 1))   ; nollställ det som utlöste avbrottet
  (setf *received* (+ *received* 1))
  ())

(defun main () ()
  (enable-interrupt 7)
  ...)
```

I ett program kompilerat för en mikrokontroller (avsnitt 3.8 i [Kompilera](../guide/compile.md)) är detta de funktioner som anropas när ett avbrott kommer. `#[interrupt(N)]` gör en funktion till hanterare för kringutrustningsavbrottet `N` (0 till 239), och `#[exception(NAME)]` för kärnans undantag `NAME`, ett av `NonMaskableInt`, `MemoryManagement`, `BusFault`, `UsageFault`, `SVCall`, `DebugMonitor`, `PendSV`, `SysTick` (`HardFault` tillhör körtidsmiljön och avslutar programmet).

- För Arduino Uno är numreringen och sättet att slå på annorlunda, och `#[exception(NAME)]` och `enable-interrupt` kan inte användas ([Kompilera](../guide/compile.md), avsnitt 3.9). Det som sägs om körtidsmiljön nedan gäller Cortex-M.
- För en Cortex-M0+ är `N` 0 till 31, och `NAME` kan bara vara `NonMaskableInt`, `SVCall`, `PendSV` eller `SysTick`.
- För RISC-V är `N` avbrottets nummer i `mcause` (0 till 31), och `#[exception(NAME)]` kan inte användas. Det som sägs om körmiljön nedan gäller även RISC-V.
- De sitter på en `defun` på toppnivå som inte tar något och returnerar `()` (inga typparametrar heller). Ett avbrott har en hanterare, och en funktion hanterar ett avbrott.
- Ett kringutrustningsavbrott kommer inte förrän `(enable-interrupt N)` slår på det (`(disable-interrupt N)` stoppar det; se [System](functions/system.md)). Ett undantag som SysTick kommer så snart registren är inställda för att utlösa det.
- En hanterare körs genast, där avbrottet kom. Kommer det mitt i körtidsmiljöns arbete (allokering, skräpsamling, utmatning, byte av uppgift och så vidare) körs hanteraren så snart det arbetet är klart. Hanterare avbryter inte varandra.
- Ingen skräpsamling sker i en hanterare (heapen växer vid behov). Programmets tillstånd, som globala variabler, läses och skrivs som vanligt.
- En hanterare kan inte vänta. En hanterare som använder `sleep` är ett kompileringsfel. En operation som bara ibland väntar, som att ta emot från en kanal, går att använda så länge den inte behöver vänta; skulle den behöva det är det en panic.
- En `panic` eller `throw` som lämnar en hanterare avslutar programmet, som en ofångad gör.
- Inget avbrott kommer i tolken eller i ett program kompilerat för något annat än en mikrokontroller. I tolken kan en hanterare anropas som en vanlig funktion (för tester). `typl -c` för något annat än en mikrokontroller avvisar ett program med en hanterare.

## 4. Bindning och villkor

```lisp
(let ((name val) ...) body...)      ; parallell bindning
(let* ((name val) ...) body...)     ; sekventiell bindning (tidigare bindningar kan användas i senare initierare)

(if cond then else)                 ; else är obligatoriskt (alltid tre element)
(when cond body...)                 ; ett if utan else (typen Unit). defmacro
(unless cond body...)               ; negationen av when. defmacro
(cond (test1 body...) (test2 body...) ... (:else body...))   ; defmacro
(case expr
  (key1 body...)
  ((key2 key3) body...)             ; en lista av nycklar: matchar om någon av dem gör det
  (:else body...))                   ; expr utvärderas en gång. nycklar jämförs med equal.
                                     ; nycklar är "literaler" och utvärderas inte (som i CL).
                                     ; en bar symbol a betyder symbolen 'a.
                                     ; att skriva 'a är ett fel (använd den bara a). defmacro
(ecase expr (key body...) ...)      ; ett case som kräver en träff. ger panic om inget matchar. defmacro
(ccase expr (key body...) ...)      ; CL:s ccase. det finns inga restarts att erbjuda, så det är samma som ecase. defmacro
(and expr...)                       ; kortslutningsutvärdering. true med noll argument. defmacro
(or expr...)                        ; kortslutningsutvärdering. false med noll argument. defmacro
(progn body...)                     ; kör i ordning och returnerar det sista värdet
(unsafe body...)                    ; samma som progn, plus tillstånd att skriva FFI-anrop
                                     ; och råa ord. se 3.3 defffi
(prog1 form more...)                ; utvärderar allt; värdet är det av form. defmacro
(prog2 a b more...)                 ; utvärderar allt; värdet är det av b. defmacro
(the Type expr)                     ; en typannotering (ingen effekt vid körning)
```

### 4.1 unsafe — ta på sig antaganden som inte kan kontrolleras

```lisp
(unsafe body...)
```

Samma som `progn`: utvärderar kroppen i ordning och returnerar det sista värdet. Det skapar ingen räckvidd
och är ingen funktionsgräns (`break` / `return-from` går rakt igenom till utsidan). Skillnaden är att vissa
saker bara kan skrivas inuti det.

Tre saker kräver för närvarande `unsafe`: att anropa C-funktioner som deklarerats med
[defffi](#33-defffi--deklarera-c-funktioner-ffi), att göra råa maskinord (`ptr` / `c-long` / `c-ulong` /
`(ptr T)`) till värden, och [`def-c-struct` och `c-alloc`](#def-c-struct-och-typade-pekare--allokera-c-structs).

Minne som allokerats med `c-alloc` frigörs när det yttersta `unsafe` inom samma funktion lämnas. Bara det
`unsafe` har, till skillnad från `progn`, något att göra på vägen ut: frigörandet.

Det `unsafe` tar på sig är följande antaganden som kompilatorn inte kan verifiera:

- **Att typerna stämmer.** Att den deklarerade C-signaturen stämmer med den verkliga. Annars hamnar
  argument i fel register och returvärden läses med fel bredd.
- **Minnessäkerhet.** Vad C-sidan gör med det den får.
- **Processövergripande tillstånd.** Miljövariabler, signalhanterare, `errno`. Till exempel bryter ett
  anrop av `setenv` genom FFI de antaganden den här implementationens `decode-universal-time` gör när den
  räknar ut lokal tid.
- **Trådsäkerhet.**

Det är ingen väg runt typkontrollen. `(unsafe (+ 1 "two"))` passerar inte. Det som tillåts är att skriva
vissa **operationer**, inte att skriva nonsens.

Det fungerar lexikalt. Kroppen i en `lambda` som skrivs inuti `unsafe` ärver tillståndet (som med closures
inuti Rusts `unsafe`-block). Värdet kan senare anropas utifrån `unsafe`, men att skriva det där tas i sig
som att man tar ansvaret.

### 4.2 destructuring-bind — plocka isär listor efter form

```lisp
(destructuring-bind lambda-list form body...)
```

Plockar isär listan som `form` producerar **efter dess form** och binder den. Lambdalistan är den för
`defmacro` (required → `&optional` → `&rest`/`&body` → `&key`, var och en med standarduttryck), av samma
skäl som CL delar en mellan de två: de är två former som plockar isär samma sak.

```lisp
(destructuring-bind (op a b) (quote (+ 1 2)) (format false "~a ~a ~a" op a b))  ; "+ 1 2"
(destructuring-bind (head &rest tail) xs (format false "~a | ~a" head tail))
(destructuring-bind (a &optional (b 9)) (quote (1)) b)                          ; 9
(destructuring-bind (&key (x 0) y) (quote (:y 7)) (format false "~a ~a" x y))   ; "0 7"
```

- **Varje bunden variabel är en `Option<Sexpr>`.** Det här är inte en begränsning i implementationen utan
  naturen hos det som binds: S-uttryckslistor är de enda listorna i det här språket, så det finns ingen
  annan typ att ge elementen. Att falla tillbaka på `match` där en skalär behövs är samma som i en
  `defmacro`-kropp.
- **En form som inte stämmer ger panic** (motsvarar CL:s fel): för få eller för många element, en
  `&key`-följd av udda längd eller ett okänt nyckelord. `sexpr-car` är en tillåtande funktion som returnerar
  `()` för `()`, så utan kontrollen skulle en kort lista tyst bindas till en tom följd.
- **Nästlade lambdalistor stöds inte.** `defmacro` tar dem inte heller, så det finns en regel.
  `(a (b c))` binder inte tyst en underlista till `b`; det är ett fel som säger det.
- Standarduttrycken för `&optional` / `&key` **utvärderas bara när de används** (som i CL).
- Det finns inget som motsvarar CL:s `&allow-other-keys` (`defmacro` har inget heller).

### 4.3 match — mönstermatchning

```lisp
(match expr
  (pattern body...)
  ...)
```

Slag av mönster:
- `_` — jokertecken
- Ett variabelnamn — ett bindningsmönster (matchar alltid). Men om scrutineens typ har en variant med det
  namnet löses det upp som **mönstret för bart variantnamn nedan**
- Ett bart variantnamn — matchar en variant som inte tar några argument (`(match c (Red 1) (Blue 2))`). Att
  skriva en variant med fält med dess bara namn är ett aritetsfel, så skriv den inom parenteser, som i
  `(Circle r)`
- **Omedelbara literaler**: heltal / `true`/`false` / tecken — jämförs som ord
- **Värdeliteraler**: strängar / flyttal / symboler (`'foo`) / bignum-heltal / kvoter — jämförs efter värde
  med den typens `equal` ([Standardtraits](functions/traits.md#2-equal--ord-jämförelse)). Strängar jämförs
  efter innehåll, inte efter identitet
- `(:= expr)` — utvärderar vilket uttryck som helst och jämför med `equal`. Det enda sättet att jämföra
  typer som saknar literalsyntax (`defstruct`-instanser, globaler, beräknade resultat), och en
  användardefinierad `Equal`-implementation blir jämförelseregeln som den är. `expr` kan referera till allt
  som syns från grenens position (argument, yttre bindningar, globaler)
- `(Ctor sub-pattern...)` — konstruktormönster (`(Some x)` `(None)` `(Cons a d)` `(Ok v)` och så vidare)
- `(Type :slot pattern... :slot...)` — structmönster. Skriv platserna efter typnamnet som nyckelord. Följs
  ett nyckelord av ett mönster matchas platsen mot mönstret; följs det av ett annat nyckelord eller
  ingenting binds platsen till en variabel med samma namn. Platser som inte skrivs matchas inte (mönstret
  beror alltså inte på fältens antal eller ordning):

  ```lisp
  (defstruct point (x i32) (y Option<i32>))

  (defun f ((p point)) i32
    (match p
      ((point :x :y (Some b)) (+ x b))   ; binder x och matchar y mot (Some b)
      ((point :x a) a)))                 ; binder a
  ```
- `#{p0 p1 ...}` — ett tupelmönster. Varje element matchas mot sitt eget delmönster. Mot en `Sexpr`
  matchar det bara `#{..}`-data med samma antal element
- `(:or p1 p2 ...)` — ett eller-mönster: det matchar när något av alternativen matchar. Det finns en
  enda kropp, så varje alternativ måste binda samma variabler med samma typer. Det kan också skrivas
  inuti ett konstruktormönster (`(Some (:or (Circle r) (Rect r _)))`)

Att jämföra en typ som inte implementerar `Equal` med en värdeliteral / `(:= expr)` är ett typfel (det här
språket väljer att säga "dessa kan inte jämföras" i stället för att lämna en gren som tyst aldrig matchar).

**Vakter**: `:when villkor` efter mönstret väljer grenen bara när mönstret matchar och villkoret
dessutom är sant. Är villkoret falskt prövas nästa gren. Villkoret kan läsa variablerna som mönstret
band.

```lisp
(defun classify ((n int)) string
  (match n
    (0 "zero")
    (k :when (< k 0) "negative")
    (k :when (evenp k) "even")
    (_ "odd")))
```

- En gren med vakt räknas inte för uttömmande täckning (som i Rust). Dess villkor kan vara falskt,
  så varianterna den skulle täcka behöver dessutom en gren utan vakt eller ett `_`.
- Eller-mönster och vakter går att kombinera. Vakten utvärderas vilket alternativ som än matchade
  (`((:or 1 2 3) :when on "small")`).

**Värdeliteraler mot ett `Sexpr` som granskas**: `equal` för `Sexpr` är CL:s `equal`, så `'foo` /
heltal / tecken / `true`/`false` / strängar / flyttal / stora heltal / bråk kan skrivas som de är och
matchar efter innehåll (strängar efter innehåll, tal med `eql`):

```lisp
(match s ('add 1) (42 2) (#\a 3) ("hi" 4) (_ 0))
```

**Scrutineen behöver inte vara en ADT.** `string`/`symbol`/`i32`/`f64` och liknande kan matchas direkt
(det är där strängliteralmönster hör hemma). En typ utan varianter kan dock inte täckas genom uppräkning,
så `_` (eller ett bindningsmönster som fungerar som jokertecken) krävs:

```lisp
(defun kind ((s string)) i32
  (match s
    ("add" 1)
    ("sub" 2)
    (_     0)))          ; en typ utan varianter behöver `_`
```

Mot en `Sexpr`-scrutinee kan man, förutom de 19 inbyggda variantmönstren ovan, skriva
**nedkastningsmönster** (för att ta ut instanser av användardefinierade ADT:er): syntax för att få tillbaka,
med `match`, en instans av en `defstruct`/`defenum` (kapitel 3) som implicit konverterats till `Sexpr`,
som i `(list p 42)`:

- `(TypeName :slot pattern...)` — fältuppdelning med **typnamnet** först (bara structar), skriven i samma
  form som structmönstren ovan. Till exempel för `(defstruct point (x f64) (y f64))`: `(point :x :y)`.
- Ett naket variantnamn `(VariantName sub-pattern...)` — tar ut en variant ur en `defenum`. Löses som
  ett naket namn som blivit synligt genom att tas in, till exempel med `(use EnumType::*)` (samma
  synlighetsregler som när konstruktorn anropas). Till exempel för `(defenum color (Red) (Blue))`,
  `(Red)` `(Blue)` efter `(use color::*)`. Med den kvalificerade formen `(EnumType::VariantName ...)`
  behövs inget `use`.
- `(the Type pattern)` — en nedkastning av hela typen (att binda den som helhet). Den delar inte upp
  fält; den skickar värdet till `pattern` som det är. Det enda sättet att ta ut en föränderlig struct
  samtidigt som dess identitet behålls, och också det enda sättet att ta ut en
  `Vector<T>`/`HashTable<K,V>` ur en `Sexpr` (de har ingen form för fältuppdelning). Till exempel efter
  `(the point p)` återspeglas `(setf p::x 9)` också i originalinstansen i listan.

**Mönster för `Option<Sexpr>`**: typen för S-uttrycksdata är inte `Sexpr` utan `Option<Sexpr>`, och den
tomma listan är inte en variant av `Sexpr` utan `None` i `Option`. Så när man matchar en `Option<Sexpr>`
kan de 19 varianterna av `Sexpr` och `None` skrivas **platt i samma lista av grenar** (ingen yttre `match`
för att skala bort `Option` behövs):

```lisp
(defun tag ((s Option<Sexpr>)) i32
  (match s
    ((Int _)    1)
    ((Cons _ _) 2)
    ((Str _)    3)
    ((None)     0)          ; den tomma listan
    (_          9)))
```

Uttömmande täckning kontrolleras i samma platta universum: de 19 varianterna av `Sexpr` plus `None`, 20 i
allt. Att glömma `(None)` är ett fel om det inte finns en `_`. `(Some x)` kan också skrivas och binder
"något icke-tomt".

Det här sockret gäller **exakt** bara `Option<Sexpr>`. För `Option<Option<Sexpr>>` skulle det vara oklart
vilket lager `(Int n)` skalade bort, så skriv två nivåer av `match` som vanligt.

Samma nedkastningsmönster kan användas som de är på **en trait-objekt-scrutinee (`:dyn Trait`, kapitel 2)**:
`match` packar upp den och lämnar den sedan till `Sexpr`-mönstermaskineriet ovan, så ingen ytterligare
syntax behövs. Mängden implementerande typer är öppen, så den kan aldrig vara uttömmande, och `_` krävs:

```lisp
(defun area ((d :dyn Drawable)) i32
  (match d
    ((circle :r) (* (* r r) 3))    ; fältuppdelning med typnamnet först
    ((the square s) (* s::side s::side))
    (_ 0)))
```

Ett trait-objekt i ett fält i en struct eller i en variant kan matchas med samma mönster. Även här är
mängden implementerande typer öppen, så en `_`-gren behövs:

```lisp
(defstruct holder (d :dyn Drawable))

(defun size ((h holder)) i32
  (match h
    ((holder :d (circle :r)) r)
    (_ 0)))
```

**Typinferens över grenar**: alla grenar måste ha samma typ (utom grenar som divergerar, som med `panic`).
I en `match` skriven där ingen typ förväntas fyller grenarna i varandras saknade typargument:
`(Result::Ok v)` fastställer bara `T`, och `(Result::Err e)` bara `E`, men tillsammans fastställer de
`Result<T,E>`. Ett typargument som ingen gren kan fastställa vid slutet är ett fel i den grenen
(`cannot infer type argument ...`). Utanför `match` är ett typargument som inte kan fastställas ett fel på
stället.

Kontrollen av uttömmande täckning för en `match` som använder nedkastningsmönster räknar inte dem som
täckning av `Sexpr`s egna varianter (en `match` som bara listar nedkastningsmönster måste avslutas med
`_`). För generiska ADT:er (`defstruct point<T> ...` och så vidare) kan typargumenten i ett
nedkastningsmönster inte härledas, så formen för fältuppdelning (`(point ...)`) och formen med bart
variantnamn kan inte användas; ange dem med `the`, som i `(the point<i32> p)`.

**Nedkastningar tittar också på instansieringen.** Explicita typargument används för matchningen:
`(the point<i32> p)` släpper bara igenom värden av `point<i32>`, och ett `point<string>` passerar vidare
till nästa gren. Det beror på att ett värde kommer ihåg sin typ inklusive sina typargument (samma mekanism
som väljer `print-object`).

```lisp
(if-let (pattern val) then els)     ; then (med bindningar) om val matchar pattern, annars els. defmacro
(while-let (pattern val) body...)   ; slingrar medan val (omvärderas varje gång) matchar pattern. defmacro
```

## 5. Iteration

```lisp
(loop body...)                      ; en oändlig slinga. lämna med break/return
(while test body...)                ; slingrar medan test är sant. defmacro
(until test body...)                ; slingrar medan test är falskt (negationen av while). defmacro
(dotimes (var count-expr) body...)  ; utvärderar count-expr en gång och låter var gå över 0..count-1. defmacro
(do ((var init step) ...)
    (test result...)
  body...)                          ; iteration i CL-stil med parallell stegning. defmacro
(do* ((var init step) ...)
     (test result...)
  body...)                          ; den sekventiella versionen av do (let*-bindning, tilldelas i ordning). defmacro
(doiter (var coll-expr) body...)    ; itererar över ett värde som implementerar traitet Iter. defmacro

(break)                             ; lämnar bara den innersta slingan. värdet är alltid Unit
(return)                            ; lämnar bara den innersta slingan
(return value)                      ; lämnar den innersta slingan med ett värde
```

Både `break`/`return` lämnar **bara den innersta omslutande slingan** (de är inte en tidig retur från
funktionen, och de kan inte korsa en `lambda`-gräns). Typen på en `loop` är föreningen av värdetyperna för
de `break`/`return` som finns inuti den (`!` om den aldrig lämnas). För att lämna en funktion används
`return-from`, nedan.

### 5.1 `block` / `return-from` — namngivna utgångar

```lisp
(block name body...)                ; ett namngivet utgångsmål. värdet är den sista formen,
                                    ; eller värdet som skickas av return-from
(return-from name)                  ; lämnar det blocket med Unit
(return-from name value)            ; lämnar med ett värde
```

**Varje funktion i `defun` / metoder i `impl` / `labels` upprättar implicit ett block med sitt eget namn** (som i
CL). Så `(return-from f v)` är en tidig retur från funktionen:

```lisp
(defun first-even ((a i32) (b i32)) i32
  (if (= (mod a 2) 0) (return-from first-even a) ())
  (if (= (mod b 2) 0) (return-from first-even b) ())
  -1)
```

`block` är en **lexikal** utgång, och namnet **löses upp där det skrivs**: kontrollen associerar ett
`return-from` med det omslutande `block` och för in typen på dess värde i blockets utgångstyp. Så:

- Ett `return-from` utan matchande `block` är ett **typfel** (inte ett fel vid körning).
- Ett värde vars typ inte passar de andra utgångarna eller kroppens typ är ett **typfel** (samma regel som
  för `match`-grenar).
- Om block med samma namn är nästlade **vinner det inre** (CL:s skuggningsregel).
- **Det kan inte korsa funktionsgränser.** Inifrån en `lambda` kan man inte lämna till ett yttre `block`
  (`lambda` upprättar inget block: CL:s implicita block behöver ett *namn*, och anonyma funktioner har
  inget). Det som behöver korsa är `catch`/`throw` (kapitel 8, som är **dynamiskt**).

Liksom `break`/`return` (kapitel 5) är det en **statisk** utgång, så i kompilerad kod är det en förgrening
till ett basblock som är fast vid kompileringen. Om det finns ett `unwind-protect` däremellan körs dess
`cleanup` (kapitel 8).

Om du aldrig skriver `return-from` kostar det implicita blocket ingenting.

### 5.2 Utökad `loop` (CL:s LOOP)

**Om det första elementet i `loop` är ett keyword** läses den som en följd av satser. Annars förblir det
den enkla slingan ovan, och betydelsen av befintliga `loop` ändras inte (samma som CL:s egen regel för
enkel loop).

CL skriver satsorden som bara symboler (`(loop for i from 1 to 3 collect i)`), men här är **alla
keywords**: ett bart `for` vore bara en variabelreferens, och att vara ett keyword är också det som skiljer
det från en enkel slinga. Ordet som skiljer en variabel från dess värde är inget undantag: det skrivs `:=`.

```lisp
(loop :for i :from 1 :to 3 :collect i)              ; #(1 2 3)
(loop :for x :in (iter v) :when (evenp x) :sum x)
(loop :repeat 4 :for x := 1 :then (* x 2) :collect x) ; #(1 2 4 8)
(loop :for i :from 1 :to 4 :sum i :into s :finally (return (* s 2))) ; 20
```

**Variabelsatser** (skrivs före kroppssatser. Det är CL:s regel: skrivna efter kunde de läsas som "iterera
bara härifrån och framåt", så det är ett fel):

| Sats | Betydelse |
|---|---|
| `:with v := e` | Binder en gång. Får läsa variablerna från tidigare satser |
| `:for v :in s` / `:for v :across s` | Elementen i en `Iter` i ordning. CL:s skillnad mellan lista/vektor finns inte här, så dessa är två stavningar av samma sats |
| `:for v :on s` | De på varandra följande **suffixen**. CL skickar den delade svans-cons, men en `Iter` har ingen svans att dela, så var och en är en ny `Vector` |
| `:for v :from a [:to b \| :below b \| :downto b \| :above b] [:by s]` | Räkning. `:downfrom`/`:upfrom` fungerar också |
| `:for v := e [:then f]` | Börjar med `e`, och från andra gången används `f` (utan `:then`, `e` varje gång) |
| `:repeat n` | Itererar så många gånger |

Med flera `:for` stegar de **parallellt**, och slingan slutar så fort någon av dem är uttömd.

**Kroppssatser** (körs varje gång, i den ordning de skrivs):

| Sats | Betydelse |
|---|---|
| `:do form...` | För sidoeffekter |
| `:collect e [:into v]` | Samlar i en `Vector<T>` |
| `:append e [:into v]` | Lägger till innehållet i en `Iter` |
| `:sum e` / `:count e` | Summan / antalet gånger den var sann |
| `:maximize e` / `:minimize e` | Maximum / minimum. **`Option<T>`** (precis som CL returnerar nil för en tom sekvens; en godtycklig `Ord`-typ har inget minsta element) |
| `:always e` / `:never e` | `true` om alla gäller; `false` direkt när en misslyckas |
| `:thereis e` | `e` är ett **`Option<T>`**. Returnerar det första `Some`, eller `None` om det inte finns något (det är det som motsvarar CL:s "första värde som inte är nil"; för att testa en `bool`, använd `:always`/`:never`) |
| `:while e` / `:until e` | **Avslutar normalt** här (`:finally` körs, och det som samlats är svaret) |
| `:when e clause` / `:unless e clause` / `:if e clause [:else clause]` | Gör en sats villkorlig |
| `:return e` | Lämnar direkt med det värdet (`:finally` körs inte, som i CL) |
| `:initially form...` / `:finally form...` | Före slingan / vid normalt avslut |

**`:named name`** (före alla andra satser, bara en gång) omsluter hela slingan i `(block name …)`.
`(return-from name e)` kan lämna direkt även inifrån nästlade slingor, och liksom `:return` körs inte
`:finally`. Utan namn upprättas inget block: CL:s onamnade `loop` upprättar `block nil`, men det finns
inget `nil` här, och `break`/`return` (kapitel 5) ger redan "lämna den innersta slingan".

```lisp
(loop :named outer :for i :from 1 :to 3
  :do (loop :for j :from 1 :to 3 :do (if (= (* i j) 4) (return-from outer (* 100 i)) ()))
  :finally (return 0))                                  ; 200
```

Att utelämna `:finally (return 0)` är ett **typfel**. Det är bara reglerna för `block` i arbete (5.1):
utgångens typ `int` passar inte `()` som slingan lämnar när den är uttömd.

**Slingans värde** är ackumuleringen i den ackumulerande satsen om det finns en (den första, om det finns
flera), `true` för `:always`/`:never`, `None` för `:thereis`, och `()` om det inte finns någon. Om det sista
i `:finally` är `(return e)` är det värdet: CL:s idiom `finally (return …)`, det enda sättet en slinga som
inte ackumulerar kan namnge sitt eget svar.

**Skillnader mot CL / vad som inte ingår**:

- **Satsorden är keywords** (ovan).
- `:maximize`/`:minimize`/`:thereis` returnerar `Option<T>` (det finns inget nil).
- **Att bara skriva `:return`, utan vare sig en ackumulering eller `:finally`, är ett fel.** CL returnerar
  nil när den är uttömd, men det finns inget sådant här, så slingan måste säga vad dess värde är när den
  är uttömd.
- Att foga ihop parallella satser med `:and`, `:being`/dedikerad iteration över hashtabeller, `:it` och
  `:nconc` ingår inte.
- Elementtypen för `:collect` kommer från typen på det ackumulerade uttrycket. Att försöka samla en typ som
  **inte kan skrivas som ett typnamn**, som en funktionstyp, är ett fel som säger det.

## 6. Funktionsvärden och anrop

```lisp
(lambda (params) RetType body...)   ; skapar ett förstklassigt funktionsvärde (en closure)
(labels ((name (params) RetType body...) ...) body...)   ; lokala funktionsdefinitioner som kan vara ömsesidigt rekursiva
(apply f arg1 ... argN rest-list)   ; anropar f (en variadisk funktion med &rest), och sprider rest-list
```

Namngivna funktioner kan också skickas som värden som de är (som argument till högre ordningens funktioner
och så vidare).

## 7. Övriga specialformer

```lisp
(setq var value ...)                ; CL:s variabeltilldelning. bara en följd av (setf var value). defmacro
(psetq var value ...)               ; parallell tilldelning. utvärderar alla värden först, tilldelar sedan. defmacro
(psetf place value ...)             ; psetq generaliserad till platser (samma expansion). defmacro
(setf place value)                  ; tilldelning till en plats. en plats är ett variabelnamn / var::field /
                                     ; ett anrop av formen (accessor recv key...). giltigt om den
                                     ; statiska typen på recv har en instansmetod som heter
                                     ; set-{accessor} (för get i Vector<T> och HashTable<K,V>
                                     ; motsvarar set som ett undantag; annars set-accessornamn).
                                     ; värdet är det tilldelade värdet (som i CL). så
                                     ; i (if c (setf x 1) ()) har then och else inte matchande typer
(incf place)  (incf place delta)    ; place += delta (delta=1 om utelämnat). resultatet är som med setf
(decf place)  (decf place delta)    ; place -= delta (delta=1 om utelämnat)
(rotatef place1 place2 ... placeN)  ; roterar N platser (ny place1=gammal place2, ...,
                                     ; ny placeN=gammal place1). varje placs delformer utvärderas en gång
(shiftf place1 ... placeN newvalue) ; skiftar värdena för place2..N åt vänster och lägger newvalue i placeN.
                                     ; returvärdet är det gamla värdet av place1
(list e1 e2 ... en)                 ; expanderar till (cons e1 (cons e2 (... ()))). () med noll argument.
                                     ; varje element konverteras implicit till Sexpr (som CL:s cons kan
                                     ; det hålla vilket värde som helst). skalärer (int/i32/f64/ratio/char/bool/string/
                                     ; symbol) omsluts i den matchande Sexpr-varianten, och defstruct/
                                     ; defenum/Vector<T>/HashTable<K,V> och liknande går in som de är
                                     ; (utan konverteringskostnad). samma för &rest/format-argument.
                                     ; bygger, där en listtyp väntas, en lista av den typen (se nedan)
(source-file)                       ; namnet på filen den här formen lästes från (sträng). fast som en
                                     ; konstant vid kontrolltillfället. motsvarar CL:s *load-pathname*, men är
                                     ; inte en variabel: modulkroppar körs efter kontrollen, så "läses in just nu"
                                     ; kan inte förlitas på, medan det vid kontrolltillfället alltid är känt.
                                     ; för källor som inte är filer, läsarens namn för dem (<stdin>/<input>)
(quote datum)                       ; samma som 'datum. returnerar det som Sexpr-data utan att utvärdera
                                     ; bygger, där en listtyp väntas, en lista av den typen (se nedan)
(quasiquote template)               ; samma som `template. bäddar in uttryck i mallen med ,/,@
                                     ; bygger, där en listtyp väntas, en lista av den typen (se nedan)
(documentation name)                ; returnerar dokumentationssträngen för name (ett bart namn eller Type::method) som Option<string>
(panic message)                     ; message: string. avslutar onormalt med ett icke återhämtningsbart fel. typ !
(unreachable)                       ; expanderar till (panic "unreachable"). defmacro
(todo)                              ; expanderar till (panic "todo"). defmacro
(as Type expr)                      ; tal-/teckentypkonvertering. konverteringar som kan misslyckas ger panic vid misslyckande
(try-as Type expr)                  ; som as, men returnerar resultatet som Option<Type> (None vid misslyckande)
(size-of Type)                      ; antal byte för ett värde av Type (int)
(size-of-val expr)                  ; antal byte för ett värde av expr:s typ (int); expr utvärderas inte
(print control args...)             ; expanderar formatet och skriver till standard ut (inget radbyte)
(println control args...)           ; samma (med ett radbyte på slutet)
(format dest control args...)       ; CL:s format. returnerar den expanderade strängen
(pprint x)                          ; skriver snyggt. skriver ett radbyte först, som i CL
(pprint-fill x)                     ; fyllande layout
(pprint-linear x)                   ; allt på en rad eller ett element per rad
(pprint-tabular x [colinc])         ; tabelllayout (16 kolumner som standard)
(pprint-logical-block (obj :prefix p :suffix s) body...)  ; bygg ett logiskt block själv
```

På en plats där en listtyp ([kapitel 2](#2-hur-typer-skrivs)) väntas – en returtyp, en argumenttyp, `the` och så vidare –
bygger `list`, `quote` och `quasiquote` en lista av den typen i stället för S-uttrycksdata. Varje element
kontrolleras mot elementtypen på sin position, så även ett värde vars typ fortfarande är ett typargument
får plats:

```lisp
(defun two<T,U> ((t T) (u U)) (T U)
  `(,t ,u))                         ; samma som (list t u) eller (cons t (cons u ()))
(two 1 "a")                         ; => (1 "a")
(the (int string) '(1 "a"))         ; innehållet i en quote evalueras inte. elementen är literaler av sin typ
(the ((int int) symbol) `((1 ,(+ 1 1)) foo))  ; en nästlad lista byggs med elementets typ
```

- Typen bestämmer antalet element. För många eller för få är ett fel.
- `,@x` får också stå i mitten när typen för `x` är en listtyp med fast längd (som slutar på `()`). Ett
  `,@x` sist i mallen gör `x` självt till resten av listan (typen för `x` behöver bara vara restens typ).
- Slutar typen i S-uttrycksdata (`(int . Option<Sexpr>)`) byggs resten av mallen som S-uttrycksdata.
- På en plats där ingen listtyp väntas blir resultatet som förut S-uttrycksdata (`Option<Sexpr>`).

Familjen `print`/`println`/`format`/`pprint` är specialformer, så deras variadiska argument (ett enda
objekt för `pprint`-familjen) omsluts i `Sexpr` med sina egna typer innan de skickas: det är därför
`(println "~a" my-struct)` bara fungerar. Detaljerna om formatdirektiv och den snygga skrivaren finns i
[Formatdirektiv](functions/format.md) och [Utskrift](functions/printing.md#4-den-snygga-skrivaren-pretty-printer).

`as`/`try-as` hanterar bara det numeriska katalogen och teckenkatalogen (mellan `int`, heltalstyperna med
fast bredd, `f32`/`f64`/`ratio`/`char`). Samma typ är ingen konvertering. **Konverteringar mellan
heltalsbredder (inklusive `int`) och mellan `f32`↔`f64` är riktiga konverteringar**: `as` trunkerar /
avrundar, och `try-as` svarar om det ryms i den bredden (precisionen). `(as int x)` är den exakta
vidgningen från en fast bredd, och `(as i32 n)` trunkeringen från `int`. Heltal → `char` kan misslyckas
utanför intervallet, så `as` ger panic och `try-as` ger `None`. Allt annat (vidgning, och trunkeringen i
`float->int`/`ratio->int`) lyckas alltid. `float->int`/`ratio->int`/`char->int` landar på `int`, och om en
smalare bredd efterfrågas anropas `int->W` efter dem. Detta är socker som expanderar till motsvarande
konverteringsmetoder (`int->char`/`int->int`/`int->W` och så vidare i [Tal](functions/numbers.md)).

Från `rational` konverterar `as`/`try-as` till `int` (`as` avkortar, `try-as` lyckas bara för ett
heltal), `ratio` och `f64`; från `int`/`ratio` till `rational`.

`size-of`/`size-of-val` motsvarar `sizeof` i C. Svaret är en konstant som bestäms vid kompileringen: storleken på målet
där koden körs:

| Typ | Byte |
|---|---|
| `i8` `u8` `bool` | 1 |
| `i16` `u16` | 2 |
| `i32` `u32` `f32` `char` | 4 |
| `f64` | 8 |
| `c-long` `c-ulong` | samma som `long` i C på målet |
| `ptr` `(ptr T)` | samma som en pekare på målet |
| `def-c-struct` | samma som C-strukturen (inklusive utfyllnad) |
| `()` | 0 |
| Allt annat (`int`, `string`, en `defstruct`-typ osv.) | ett ord (samma som en pekare på målet): själva värdet, eller platsen där det finns |

```lisp
(size-of u16)                       ; => 2
(size-of-val (as i8 5))             ; => 1
(let ((x 1.0)) (size-of-val x))     ; => 8
```

Även en typparameter i en generisk funktion kan skrivas; typen vid varje anrop avgör. `!` har inget värde, så det är ett
fel. En `def-c-struct`-typ kan skrivas även utanför `unsafe`.

`documentation` är, liksom `quote`/`compile`, en specialform som läser `name` utan att utvärdera den, som
en onekvaliserad bar symbol / `::`-sökväg. Till skillnad från CL:s `(documentation 'name 'function)` tar den
inget typargument: den löser upp `name` i ordningen variabel → funktion → typ → trait → makro (samma
prioritet som när en bar identifierare utvärderas som ett uttryck) och returnerar dokumentationssträngen
för den definition som hittas (`(documentation Type::method)` är för metoder). Att inte kunna lösa upp (ingen
definition med det namnet) är ett fel vid kontrolltillfället; en definition som finns men saknar
dokumentationssträng ger `Option::None`. Allt avgörs som en konstant vid kontrolltillfället: ingen
uppslagning sker vid körning. Modulkvalificerade fria namn (`mod::name`, utom `Type::method`) stöds inte.

## 8. Icke-lokala utgångar (catch / throw / unwind-protect)

```lisp
(catch 'tag body)                   ; kör body. om (throw 'tag v) sker någonstans
                                    ; body når blir det v värdet
(throw 'tag value)                  ; lämnar till närmaste dynamiskt omslutande (catch 'tag ...)
(unwind-protect protected cleanup)  ; kör cleanup hur protected än lämnas
```

Till skillnad från `break`/`return` (kapitel 5) är detta en **dynamisk** utgång: `throw` letar inte
lexikalt efter `catch` runt sig, och når ett `catch` med samma tagg över hur många funktionsanrop som helst.

```lisp
(defun find-first ((xs Option<Sexpr>)) int
  (catch 'found
    (progn
      (dolist (x xs)
        (match x ((Int n) (if (> n 10) (throw 'found n) ())) (_ ())))
      -1)))                         ; om det inte hittas, värdet på slutet som vanligt
```

- **Taggar är bara literala symboler** (`'done`). Till skillnad från CL utvärderas de inte.
- **En `catch` och en `throw` som når den bär en och samma typ.** En `throw` med samma tagg skriven
  lexikalt inuti `catch` är ett typfel om typerna skiljer sig. En `throw` som kommer från en annan
  funktion är ett körtidsfel (`panic`) om dess typ skiljer sig från den nådda `catch`. En `catch` med en
  annan tagg passeras, oavsett vilken typ den bär.
- Typen bestäms på varje användningsställe. En tagg i en generisk kropp bär varje instansieringens typ.
- Typen för `throw` är `!` (divergerar). Typen för `(catch 'tag expr)` är typen för `expr`, och värdet som
  `catch` tar emot har också denna typ. När `expr` är `!` och ingen `throw` inuti bestämmer typen är den `!`.
- Värdet av `unwind-protect` är värdet av `protected`. Värdet av `cleanup` kastas. `cleanup` körs hur
  `protected` än lämnas: förutom normalt färdigställande, `throw` och `panic` körs den också när den lämnas
  med `break`/`return`/`return-from`. En icke-lokal utgång från `cleanup` självt vinner över utgången som
  pågår.
- Nästlade `unwind-protect` körs inifrån och ut. Ett `break` som lämnar en slinga **inuti** `protected` har
  inte lämnat `protected`, så dess `cleanup` körs inte.

CL:s conditions (`define-condition`/`handler-bind`/`invoke-restart`) är inte antagna. De passar dåligt med
statisk typning, så återhämtningsbara misslyckanden uttrycks med `Result` (kapitel 9).

## 9. Policy för felhantering

- Återhämtningsbara misslyckanden: `Result<T,E>` + `match`. Icke återhämtningsbara misslyckanden (buggar,
  brutna invarianter): `panic`.
- Det finns ingen syntax som motsvarar `?`/try. Förgreningar skrivs explicit med `match`.
- Funktions- och specialformsnamn använder inte `!` (destruktiva operationer) eller `?` (predikat) som
  ändelser. Predikat namnges med ändelsen `-p`/`p` (`zerop`, `consp` och så vidare) eller prefixet `is-`
  (`is-some`, `is-ok` och så vidare).

## 10. Kompilering

```lisp
(compile name)                      ; JIT-kompilerar en redan definierad defun/metod till nativ kod
(compile-file src-path out-path)    ; AOT-kompilerar en källfil till en nativ körbar fil (hoppar över det avslutande `(main)`)
(dump path)                         ; skriver den aktuella miljön (typinformation + kompilerade kroppar) till en fil
(disassemble name)                  ; skriver ut vad den definitionen blir (värdmaskinens maskinkod som standard, LLVM IR med true som andra argument)
```

`compile` är en specialform; `name` utvärderas inte och läses som en onekvaliserad bar symbol /
`::`-sökväg (en sträng är ett typfel). Generiska funktioner kan inte vara mål: en kopia för varje typ görs
på varje användningsställe, så ingen enskild kompilerad kropp finns. **Ett namn som inte kan lösas upp är ett
fel vid kontrolltillfället** och förs aldrig över till körning (det finns separata meddelanden för: typen
finns men inte den metoden / varken typen eller funktionen finns / ett bart odefinierat namn). Synlighet
behandlas här som för varje annan referens: "finns men syns inte härifrån" misslyckas vid kontrolltillfället,
precis som "löses inte upp".

Anropade funktioner kompileras också transitivt, så **en funktion som (även indirekt) anropar något som
inte kan kompileras kan inte kompileras**. Processen kraschar inte; den avvisas med ett fel som säger det.
Varje inbyggd funktion kan kompileras, så de enda funktioner som avvisas på det här sättet är de som anropar
följande operationer som bara finns i tolken:

```lisp
(defun g () int 1)
(defun f () () (progn (trace g) ()))
(compile f)
; => trace: `(trace ...)` is an interpreter-only action and cannot itself be compiled
```

De som bara finns i tolken är `compile`/`compile-file`/`dump` och `trace`/`untrace`/`step`/`disassemble`
([Implementationsverktyg](functions/system.md#5-implementationsverktyg-clhs-252)). I stället för att vara
saker som inte kan kompileras är dessa operationer på den kompilerande sidan (det `dump` skriver ut är
själva tolkens miljö, som en AOT-körbar fil inte har; det `trace` bevakar och var `step` stannar är
anropsvägarna i den tolk som körs; och `disassemble` använder själva kompilatorn).
`room`/`dribble`/`ed` ingår inte bland dem och kan kompileras normalt.

Det som **kan** kompileras: ström- och fil-I/O, `random`, `gensym`, `symbol->string`/`intern`,
`parse-int`/`parse-float`, `get-universal-time`/`get-internal-real-time`, `exit`, de transcendenta
funktionerna, bitoperationer, `catch`/`throw`/`unwind-protect`, alla fyra av `eq`/`eql`/`equal`/`equalp`, hela utskriftsfamiljen inklusive `print`/`println`/
`format`/`pprint` och `pprint-logical-block`, `read` och `eval`. Standardbiblioteket levereras redan
kompilerat.

En AOT-körbar fil innehåller bara de funktioner programmet använder. Ett program som inte skriver ut får
ingen formatmotor, ett som inte anropar `read` får ingen läsare, och ett som inte anropar `eval` får ingen
kontroll och ingen tolk.

Från kommandoraden gör `typl -c src-path [-o out-path]` (`-c` kan också skrivas `--compile`) samma sak som
`compile-file`. Utan `-o` är utdata `src-path` med filändelsen `.typl` borttagen. Som standard är det
statiska biblioteket `libtypelisp_front.a` som länkas in i körbara filer, för ett release-bygge av `typl`,
det som `typl` bär inuti sig självt, utskrivet vid den första länkningen till
`$TYPELISP_HOME/lib/<bygg-ID>/` (eller `~/.typelisp/lib/<bygg-ID>/` utan `TYPELISP_HOME`) och använt
därifrån; för ett debug-bygge det där `typl` byggdes. `typl --remove-lib` tar bort det som den `typl`
skrev ut. Med `--others` tar den bort de med andra bygg-ID; med `--all` de för varje bygg-ID. Med
`typl --lib-dir DIR` används det i `DIR` (för både `-c` och `compile-file`), och om det inte finns där är
det ett fel vid start.

### 10.1 Dumpar

```lisp
(dump "session.typld")     ; skriv ut en
```
```sh
typl --image session.typld prog.typl   # starta från den
typl --image session.typld             # REPL också
```

En dump håller typinformation och kompilerade kroppar i en fil. Det `(dump path)` skriver är det den
aktuella sessionen läste in (standardbiblioteket, eller en dump som skickats med `--image`) plus **det
sessionen själv definierade**. Så utdata är fristående, och `typl --image` startar upp samma miljö. Det
sessionen har gjort `(compile f)` på skrivs i kompilerad form.

Det som sparas är **definitioner, inte historik**:

- Sessionens toppnivåuttryck (`(println ...)` och så vidare) ingår inte. Det vore ett problem om
  inläsningen körde om dem.
- Globala variabler kommer tillbaka med **värdet av att deras initierare körs igen**, inte värdet vid
  dumptillfället. Det är en medveten skillnad mot SBCL:s `save-lisp-and-die` (som skriver ut heapen som
  den är), och det här valet får en hel familj av problem att försvinna: "värden som inte kan sparas", som
  öppna strömmar, funktionspekare för closures och externt minne.
- Till skillnad från `save-lisp-and-die` **dör inte processen**, eftersom skrivandet inte skadar avbilden.

En dump registrerar versionerna av standardbiblioteket och kompilatorn i den implementation som skrev
den. Att läsa in den med en `typl` av en annan version är ett fel; den accepteras aldrig tyst.

### 10.2 `eval` i AOT-körbara filer

`eval` typkontrollerar mot "den aktuella globala miljön" och utvärderar sedan
([Tolkning och utvärdering](functions/system.md#6-tolkning-och-utvärdering)). Den miljön (tabellerna över
signaturer, typer och makron som kontrollen konsulterar, och de kroppar tolken kan köra) finns **inte i
maskinkoden**. En kompilerad funktion är inget annat än en symbol placerad på en adress; den har varken sina
argumenttyper eller en tabell för att slå upp kroppar efter namn.

Så, bara för program som anropar `eval`, **bygger `compile-file` den miljön vid kompilering och skriver in
den i den körbara filen**. Formatet är samma som en dump, och innehåller standardbibliotekets del och
programmets egen del. Allt som sker vid start är att återställa den: källan läses inte om, och inget
typkontrolleras igen. Ingenting läggs till i program som inte anropar `eval`.

Följder:

- **Starten tar längre tid och den körbara filen blir större**, eftersom koden för kontrollen och tolken
  samt en ögonblicksbild av miljön går in. Heapen görs också något större.
- **Former som skickas till eval tolkas.** Även när formen som skickas till eval anropar programmets egna
  funktioner är det den tolkningsbara kroppen ögonblicksbilden håller som körs. Resultatet är detsamma;
  bara hastigheten skiljer sig.

Lagringen av globala variabler är **delad** med kompilerad kod (samma platser). En `defvar`-initierare
körs en gång av den kompilerade initieringen, och återställningen hoppar över den, så en initierare med
sidoeffekter körs inte två gånger.

`compile-file` läser även standardbiblioteket (och bäddar in dess kroppar i den körbara filen), så funktioner i
standardbiblioteket som `abs`/`gcd`, och `(impl print-object ...)`, kan användas med AOT.

`compile-file` accepterar också `use` (och `import`/`shadowing-import`). Ingångsfilens `(use m)` hittar
filer enligt samma regler som `typl file.typl`, och de beroendefiler som hittas kompileras och länkas också
in i den körbara filen: en uppläggning där `main.typl` läser `http.typl` genom `(use http)` kan
AOT-kompileras som den är. Ingångsfilens egna definitioner hamnar också i modulen uppkallad efter filen,
som med `typl file.typl` (`point` i `p.typl` är `p::point`). Så värdens utskriftsform
(`#<p::point x: 1 y: 2>`) är densamma oavsett hur det körs.

## 11. Läsarmakron (readtable)

Det läsaren **gör när den möter ett visst tecken** kan ersättas från programmet (CLHS 23.1).

```lisp
(set-macro-character c f)             ; f läser tecknet c
(get-macro-character c)               ; Option<f>
(set-dispatch-macro-character d s f)  ; f läser teckenföljden d s med två tecken
(get-dispatch-macro-character d s)    ; Option<f>
```

Typen på `f` är `(fn (string-input-stream char) Option<Sexpr>)`. Det första argumentet är **en ström över
den text som ännu inte lästs**, och det andra är **tecknet som utlöste det** (det andra tecknet för en
dispatch). Returvärdet blir den data som lästes på det stället. Strömmen är en konkret typ i stället för
`:dyn PeekInput` eftersom läsaren alltid skickar just det här ena slaget: `read-sexpr` / `read-char` /
`peek-char` / `unread-char` / `read-delimited-list` tar alla `(:where (PeekInput S))`, så alla fungerar på
den konkreta typen som den är.

```lisp
(use std::reader::read-sexpr)
(set-macro-character #\!
  (lambda ((s string-input-stream) (c char)) Option<Sexpr>
    (match (read-sexpr s)
      ((Ok o) (match o
                ((Datum d) (sexpr-cons (quote not) (sexpr-cons d (quote ()))))
                ((Eof) (quote ()))))
      ((Err e) (quote ())))))

!(equal 1 2)   ; => läses som (not (equal 1 2)), det vill säga true
```

Läsaren **tittar på makrotecken före den inbyggda syntaxen**, så den kan ta över även `(` och `'`.
Undertecken till `#` som registreras på det här sättet har företräde framför de inbyggda `#b`/`#x`/`#.`. Ett
annat tecken än `#` blir ett dispatch-tecken på stället när det skickas till
`set-dispatch-macro-character`: det finns **ingen** motsvarighet till CL:s `make-dispatch-macro-character`.
Registreringen gör redan sitt jobb, så ett separat steg skulle inte ha något att göra.

**När de får effekt** beror på läsvägen, samma som för `#.` (kapitel 1):

- REPL och `(load ...)` kör en form i taget, så **funktioner som definierats i tidigare former** kan
  registreras som de är.
- Modulfiler kontrolleras som en enhet och körs senare, så **bara anropen till `set-macro-character` /
  `set-dispatch-macro-character` körs omedelbart** (rollen för CL:s `(eval-when (:compile-toplevel) ...)`).
  Eftersom de körs omedelbart **måste funktionen som skickas redan finnas vid den punkten**. En `defun` i
  samma fil har inte körts än, så skriv en `lambda`, eller använd standardbiblioteket eller något som
  redan har körts. Bara anrop på toppnivå omfattas; den tittar inte inuti `progn` eller `let`.

De inbyggda `read` / `read-from-string` konsulterar också readtable (som i CL).

**Vad som inte finns**: `*readtable*` och `copy-readtable`, samt `readtable-case`. De två första eftersom
en readtable **inte är ett värde**: ett värde skulle behöva vara "något som kan lämnas till en läsare", men
läsaren som läser källkoden ligger utanför programmet, utan någonstans att lämna den till. `readtable-case` eftersom kapitel 1 avgör att det här språkets läsare läser namn som de är skrivna (CL:s `:preserve`).


## 12. Samtidighet (tasks)

**En task är en lättviktstråd** (i Go-termer, det en `go`-sats startar) och körs kooperativt (det finns
ingen preemption). Växlingen går inte genom kärnan, och körtillståndet ligger på heapen i stället för på en
maskinstack, så tasks är billiga att skapa i stort antal.

**Tasks körs samtidigt på flera OS-trådar** (flerkärnig parallellism). Antalet trådar är miljövariabeln
`TYPELISP_THREADS` (totalen, inklusive tråden som kör `main`; standard är maskinens parallellism). I `typl`
körs **bara kompilerade tasks** på andra trådar, och tolkade tasks körs på tolkens tråd (12.7). Delad data
går genom `Mutex<T>` eller `Chan<T>`; samtidiga läsningar och skrivningar som inte gör det är odefinierade,
som i Go (12.7).

Av vokabulären är **bara `task` / `thread` / `select` specialformer**; resten är vanliga funktioner,
metoder och makron ([Tasks och kanaler](functions/concurrency.md)).

### 12.1 `task` — starta en task

```lisp
(task (f arg...))                   ; returnerar Task<T>, där T är returtypen för f
```

**Den tar bara formen av ett anrop.** `f` och varje `arg` utvärderas där `task` är skrivet, i den ordning de
skrivs, och bara **själva anropet** sker i den nya tasken. Det är samma regel som Gos `go f(x)`, och det är
också därför den tar en anropsform i stället för en thunk: en thunk skulle fånga sina argument utan att
utvärdera dem.

```lisp
(dotimes (i 10)
  (task (worker i ch)))             ; i utvärderas på stället varje gång; ingen fångstfälla

(task ((lambda () ()                ; för att köra en godtycklig kropp, anropa en lambda
         (println "start")
         (send ch 1))))
```

Specialformer (`if` / `let` / `progn` …) kan inte skrivas direkt under `task`.

**Varför det inte kan vara en funktion**: att skriva `(spawn (lambda () T body...))` skulle kräva att `T`
stavas ut, eftersom `lambda` kräver en returtypsannotering, och ett makro känner inte till returtypen för
`(f a b)`. Bara kontrollen känner till den.

### 12.2 `thread` — starta en task på en dedikerad OS-tråd

```lisp
(thread (f arg...))                 ; returnerar Thread<T>, där T är returtypen för f
(join th)                           ; väntar på färdigställande och returnerar dess värde (hur många gånger som helst)
```

Formen och utvärderingsreglerna är desamma som för `task` (den tar bara en anropsform, och `f` och `arg`
utvärderas där den skrivs). Skillnaden är var den körs: **den startar en OS-tråd dedikerad åt den tasken och
körs bara på den**. Den multiplexas inte med andra tasks, så att anropa en blockerande C-funktion
(`defffi`) inuti stoppar bara den tråden, och andra tasks gör framsteg. Inuti den kan `task`, `send`, `recv`
och resten användas som de är.

- `Thread<T>` är motsvarigheten till `Task<T>`. Liksom `wait` stoppar `join` **den anropande tasken**, och
  värdet cachas. När tasken tar slut tar tråden också slut.
- Reglerna för panic är desamma som för `task` (hela processen går ner). När `main` returnerar tar
  processen slut.
- För att skriva det som en funktion används `(Thread::spawn (lambda () T body...))` (Rusts
  `std::thread::spawn`). En namngiven funktion får också skickas.
- **Bara kompilerad kod körs på en dedikerad tråd.** När `typl` utvärderar `(thread (f ...))` eller
  `Thread::spawn` under tolkning kompilerar den funktionen som ska köras (och det den anropar) på stället
  innan den körs. Det som inte kan kompileras (en `lambda` som refererar till lokala variabler utanför sig,
  att konstruera en struct och så vidare) är, innan tråden startas, en panic som behandlas på samma sätt som
  en `(panic ...)`. En `lambda` som refererar till lokala variabler kan skickas om den skapas inuti en
  kompilerad funktion.

### 12.3 `select` — vänta på flera kanaloperationer samtidigt

```lisp
(select
  ((v (recv ch1)) body...)          ; en mottagningsgren. v binds till en Option<T>
  ((send ch2 x) body...)            ; en sändningsgren
  (:else body...))                   ; valfritt. **om det skrivs kommer det sist**
```

- **Med `:else` blockerar den inte** (Gos `default`). Utan det väntar den tills en blir möjlig.
- **Om flera är möjliga samtidigt väljs en slumpmässigt** (i skriven ordning skulle senare grenar svälta).
- `v` i en mottagningsgren är ett **`Option<T>`**. En stängd kanal är "ett svar", inte ett skäl att hoppa
  över grenen, så gör `match` på den inuti grenen.
- Typen är **föreningen av typerna för alla grenars kroppar** (samma regel som för `match`-grenar).
- `(select)` med noll grenar är ett typfel (Gos `select{}`, som blockerar för alltid, är inte antaget). En
  `select` med bara `:else` är det också, eftersom det är samma som att skriva kroppen direkt.

**Kanaluttrycken och värdena som ska skickas utvärderas en gång vardera, från vänster till höger, oavsett
vilken gren som väljs** (samma disciplin som `case` har för sina nycklar).

```lisp
(use std::sync::after)
(select                             ; ta emot med en timeout
  ((v (recv ch))          (println "~a" (unwrap v)))
  ((z (recv (after 0.5))) (println "timeout")))
```

`after` ([en kanal som levererar efter en tid](functions/concurrency.md#5-after--en-kanal-som-levererar-efter-en-tid))
är "en kanal som levererar ett värde efter `sec` sekunder", och motsvarar Gos `time.After`.

### 12.4 Samspel med andra funktioner

| Funktion | Hur den förhåller sig till tasks |
|---|---|
| `catch` / `throw` | **Korsar inte taskgränser.** Ett `throw` som försöker lämna en tasks kropp är en panic |
| `unwind-protect` | Uppstädningen körs när en task tar slut naturligt. **Den körs inte när processen tar slut för att huvudtasken tog slut** |
| `block` / `return-from` | Lexikala, så de korsar inte `lambda`-gränser |
| `panic` | Som i Go går hela processen ner. `wait` observerar inte en panic som ett värde |
| `dlet` | **Inte en bindning per task.** Det "lånar och lämnar tillbaka en global" ändå, så tasks stör varandra |
| Standard ut | Delas av alla tasks. Utdata från en `println` blandas aldrig med andras mitt i en rad |
| `compile` / `eval` | Inga begränsningar. `(compile f)` inuti en task fungerar |

### 12.5 Var tasks byter

Schemaläggningen är kooperativ, så **tasks byter bara där du skriver det**: `(yield)`, `(sleep ...)`,
`(wait ...)`, **kanaloperationer som måste vänta** (`send`/`recv`/`select`) och **socketoperationer som
måste vänta** (`accept` / `tcp-connect` (inklusive namnuppslagning) / läsning och skrivning av socketar /
`recv-from`; [Nätverk](functions/network.md)). Alla socketar är icke-blockerande: om en inte är redo
stoppar bara den tasken, och den återupptas när OS säger att den är redo, samma form som Gos netpoller.
Först när ingen task kan köra väntar implementationen på OS till närmaste `sleep`-tidsgräns.

Kanaloperationer som kan svara på stället (ett `send` med plats i bufferten, ett `recv` med ett värde som
väntar, `(len ch)`/`(cap ch)`/`(close ch)`/`(Chan::new n)`) **förbrukar inte turen**. Det innebär att du inte
avbryts oväntat av en läsning, och det behandlas annorlunda än `(sleep 0.0)`, som är CL:s "yield i 0
sekunder".

**Det finns ingen preemption.** En tät slinga som inte anropar något svälter andra tasks. Kompilerade
slingor lämnar dock periodiskt över kontrollen till schemaläggaren, så en kompilerad tät slinga svälter dem
inte.

### 12.6 Kompilerad kod och tasks

Kompilerad kod kan också avbryta tasks. Detsamma gäller körbara filer gjorda med `compile-file`: `main` körs
som schemaläggarens huvudtask, och `task`, `sleep`, `wait`, kanaler och socketväntan fungerar alla med
samma betydelse som i `typl`. När `main` returnerar tar processen slut och de återstående tasks avbryts
(som i Go). Tolken läggs aldrig in i den körbara filen för schemaläggarens skull.

Det enda undantaget är "inuti en C FFI-callback", där operationer som **skulle behöva vänta** är fel
(vänligare än att tyst hamna i baklås): medan en funktion som skickats med `defffi` anropas från C ligger
C:s stack överst, och det finns inget sätt att avbryta tasken och återuppta den senare.

Följande platser är också funktioner som anropas mitt i en task, men kan inte avbryta:
`print-object`-metoder, `~/name/` i `format`, läsarmakron, inuti `eval` och `defvar`-initierare i
AOT-körbara filer. Här **går operationer som svarar utan att vänta igenom** (`(recv ch)` med ett värde i
bufferten, `read-line` på en socket med data som redan tagits emot, `(task ...)`, `(yield)` och så vidare),
och **operationer som verkligen skulle behöva vänta är fel** (inte att processen stoppas på stället, utan en
panic som `` `recv` cannot block: ... ``, behandlad på samma sätt som en `(panic ...)`).

### 12.7 Skillnader mot Go

- **I `typl` går bara kompilerade tasks ut på andra trådar.** Tolkens tillstånd kan inte delas mellan
  trådar, så tasks från en tolkad `task` körs på tolkens tråd. En kompilerad task **flyttas också till
  tolkens tråd och stannar där** (den går inte tillbaka) vid den punkt där den anropar ett tolkat
  funktionsvärde, anropar en `:dyn`-metod som ingen har kompilerat, eller anropar
  `eval`/`macroexpand`/`read`. Om en lång beräkning rör tolkad kod ens en gång på vägen körs resten på
  tolkens tråd.
- **I `typl` lever arbetarna bara under en toppnivåutvärdering.** Medan REPL väntar på indata, och mellan
  toppnivåformer, för andra trådar inte tasks framåt (återstående tasks fortsätter från där de slutade i
  nästa utvärdering). Vid slutet av en utvärdering väntar den på att varje tråd ska bli klar med sitt
  aktuella steg, så om en C-funktion (`defffi`) fortsätter blockera inuti en `thread` tar utvärderingen inte
  slut förrän den returnerar.
- **Utskrift på workers**: tolkade `print-object`-metoder kan inte köras på andra trådar, så att skriva
  ut sådana värden på en annan tråd är en panic som behandlas som en `(panic ...)`
  (`(compile T::print-object)`, eller skriv ut från huvuduppgiften).
- **Dataracer är odefinierade** (samma ståndpunkt som Go). Resultatet av att flera tasks ändrar samma värde
  utan att gå genom `Mutex<T>` / `Chan<T>` är inte garanterat.
- **`task` returnerar ett värde.** Till skillnad från Gos `go`-sats returnerar den en `Task<T>`, och
  `(wait t)` får resultatet.
- **Det finns inga nil-kanaler.** Gos fan-in-idiom (att sätta en stängd kanal till `nil` för att ta bort den
  från grenarna i `select`) kan inte skrivas, så starta en task per indata och slå ihop dem med en
  `WaitGroup` ([WaitGroup](functions/concurrency.md#4-waitgroup--vänta-på-n-färdigställanden)). Det är också
  det rekommenderade sättet i Go, men det är **den första skillnaden folk som kommer från Go stöter på**.
