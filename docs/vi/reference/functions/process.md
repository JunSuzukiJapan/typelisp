<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Tiến trình bên ngoài

Các kiểu và phương thức của `std::process`, theo mẫu `std::process::Command` của Rust và `os/exec` của Go.
Chương trình được khởi động trực tiếp, không qua shell, và các đối số đến đúng như đã đưa (không gì tách
chúng theo khoảng trắng hay mở rộng `$`). Khi cần tính năng của shell, hãy khởi động `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Thứ phải chờ là tác vụ, không phải luồng.** Trong khi chờ tiến trình con kết thúc và khi đọc đầu ra của
nó, chỉ tác vụ đó dừng; mọi tác vụ khác vẫn chạy tiếp (giống socket, xem [Mạng](network.md)).

## 1. Kiểu

| Kiểu | Ý nghĩa |
|---|---|
| `Command` | Chương trình cần khởi động, cùng các đối số, biến môi trường, thư mục làm việc và cách nối các luồng chuẩn của nó. Tạo bằng `Command::new` |
| `Child` | Một tiến trình con đã khởi động. Thứ `spawn` trả về |
| `Stdio` | Cách nối một luồng chuẩn: `Inherit` (của chính tiến trình này), `Piped` (qua một ống), `Null` (không nối với gì) |
| `ExitStatus` | Tiến trình con kết thúc thế nào: một mã thoát, hoặc tín hiệu đã kết thúc nó |
| `ProcessOutput` | Kết quả của `output`. Các trường là `status` (`ExitStatus`), `stdout` và `stderr` (đều là `string`) |
| `pipe-stream` | Ống tới một luồng chuẩn của tiến trình con (ký tự). Triển khai `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | Cùng ống đó dưới dạng byte. Triển khai `ByteInput` `ByteOutput` |
| `ProcessError` | `Err` khi không khởi động được tiến trình con (không có chương trình đó, không có quyền chạy, không có thư mục đó). Triển khai `Error` |

## 2. `Command`

Các phương thức thiết lập thay đổi chính `Command` và trả về nó, nên có thể nối tiếp nhau.

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Lệnh khởi động `program`. Nếu không chứa `/`, chương trình được tìm trong `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Thêm một đối số |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Thêm từng phần tử của `as` làm đối số |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Đặt biến môi trường `name` cho tiến trình con. Các biến khác được kế thừa từ tiến trình này |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Khởi động tiến trình con trong `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Cách nối đầu vào, đầu ra và lỗi chuẩn |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Khởi động tiến trình con và trả về ngay. Luồng nào chưa được đặt cách nối thì dùng của tiến trình này |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Khởi động tiến trình con, chờ nó kết thúc và trả về nó kết thúc thế nào. Cách nối mặc định giống `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Khởi động tiến trình con, chờ nó kết thúc và trả về nó kết thúc thế nào cùng những gì nó đã ghi ra đầu ra và lỗi chuẩn. Nếu không đặt, đầu vào chuẩn là `Null`, đầu ra và lỗi chuẩn là `Piped` |

`output` đọc đầu ra chuẩn và lỗi chuẩn cùng lúc, nên tiến trình con ghi đầy một trong hai cũng không bị kẹt.
Nó đọc ký tự; đầu ra không phải UTF-8 thì đọc bằng `spawn` và dạng byte của ống.

## 3. `Child`

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | Đầu vào, đầu ra và lỗi chuẩn của tiến trình con. Chỉ là `Some` với những luồng nối bằng `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | Dạng byte của cùng ống đó |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Chờ tiến trình con kết thúc và trả về nó kết thúc thế nào. Gọi lại sẽ trả về như cũ |
| `kill` | `(kill c)` | `(Child)→()` | Kết thúc tiến trình con (`SIGKILL`). Muốn biết nó kết thúc thế nào thì gọi `wait` sau đó |
| `id` | `(id c)` | `(Child)→int` | ID tiến trình của tiến trình con |

Ống được đóng bằng `close` (GC không đóng, giống tệp). Đóng đầu vào chuẩn của tiến trình con là chỗ tiến
trình con đọc thấy kết thúc đầu vào. Với tiến trình con khởi động bằng `spawn`, tiến trình này chỉ dọn dẹp xong
sau khi `wait` được gọi.

```lisp
(use std::process::Command std::process::Stdio)

(match (spawn (stdout (stdin (Command::new "sort") (Stdio::Piped)) (Stdio::Piped)))
  ((Ok c)
   (match (stdin c)
     ((Some i) (write-line i "pear") (write-line i "apple") (close i))
     ((None) ()))
   (match (stdout c)
     ((Some o) (print "~a" (read-all o)) (close o))
     ((None) ()))
   (println "~a" (wait c)))
  ((Err e) (println "~a" (message e))))
;; apple
;; pear
;; exit code 0
```

## 4. `ExitStatus`

| Tên | Cách dùng | Kiểu | Ý nghĩa |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Có kết thúc với mã thoát 0 hay không |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | Mã thoát. `None` nếu một tín hiệu đã kết thúc nó |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Số của tín hiệu đã kết thúc tiến trình con. `None` nếu nó kết thúc với mã thoát |

## 5. Nơi không dùng được

Tiến trình bên ngoài chỉ dùng được trong tệp thực thi native và trong `typl`. Khi biên dịch cho WebAssembly
hoặc bo mạch vi điều khiển, chương trình dùng tiến trình bên ngoài bị từ chối ngay khi biên dịch.
