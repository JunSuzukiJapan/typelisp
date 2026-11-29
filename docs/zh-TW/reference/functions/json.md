<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

`std::json` 的型別與函式。讀取 JSON（RFC 8259）文字，並把值寫成 JSON 文字。

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**數**：既沒有小數點也沒有指數的數是 `Int`（`int`。位數沒有上限，不做捨入），其他的數是 `Float`（`f64`）。
`1` 和 `1.0` 讀成不同的值，寫出時也保持 `1` 和 `1.0`。

**物件**：成員依讀取的順序保存，寫出時也是同樣的順序。同一個鍵出現兩次時，兩個都保存。

## 1. 型別

| 型別 | 意義 |
|---|---|
| `Json` | JSON 值。變體為 `Null`、`Bool`（`bool`）、`Int`（`int`）、`Float`（`f64`）、`Str`（`string`）、`Array`（`Vector<Json>`）、`Object`（`Vector<#{string Json}>`，依序排列的鍵與值的組） |
| `JsonError` | 讀取的文字不是 JSON 時，或轉換的值不是 `from-json` 要求的形狀時的 `Err`。實作 `Error` |
| `ToJson` | 能轉換為 `Json` 的型別的 trait。方法是 `(to-json x)` |
| `FromJson` | 能從 `Json` 轉換的型別的 trait。方法是靜態方法 `(T::from-json j)` |

`Json` 的值透過 `print-object` 印成 JSON 文字（`~a` 和 `~s` 皆是）。

## 2. 讀取

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | 讀取 `s`。值的前後只能有空白 |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | 從串流 `s` 讀取一個值，其後的內容不讀而留下。接著呼叫會讀取下一個值 |

錯誤訊息包含文字不再是 JSON 之處的行與欄
（`` expected a value but found `]` at line 2, column 3 ``）。行與欄都從 1 開始數。`read-json` 的位置從該次呼叫
開始讀取之處數起。

巢狀深度沒有上限。讀取深層巢狀也不使用堆疊。

## 3. 寫出

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | 不加空白地寫出 |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | 陣列與物件的元素每個佔一行，每層以 2 個空格縮排寫出 |

字串中只改寫 `"`、`\` 與控制字元（代碼小於 32）。其他字元原樣寫出。`Float` 為 NaN 或無限大時，JSON 中沒有
對應的數，因此 panic。

寫入串流時寫 `(write-string out (to-string j))`。

## 4. 檢視值

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | 物件的成員 `key` 的值。同一個鍵有多個時取第一個。沒有該鍵、不是物件時為 `None` |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | 陣列的第 `i` 個（從 0 開始）。超出範圍、不是陣列時為 `None` |
| `is-null` | `(is-null j)` | `(Json)→bool` | 是否為 `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | `Bool` 的值 |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | `Int` 的值 |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | `Float` 的值。若是 `Int`，則為轉換成 `f64` 的值 |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | `Str` 的值 |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | `Array` 的元素 |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | `Object` 的成員 |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | 把物件的成員 `key` 轉換為 `T` 的結果。沒有該成員時為轉換 `null` 的結果（`Option<T>` 則為 `None`），若 `T` 不能從 `null` 轉換則為 `Err` |

`Json` 是列舉型別，所以也可以用 `match` 依變體分別處理。

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` 與 `FromJson`

| 型別 | `to-json` 的結果 | `from-json` 接受的值 |
|---|---|---|
| `Json` | 原樣 | 任意 |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`、`Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array`（元素各自轉換為 `T`） |
| `Option<T>` | `None` 為 `Null`，`Some` 為轉換其內容的結果 | `Null` 為 `None`，其他轉換為 `T` 後放入 `Some` |

為自己的型別寫 `impl`。在 `from-json` 中使用 `field`，可以逐個成員地轉換。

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

轉換失敗時的訊息會在前面加上值中失敗的位置。陣列的元素寫 `[1]`，物件的成員寫 `"y"`
（`[1]: "y": expected an integer, found a string`）。
