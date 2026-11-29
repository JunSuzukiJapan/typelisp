<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Die Typen und Funktionen von `std::json`. Sie lesen JSON-Text (RFC 8259) und schreiben Werte als JSON-Text.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Zahlen**: Eine Zahl ohne Dezimalpunkt und ohne Exponent ist ein `Int` (`int`, ohne Grenze für die Ziffern
und ohne Rundung); jede andere ist ein `Float` (`f64`). `1` und `1.0` werden als verschiedene Werte gelesen und
als `1` und `1.0` zurückgeschrieben.

**Objekte**: Die Mitglieder bleiben in der Reihenfolge, in der sie gelesen wurden, und werden in derselben
Reihenfolge geschrieben. Ein Schlüssel, der zweimal vorkommt, bleibt zweimal erhalten.

## 1. Typen

| Typ | Bedeutung |
|---|---|
| `Json` | Ein JSON-Wert. Seine Varianten sind `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) und `Object` (`Vector<#{string Json}>`: die Paare aus Schlüssel und Wert, in Reihenfolge) |
| `JsonError` | Das `Err`, wenn der gelesene Text kein JSON ist oder ein Wert nicht die Form hat, die ein `from-json` verlangt. Implementiert `Error` |
| `ToJson` | Der Trait der Typen, die sich in `Json` umwandeln lassen. Seine Methode ist `(to-json x)` |
| `FromJson` | Der Trait der Typen, die sich aus `Json` umwandeln lassen. Seine Methode ist die statische Methode `(T::from-json j)` |

Ein `Json`-Wert wird über `print-object` als sein JSON-Text ausgegeben (mit `~a` wie mit `~s`).

## 2. Lesen

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Liest `s`. Vor und nach dem Wert darf nur Leerraum stehen |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Liest einen Wert aus dem Strom `s` und lässt das Folgende ungelesen. Ein weiterer Aufruf liest den nächsten Wert |

Die Meldung eines Fehlers enthält Zeile und Spalte, an der der Text aufhört, JSON zu sein
(`` expected a value but found `]` at line 2, column 3 ``). Beide zählen ab 1. Bei `read-json` zählen sie ab
der Stelle, an der dieser Aufruf zu lesen begann.

Die Tiefe der Verschachtelung ist nicht begrenzt. Das Lesen tiefer Verschachtelung braucht keinen Stack.

## 3. Schreiben

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Schreibt den Wert ohne Leerraum |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Schreibt den Wert mit jedem Element eines Arrays oder Objekts auf einer eigenen Zeile, um zwei Leerzeichen pro Ebene eingerückt |

Innerhalb einer Zeichenkette werden nur `"`, `\` und Steuerzeichen (Codes unter 32) maskiert. Jedes andere
Zeichen wird unverändert geschrieben. Ein `Float`, der NaN oder unendlich ist, hat keine JSON-Zahl; ihn zu
schreiben löst eine Panic aus.

Um in einen Strom zu schreiben, schreibt man `(write-string out (to-string j))`.

## 4. Einen Wert untersuchen

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Der Wert des Mitglieds `key` eines Objekts; das erste, wenn der Schlüssel mehrfach vorkommt. `None`, wenn es keinen solchen Schlüssel gibt und wenn der Wert kein Objekt ist |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Element `i` eines Arrays (ab 0). `None` außerhalb seines Bereichs und wenn der Wert kein Array ist |
| `is-null` | `(is-null j)` | `(Json)→bool` | Ob es `null` ist |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Der Wert eines `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Der Wert eines `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Der Wert eines `Float`; ein `Int` in `f64` umgewandelt |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Der Wert eines `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Die Elemente eines `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Die Mitglieder eines `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Das Mitglied `key` eines Objekts, in `T` umgewandelt. Ein fehlendes Mitglied ergibt, was die Umwandlung von `null` ergibt (`None` für ein `Option<T>`), und ein `Err` für ein `T`, das sich nicht aus `null` umwandeln lässt |

`Json` ist ein Aufzählungstyp, daher lassen sich seine Varianten auch mit `match` unterscheiden.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` und `FromJson`

| Typ | Ergebnis von `to-json` | Was `from-json` annimmt |
|---|---|---|
| `Json` | Er selbst | Alles |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (jedes Element in `T` umgewandelt) |
| `Option<T>` | `Null` für `None`; bei `Some` der umgewandelte Inhalt | `None` für `Null`; alles andere in `T` umgewandelt, in `Some` |

Für einen eigenen Typ schreibt man ein `impl`. Innerhalb von `from-json` wandelt `field` ein Mitglied nach dem
anderen um.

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

Schlägt eine Umwandlung fehl, steht vor ihrer Meldung, wo im Wert sie fehlschlug: `[1]` für ein Element eines
Arrays, `"y"` für ein Mitglied eines Objekts (`[1]: "y": expected an integer, found a string`).
