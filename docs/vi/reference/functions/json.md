<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Các kiểu và hàm của `std::json`. Chúng đọc văn bản JSON (RFC 8259) và ghi giá trị thành văn bản JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Số**: số không có dấu thập phân và không có số mũ là `Int` (`int`, không giới hạn số chữ số và không làm
tròn); mọi số khác là `Float` (`f64`). `1` và `1.0` được đọc thành hai giá trị khác nhau và được ghi lại thành `1`
và `1.0`.

**Đối tượng**: các thành viên được giữ theo thứ tự đã đọc và được ghi theo cùng thứ tự. Một khóa xuất hiện hai
lần thì được giữ cả hai.

## 1. Kiểu

| Kiểu | Ý nghĩa |
|---|---|
| `Json` | Một giá trị JSON. Các biến thể là `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) và `Object` (`Vector<#{string Json}>`: các cặp khóa và giá trị theo thứ tự) |
| `JsonError` | `Err` khi văn bản đọc được không phải JSON, hoặc khi một giá trị không có dạng mà `from-json` yêu cầu. Hiện thực `Error` |
| `ToJson` | Trait của các kiểu chuyển được thành `Json`. Phương thức là `(to-json x)` |
| `FromJson` | Trait của các kiểu chuyển được từ `Json`. Phương thức là phương thức tĩnh `(T::from-json j)` |

Giá trị `Json` được in ra thành văn bản JSON của nó qua `print-object` (với cả `~a` và `~s`).

## 2. Đọc

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Đọc `s`. Trước và sau giá trị chỉ được có khoảng trắng |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Đọc một giá trị từ luồng `s`, để phần theo sau chưa đọc. Gọi lại sẽ đọc giá trị tiếp theo |

Thông điệp lỗi có dòng và cột nơi văn bản không còn là JSON
(`` expected a value but found `]` at line 2, column 3 ``). Cả hai đếm từ 1. Với `read-json`, chúng đếm từ chỗ lần
gọi đó bắt đầu đọc.

Độ sâu lồng nhau không bị giới hạn. Đọc lồng nhau sâu không dùng ngăn xếp.

## 3. Ghi

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Ghi giá trị không có khoảng trắng |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Ghi giá trị với mỗi phần tử của mảng hay đối tượng trên một dòng riêng, thụt lề hai dấu cách cho mỗi cấp |

Trong chuỗi, chỉ `"`, `\` và các ký tự điều khiển (mã dưới 32) được thoát. Mọi ký tự khác được ghi nguyên. Một
`Float` là NaN hay vô cực không có số JSON tương ứng, nên ghi nó sẽ gây panic.

Để ghi vào một luồng, viết `(write-string out (to-string j))`.

## 4. Xem xét một giá trị

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Giá trị của thành viên `key` trong một đối tượng; cái đầu tiên nếu khóa xuất hiện nhiều lần. `None` khi không có khóa đó và khi giá trị không phải đối tượng |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Phần tử thứ `i` của một mảng (từ 0). `None` ngoài phạm vi và khi giá trị không phải mảng |
| `is-null` | `(is-null j)` | `(Json)→bool` | Có phải `null` không |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Giá trị của một `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Giá trị của một `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Giá trị của một `Float`; hoặc một `Int` đã chuyển sang `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Giá trị của một `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Các phần tử của một `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Các thành viên của một `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Thành viên `key` của một đối tượng, chuyển thành `T`. Thành viên vắng mặt cho ra kết quả của việc chuyển `null` (`None` với `Option<T>`), và `Err` với một `T` không chuyển được từ `null` |

`Json` là một enum, nên các biến thể của nó cũng phân biệt được bằng `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` và `FromJson`

| Kiểu | Kết quả của `to-json` | Cái `from-json` nhận |
|---|---|---|
| `Json` | Chính nó | Bất cứ gì |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (mỗi phần tử chuyển thành `T`) |
| `Option<T>` | `Null` với `None`; với `Some` là nội dung đã chuyển | `None` với `Null`; mọi thứ khác chuyển thành `T`, trong `Some` |

Với kiểu của riêng bạn, hãy viết một `impl`. Trong `from-json`, `field` chuyển từng thành viên một.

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

Khi một lần chuyển thất bại, thông điệp của nó được thêm phía trước chỗ thất bại trong giá trị: `[1]` cho phần tử
mảng, `"y"` cho thành viên đối tượng (`[1]: "y": expected an integer, found a string`).
