<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Los tipos y funciones de `std::json`. Leen texto JSON (RFC 8259) y escriben valores como texto JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Números**: un número sin punto decimal ni exponente es un `Int` (`int`, sin límite de dígitos y sin
redondeo); cualquier otro es un `Float` (`f64`). `1` y `1.0` se leen como valores distintos y se vuelven a
escribir como `1` y `1.0`.

**Objetos**: los miembros se guardan en el orden en que se leyeron y se escriben en el mismo orden. Una clave
que aparece dos veces se guarda dos veces.

## 1. Tipos

| Tipo | Significado |
|---|---|
| `Json` | Un valor JSON. Sus variantes son `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) y `Object` (`Vector<#{string Json}>`: los pares de clave y valor, en orden) |
| `JsonError` | El `Err` cuando el texto leído no es JSON, o cuando un valor no tiene la forma que pide un `from-json`. Implementa `Error` |
| `ToJson` | El trait de los tipos que se convierten a `Json`. Su método es `(to-json x)` |
| `FromJson` | El trait de los tipos que se convierten desde `Json`. Su método es el método estático `(T::from-json j)` |

Un valor `Json` se imprime como su texto JSON mediante `print-object` (tanto con `~a` como con `~s`).

## 2. Leer

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Lee `s`. Antes y después del valor solo puede haber espacios en blanco |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Lee un valor del flujo `s` y deja sin leer lo que sigue. Llamarla otra vez lee el valor siguiente |

El mensaje de un error incluye la línea y la columna donde el texto deja de ser JSON
(`` expected a value but found `]` at line 2, column 3 ``). Ambas cuentan desde 1. En `read-json` cuentan desde
donde esa llamada empezó a leer.

La profundidad del anidamiento no tiene límite. Leer un anidamiento profundo no usa la pila.

## 3. Escribir

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Escribe el valor sin espacios en blanco |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Escribe el valor con cada elemento de un arreglo o de un objeto en su propia línea, sangrado con dos espacios por nivel |

Dentro de una cadena solo se escapan `"`, `\` y los caracteres de control (códigos menores que 32). Los demás
caracteres se escriben tal cual. Un `Float` que es NaN o infinito no tiene número JSON, así que escribirlo provoca un
pánico.

Para escribir en un flujo, escriba `(write-string out (to-string j))`.

## 4. Examinar un valor

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | El valor del miembro `key` de un objeto; el primero si la clave aparece más de una vez. `None` si no existe esa clave y si el valor no es un objeto |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | El elemento `i` de un arreglo (desde 0). `None` fuera de su rango y si el valor no es un arreglo |
| `is-null` | `(is-null j)` | `(Json)→bool` | Si es `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | El valor de un `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | El valor de un `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | El valor de un `Float`; un `Int` convertido a `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | El valor de un `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Los elementos de un `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Los miembros de un `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | El miembro `key` de un objeto, convertido a `T`. Un miembro ausente da lo que da convertir `null` (`None` para un `Option<T>`), y un `Err` para un `T` que no se puede convertir desde `null` |

`Json` es una enumeración, así que sus variantes también se distinguen con `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` y `FromJson`

| Tipo | Resultado de `to-json` | Lo que acepta `from-json` |
|---|---|---|
| `Json` | El mismo valor | Cualquier cosa |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (cada elemento convertido a `T`) |
| `Option<T>` | `Null` para `None`; para `Some`, su contenido convertido | `None` para `Null`; cualquier otra cosa convertida a `T`, en `Some` |

Para un tipo propio, escriba un `impl`. Dentro de `from-json`, `field` convierte un miembro cada vez.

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

Cuando una conversión falla, su mensaje lleva delante dónde del valor falló: `[1]` para un elemento de un
arreglo, `"y"` para un miembro de un objeto (`[1]: "y": expected an integer, found a string`).
