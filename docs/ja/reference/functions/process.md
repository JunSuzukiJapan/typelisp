# 外部プロセス

`std::process` の型とメソッド。Rust の `std::process::Command` と Go の `os/exec` に倣う。
プログラムはシェルを通さずに直接起動し、引数は渡したとおりに届く（空白で分けたり `$` を展開したり
しない）。シェルの機能が要るときは `sh -c` を起動する。

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**待つのはタスクであってスレッドではない。** 子の終了を待つ間も、子の出力を読む間も、
止まるのはそのタスクだけで、ほかのタスクは走り続ける（ソケットと同じ。[ネットワーク](network.md)）。

## 1. 型

| 型 | 意味 |
|---|---|
| `Command` | 起動するプログラムと、その引数・環境変数・作業ディレクトリ・標準入出力のつなぎ方。`Command::new` で作る |
| `Child` | 起動した子プロセス。`spawn` が返す |
| `Stdio` | 標準入出力のつなぎ方。`Inherit`（このプロセスのものをそのまま使う）、`Piped`（パイプでつなぐ）、`Null`（何もつながない） |
| `ExitStatus` | 子の終わり方。終了コードか、子を終わらせたシグナル |
| `ProcessOutput` | `output` の結果。欄は `status`（`ExitStatus`）、`stdout`、`stderr`（どちらも `string`） |
| `pipe-stream` | 子の標準入出力のパイプ（文字）。`CharInput` `PeekInput` `CharOutput` を実装する |
| `pipe-byte-stream` | 同じパイプのバイト版。`ByteInput` `ByteOutput` を実装する |
| `ProcessError` | 子を起動できなかったときの `Err`（プログラムが無い、実行の権限が無い、ディレクトリが無い）。`Error` を実装する |

## 2. `Command`

設定のメソッドは `Command` 自身を書き換えて、それ自身を返す。続けて書ける。

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | `program` を起動するコマンド。`/` を含まなければ `PATH` から探す |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | 引数を 1 つ足す |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | `as` の各要素を引数として足す |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | 子の環境変数 `name` を設定する。ほかの環境変数はこのプロセスのものを受け継ぐ |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | 子を `dir` で起動する |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | 標準入力・出力・エラーのつなぎ方 |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | 起動してすぐ返る。つなぎ方を決めていない流れはこのプロセスのものを使う |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | 起動して終わるまで待ち、終わり方を返す。つなぎ方の既定は `spawn` と同じ |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | 起動して終わるまで待ち、終わり方と、標準出力・標準エラーに書いたものを返す。つなぎ方を決めていなければ、標準入力は `Null`、標準出力と標準エラーは `Piped` |

`output` は標準出力と標準エラーを同時に読む。子が片方を書き詰まらせても止まらない。
読むのは文字なので、UTF-8 でない出力は `spawn` とバイト版のパイプで読む。

## 3. `Child`

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | 子の標準入力・出力・エラー。`Piped` でつないだものだけ `Some` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | 同じパイプのバイト版 |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | 子が終わるまで待ち、終わり方を返す。もう一度呼ぶと同じものを返す |
| `kill` | `(kill c)` | `(Child)→()` | 子を終わらせる（`SIGKILL`）。終わり方を知るには、そのあと `wait` を呼ぶ |
| `id` | `(id c)` | `(Child)→int` | 子のプロセス ID |

パイプは `close` で閉じる（GC では閉じない。ファイルと同じ）。子の標準入力を閉じると、子はそこで
入力の終わりを読む。`spawn` で起動した子は `wait` を呼ぶまで、このプロセスが後始末を終えられない。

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

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | 終了コード 0 で終わったか |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | 終了コード。シグナルで終わったなら `None` |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | 子を終わらせたシグナルの番号。終了コードで終わったなら `None` |

## 5. 使えないところ

外部プロセスはネイティブの実行ファイルと `typl` でだけ使える。WebAssembly とマイコンのボード向けに
コンパイルすると、外部プロセスを使うプログラムはコンパイルの時点で断られる。
