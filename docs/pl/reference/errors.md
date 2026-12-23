<!-- translated-from: docs/ja/reference/errors.md @ 5afb97eccb764715e8dc752b1444cec1bc0dde97 -->
# Komunikaty o błędach

Co oznaczają główne komunikaty o błędach z `typl` i jak je naprawić.

## 1. Odczytywanie błędu

Błędy są zapisywane na standardowe wyjście błędów w tej postaci:

```text
error: file:line:column: kind: message
```

`kind` mówi, kiedy błąd został znaleziony.

| Rodzaj | Kiedy | Znaczenie |
|---|---|---|
| `type error` | Przed uruchomieniem (w czasie sprawdzania) | Błąd w typach lub nazwach. Ta forma nie jest uruchamiana |
| (brak rodzaju) | Przy wczytywaniu lub sprawdzaniu | Błąd składni, taki jak niezbalansowane nawiasy, albo nazwa, której nie można znaleźć |
| `panic` | W trakcie działania | Nieodwracalne niepowodzenie. Program zatrzymuje się po wykonaniu kodu sprzątającego `unwind-protect` |

Linie zaczynające się od `warning:` to ostrzeżenia, a przetwarzanie trwa dalej.

`file:line:column` wskazuje wyrażenie z błędem. W przypadku błędu w czasie działania, który zdarza się
wewnątrz funkcji biblioteki standardowej, wskazuje miejsce, w którym program wywołał tę funkcję.
Niektóre błędy nie mają pozycji (jak `error: panic: ...`).

Przykład:

```text
error: main.typl:1:24: type error: type mismatch: expected `i32`, found `string`
```

Oznacza to, że wyrażenie w linii 1, kolumnie 24 pliku `main.typl` było typu `string` tam, gdzie oczekiwano `i32`.

## 2. Błędy w czasie sprawdzania

Błędy znalezione przed uruchomieniem. Forma nie jest uruchamiana, dopóki nie zostaną naprawione.

### 2.1 Typy

| Komunikat | Znaczenie i naprawa |
|---|---|
| ``type mismatch: expected `T`, found `U` `` | Wyrażenie typu `U` stoi tam, gdzie potrzebny jest typ `T`. Nie ma niejawnych konwersji; dla liczb przekonwertuj za pomocą `(as T x)`. `int` i `i32` to także różne typy |
| ``integer literal 300 is out of range for u8 (0..=255)`` | Literał nie mieści się w typie. Jeśli chcesz go obciąć, napisz `(as u8 300)` |
| ``unknown type `foo`: no type of that name is visible here. ...`` | Nie ma typu o tej nazwie. Zdefiniuj typ przed pierwszą formą, która go używa (typy nie mają deklaracji wyprzedzających). Jeśli miałeś na myśli zmienną typową, zapisz ją w pozycji deklarującej, takiej jak `<foo>` po nazwie funkcji ([Referencja składni 3.6](syntax.md#36-defstruct--struktury-typy-definiowane-przez-użytkownika)) |
| ``cannot infer type argument `t` for `Vector::new` `` | Nie da się określić argumentu typu. Zapisz typ za pomocą `the`, jak w `(the Vector<int> (Vector::new))` |
| ``non-exhaustive match on `color`: 1/2 variants covered`` | `match` nie obsługuje każdego wariantu. Dodaj ramiona dla brakujących wariantów lub ramię `_` |
| ``type `pt` does not implement trait `std::cmp::Equal` required by `:where` clause on type parameter `T` `` | Funkcja wymaga traitu, którego przekazany typ nie implementuje. Napisz `(impl Equal pt ...)` ([Traity standardowe](functions/traits.md)) |
| ``equal: `pt` does not implement `Equal` `` | Napisano `equal` dla typu, który nie implementuje `Equal`. Napisz `(impl Equal pt ...)` albo użyj `eq`/`eql`, które porównują według tożsamości, lub `equalp`, które porównuje według struktury |
| ``` `sq` does not implement `shape`, so it cannot be used as `:dyn shape` ``` | Wartość typu, który nie implementuje traitu, została przekazana tam, gdzie oczekiwane jest `:dyn`. Napisz `impl` |
| ``` `error` is a trait, not a type — write `:dyn error` for a trait object ``` | Nazwę traitu zapisano tam, gdzie powinien stać typ. Napisz `:dyn Error` |
| ``if: (if cond then else)`` | `if` ma niewłaściwy kształt. `if` wymaga gałęzi else. Gdy jej nie potrzebujesz, użyj `when` |

### 2.2 Nazwy

| Komunikat | Znaczenie i naprawa |
|---|---|
| `no such function: bar` | Nie ma funkcji ani metody o tej nazwie. Sprawdź pisownię |
| ``no method `upcase` for type `int` (the type of the first argument, which selects the method); `upcase` is a method of `char`, `string` `` | Metody są wybierane według typu pierwszego argumentu. Metoda o tej nazwie istnieje, ale nie dla typu pierwszego argumentu (tutaj `int`). Koniec komunikatu wymienia typy, które mają tę metodę (dla metody napisanej dla jednej instancjacji — sama instancjacja, np. `box<int>`) |
| ``no method `twice` for type `box<string>` (the first parameter of the function this value is expected to be, which selects the method); `twice` is a method of `box<int>` `` | Metoda przekazana jako wartość jest wybierana według typu pierwszego parametru typu funkcji, jako który jest przekazywana. Ten typ (tutaj `box<string>`) nie ma metody o tej nazwie. Koniec komunikatu wymienia typy, które ją mają |
| `unbound variable: y` | Nie ma zmiennej o tej nazwie. Sprawdź pisownię i zakres wiązania (czy jest użyta poza swoim `let`?) |
| ``cannot define variable `f`: a function of that name already exists here — a name has one meaning, whether a function, a variable or a macro`` | W jednym module dwóm spośród funkcji, zmiennej globalnej i makra nadano tę samą nazwę. Zmień nazwę jednego z nich (zob. [Referencja składni 3.10](syntax.md#310-module--use--przestrzenie-nazw)) |
| ``` `point` has no static method `new`; a struct's methods are written in its `impl`, ...``` | Dla struktury nie jest generowane żadne `new`. Utwórz wartość przez `make-instance` albo napisz `new` w `impl` (zob. [Referencja składni 3.5](syntax.md#35-impl--metody-typu)) |
| `impl: a method is written (defun name (params...) ReturnType body...), or (pub defun ...) to make it public` | Elementowi `impl` lub `deftrait` brakuje `defun`. Pisz `(defun name (self) ...)`, nie `(name (self) ...)` ([Referencja składni 3.5](syntax.md#35-impl--metody-typu)) |
| ``defmethod: there is no `defmethod`; a method is a `defun` inside an `impl` — ...`` | Zapisano `defmethod`. Metodę zapisuje się jako `defun` w `impl`; aby dać kilku typom metodę o tej samej nazwie albo dodać metodę do typu biblioteki standardowej, użyj traitu ([Referencja składni 3.5](syntax.md#35-impl--metody-typu)) |
| ``defstruct: (:constructor ...) is gone — ...`` | Nie ma opcji `:constructor`. Konstruktor pisze się w `impl` jako metodę statyczną |
| ``method box::m: `box` has a `m` for every instantiation already, so an `impl` of `box<int>` cannot define its own ...`` | Metodę o jednej nazwie napisano zarówno w `impl`, którego parametry typu są zmiennymi (`Box<T>`), jak i w `impl` instancjacji (`Box<int>`), w dowolnej kolejności. Zostaw tylko jedną ([Referencja składni 3.5](syntax.md#35-impl--metody-typu)) |
| ``impl show box<int>: `box` implements `show` for every instantiation already, ...`` | Tę samą cechę zaimplementowano dla `Box<T>` i dla `Box<int>`. Zostaw tylko jedną implementację |
| ``use: unresolved `nosuch` `` | Nie można znaleźć modułu wskazanego w `use`. Informacje o tym, jak nazwy plików odpowiadają ścieżkom modułów, znajdziesz w [Referencji składni 3.11](syntax.md#311-pliki-i-moduły-projekty-wieloplikowe) |
| `unresolved path: c::hidden` | Moduł istnieje, ale nazwa nie, albo nie jest widoczna, bo brakuje jej `pub` |
| `circular module dependency: a -> b -> a` | Moduły wprowadzają się nawzajem przez `use`. Przenieś wspólną część do osobnego modułu |
| ``return-from: no enclosing block named `nope` `` | Żaden `block` o nazwie podanej w `return-from` go nie otacza. Bloku funkcji można używać tylko wewnątrz tej funkcji |

### 2.3 Wywołania

| Komunikat | Znaczenie i naprawa |
|---|---|
| `f: expected 1 argument(s), got 2` | Liczba argumentów się nie zgadza |
| `f: unknown keyword argument :b` | Przekazano argument kluczowy, którego funkcja nie ma |
| `circle: expected 1 field(s), got 2` | Liczba wartości przekazanych do wariantu enumu nie zgadza się z liczbą jego pól |
| ``make-instance point: slot `y` is not given and has no default`` | Do `make-instance` nie podano pola bez wartości domyślnej |
| ``make-instance point: no slot `z` (its slots are `x`, `y`)`` | Podano pole, którego struktura nie ma |
| ``make-instance geo::pt: slot `secret` is not `pub`, so it can be given only inside module `geo` `` | Pole, które nie jest `pub`, podano poza modułem definiującym typ. Poproś ten moduł o konstruktor z `pub` |
| ``` `box::make` is written for `box<int>`, `box<string>`; the type the call is expected to return picks one, ...``` | `impl` kilku instancjacji mają metodę statyczną o tej nazwie i nic nie rozstrzyga, którą wywołać. Podaj oczekiwany typ, jak w `(the Box<int> (Box::make))` |
| ``compile: `box::twice` is written for more than one instantiation of `box`; name one: ...`` | Metodę napisaną dla instancjacji przekazano do `compile`, `trace`, `documentation` itp. samą nazwą typu. Napisz instancjację, jak w `box<int>::twice` |
| ``setf: cannot assign to constant `k` `` | Przypisano do nazwy zdefiniowanej za pomocą `defconstant`. Jeśli ma się zmieniać, użyj `defvar` |
| ``defsignature: `later` has no definition in this file — a declaration promises one`` | Funkcja zadeklarowana za pomocą `defsignature` nie jest zdefiniowana |
| ``format: ~/nosuch/ calls what (nosuch arg colon at) with arg a `string` would: no such function: nosuch`` | Wywołania `(nosuch arg colon at)` zapisanego w tym miejscu nie da się rozstrzygnąć. Zdefiniuj metodę typu argumentu albo funkcję ([Dyrektywy formatu, rozdział 5](functions/format.md#5-name)) |
| ``format: ~/brief/ can be handed an element of a list argument, whose type is only `Sexpr` — ...`` | `~/name/` zapisano tam, gdzie dostaje elementy listy, np. wewnątrz `~{`. Typ elementów nie pozwala ustalić, co wywołać |

## 3. Błędy odczytu

| Komunikat | Znaczenie i naprawa |
|---|---|
| `unexpected end of input while reading a list` | Brakuje nawiasu zamykającego. Pozycja wskazuje miejsce, w którym zakończył się odczyt (na przykład koniec pliku), więc szukaj nawiasu otwierającego |

## 4. Błędy w czasie działania (panic)

| Komunikat | Znaczenie i naprawa |
|---|---|
| `panic: divide by zero` | Dzielenie przez zero na liczbach całkowitych lub ułamkach. Dzielenie zmiennoprzecinkowe przez zero nie powoduje panic; daje `inf`/`NaN` |
| `panic: unwrap: called on None` | `unwrap` zastosowano do `None`. Obsłuż przypadek `None` za pomocą `match` lub `unwrap-or` |
| `panic: Vector: index 5 out of bounds` | Indeks poza zakresem. Sprawdź długość za pomocą `len` albo użyj funkcji zwracającej `None` poza zakresem (`nth`, `pop` i tak dalej) |
| `panic: an integer argument does not fit a fixnum` | `int`, który nie mieści się w 63 bitach, przekazano do argumentu przyjmującego indeks lub liczbę |
| `throw: no enclosing (catch 'oops) for this throw` | Wykonano `throw` bez otaczającego `catch` z tym samym znacznikiem |
| ``panic: throw: `oops` carries `...`, but the nearest (catch 'oops) carries `...` `` | `throw` dotarł do `catch` z tym samym znacznikiem, który niesie inny typ |
| `panic: <message>` | Program wywołał `(panic "<message>")`. Nieudane `assert` daje `assertion failed: ...` |

`panic` zatrzymuje cały proces nawet wtedy, gdy zdarza się wewnątrz zadania
([Referencja składni 12.4](syntax.md#124-współdziałanie-z-innymi-funkcjami)). Niepowodzenia, z których chcesz
się podnieść, wyrażaj za pomocą `Result` ([Referencja składni, rozdział 9](syntax.md#9-zasady-obsługi-błędów)).

## 5. Ostrzeżenia

| Komunikat | Znaczenie |
|---|---|
| ``warning: redefining function `f` `` | Funkcja o tej samej nazwie została zdefiniowana ponownie. Obowiązuje późniejsza definicja. Pojawia się normalnie, gdy poprawiasz definicję w REPL |
