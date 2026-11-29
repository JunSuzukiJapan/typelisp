<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Типы и функции `std::json`. Они читают текст JSON (RFC 8259) и записывают значения как текст JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Числа**: число без десятичной точки и без показателя степени — это `Int` (`int`, без ограничения на число
цифр и без округления); любое другое — `Float` (`f64`). `1` и `1.0` читаются как разные значения и записываются
обратно как `1` и `1.0`.

**Объекты**: члены хранятся в том порядке, в каком были прочитаны, и записываются в том же порядке. Ключ,
встретившийся дважды, хранится дважды.

## 1. Типы

| Тип | Смысл |
|---|---|
| `Json` | Значение JSON. Его варианты: `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) и `Object` (`Vector<#{string Json}>`: пары ключа и значения по порядку) |
| `JsonError` | `Err`, когда прочитанный текст не JSON или когда значение не той формы, которую требует `from-json`. Реализует `Error` |
| `ToJson` | Трейт типов, которые преобразуются в `Json`. Его метод — `(to-json x)` |
| `FromJson` | Трейт типов, которые преобразуются из `Json`. Его метод — статический метод `(T::from-json j)` |

Значение `Json` печатается как его текст JSON через `print-object` (и с `~a`, и с `~s`).

## 2. Чтение

| Имя | Использование | Тип | Смысл |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Читает `s`. До и после значения могут быть только пробельные символы |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Читает одно значение из потока `s`, оставляя непрочитанным то, что идёт после. Повторный вызов читает следующее значение |

Сообщение об ошибке содержит строку и столбец, где текст перестаёт быть JSON
(`` expected a value but found `]` at line 2, column 3 ``). Оба считаются с 1. У `read-json` они считаются от места,
где этот вызов начал читать.

Глубина вложенности не ограничена. Чтение глубокой вложенности не использует стек.

## 3. Запись

| Имя | Использование | Тип | Смысл |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Записывает значение без пробельных символов |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Записывает значение, помещая каждый элемент массива или объекта на отдельную строку с отступом в два пробела на уровень |

Внутри строки экранируются только `"`, `\` и управляющие символы (коды меньше 32). Все остальные символы
записываются как есть. У `Float`, равного NaN или бесконечности, нет числа JSON, поэтому его запись вызывает панику.

Чтобы записать в поток, пишут `(write-string out (to-string j))`.

## 4. Исследование значения

| Имя | Использование | Тип | Смысл |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Значение члена `key` объекта; первое, если ключ встречается несколько раз. `None`, если такого ключа нет и если значение не объект |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Элемент `i` массива (с 0). `None` вне его диапазона и если значение не массив |
| `is-null` | `(is-null j)` | `(Json)→bool` | Является ли значение `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Значение `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Значение `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Значение `Float`; `Int`, преобразованный в `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Значение `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Элементы `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Члены `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Член `key` объекта, преобразованный в `T`. Отсутствующий член даёт то, что даёт преобразование `null` (`None` для `Option<T>`), и `Err` для `T`, который нельзя получить из `null` |

`Json` — перечисление, поэтому его варианты можно различать и через `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` и `FromJson`

| Тип | Результат `to-json` | Что принимает `from-json` |
|---|---|---|
| `Json` | Само значение | Что угодно |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (каждый элемент преобразуется в `T`) |
| `Option<T>` | `Null` для `None`; для `Some` — преобразованное содержимое | `None` для `Null`; всё остальное преобразуется в `T` внутри `Some` |

Для своего типа пишут `impl`. Внутри `from-json` `field` преобразует по одному члену.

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

Когда преобразование не удаётся, перед его сообщением стоит место в значении, где оно не удалось: `[1]` для
элемента массива, `"y"` для члена объекта (`[1]: "y": expected an integer, found a string`).
