<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

I tipi e le funzioni di `std::json`. Leggono testo JSON (RFC 8259) e scrivono valori come testo JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Numeri**: un numero senza punto decimale né esponente è un `Int` (`int`, senza limite di cifre e senza
arrotondamento); ogni altro è un `Float` (`f64`). `1` e `1.0` sono letti come valori diversi e riscritti come `1`
e `1.0`.

**Oggetti**: i membri restano nell'ordine in cui sono stati letti e sono scritti nello stesso ordine. Una
chiave che compare due volte resta due volte.

## 1. Tipi

| Tipo | Significato |
|---|---|
| `Json` | Un valore JSON. Le sue varianti sono `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) e `Object` (`Vector<#{string Json}>`: le coppie di chiave e valore, in ordine) |
| `JsonError` | L'`Err` quando il testo letto non è JSON, o quando un valore non ha la forma richiesta da un `from-json`. Implementa `Error` |
| `ToJson` | Il trait dei tipi convertibili in `Json`. Il suo metodo è `(to-json x)` |
| `FromJson` | Il trait dei tipi convertibili da `Json`. Il suo metodo è il metodo statico `(T::from-json j)` |

Un valore `Json` si stampa come il suo testo JSON tramite `print-object` (sia con `~a` sia con `~s`).

## 2. Leggere

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Legge `s`. Prima e dopo il valore possono esserci solo spazi bianchi |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Legge un valore dallo stream `s`, lasciando non letto ciò che segue. Chiamarla di nuovo legge il valore successivo |

Il messaggio di un errore include la riga e la colonna in cui il testo smette di essere JSON
(`` expected a value but found `]` at line 2, column 3 ``). Entrambe contano da 1. Per `read-json` contano dal
punto in cui quella chiamata ha iniziato a leggere.

La profondità di annidamento non ha limite. Leggere un annidamento profondo non usa lo stack.

## 3. Scrivere

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Scrive il valore senza spazi bianchi |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Scrive il valore con ogni elemento di un array o di un oggetto su una riga propria, indentato di due spazi per livello |

Dentro una stringa si fa l'escape solo di `"`, `\` e dei caratteri di controllo (codici sotto 32). Ogni altro
carattere è scritto così com'è. Un `Float` NaN o infinito non ha un numero JSON, quindi scriverlo causa un panic.

Per scrivere su uno stream, scrivere `(write-string out (to-string j))`.

## 4. Esaminare un valore

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Il valore del membro `key` di un oggetto; il primo se la chiave compare più volte. `None` se la chiave non c'è e se il valore non è un oggetto |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | L'elemento `i` di un array (da 0). `None` fuori dal suo intervallo e se il valore non è un array |
| `is-null` | `(is-null j)` | `(Json)→bool` | Se è `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Il valore di un `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Il valore di un `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Il valore di un `Float`; un `Int` convertito in `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Il valore di uno `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Gli elementi di un `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | I membri di un `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Il membro `key` di un oggetto, convertito in `T`. Un membro mancante dà ciò che dà la conversione di `null` (`None` per un `Option<T>`), e un `Err` per un `T` che non si converte da `null` |

`Json` è un'enumerazione, quindi le sue varianti si distinguono anche con `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` e `FromJson`

| Tipo | Risultato di `to-json` | Ciò che accetta `from-json` |
|---|---|---|
| `Json` | Se stesso | Qualsiasi cosa |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (ogni elemento convertito in `T`) |
| `Option<T>` | `Null` per `None`; per `Some`, il contenuto convertito | `None` per `Null`; qualsiasi altra cosa convertita in `T`, in `Some` |

Per un tipo proprio, scrivere un `impl`. Dentro `from-json`, `field` converte un membro alla volta.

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

Quando una conversione fallisce, il suo messaggio è preceduto dal punto del valore in cui è fallita: `[1]` per
un elemento di un array, `"y"` per un membro di un oggetto (`[1]: "y": expected an integer, found a string`).
