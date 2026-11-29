<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Typy i funkcje `std::json`. Czytają tekst JSON (RFC 8259) i zapisują wartości jako tekst JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Liczby**: liczba bez kropki dziesiętnej i bez wykładnika to `Int` (`int`, bez ograniczenia liczby cyfr i bez
zaokrąglania); każda inna to `Float` (`f64`). `1` i `1.0` są czytane jako różne wartości i zapisywane z powrotem jako
`1` i `1.0`.

**Obiekty**: składowe są przechowywane w kolejności, w jakiej je przeczytano, i zapisywane w tej samej
kolejności. Klucz, który występuje dwa razy, jest przechowywany dwa razy.

## 1. Typy

| Typ | Znaczenie |
|---|---|
| `Json` | Wartość JSON. Jej warianty to `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) i `Object` (`Vector<#{string Json}>`: pary klucza i wartości, po kolei) |
| `JsonError` | `Err`, gdy przeczytany tekst nie jest JSON-em albo gdy wartość nie ma kształtu, jakiego żąda `from-json`. Implementuje `Error` |
| `ToJson` | Cecha typów, które dają się zamienić na `Json`. Jej metoda to `(to-json x)` |
| `FromJson` | Cecha typów, które dają się zamienić z `Json`. Jej metoda to metoda statyczna `(T::from-json j)` |

Wartość `Json` jest drukowana jako jej tekst JSON przez `print-object` (zarówno z `~a`, jak i z `~s`).

## 2. Czytanie

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Czyta `s`. Przed wartością i po niej mogą być tylko białe znaki |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Czyta jedną wartość ze strumienia `s`, zostawiając nieprzeczytane to, co następuje. Kolejne wywołanie czyta następną wartość |

Komunikat błędu zawiera wiersz i kolumnę, w których tekst przestaje być JSON-em
(`` expected a value but found `]` at line 2, column 3 ``). Oba liczone są od 1. W `read-json` liczone są od miejsca,
w którym to wywołanie zaczęło czytać.

Głębokość zagnieżdżenia nie ma ograniczenia. Czytanie głębokiego zagnieżdżenia nie używa stosu.

## 3. Zapisywanie

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Zapisuje wartość bez białych znaków |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Zapisuje wartość z każdym elementem tablicy lub obiektu w osobnym wierszu, z wcięciem o dwie spacje na poziom |

Wewnątrz napisu zamieniane są tylko `"`, `\` i znaki sterujące (kody poniżej 32). Każdy inny znak jest
zapisywany bez zmian. `Float` będący NaN lub nieskończonością nie ma liczby JSON, więc jego zapis kończy się paniką.

Aby zapisać do strumienia, pisze się `(write-string out (to-string j))`.

## 4. Badanie wartości

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Wartość składowej `key` obiektu; pierwsza, gdy klucz występuje więcej niż raz. `None`, gdy nie ma takiego klucza i gdy wartość nie jest obiektem |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Element `i` tablicy (od 0). `None` poza jej zakresem i gdy wartość nie jest tablicą |
| `is-null` | `(is-null j)` | `(Json)→bool` | Czy to `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Wartość `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Wartość `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Wartość `Float`; `Int` zamieniony na `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Wartość `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Elementy `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Składowe `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Składowa `key` obiektu zamieniona na `T`. Brakująca składowa daje to, co daje zamiana `null` (`None` dla `Option<T>`), a `Err` dla `T`, którego nie da się zamienić z `null` |

`Json` jest typem wyliczeniowym, więc jego warianty można też rozróżnić przez `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` i `FromJson`

| Typ | Wynik `to-json` | Co przyjmuje `from-json` |
|---|---|---|
| `Json` | Ona sama | Cokolwiek |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (każdy element zamieniony na `T`) |
| `Option<T>` | `Null` dla `None`; dla `Some` zamieniona zawartość | `None` dla `Null`; wszystko inne zamienione na `T`, w `Some` |

Dla własnego typu pisze się `impl`. Wewnątrz `from-json` `field` zamienia po jednej składowej.

```lisp
(use std::json::Json std::json::JsonError std::json::ToJson std::json::FromJson)

(defstruct Point (x int) (y int))

(impl ToJson Point
  (defmethod to-json (self) Json
    (let ((ms (the Vector<#{string Json}> (Vector::new))))
      (push ms (tuple "x" (to-json self::x)))
      (push ms (tuple "y" (to-json self::y)))
      (Json::Object ms))))

(impl FromJson Point
  (defmethod from-json ((j Json)) Result<Point, JsonError>
    (match (field j "x")
      ((Err e) (Result::Err e))
      ((Ok x) (match (field j "y")
                ((Err e) (Result::Err e))
                ((Ok y) (Result::Ok (make-instance 'Point :x x :y y))))))))

(match (Json::parse "[{\"x\": 1, \"y\": 2}, {\"x\": 3, \"y\": 4}]")
  ((Ok j)
   (match (the Result<Vector<Point>, JsonError> (Vector::from-json j))
     ((Ok ps) (println "~a" (to-json ps)))   ; [{"x":1,"y":2},{"x":3,"y":4}]
     ((Err e) (println "~a" (message e)))))
  ((Err e) (println "~a" (message e))))
```

Gdy zamiana się nie powiedzie, przed jej komunikatem stoi miejsce w wartości, w którym się nie powiodła: `[1]`
dla elementu tablicy, `"y"` dla składowej obiektu (`[1]: "y": expected an integer, found a string`).
