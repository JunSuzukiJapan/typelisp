<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Biểu thức chính quy

Các kiểu và phương thức của `std::regex`. Cú pháp và ý nghĩa là của crate `regex` trong Rust, và
việc khớp mất thời gian tỉ lệ với độ dài chuỗi được tìm. Vì vậy không có tham chiếu ngược (`\1`)
và không có nhìn trước hay nhìn sau (`(?=...)` và tương tự).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Bên trong một literal chuỗi, `\` được viết là `\\` (`"\\d"` là biểu thức chính quy `\d`).

Mọi vị trí đều là **vị trí ký tự**, đếm giống như `length`, `ref` và `substring`.
Khi `(find re "あい 42")` khớp các chữ số, `start` là 3, không phải số byte 7.

## 1. Kiểu

| Kiểu | Ý nghĩa |
|---|---|
| `Regex` | Một biểu thức chính quy đã biên dịch. Tạo bằng `Regex::new` |
| `RegexMatch` | Một lần khớp: bắt đầu và kết thúc ở đâu, và khớp với gì |
| `Captures` | Một lần khớp, và mỗi nhóm khớp với gì |
| `RegexError` | `Err` của `Regex::new` khi mẫu không phải là biểu thức chính quy. Triển khai `Error` |

Gọi `Regex::new` hai lần với cùng một mẫu sẽ dùng lại biểu thức đã biên dịch lần đầu.
Tạo nó trong vòng lặp không biên dịch lại.

## 2. `Regex`

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Biên dịch `pattern`. Nếu không phải biểu thức chính quy thì `Err`, với thông báo chỉ ra chỗ sai trong mẫu |
| `as-str` | `(as-str re)` | `(Regex)→string` | Mẫu đã được biên dịch |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Có khớp ở bất kỳ đâu trong `s` hay không |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | Lần khớp ở xa bên trái nhất |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Mọi lần khớp, từ trái sang phải. Các lần khớp chồng lên nhau không được tính |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | Lần khớp ở xa bên trái nhất, và mỗi nhóm khớp với gì |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `Captures` của mỗi lần khớp mà `find-all` tìm thấy |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | Chuỗi với lần khớp bên trái nhất được thay bằng `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | Chuỗi với mọi lần khớp được thay |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Các phần nằm giữa các lần khớp. Giữa hai lần khớp liền nhau còn lại một chuỗi rỗng (giống `split` của `string`) |

Trong `rep`, `$1` là phần nhóm 1 khớp, `${name}` là phần một nhóm có tên khớp, và `$$` là chính ký tự
`$`. `$1x` được đọc là nhóm tên `1x` và trở thành chuỗi rỗng, nên muốn viết thêm ký tự sau một nhóm
thì viết `${1}x`.

## 3. `RegexMatch`

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | Vị trí lần khớp bắt đầu |
| `end` | `(end m)` | `(RegexMatch)→int` | Vị trí lần khớp kết thúc (ngay sau ký tự cuối của nó) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Văn bản đã khớp |

## 4. `Captures`

Nhóm 0 là toàn bộ lần khớp; từ 1 trở đi, các nhóm được đánh số theo `(` của chúng đếm từ trái.

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Số nhóm, kể cả nhóm 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Phần nhóm `i` khớp. `None` cho nhóm không tham gia vào lần khớp và cho số không thuộc nhóm nào |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Phần `(?<group>...)` khớp |

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<key>\\w+)=(?<value>\\w+)")
  ((Ok re)
   (doiter (c (iter (captures-all re "a=1 b=2")))
     (println "~a ~a" (name c "key") (name c "value"))))
  ((Err e) (println "~a" (message e))))
;; (Some a) (Some 1)
;; (Some b) (Some 2)
```

## 5. Nơi không dùng được

Biểu thức chính quy dùng được trên các đích có thư viện chuẩn (native, `wasm32-wasip1`,
`wasm32-unknown-unknown`). Khi biên dịch cho bo mạch vi điều khiển, chương trình dùng biểu thức
chính quy bị từ chối ngay khi biên dịch.
