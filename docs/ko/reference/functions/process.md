<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# 외부 프로세스

`std::process`의 타입과 메서드. Rust의 `std::process::Command`와 Go의 `os/exec`를 따른다. 프로그램은
셸을 거치지 않고 직접 실행하며, 인자는 넘긴 그대로 도착한다(공백으로 나누거나 `$`를 전개하지 않는다).
셸의 기능이 필요하면 `sh -c`를 실행한다.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**기다리는 것은 스레드가 아니라 태스크다.** 자식의 종료를 기다리는 동안에도, 자식의 출력을 읽는 동안에도
멈추는 것은 그 태스크뿐이고 다른 태스크는 계속 돈다(소켓과 같다. [네트워크](network.md)).

## 1. 타입

| 타입 | 의미 |
|---|---|
| `Command` | 실행할 프로그램과 그 인자·환경 변수·작업 디렉터리·표준 입출력을 잇는 방법. `Command::new`로 만든다 |
| `Child` | 실행한 자식 프로세스. `spawn`이 반환한다 |
| `Stdio` | 표준 입출력을 잇는 방법. `Inherit`(이 프로세스의 것을 그대로 쓴다), `Piped`(파이프로 잇는다), `Null`(아무것에도 잇지 않는다) |
| `ExitStatus` | 자식이 끝난 방식. 종료 코드, 또는 자식을 끝낸 시그널 |
| `ProcessOutput` | `output`의 결과. 필드는 `status`(`ExitStatus`), `stdout`, `stderr`(둘 다 `string`) |
| `pipe-stream` | 자식의 표준 입출력 파이프(문자). `CharInput` `PeekInput` `CharOutput`을 구현한다 |
| `pipe-byte-stream` | 같은 파이프의 바이트판. `ByteInput` `ByteOutput`을 구현한다 |
| `ProcessError` | 자식을 실행하지 못했을 때의 `Err`(프로그램이 없다, 실행 권한이 없다, 디렉터리가 없다). `Error`를 구현한다 |

## 2. `Command`

설정 메서드는 `Command` 자신을 바꾸고 자신을 반환한다. 이어서 쓸 수 있다.

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | `program`을 실행하는 명령. `/`를 포함하지 않으면 `PATH`에서 찾는다 |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | 인자를 하나 더한다 |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | `as`의 각 요소를 인자로 더한다 |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | 자식의 환경 변수 `name`을 설정한다. 다른 환경 변수는 이 프로세스의 것을 물려받는다 |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | 자식을 `dir`에서 실행한다 |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | 표준 입력·출력·오류를 잇는 방법 |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | 실행하고 바로 돌아온다. 잇는 방법을 정하지 않은 흐름은 이 프로세스의 것을 쓴다 |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | 실행하고 끝날 때까지 기다려, 끝난 방식을 반환한다. 잇는 방법의 기본값은 `spawn`과 같다 |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | 실행하고 끝날 때까지 기다려, 끝난 방식과 표준 출력·표준 오류에 쓴 것을 반환한다. 잇는 방법을 정하지 않았으면 표준 입력은 `Null`, 표준 출력과 표준 오류는 `Piped` |

`output`은 표준 출력과 표준 오류를 동시에 읽는다. 자식이 한쪽을 가득 채워도 멈추지 않는다.
읽는 것은 문자이므로, UTF-8이 아닌 출력은 `spawn`과 바이트판 파이프로 읽는다.

## 3. `Child`

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | 자식의 표준 입력·출력·오류. `Piped`로 이은 것만 `Some` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | 같은 파이프의 바이트판 |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | 자식이 끝날 때까지 기다려, 끝난 방식을 반환한다. 다시 부르면 같은 것을 반환한다 |
| `kill` | `(kill c)` | `(Child)→()` | 자식을 끝낸다(`SIGKILL`). 끝난 방식을 알려면 그 뒤에 `wait`를 부른다 |
| `id` | `(id c)` | `(Child)→int` | 자식의 프로세스 ID |

파이프는 `close`로 닫는다(GC로는 닫히지 않는다. 파일과 같다). 자식의 표준 입력을 닫으면 자식은 거기서
입력의 끝을 읽는다. `spawn`으로 실행한 자식은 `wait`를 부를 때까지 이 프로세스가 뒷정리를 끝내지 못한다.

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

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | 종료 코드 0으로 끝났는지 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | 종료 코드. 시그널로 끝났으면 `None` |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | 자식을 끝낸 시그널의 번호. 종료 코드로 끝났으면 `None` |

## 5. 쓸 수 없는 곳

외부 프로세스는 네이티브 실행 파일과 `typl`에서만 쓸 수 있다. WebAssembly와 마이크로컨트롤러 보드용으로
컴파일하면 외부 프로세스를 쓰는 프로그램은 컴파일 시점에 거부된다.
