<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

Các kiểu và hàm của `std::http`: một máy khách và máy chủ HTTP/1.1. `https` chạy trên TLS (`tls-connect` trong
[Mạng](network.md)).

```lisp
(use std::http::http-get)

(match (http-get "https://example.com/")
  ((Ok r) (println "~a ~a" r::status (text r)))
  ((Err e) (println "~a" (message e))))
```

```lisp
(use std::http::Request std::http::Response std::http::http-serve)

(defun route ((r Request)) Response
  (if (equal r::target "/")
      (Response::new 200 "hello\n")
      (Response::new 404 "not found\n")))

(http-serve "127.0.0.1" 8080 route)   ; chỉ trả về khi lắng nghe thất bại
```

**Mỗi kết nối một lần trao đổi.** Cả máy khách lẫn máy chủ gửi `Connection: close` và đóng kết nối sau phản hồi.
Keep-alive, HTTP/2 và nén (`Content-Encoding`) không được xử lý.

**Thứ chờ là tác vụ, không phải luồng.** Chờ kết nối, gửi hay nhận chỉ dừng tác vụ đó (như trong [Mạng](network.md)).
Máy chủ khởi một tác vụ cho mỗi kết nối.

## 1. Kiểu

| Kiểu | Ý nghĩa |
|---|---|
| `Request` | Một yêu cầu. Các trường là `method`, `target` (đường dẫn và truy vấn), `headers` (`Vector<#{string string}>`, theo thứ tự đã viết) và `body` (`Vector<int>`) |
| `Response` | Một phản hồi. Các trường là `status` (`int`), `reason`, `headers` và `body` (`Vector<int>`) |
| `HttpError` | `Err` của một lần trao đổi thất bại (không kết nối được, phía bên kia gửi thứ không phải HTTP, quá nhiều lần chuyển hướng, một yêu cầu không gửi được). Hiện thực `Error` |

Thân là các byte, và `Content-Length` là số byte đó. Để đọc nó thành chuỗi, dùng `text`; thành JSON, dùng `body-json`.

## 2. Máy khách

| Tên | Dạng | Kiểu | Mô tả |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Gửi một yêu cầu và trả về phản hồi |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | `POST` `text` dưới dạng UTF-8. `Content-Type` mặc định là `text/plain; charset=utf-8` |

`url` bắt đầu bằng `http://` hoặc `https://`. Các từ khóa của `http-request`:

| Từ khóa | Mặc định | Ý nghĩa |
|---|---|---|
| `:headers` | Không có | Các header cần thêm. `Host`, `User-Agent`, `Connection` và `Content-Length` được tự thêm |
| `:body` | Rỗng | Thân cần gửi (byte) |
| `:timeout` | `30.0` | Số giây trước khi bỏ kết nối |
| `:redirects` | `10` | Số lần chuyển hướng tối đa được theo. Quá mức đó là `Err` |
| `:ca-file` | Không có | Các chứng chỉ CA (PEM) dùng để kiểm chứng chứng chỉ của phía `https`. Nếu bỏ qua, dùng của hệ thống |

Một chuyển hướng (301, 302, 303, 307, 308) được theo tới `Location` của nó. Sau 303, và sau 301 hoặc 302 cho một `POST`,
yêu cầu tiếp theo là `GET` không thân (như trình duyệt). 307 và 308 tiếp tục với cùng phương thức và thân. `Location` có
thể là một URL, một đường dẫn trên cùng máy chủ (`/new`) hoặc đường dẫn tương đối với đường dẫn hiện tại (`b`).

Khi nguồn gốc (scheme, host, cổng) của đích chuyển hướng khác nguồn gốc ban đầu, các header `Authorization`,
`Cookie` và `Proxy-Authorization` bị bỏ đi trước khi tiếp tục. Chuyển hướng từ `https` sang `http` không được
đi theo: đó là `Err`.

Phương thức không phải token, tên header không phải token, hoặc ký tự điều khiển (ví dụ xuống dòng) trong giá
trị header hay trong đường dẫn của `url` làm hàm trả về `Err` mà không gửi gì. Ký tự xuống dòng trong một giá
trị không thể thêm header hay yêu cầu.

Thân được đọc theo `Content-Length` hoặc ở dạng `Transfer-Encoding: chunked`. Với phản hồi không có cả hai, mọi thứ cho đến
khi kết nối đóng là thân. Phản hồi cho `HEAD`, và 204 cùng 304, không có thân.

## 3. Máy chủ

| Tên | Dạng | Kiểu | Mô tả |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Lắng nghe trên `host` và `port` rồi `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Khởi một tác vụ cho mỗi kết nối trên bộ lắng nghe `l`, đọc một yêu cầu và gửi lại phản hồi của `handler` |

Từ khóa:

| Từ khóa | Mặc định | Ý nghĩa |
|---|---|---|
| `:timeout` | `30.0` | Số giây để yêu cầu đến đủ, và số giây để gửi xong phản hồi |
| `:max-header-bytes` | `65536` | Số byte tối đa của dòng yêu cầu và các header cộng lại |
| `:max-body-bytes` | `10485760` | Số byte tối đa của thân |

Cả hai chỉ trả về, kèm lý do, khi `accept` thất bại (ví dụ sau khi đóng bộ lắng nghe bằng `close`). Với máy chủ `https`,
truyền bộ lắng nghe của `tls-listen` cho `http-serve-on`. Yêu cầu không phải HTTP được trả lời 400. Phản hồi được thêm
`Content-Length` và `Connection: close`.

Yêu cầu vượt giới hạn được trả lời mà không chuyển cho `handler`: 408 nếu không đến đủ trong `timeout`
giây, 431 nếu dòng yêu cầu và các header vượt `max-header-bytes`, 413 nếu thân vượt `max-body-bytes`.
`Content-Length` vượt giới hạn bị từ chối ngay; thân `chunked` được đếm trong khi đọc. Nếu không gửi xong phản
hồi trong `timeout` giây, kết nối bị đóng.

Phản hồi `handler` trả về mà không ghi được (ký tự điều khiển trong cụm lý do hay giá trị header, tên header
không phải token, mã trạng thái không phải ba chữ số) sẽ không được gửi; máy khách được trả lời 500. Thân không
nêu lý do. Các kết nối khác vẫn tiếp tục.

## 4. Các phương thức của `Request` và `Response`

| Tên | Dạng | Kiểu | Mô tả |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | Giá trị của header `name`. Tên được so sánh không phân biệt hoa thường. Cái đầu tiên nếu có nhiều |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Thân đọc dưới dạng UTF-8. `None` nếu không phải UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Thân đọc dưới dạng JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Một phản hồi với `status`, cụm lý do chuẩn của nó, và `text` làm thân `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Một phản hồi với `value` làm thân `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Thêm một header và trả về phản hồi |

Một dòng header được đọc mỗi byte một ký tự (Latin-1, điều ngữ pháp HTTP cho phép). Để đặt ký tự ngoài ASCII vào một
giá trị, bên gửi và bên nhận phải thống nhất một cách mã hóa.
