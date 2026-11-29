<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Các hàm của `std::encoding`. Chúng chuyển đổi giữa byte và văn bản Base64 (RFC 4648). Byte là một `Vector<int>` (mỗi
phần tử từ 0 đến 255), cùng dạng mà `string->utf8` trả về.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Tên | Dạng | Kiểu | Mô tả |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` dưới dạng văn bản Base64. Phần tử ngoài 0 đến 255 gây panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Các byte mà văn bản Base64 `s` biểu diễn |
| `Base64Error` | — | `defenum` | `Err` của `base64-decode`. Hiện thực `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` dưới dạng chuỗi thập lục phân, mỗi byte hai chữ số thường (`#(1 171)` là `"01ab"`). Phần tử ngoài 0 đến 255 gây panic |

Có hai đối số từ khóa, cùng ý nghĩa với `base64-encode` và `base64-decode`.

| Từ khóa | Mặc định | Ý nghĩa |
|---|---|---|
| `:url` | `false` | Nếu `true`, dùng bảng chữ an toàn cho URL (hai chữ số cuối là `-` `_` thay cho `+` `/`) |
| `:pad` | `true` | Nếu `false`, không thêm `=` để độ dài là bội của 4 |

`base64-decode` chặt chẽ: một dãy byte có đúng một văn bản. Các trường hợp sau là `Err`:

- Ký tự ngoài bảng chữ (kể cả khoảng trắng và xuống dòng), hoặc ký tự của bảng chữ khác với bảng `:url` đã chọn
- Thiếu hoặc thừa `=` khi `:pad true`; bất kỳ `=` nào khi `:pad false`; ký tự sau `=`
- Chữ số cuối có các bit không byte nào dùng mà khác 0 (`Zh==`)

Với ký tự ngoài bảng chữ, thông điệp lỗi có số cột của nó (đếm từ 1).
