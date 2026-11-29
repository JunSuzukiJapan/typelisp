<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

`std::json` 的类型和函数。读取 JSON（RFC 8259）文本，并把值写成 JSON 文本。

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**数**：既没有小数点也没有指数的数是 `Int`（`int`。位数没有上限，不做舍入），其他的数是 `Float`（`f64`）。
`1` 和 `1.0` 读作不同的值，写出时也保持 `1` 和 `1.0`。

**对象**：成员按读取的顺序保存，写出时也是同样的顺序。同一个键出现两次时，两个都保存。

## 1. 类型

| 类型 | 含义 |
|---|---|
| `Json` | JSON 值。变体为 `Null`、`Bool`（`bool`）、`Int`（`int`）、`Float`（`f64`）、`Str`（`string`）、`Array`（`Vector<Json>`）、`Object`（`Vector<#{string Json}>`，按顺序排列的键与值的对） |
| `JsonError` | 读取的文本不是 JSON 时，或转换的值不是 `from-json` 要求的形状时的 `Err`。实现 `Error` |
| `ToJson` | 能转换为 `Json` 的类型的 trait。方法是 `(to-json x)` |
| `FromJson` | 能从 `Json` 转换的类型的 trait。方法是静态方法 `(T::from-json j)` |

`Json` 的值通过 `print-object` 打印为 JSON 文本（`~a` 和 `~s` 都是）。

## 2. 读取

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | 读取 `s`。值的前后只能有空白 |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | 从流 `s` 读取一个值，其后的内容不读而留下。接着调用会读取下一个值 |

错误消息包含文本不再是 JSON 的位置的行和列
（`` expected a value but found `]` at line 2, column 3 ``）。行和列都从 1 开始数。`read-json` 的位置从该次调用
开始读取的地方数起。

嵌套深度没有上限。读取深层嵌套也不使用栈。

## 3. 写出

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | 不加空白地写出 |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | 数组和对象的元素每个占一行，每层用 2 个空格缩进写出 |

字符串中只改写 `"`、`\` 和控制字符（代码小于 32）。其他字符原样写出。`Float` 为 NaN 或无穷大时，JSON 中没有
对应的数，因此 panic。

写入流时写 `(write-string out (to-string j))`。

## 4. 查看值

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | 对象的成员 `key` 的值。同一个键有多个时取第一个。没有该键、不是对象时为 `None` |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | 数组的第 `i` 个（从 0 开始）。超出范围、不是数组时为 `None` |
| `is-null` | `(is-null j)` | `(Json)→bool` | 是否为 `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | `Bool` 的值 |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | `Int` 的值 |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | `Float` 的值。若是 `Int`，则为转换成 `f64` 的值 |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | `Str` 的值 |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | `Array` 的元素 |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | `Object` 的成员 |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | 把对象的成员 `key` 转换为 `T` 的结果。没有该成员时为转换 `null` 的结果（`Option<T>` 则为 `None`），若 `T` 不能从 `null` 转换则为 `Err` |

`Json` 是枚举类型，所以也可以用 `match` 按变体分别处理。

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` 与 `FromJson`

| 类型 | `to-json` 的结果 | `from-json` 接受的值 |
|---|---|---|
| `Json` | 原样 | 任意 |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`、`Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array`（元素各自转换为 `T`） |
| `Option<T>` | `None` 为 `Null`，`Some` 为转换其内容的结果 | `Null` 为 `None`，其他转换为 `T` 后放入 `Some` |

为自己的类型写 `impl`。在 `from-json` 中使用 `field`，可以逐个成员地转换。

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

转换失败时的消息会在前面加上值中失败的位置。数组的元素写 `[1]`，对象的成员写 `"y"`
（`[1]: "y": expected an integer, found a string`）。
