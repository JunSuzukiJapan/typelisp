<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

The types and functions of `std::json`. They read JSON (RFC 8259) text and write values as JSON text.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Numbers**: a number with neither a decimal point nor an exponent is an `Int` (`int`, with no limit on its
digits and no rounding); any other is a `Float` (`f64`). `1` and `1.0` are read as different values and are
written back as `1` and `1.0`.

**Objects**: the members are kept in the order they were read, and written in the same order. A key that
appears twice is kept twice.

## 1. Types

| Type | Meaning |
|---|---|
| `Json` | A JSON value. Its variants are `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) and `Object` (`Vector<#{string Json}>`: the pairs of a key and a value, in order) |
| `JsonError` | The `Err` when the text read is not JSON, or when a value is not of the shape a `from-json` asks for. Implements `Error` |
| `ToJson` | The trait of types that convert to `Json`. Its method is `(to-json x)` |
| `FromJson` | The trait of types that convert from `Json`. Its method is the static method `(T::from-json j)` |

A `Json` value prints as its JSON text through `print-object` (with both `~a` and `~s`).

## 2. Reading

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Read `s`. Only whitespace may come before and after the value |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Read one value from the stream `s`, leaving what follows it unread. Calling it again reads the next value |

An error's message includes the line and column where the text stops being JSON
(`` expected a value but found `]` at line 2, column 3 ``). Both count from 1. For `read-json`, they count
from where that call started reading.

There is no limit on the depth of nesting. Reading deep nesting uses no stack.

## 3. Writing

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Write the value with no whitespace |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Write the value with each element of an array or an object on a line of its own, indented by two spaces for each level |

Inside a string, only `"`, `\` and control characters (codes below 32) are escaped. Every other character
is written as it is. A `Float` that is NaN or an infinity has no JSON number, so writing it panics.

To write to a stream, write `(write-string out (to-string j))`.

## 4. Looking into a Value

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | The value of the member `key` of an object; the first one when the key appears more than once. `None` when there is no such key, and when the value is not an object |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Element `i` of an array (from 0). `None` outside its range, and when the value is not an array |
| `is-null` | `(is-null j)` | `(Json)→bool` | Whether it is `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | The value of a `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | The value of an `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | The value of a `Float`; an `Int` converted to `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | The value of a `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | The elements of an `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | The members of an `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | The member `key` of an object, converted to `T`. A missing member is what converting `null` gives (`None` for an `Option<T>`), and an `Err` for a `T` that cannot be converted from `null` |

`Json` is an enum, so its variants can also be told apart with `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` and `FromJson`

| Type | Result of `to-json` | What `from-json` accepts |
|---|---|---|
| `Json` | Itself | Anything |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (each element converted to `T`) |
| `Option<T>` | `Null` for `None`; for `Some`, its content converted | `None` for `Null`; anything else converted to `T`, in `Some` |

For a type of your own, write an `impl`. Inside `from-json`, `field` converts one member at a time.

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

When a conversion fails, its message is prefixed with where in the value it failed: `[1]` for an array
element, `"y"` for an object member (`[1]: "y": expected an integer, found a string`).
