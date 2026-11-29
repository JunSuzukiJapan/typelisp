<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Типи й функції `std::json`. Вони читають текст JSON (RFC 8259) і записують значення як текст JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Числа**: число без десяткової крапки й без показника степеня — це `Int` (`int`, без обмеження кількості цифр і
без округлення); будь-яке інше — `Float` (`f64`). `1` і `1.0` читаються як різні значення й записуються назад як `1`
і `1.0`.

**Об'єкти**: члени зберігаються в тому порядку, у якому їх прочитано, і записуються в тому ж порядку. Ключ, що
трапився двічі, зберігається двічі.

## 1. Типи

| Тип | Значення |
|---|---|
| `Json` | Значення JSON. Його варіанти: `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) і `Object` (`Vector<#{string Json}>`: пари ключа й значення за порядком) |
| `JsonError` | `Err`, коли прочитаний текст не JSON або коли значення не тієї форми, якої вимагає `from-json`. Реалізує `Error` |
| `ToJson` | Трейт типів, що перетворюються на `Json`. Його метод — `(to-json x)` |
| `FromJson` | Трейт типів, що перетворюються з `Json`. Його метод — статичний метод `(T::from-json j)` |

Значення `Json` друкується як його текст JSON через `print-object` (і з `~a`, і з `~s`).

## 2. Читання

| Назва | Використання | Тип | Значення |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Читає `s`. Перед значенням і після нього можуть бути лише пробільні символи |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Читає одне значення з потоку `s`, лишаючи непрочитаним те, що йде далі. Повторний виклик читає наступне значення |

Повідомлення про помилку містить рядок і стовпець, де текст перестає бути JSON
(`` expected a value but found `]` at line 2, column 3 ``). Обидва рахуються з 1. У `read-json` вони рахуються від
місця, де цей виклик почав читати.

Глибина вкладеності не обмежена. Читання глибокої вкладеності не використовує стек.

## 3. Запис

| Назва | Використання | Тип | Значення |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Записує значення без пробільних символів |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Записує значення, ставлячи кожен елемент масиву чи об'єкта в окремий рядок із відступом у два пробіли на рівень |

Усередині рядка екрануються лише `"`, `\` і керівні символи (коди менші за 32). Усі інші символи записуються як
є. `Float`, що дорівнює NaN або нескінченності, не має числа JSON, тож його запис спричиняє паніку.

Щоб записати в потік, пишуть `(write-string out (to-string j))`.

## 4. Дослідження значення

| Назва | Використання | Тип | Значення |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Значення члена `key` об'єкта; перше, якщо ключ трапляється кілька разів. `None`, якщо такого ключа немає і якщо значення не об'єкт |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Елемент `i` масиву (з 0). `None` поза його діапазоном і якщо значення не масив |
| `is-null` | `(is-null j)` | `(Json)→bool` | Чи є значення `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Значення `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Значення `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Значення `Float`; `Int`, перетворений на `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Значення `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Елементи `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Члени `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Член `key` об'єкта, перетворений на `T`. Відсутній член дає те, що дає перетворення `null` (`None` для `Option<T>`), і `Err` для `T`, якого не можна отримати з `null` |

`Json` — перелічення, тож його варіанти можна розрізняти й через `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` і `FromJson`

| Тип | Результат `to-json` | Що приймає `from-json` |
|---|---|---|
| `Json` | Саме значення | Будь-що |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (кожен елемент перетворюється на `T`) |
| `Option<T>` | `Null` для `None`; для `Some` — перетворений вміст | `None` для `Null`; усе інше перетворюється на `T` усередині `Some` |

Для власного типу пишуть `impl`. Усередині `from-json` `field` перетворює по одному члену.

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

Коли перетворення не вдається, перед його повідомленням стоїть місце у значенні, де воно не вдалося: `[1]` для
елемента масиву, `"y"` для члена об'єкта (`[1]: "y": expected an integer, found a string`).
