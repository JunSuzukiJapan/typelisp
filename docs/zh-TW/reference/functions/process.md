<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# 外部行程

`std::process` 的型別與方法，仿照 Rust 的 `std::process::Command` 與 Go 的 `os/exec`。程式不經過 shell
直接啟動，參數照原樣送達（不會依空白拆開，也不會展開 `$`）。需要 shell 的功能時，啟動 `sh -c`。

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**等待的是任務而不是執行緒。** 等待子行程結束時以及讀取子行程的輸出時，停下來的只有該任務，其他任務繼續執行
（與 socket 相同，參見[網路](network.md)）。

## 1. 型別

| 型別 | 意義 |
|---|---|
| `Command` | 要啟動的程式，以及它的參數、環境變數、工作目錄與標準輸入輸出的連接方式。用 `Command::new` 建立 |
| `Child` | 已啟動的子行程。`spawn` 的傳回值 |
| `Stdio` | 標準輸入輸出的連接方式。`Inherit`（直接使用本行程的）、`Piped`（用管線連接）、`Null`（什麼都不連接） |
| `ExitStatus` | 子行程的結束方式。結束碼，或結束子行程的訊號 |
| `ProcessOutput` | `output` 的結果。欄位為 `status`（`ExitStatus`）、`stdout`、`stderr`（都是 `string`） |
| `pipe-stream` | 通往子行程標準輸入輸出的管線（字元）。實作了 `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | 同一管線的位元組版。實作了 `ByteInput` `ByteOutput` |
| `ProcessError` | 無法啟動子行程時的 `Err`（沒有該程式、沒有執行權限、沒有該目錄）。實作了 `Error` |

## 2. `Command`

設定用的方法會修改 `Command` 本身並傳回它自己，可以接著寫。

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | 啟動 `program` 的命令。不含 `/` 時從 `PATH` 中尋找 |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | 加入一個參數 |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | 把 `as` 的每個元素當作參數加入 |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | 設定子行程的環境變數 `name`。其他環境變數沿用本行程的 |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | 在 `dir` 中啟動子行程 |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | 標準輸入、輸出、錯誤的連接方式 |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | 啟動後立即傳回。未指定連接方式的串流使用本行程的 |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | 啟動並等待結束，傳回結束方式。連接方式的預設值與 `spawn` 相同 |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | 啟動並等待結束，傳回結束方式以及寫到標準輸出與標準錯誤的內容。未指定連接方式時，標準輸入為 `Null`，標準輸出與標準錯誤為 `Piped` |

`output` 同時讀取標準輸出與標準錯誤，子行程寫滿其中一方也不會卡住。
讀取的是字元，非 UTF-8 的輸出請用 `spawn` 與位元組版管線讀取。

## 3. `Child`

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | 子行程的標準輸入、輸出、錯誤。只有用 `Piped` 連接的才是 `Some` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | 同一管線的位元組版 |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | 等待子行程結束並傳回結束方式。再次呼叫傳回相同的結果 |
| `kill` | `(kill c)` | `(Child)→()` | 結束子行程（`SIGKILL`）。要知道結束方式，之後呼叫 `wait` |
| `id` | `(id c)` | `(Child)→int` | 子行程的行程 ID |

管線用 `close` 關閉（GC 不會關閉它，與檔案相同）。關閉子行程的標準輸入後，子行程會在那裡讀到輸入的結束。
用 `spawn` 啟動的子行程，在呼叫 `wait` 之前本行程無法完成善後。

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

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | 是否以結束碼 0 結束 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | 結束碼。由訊號結束時為 `None` |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | 結束子行程的訊號編號。以結束碼結束時為 `None` |

## 5. 不能使用的地方

外部行程只能在原生執行檔與 `typl` 中使用。為 WebAssembly 與微控制器開發板編譯時，
使用外部行程的程式會在編譯時被拒絕。
