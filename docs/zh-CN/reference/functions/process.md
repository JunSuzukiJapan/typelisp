<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# 外部进程

`std::process` 的类型和方法，仿照 Rust 的 `std::process::Command` 和 Go 的 `os/exec`。程序不经过 shell
直接启动，参数按原样传到（不会按空格拆分，也不会展开 `$`）。需要 shell 的功能时，启动 `sh -c`。

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**等待的是任务而不是线程。** 等待子进程结束时以及读取子进程的输出时，停下来的只有该任务，其他任务继续运行
（与套接字相同，参见[网络](network.md)）。

## 1. 类型

| 类型 | 含义 |
|---|---|
| `Command` | 要启动的程序，以及它的参数、环境变量、工作目录和标准输入输出的连接方式。用 `Command::new` 创建 |
| `Child` | 已启动的子进程。`spawn` 的返回值 |
| `Stdio` | 标准输入输出的连接方式。`Inherit`（直接使用本进程的）、`Piped`（用管道连接）、`Null`（什么都不连接） |
| `ExitStatus` | 子进程的结束方式。退出码，或结束子进程的信号 |
| `ProcessOutput` | `output` 的结果。字段为 `status`（`ExitStatus`）、`stdout`、`stderr`（都是 `string`） |
| `pipe-stream` | 通向子进程标准输入输出的管道（字符）。实现了 `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | 同一管道的字节版。实现了 `ByteInput` `ByteOutput` |
| `ProcessError` | 无法启动子进程时的 `Err`（没有该程序、没有执行权限、没有该目录）。实现了 `Error` |

## 2. `Command`

设置用的方法会修改 `Command` 本身并返回它自己，可以连着写。

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | 启动 `program` 的命令。不含 `/` 时从 `PATH` 中查找 |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | 添加一个参数 |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | 把 `as` 的每个元素作为参数添加 |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | 设置子进程的环境变量 `name`。其他环境变量继承本进程的 |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | 在 `dir` 中启动子进程 |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | 标准输入、输出、错误的连接方式 |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | 启动后立即返回。未指定连接方式的流使用本进程的 |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | 启动并等待结束，返回结束方式。连接方式的默认值与 `spawn` 相同 |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | 启动并等待结束，返回结束方式以及写到标准输出和标准错误的内容。未指定连接方式时，标准输入为 `Null`，标准输出和标准错误为 `Piped` |

`output` 同时读取标准输出和标准错误，子进程写满其中一方也不会卡住。
读取的是字符，非 UTF-8 的输出请用 `spawn` 和字节版管道读取。

## 3. `Child`

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | 子进程的标准输入、输出、错误。只有用 `Piped` 连接的才是 `Some` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | 同一管道的字节版 |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | 等待子进程结束并返回结束方式。再次调用返回相同的结果 |
| `kill` | `(kill c)` | `(Child)→()` | 结束子进程（`SIGKILL`）。要知道结束方式，之后调用 `wait` |
| `id` | `(id c)` | `(Child)→int` | 子进程的进程 ID |

管道用 `close` 关闭（GC 不会关闭它，与文件相同）。关闭子进程的标准输入后，子进程会在那里读到输入的结束。
用 `spawn` 启动的子进程，在调用 `wait` 之前本进程无法完成善后。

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

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | 是否以退出码 0 结束 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | 退出码。由信号结束时为 `None` |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | 结束子进程的信号编号。以退出码结束时为 `None` |

## 5. 不能使用的地方

外部进程只能在本机可执行文件和 `typl` 中使用。为 WebAssembly 和微控制器开发板编译时，
使用外部进程的程序会在编译时被拒绝。
