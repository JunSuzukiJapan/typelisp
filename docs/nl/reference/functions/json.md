<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

De typen en functies van `std::json`. Ze lezen JSON-tekst (RFC 8259) en schrijven waarden als JSON-tekst.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Getallen**: een getal zonder decimaalteken en zonder exponent is een `Int` (`int`, zonder grens aan het aantal
cijfers en zonder afronding); elk ander is een `Float` (`f64`). `1` en `1.0` worden als verschillende waarden gelezen
en als `1` en `1.0` teruggeschreven.

**Objecten**: de leden blijven in de volgorde waarin ze gelezen zijn en worden in dezelfde volgorde geschreven.
Een sleutel die twee keer voorkomt, blijft twee keer bewaard.

## 1. Types

| Type | Betekenis |
|---|---|
| `Json` | Een JSON-waarde. De varianten zijn `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) en `Object` (`Vector<#{string Json}>`: de paren van sleutel en waarde, op volgorde) |
| `JsonError` | De `Err` wanneer de gelezen tekst geen JSON is, of wanneer een waarde niet de vorm heeft die een `from-json` vraagt. Implementeert `Error` |
| `ToJson` | De trait van typen die naar `Json` omzetten. De methode is `(to-json x)` |
| `FromJson` | De trait van typen die uit `Json` omzetten. De methode is de statische methode `(T::from-json j)` |

Een `Json`-waarde wordt via `print-object` als haar JSON-tekst afgedrukt (met `~a` en met `~s`).

## 2. Lezen

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Leest `s`. Voor en na de waarde mag alleen witruimte staan |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Leest één waarde uit de stroom `s` en laat wat erna komt ongelezen. Opnieuw aanroepen leest de volgende waarde |

De melding van een fout bevat de regel en kolom waar de tekst ophoudt JSON te zijn
(`` expected a value but found `]` at line 2, column 3 ``). Beide tellen vanaf 1. Bij `read-json` tellen ze vanaf
waar die aanroep begon te lezen.

Er is geen grens aan de diepte van nesting. Diepe nesting lezen gebruikt geen stack.

## 3. Schrijven

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Schrijft de waarde zonder witruimte |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Schrijft de waarde met elk element van een array of object op een eigen regel, ingesprongen met twee spaties per niveau |

Binnen een string worden alleen `"`, `\` en stuurtekens (codes onder 32) ge-escaped. Elk ander teken wordt
geschreven zoals het is. Een `Float` die NaN of oneindig is, heeft geen JSON-getal; hem schrijven geeft een panic.

Om naar een stroom te schrijven, schrijf je `(write-string out (to-string j))`.

## 4. Een waarde onderzoeken

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | De waarde van het lid `key` van een object; het eerste als de sleutel vaker voorkomt. `None` als er zo'n sleutel niet is, en als de waarde geen object is |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Element `i` van een array (vanaf 0). `None` buiten het bereik, en als de waarde geen array is |
| `is-null` | `(is-null j)` | `(Json)→bool` | Of het `null` is |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | De waarde van een `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | De waarde van een `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | De waarde van een `Float`; een `Int` omgezet naar `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | De waarde van een `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | De elementen van een `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | De leden van een `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Het lid `key` van een object, omgezet naar `T`. Een ontbrekend lid geeft wat het omzetten van `null` geeft (`None` voor een `Option<T>`), en een `Err` voor een `T` die niet uit `null` om te zetten is |

`Json` is een opsommingstype, dus de varianten zijn ook met `match` te onderscheiden.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` en `FromJson`

| Type | Resultaat van `to-json` | Wat `from-json` aanneemt |
|---|---|---|
| `Json` | Zichzelf | Alles |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (elk element omgezet naar `T`) |
| `Option<T>` | `Null` voor `None`; voor `Some` de omgezette inhoud | `None` voor `Null`; al het andere omgezet naar `T`, in `Some` |

Voor een eigen type schrijf je een `impl`. Binnen `from-json` zet `field` één lid tegelijk om.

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

Als een omzetting mislukt, staat voor de melding waar in de waarde het misliep: `[1]` voor een element van een
array, `"y"` voor een lid van een object (`[1]: "y": expected an integer, found a string`).
