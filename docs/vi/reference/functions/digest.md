<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Giá trị băm

Các hàm của `std::hash`. Chúng tính giá trị băm của các byte (`Vector<int>`, mỗi phần tử từ 0 đến 255). Kết quả cũng
là byte; để thành chuỗi thập lục phân, dùng `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Tên | Dạng | Kiểu | Mô tả |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 byte |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 byte |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 byte |

Phần tử ngoài 0 đến 255 gây panic.

**SHA-1 và MD5 không an toàn.** Với cả hai, đã biết cách tạo ra một đầu vào khác có cùng giá trị băm. Đừng dùng chúng
để phát hiện sửa đổi, cho chữ ký hay để lưu mật khẩu; chỉ dùng khi một định dạng có sẵn đòi hỏi (tên đối tượng Git,
giao thức cũ). Ở chỗ bạn tự quyết định, hãy dùng `sha256`.

`sha256` cũng không hợp để lưu mật khẩu (nó tính nhanh, nên yếu trước tấn công vét cạn).
