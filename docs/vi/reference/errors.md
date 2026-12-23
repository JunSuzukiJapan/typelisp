<!-- translated-from: docs/ja/reference/errors.md @ 5afb97eccb764715e8dc752b1444cec1bc0dde97 -->
# Thông báo lỗi

Ý nghĩa của các thông báo lỗi chính từ `typl` và cách sửa chúng.

## 1. Đọc một thông báo lỗi

Lỗi được ghi ra đầu ra lỗi chuẩn theo dạng này:

```text
error: file:line:column: kind: message
```

`kind` cho bạn biết lỗi được phát hiện vào lúc nào.

| Loại | Khi nào | Ý nghĩa |
|---|---|---|
| `type error` | Trước khi chạy (lúc kiểm tra) | Sai sót về kiểu hoặc tên. Dạng đó không được chạy |
| (không có loại) | Khi đọc hoặc kiểm tra | Lỗi cú pháp như ngoặc không cân bằng, hoặc một tên không tìm thấy |
| `panic` | Khi đang chạy | Một thất bại không thể khôi phục. Chương trình dừng sau khi chạy phần dọn dẹp của `unwind-protect` |

Các dòng bắt đầu bằng `warning:` là cảnh báo, và quá trình xử lý vẫn tiếp tục.

`file:line:column` trỏ vào biểu thức có sai sót. Với lỗi lúc chạy xảy ra bên trong một hàm của thư viện
chuẩn, nó trỏ vào chỗ chương trình đã gọi hàm đó. Một số lỗi không có vị trí (như
`error: panic: ...`).

Ví dụ:

```text
error: main.typl:1:24: type error: type mismatch: expected `i32`, found `string`
```

Điều này nghĩa là biểu thức ở dòng 1, cột 24 của `main.typl` là một `string` ở chỗ cần một `i32`.

## 2. Lỗi lúc kiểm tra

Các sai sót được phát hiện trước khi chạy. Dạng đó không được chạy cho đến khi chúng được sửa.

### 2.1 Kiểu

| Thông báo | Ý nghĩa và cách sửa |
|---|---|
| ``type mismatch: expected `T`, found `U` `` | Một biểu thức kiểu `U` đang ở chỗ cần kiểu `T`. Không có chuyển đổi ngầm; với số, hãy chuyển đổi bằng `(as T x)`. `int` và `i32` cũng là các kiểu khác nhau |
| ``integer literal 300 is out of range for u8 (0..=255)`` | Literal không vừa với kiểu. Nếu bạn muốn cắt bớt, hãy viết `(as u8 300)` |
| ``unknown type `foo`: no type of that name is visible here. ...`` | Không có kiểu nào mang tên đó. Hãy định nghĩa kiểu trước dạng đầu tiên dùng nó (kiểu không có khai báo trước). Nếu bạn muốn nói một biến kiểu, hãy viết nó ở vị trí khai báo như `<foo>` sau tên hàm ([Tham chiếu cú pháp 3.6](syntax.md#36-defstruct--struct-kiểu-do-người-dùng-định-nghĩa)) |
| ``cannot infer type argument `t` for `Vector::new` `` | Không xác định được một đối số kiểu. Hãy viết kiểu bằng `the`, như `(the Vector<int> (Vector::new))` |
| ``non-exhaustive match on `color`: 1/2 variants covered`` | `match` không xử lý mọi variant. Hãy thêm các nhánh cho những variant còn thiếu, hoặc một nhánh `_` |
| ``type `pt` does not implement trait `std::cmp::Equal` required by `:where` clause on type parameter `T` `` | Hàm yêu cầu một trait mà kiểu bạn truyền vào không triển khai. Hãy viết `(impl Equal pt ...)` ([Các trait chuẩn](functions/traits.md)) |
| ``equal: `pt` does not implement `Equal` `` | Đã viết `equal` cho một kiểu không cài đặt `Equal`. Viết `(impl Equal pt ...)`, hoặc dùng `eq`/`eql` để so sánh theo định danh, hay `equalp` để so sánh theo cấu trúc |
| ``` `sq` does not implement `shape`, so it cannot be used as `:dyn shape` ``` | Một giá trị của kiểu không triển khai trait được truyền vào chỗ mong đợi `:dyn`. Hãy viết `impl` |
| ``` `error` is a trait, not a type — write `:dyn error` for a trait object ``` | Một tên trait được viết ở chỗ cần kiểu. Hãy viết `:dyn Error` |
| ``if: (if cond then else)`` | `if` có dạng sai. `if` yêu cầu một nhánh else. Khi bạn không cần nó, hãy dùng `when` |

### 2.2 Tên

| Thông báo | Ý nghĩa và cách sửa |
|---|---|
| `no such function: bar` | Không có hàm hay phương thức nào mang tên đó. Kiểm tra chính tả |
| ``no method `upcase` for type `int` (the type of the first argument, which selects the method); `upcase` is a method of `char`, `string` `` | Phương thức được chọn theo kiểu của đối số đầu tiên. Có một phương thức tên đó, nhưng không dành cho kiểu của đối số đầu tiên (ở đây là `int`). Cuối thông báo liệt kê các kiểu có phương thức đó (với phương thức viết cho một thể hiện thì là chính thể hiện đó, như `box<int>`) |
| ``no method `twice` for type `box<string>` (the first parameter of the function this value is expected to be, which selects the method); `twice` is a method of `box<int>` `` | Phương thức được truyền như một giá trị được chọn theo kiểu của tham số đầu tiên của kiểu hàm mà nó được truyền vào. Kiểu đó (ở đây là `box<string>`) không có phương thức nào mang tên đó. Cuối thông báo liệt kê các kiểu có phương thức đó |
| `unbound variable: y` | Không có biến nào mang tên đó. Kiểm tra chính tả và phạm vi của ràng buộc (có dùng ngoài `let` của nó không?) |
| ``cannot define variable `f`: a function of that name already exists here — a name has one meaning, whether a function, a variable or a macro`` | Hai trong số hàm, biến toàn cục và macro được đặt cùng một tên trong một module. Đổi tên một trong số đó ([Tham chiếu cú pháp 3.10](syntax.md#310-module--use--không-gian-tên)) |
| ``` `point` has no static method `new`; a struct's methods are written in its `impl`, ...``` | Không có `new` nào được sinh cho struct. Tạo giá trị bằng `make-instance`, hoặc viết một `new` trong `impl` ([Tham chiếu cú pháp 3.5](syntax.md#35-impl--phương-thức-của-một-kiểu)) |
| `impl: a method is written (defun name (params...) ReturnType body...), or (pub defun ...) to make it public` | Mục của `impl` hoặc `deftrait` thiếu `defun`. Hãy viết `(defun name (self) ...)`, không phải `(name (self) ...)` ([Tham chiếu cú pháp 3.5](syntax.md#35-impl--phương-thức-của-một-kiểu)) |
| ``defmethod: there is no `defmethod`; a method is a `defun` inside an `impl` — ...`` | Đã viết `defmethod`. Hãy viết phương thức bằng `defun` bên trong `impl`; để cho nhiều kiểu có phương thức cùng tên, hoặc thêm phương thức cho kiểu của thư viện chuẩn, hãy dùng trait ([Tham chiếu cú pháp 3.5](syntax.md#35-impl--phương-thức-của-một-kiểu)) |
| ``defstruct: (:constructor ...) is gone — ...`` | Không có tùy chọn `:constructor`. Hàm dựng được viết trong `impl` như một phương thức tĩnh |
| ``method box::m: `box` has a `m` for every instantiation already, so an `impl` of `box<int>` cannot define its own ...`` | Một phương thức cùng tên được viết cả trong `impl` có tham số kiểu là biến (`Box<T>`) lẫn trong `impl` của một thể hiện (`Box<int>`), theo thứ tự nào cũng vậy. Chỉ giữ lại một ([Tham chiếu cú pháp 3.5](syntax.md#35-impl--phương-thức-của-một-kiểu)) |
| ``impl show box<int>: `box` implements `show` for every instantiation already, ...`` | Cùng một trait được cài đặt cho cả `Box<T>` lẫn `Box<int>`. Chỉ giữ lại một |
| ``use: unresolved `nosuch` `` | Không tìm thấy module được nêu trong `use`. Về cách tên tệp ánh xạ sang đường dẫn module, xem [Tham chiếu cú pháp 3.11](syntax.md#311-tệp-và-module-dự-án-nhiều-tệp) |
| `unresolved path: c::hidden` | Module tồn tại, nhưng tên thì không, hoặc nó không hiển thị vì thiếu `pub` |
| `circular module dependency: a -> b -> a` | Các module `use` lẫn nhau. Hãy chuyển phần dùng chung sang một module riêng |
| ``return-from: no enclosing block named `nope` `` | Không có `block` nào mang tên đưa cho `return-from` bao quanh nó. Block của một hàm chỉ dùng được bên trong hàm đó |

### 2.3 Lời gọi

| Thông báo | Ý nghĩa và cách sửa |
|---|---|
| `f: expected 1 argument(s), got 2` | Số đối số không khớp |
| `f: unknown keyword argument :b` | Đã truyền một đối số keyword mà hàm không có |
| `circle: expected 1 field(s), got 2` | Số giá trị truyền cho một biến thể enum không khớp với số trường của biến thể đó |
| ``make-instance point: slot `y` is not given and has no default`` | Không đưa cho `make-instance` một trường không có giá trị mặc định |
| ``make-instance point: no slot `z` (its slots are `x`, `y`)`` | Đã đưa một trường mà struct không có |
| ``make-instance geo::pt: slot `secret` is not `pub`, so it can be given only inside module `geo` `` | Đã đưa một trường không phải `pub` bên ngoài module định nghĩa kiểu. Hãy nhờ module đó cung cấp một hàm dựng `pub` |
| ``` `box::make` is written for `box<int>`, `box<string>`; the type the call is expected to return picks one, ...``` | `impl` của nhiều thể hiện có phương thức tĩnh cùng tên và không gì quyết định gọi cái nào. Hãy viết kiểu kỳ vọng, như `(the Box<int> (Box::make))` |
| ``compile: `box::twice` is written for more than one instantiation of `box`; name one: ...`` | Một phương thức viết theo từng thể hiện được đưa cho `compile`, `trace`, `documentation` và tương tự chỉ bằng tên kiểu. Hãy viết thể hiện, như `box<int>::twice` |
| ``setf: cannot assign to constant `k` `` | Đã gán cho một tên định nghĩa bằng `defconstant`. Nếu cần thay đổi, hãy dùng `defvar` |
| ``defsignature: `later` has no definition in this file — a declaration promises one`` | Một hàm được khai báo bằng `defsignature` chưa được định nghĩa |
| ``format: ~/nosuch/ calls what (nosuch arg colon at) with arg a `string` would: no such function: nosuch`` | Lời gọi `(nosuch arg colon at)` viết ở vị trí đó không phân giải được. Hãy định nghĩa một phương thức của kiểu đối số hoặc một hàm ([Các chỉ thị định dạng chương 5](functions/format.md#5-name)) |
| ``format: ~/brief/ can be handed an element of a list argument, whose type is only `Sexpr` — ...`` | `~/name/` được viết ở nơi nó nhận các phần tử của danh sách, như bên trong `~{`. Kiểu của phần tử không xác định được cần gọi gì |

## 3. Lỗi khi đọc

| Thông báo | Ý nghĩa và cách sửa |
|---|---|
| `unexpected end of input while reading a list` | Thiếu một dấu ngoặc đóng. Vị trí trỏ vào chỗ việc đọc kết thúc (như cuối tệp), nên hãy tìm dấu ngoặc mở |

## 4. Lỗi lúc chạy (panic)

| Thông báo | Ý nghĩa và cách sửa |
|---|---|
| `panic: divide by zero` | Chia cho không với số nguyên hoặc ratio. Phép chia dấu phẩy động cho không không panic; nó cho `inf`/`NaN` |
| `panic: unwrap: called on None` | `unwrap` được áp dụng cho `None`. Hãy xử lý trường hợp `None` bằng `match` hoặc `unwrap-or` |
| `panic: Vector: index 5 out of bounds` | Chỉ số ngoài phạm vi. Kiểm tra độ dài bằng `len`, hoặc dùng một hàm trả về `None` khi ngoài phạm vi (`nth`, `pop`, v.v.) |
| `panic: an integer argument does not fit a fixnum` | Một `int` không vừa trong 63 bit được truyền cho một đối số nhận chỉ số hoặc số đếm |
| `throw: no enclosing (catch 'oops) for this throw` | Một `throw` chạy mà không có `catch` bao quanh cùng tag |
| ``panic: throw: `oops` carries `...`, but the nearest (catch 'oops) carries `...` `` | Một `throw` đến một `catch` cùng thẻ nhưng mang kiểu khác |
| `panic: <message>` | Chương trình gọi `(panic "<message>")`. Một `assert` thất bại cho `assertion failed: ...` |

Một `panic` dừng toàn bộ tiến trình ngay cả khi nó xảy ra bên trong một task
([Tham chiếu cú pháp 12.4](syntax.md#124-tương-tác-với-các-tính-năng-khác)). Hãy biểu diễn các thất bại
bạn muốn khôi phục bằng `Result` ([Tham chiếu cú pháp chương 9](syntax.md#9-chính-sách-xử-lý-lỗi)).

## 5. Cảnh báo

| Thông báo | Ý nghĩa |
|---|---|
| ``warning: redefining function `f` `` | Một hàm cùng tên được định nghĩa lại. Định nghĩa sau có hiệu lực. Nó xuất hiện bình thường khi bạn sửa một định nghĩa trong REPL |
