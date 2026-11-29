<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Typerna och funktionerna i `std::json`. De läser JSON-text (RFC 8259) och skriver värden som JSON-text.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Tal**: ett tal utan decimalpunkt och utan exponent är en `Int` (`int`, utan gräns för antalet siffror och
utan avrundning); alla andra är en `Float` (`f64`). `1` och `1.0` läses som olika värden och skrivs tillbaka som
`1` och `1.0`.

**Objekt**: medlemmarna behålls i den ordning de lästes och skrivs i samma ordning. En nyckel som förekommer två
gånger behålls två gånger.

## 1. Typer

| Typ | Betydelse |
|---|---|
| `Json` | Ett JSON-värde. Varianterna är `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) och `Object` (`Vector<#{string Json}>`: paren av nyckel och värde, i ordning) |
| `JsonError` | `Err` när den lästa texten inte är JSON, eller när ett värde inte har den form som en `from-json` kräver. Implementerar `Error` |
| `ToJson` | Traiten för typer som kan omvandlas till `Json`. Metoden är `(to-json x)` |
| `FromJson` | Traiten för typer som kan omvandlas från `Json`. Metoden är den statiska metoden `(T::from-json j)` |

Ett `Json`-värde skrivs ut som sin JSON-text via `print-object` (både med `~a` och med `~s`).

## 2. Läsa

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Läser `s`. Före och efter värdet får bara blanktecken stå |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Läser ett värde från strömmen `s` och lämnar det som följer oläst. Ett nytt anrop läser nästa värde |

Ett fels meddelande innehåller raden och kolumnen där texten slutar vara JSON
(`` expected a value but found `]` at line 2, column 3 ``). Båda räknas från 1. För `read-json` räknas de från där
anropet började läsa.

Nästlingens djup har ingen gräns. Att läsa djup nästling använder ingen stack.

## 3. Skriva

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Skriver värdet utan blanktecken |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Skriver värdet med varje element i en array eller ett objekt på en egen rad, indraget två mellanslag per nivå |

I en sträng escapas bara `"`, `\` och styrtecken (koder under 32). Alla andra tecken skrivs som de är. En
`Float` som är NaN eller oändlig har inget JSON-tal, så att skriva den ger en panic.

För att skriva till en ström skriver man `(write-string out (to-string j))`.

## 4. Undersöka ett värde

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Värdet av medlemmen `key` i ett objekt; den första om nyckeln förekommer flera gånger. `None` om nyckeln saknas och om värdet inte är ett objekt |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Element `i` i en array (från 0). `None` utanför dess intervall och om värdet inte är en array |
| `is-null` | `(is-null j)` | `(Json)→bool` | Om det är `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Värdet av en `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Värdet av en `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Värdet av en `Float`; en `Int` omvandlad till `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Värdet av en `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Elementen i en `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Medlemmarna i ett `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Medlemmen `key` i ett objekt, omvandlad till `T`. En saknad medlem ger det som omvandlingen av `null` ger (`None` för en `Option<T>`), och ett `Err` för en `T` som inte kan omvandlas från `null` |

`Json` är en uppräkningstyp, så dess varianter kan också särskiljas med `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` och `FromJson`

| Typ | Resultat av `to-json` | Vad `from-json` tar emot |
|---|---|---|
| `Json` | Sig själv | Vad som helst |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (varje element omvandlat till `T`) |
| `Option<T>` | `Null` för `None`; för `Some` det omvandlade innehållet | `None` för `Null`; allt annat omvandlat till `T`, i `Some` |

För en egen typ skriver man en `impl`. Inuti `from-json` omvandlar `field` en medlem i taget.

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

När en omvandling misslyckas står det före meddelandet var i värdet den misslyckades: `[1]` för ett element i en
array, `"y"` för en medlem i ett objekt (`[1]: "y": expected an integer, found a string`).
