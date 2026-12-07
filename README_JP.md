# TypeLisp

[English](README.md) | 日本語 | [简体中文](docs/zh-CN/README.md) | [繁體中文](docs/zh-TW/README.md) | [한국어](docs/ko/README.md) | [Español](docs/es/README.md) | [Português (Brasil)](docs/pt-BR/README.md) | [Deutsch](docs/de/README.md) | [Français](docs/fr/README.md) | [Русский](docs/ru/README.md) | [العربية](docs/ar/README.md) | [Italiano](docs/it/README.md) | [हिन्दी](docs/hi/README.md) | [Türkçe](docs/tr/README.md) | [Tiếng Việt](docs/vi/README.md) | [Bahasa Indonesia](docs/id/README.md) | [Polski](docs/pl/README.md) | [ภาษาไทย](docs/th/README.md) | [Українська](docs/uk/README.md) | [Nederlands](docs/nl/README.md) | [Svenska](docs/sv/README.md)

TypeLisp は静的型付きの Lisp です。
文法などは主にCommon Lispを参考にしています。

## 特徴

### 関数定義

関数を定義するときには、引数の型と戻り値の型を指定します。
具体的には、以下のようになります。

```
(defun fun-name ((arg1 type1) (arg2 type2) ...) return-type
    body ...)
```

### メソッド

```
(defstruct Point (x i32) (y i32))

(impl Point
  (defmethod show (self) ()
    (println "Point: (x ~d y ~d)" self::x self::y)))

(show (make-instance 'Point :x 1 :y 2))
```

## 例

### factorial

```
(defun factorial ((n int)) int
  (if (<= n 1)
    1
    (* n (factorial (- n 1))) ))

(let ((num (factorial 10)))
  (println "10! = ~d" num) )
```

### wc

```
(use std::env::command-line-args std::fs::open-binary-input std::process::exit)
(defun is-whitespace ((b int)) bool
  (case b
    ((#x20 #x09 #x0a #x0b #x0c #x0d) true)
    (:else false)))

(defun main () ()
  (let ((args (command-line-args)))
    (when (< (len args) 2)
      (println "usage: wc file")
      (exit 0))

    (let ((path (get args 1))
          (char-count 0)
          (word-count 0)
          (line-count 0)
          (in-word false))
      (match (open-binary-input path)
        ((Ok file)
         (progn
           (loop (match (read-byte file)
                   ((Some b)
                    (progn
                      (incf char-count)
                      (when (= b #x0a)
                        (incf line-count))
                      (if in-word
                        (when (is-whitespace b)
                          (setf in-word false))
                        (unless (is-whitespace b)
                          (setf in-word true)
                          (incf word-count)))))
                   ((None) (break))))
           (close file)
           (println "~10d ~10d ~10d ~a" line-count word-count char-count path)))
        ((Err e)
         (progn
           (println "wc: ~a" (message e))
           (exit 1)))))))

(main)
```

### Trait

```
(deftrait Animal ()
  (defmethod name (self) string)
  (defmethod sound (self) string)
  (defmethod speak (self) string
    (format false "~a says ~a" (name self) (sound self))))

(defstruct Dog (nick string))
(defstruct Cat (nick string))

(impl Animal Dog
  (defmethod name (self) string self::nick)
  (defmethod sound (self) string "Woof"))

(impl Animal Cat
  (defmethod name (self) string self::nick)
  (defmethod sound (self) string "Meow"))

(defun main () ()
  (let ((animals (the Vector<:dyn Animal> (Vector::new))))
    (push animals (make-instance 'Dog :nick "Pochi"))
    (push animals (make-instance 'Cat :nick "Tama"))
    (doiter (a (iter animals))
      (println "~a" (speak a)))))

(main)
```

### Task

```
(use std::sync::Chan)
(defun worker ((name string) (jobs Chan<int>) (results Chan<string>)) ()
  (doiter (n jobs)
    (sleep 0.1)
    (send results (format false "~a: ~d * ~d = ~d" name n n (* n n)))))

(defun main () ()
  (let ((jobs (the Chan<int> (Chan::new 0)))
        (results (the Chan<string> (Chan::new 10))))
    (task (worker "A" jobs results))
    (task (worker "B" jobs results))
    (dotimes (i 4)
      (send jobs (+ i 1)))
    (close jobs)
    (dotimes (i 4)
      (println "~a" (unwrap (recv results))))))

(main)
```






### ジェネリック

型や関数の名前に山括弧で型パラメータを書きます。トレイト境界は `:where` 節に書きます。

```
(defstruct Pair<A,B> (first A) (second B))

(impl<A,B> Pair<A,B>
  (defmethod swap (self) Pair<B,A>
    (make-instance 'Pair :first self::second :second self::first)))

(defun largest<T> ((xs Vector<T>)) Option<T> (:where (Ord T))
  (let ((best (the Option<T> (Option::None))))
    (doiter (x (iter xs))
      (setf best (Option::Some (match best
                                 ((Some b) (if (> x b) x b))
                                 ((None) x)))))
    best))

(let ((p (swap (make-instance 'Pair :first 1 :second "one"))))
  (println "~a ~a" p::first p::second))                       ; one 1

(println "~a" (largest (the Vector<int> #(3 9 4))))           ; (Some 9)
(println "~a" (largest (the Vector<string> #("pear" "fig")))) ; (Some pear)
```

### nil の代わりに Option と Result

`nil` はありません。値が無いかもしれないときは `Option<T>`、失敗するかもしれないときは
`Result<T,E>` を返し、`match` で中身を取り出します。

```
(use std::num::parse-int)
(defun find-user ((id int)) Option<string>
  (case id
    (1 (Option::Some "alice"))
    (2 (Option::Some "bob"))
    (:else (Option::None))))

(defun parse-port ((s string)) Result<int,string>
  (match (parse-int s)
    ((Ok n) (if (<= 1 n 65535)
                (Result::Ok n)
                (Result::Err (format false "port out of range: ~a" n))))
    ((Err e) (Result::Err (message e)))))

(match (find-user 3)
  ((Some name) (println "user: ~a" name))
  ((None) (println "not found")))        ; not found

(match (parse-port "99999")
  ((Ok p) (println "port ~a" p))
  ((Err m) (println "error: ~a" m)))     ; error: port out of range: 99999
```

`Option<string>` を `string` として使ったり、`match` で `None` の場合を書き忘れたりすると、
実行する前に型エラーになります。

### `->` で処理をつなげる

`->` マクロは、値を次の式の第 1 引数として順に渡します。`(-> x (f a) (g b))` は
`(g (f x a) b)` と同じです。`Option` や `Result` を返す処理を、上から順に書けます。

```
(use std::num::parse-int)
(defun half ((n int)) Option<int>
  (if (= 0 (mod n 2))
      (Option::Some (truncate n 2))
      (Option::None)))

(println "~a"
  (-> (Option::Some 40)
      (and-then half)                          ; (Some 20)
      (and-then half)                          ; (Some 10)
      (map (lambda ((x int)) int (+ x 1)))     ; (Some 11)
      (unwrap-or 0)))                          ; 11

(println "~a"
  (-> (parse-int "abc")
      (map (lambda ((n int)) int (* n 2)))
      (unwrap-or -1)))                         ; -1
```

### 型検査されるマクロ

マクロは Common Lisp と同じ `defmacro`、準クオート、`gensym` で書けます。展開した結果も
普通のコードと同じように型検査されます。

```
(defmacro swap (a b)
  (let ((tmp (gensym "tmp")))
    `(let ((,tmp ,a))
       (setf ,a ,b)
       (setf ,b ,tmp))))

(let ((x 1) (y 2))
  (swap x y)
  (println "x=~a y=~a" x y))             ; x=2 y=1
```

展開した結果が型に合わなければ、マクロを呼んだ場所でエラーになります。

```
(defmacro add-a (x) `(+ ,x "a"))
(add-a 1)
;; error: type error: type mismatch: expected `int`, found `string`
```

### そのほかの例

[examples/](examples/) にあるプログラムは、ファイル名を指定して実行できます。上の wc、Trait、Task の例も
[examples/wc.typl](examples/wc.typl)、[examples/animals.typl](examples/animals.typl)、[examples/tasks.typl](examples/tasks.typl) にあります。

```sh
typl examples/fizzbuzz.typl
typl examples/wc.typl README_JP.md
```

| ファイル | 内容 |
|---|---|
| [bst.typl](examples/bst.typl) | 二分探索木（`defenum` と `match`） |
| [factorial.typl](examples/factorial.typl) | 階乗（63 ビットを超えると自動で多倍長になる） |
| [fibonacci.typl](examples/fibonacci.typl) | フィボナッチ数列（ループ） |
| [fizzbuzz.typl](examples/fizzbuzz.typl) | FizzBuzz |
| [game_of_life.typl](examples/game_of_life.typl) | ライフゲーム |
| [maze_bfs.typl](examples/maze_bfs.typl) | 迷路の最短経路（幅優先探索） |
| [primes.typl](examples/primes.typl) | エラトステネスの篩 |
| [tasks.typl](examples/tasks.typl) | タスクとチャネルで仕事を分ける |

[examples/projects/](examples/projects/) には、複数のファイルに分かれたプログラムがあります。
`src/main.typl` を指定して実行します（例: `typl examples/projects/todo-cli/src/main.typl`）。

| プロジェクト | 内容 |
|---|---|
| [echo-server](examples/projects/echo-server/) | 接続ごとにタスクを起動するエコーサーバ |
| [expr-eval](examples/projects/expr-eval/) | 四則演算の対話計算機（字句解析、構文解析、評価） |
| [http](examples/projects/http/) | HTTP/1.1 のサーバとクライアント（TLS 対応） |
| [mini-lisp](examples/projects/mini-lisp/) | 小さな Lisp の REPL |
| [shape-canvas](examples/projects/shape-canvas/) | 文字のキャンバスに図形を描く（`:dyn` とエラー型） |
| [todo-cli](examples/projects/todo-cli/) | ToDo を管理するコマンドラインツール |

## インストール

macOS（Intel / Apple Silicon）では、ビルド済みの `typl` と `typl-lsp` を次のコマンドで
インストールできます。

```sh
curl -fsSL https://raw.githubusercontent.com/JunSuzukiJapan/typelisp/main/install.sh | sh
```

`~/.typelisp/bin` に入るので、表示に従って `PATH` に追加してください。`typl -c` で実行ファイルを
作るには Xcode Command Line Tools（`xcode-select --install`）が必要です。ビルド済みの `typl` は
Apple Silicon では macOS 26 以降、Intel では macOS 15 以降で動きます。Apple Silicon で macOS 26 より
前の macOS では、起動時に警告が 1 行出ます。そのまま使えますが、`typl` が実行中にコンパイルした
コードの中で `panic`・`throw`・`unwind-protect` を使うと、異常終了することがあります。

ビルド済みの `typl` は WebAssembly 向けのコンパイル（`typl -c --target wasm32-wasip1` など）と、
Cortex-M と RISC-V のマイコン向けのコンパイル（`--target thumbv7em-none-eabihf`、`--target thumbv8m.main-none-eabihf`、
`--target thumbv6m-none-eabi`、`--target riscv32imac-unknown-none-elf`）にも対応しています。リンクに
rustup の toolchain のリンカを使うので、`--target` を使うときは rustup が要ります。

インストール先は環境変数 `TYPELISP_HOME` で、バージョンは `TYPELISP_VERSION` で指定できます
（指定しなければ最新のリリース）。

```sh
curl -fsSL https://raw.githubusercontent.com/JunSuzukiJapan/typelisp/main/install.sh | TYPELISP_VERSION=0.3.10 sh
```

アンインストールするときは、`typl` が書き出したライブラリを削除してから、インストール先を
削除します。

```sh
typl --remove-lib --all
rm -rf ~/.typelisp
```

ソースからビルドする場合は、次の「ビルド」を参照してください。

## ビルド

### 必要なもの

- Rust（cargo）
- LLVM 22
- macOS では Xcode Command Line Tools、Linux では C コンパイラ（どちらもリンクに使います）

macOS では、LLVM 22 は Homebrew で入れられます。

```sh
brew install llvm@22
```

Linux では、ディストリビューションのパッケージで LLVM 22 の開発用ファイルを入れます。
Ubuntu 24.04、Debian 13、Fedora 44 でビルドとテストを確かめています。

- Ubuntu / Debian：[apt.llvm.org](https://apt.llvm.org/) のリポジトリを追加して `llvm-22-dev` と
  `libpolly-22-dev` を入れます。ほかに `build-essential`、`pkg-config`、`zlib1g-dev`、
  `libzstd-dev`、`libxml2-dev` が要ります。
- Fedora：`llvm-devel`、`llvm-static`、`gcc`、`gcc-c++`、`zlib-devel`、`libzstd-devel`、
  `libxml2-devel`、`libffi-devel` を入れます。

### 初回の設定

クローンした後に一度だけ、次のスクリプトを実行します。

```sh
scripts/setup-cargo-env.sh
```

このスクリプトは LLVM 22 の場所を調べ（macOS では `brew --prefix llvm@22`、Linux では
`llvm-config-22` か、LLVM 22 の `llvm-config`）、`.cargo/config.toml` を生成します。
このファイルはマシンごとに内容が違うので、Git の管理対象外です。macOS では、ビルドに使う最低 OS
バージョン（`MACOSX_DEPLOYMENT_TARGET`）も書き込みます。Rust のツールチェーンを更新したときは、
もう一度実行してください。

スクリプトが最低 OS バージョンを読み取れなかった場合は、その旨を表示して止まります。そのときは
値を自分で指定します。

```sh
scripts/setup-cargo-env.sh --deployment-target 15.0
```

設定ファイルを生成したくない場合は、cargo のコマンドを `scripts/with-llvm-env.sh` 経由で実行します。
こちらは実行のたびに同じ値を環境変数に設定します。

```sh
scripts/with-llvm-env.sh cargo build
```

Homebrew を使わない場合は、`LLVM_SYS_221_PREFIX` に LLVM 22 のインストール先を設定してください。
macOS の最低 OS バージョン（`MACOSX_DEPLOYMENT_TARGET`）は、設定しなくてもビルドできます。設定
しなければ、Rust の標準ライブラリが対象とするバージョンを使います。

### ビルドする

```sh
cargo build            # デバッグビルド（target/debug/）
cargo build --release  # リリースビルド（target/release/）
```

次の2つの実行ファイルができます。

| 実行ファイル | 役割 |
|---|---|
| `typl` | 処理系本体（使い方は次の「実行方法」） |
| `typl-lsp` | 言語サーバ（エディタ連携用） |

### cargo install でインストールする

`typl` と `typl-lsp` を `~/.cargo/bin` に入れるには、クローンしたリポジトリで次を実行します。

```sh
cargo install --locked --path .
```

`cargo install --path` は、「初回の設定」で生成した `.cargo/config.toml` を読みます。設定ファイルを
生成していない場合は、`scripts/with-llvm-env.sh cargo install --locked --path .` を実行します。
Homebrew を使わない場合は、`LLVM_SYS_221_PREFIX` を設定してから `cargo install --locked --path .` を
実行します。

インストールした `typl` は、コンパイルに使う静的ライブラリを中に持っているので、インストール後に
リポジトリを移動・削除しても `-c` や `compile-file` が使えます（次の「ファイルをコンパイルする」を
参照）。

WebAssembly 向けのコンパイル（`typl -c --target wasm32-wasip1` など）も使うときは、rustup で
`rustup target add wasm32-wasip1 wasm32-unknown-unknown` を実行してから、`--features wasm` を付けて
インストールします。

```sh
cargo install --locked --path . --features wasm
```

付けないときは、WebAssembly のためのものは何もビルドせず、`typl` にも入れません。

マイコン向けのコンパイル（`typl -c --target thumbv7em-none-eabihf` など）も使うときは、
`rustup target add thumbv7em-none-eabihf thumbv8m.main-none-eabihf thumbv6m-none-eabi riscv32imac-unknown-none-elf` を実行してから、`--features embedded` を付けます
（両方なら `--features wasm,embedded`）。

```sh
cargo install --locked --path . --features embedded
```

## 実行方法

`typl` の起動のしかたは次の3通りです。以下の例では、`typl` にパスが通っているものとします
（`install.sh` や `cargo install` で入れて `PATH` を通した場合、またはビルドした
`target/debug/`・`target/release/` にパスを通した場合）。

### インタラクティブモード（REPL）

引数を付けずに起動すると、インタラクティブモード（REPL）になります。式を1つ入力するたびに、
その場で評価して結果を表示します。`:type 式`（短く `:t 式`）は、式を評価せずにその型を
表示します。`:quit` または `:exit` で終了します。

```sh
typl
```

### ファイルを実行する

ファイル名だけを指定すると、そのファイルを実行します。ファイル名より後ろに書いた引数は、
プログラムに渡されます（`(command-line-args)` で受け取れます）。

```sh
typl foo.typl
typl foo.typl a b c
```

### テストを実行する

`#[test]` を付けた関数（テスト関数）を走らせます。プロジェクトのフォルダ（`typelisp.toml` の
あるフォルダか、その下）で実行すると、プロジェクトのすべてのファイルと `tests/` フォルダの
ファイルからテスト関数を集めます。ファイル名を指定すると、そのファイルのテスト関数だけを
走らせます。最後に文字列を書くと、名前にその文字列を含むテストだけを走らせます。

```sh
typl test
typl test parse
typl test foo.typl
```

書き方は[構文リファレンス](docs/ja/reference/syntax.md)の「`#[test]` — テスト関数」を
参照してください。

### ファイルをコンパイルする

`-c` または `--compile` を指定すると、そのファイルをコンパイルして実行ファイルを作ります。
`-o` を省くと、ファイル名から `.typl` を除いた名前の実行ファイル（この例では `foo`）ができます。

```sh
typl -c foo.typl
typl --compile foo.typl -o bar
```

`--release` を付けるとリリースビルドになり、調べるための出力 `eprint`/`eprintln` を取り除きます。
`--release` は `typl` 全体のオプションで、ファイルを実行するときやテストのときにも効きます。

```sh
typl --release -c foo.typl
```

`-O0` 〜 `-O3` で最適化のレベルを指定します（既定は `-O0` で、最適化しません）。これも `typl` 全体の
オプションです。

```sh
typl -O2 -c foo.typl
```

コンパイルして作る実行ファイルには、静的ライブラリ `libtypelisp_front.a` をリンクします。
リリースビルドの `typl`（`cargo install` で入れたものを含む）は、このライブラリを中に持って
いて、初めてコンパイルするときに `~/.typelisp/lib/<ビルドID>/` に書き出します。2回目からは
書き出したものを使います。書き出す場所は環境変数 `TYPELISP_HOME` で変えられます（`TYPELISP_HOME`
を設定すると `$TYPELISP_HOME/lib/<ビルドID>/` になります）。ビルドIDはライブラリの中身から
決まるので、別の版の `typl` を入れると、次のコンパイルで新しいディレクトリに書き出されます。

書き出したライブラリは、次のコマンドで削除できます。

```sh
typl --remove-lib           # この typl が書き出したものを削除する
typl --remove-lib --others  # 別の版の typl が書き出したものを削除する
typl --remove-lib --all     # すべての版のものを削除する
```

`typl` をアンインストールする前には `typl --remove-lib` を、入れ直した後には
`typl --remove-lib --others` を実行すると、使われないライブラリが残りません。削除したものは、
`typl` が次にコンパイルするときに書き出し直します。削除するのは `lib/` の下のビルドIDの
ディレクトリだけで、それ以外のファイルには触れません。

デバッグビルドの `typl` は、ビルドしたリポジトリの `target/debug/` にあるものを使い、何も
書き出しません。

別の場所に置いたライブラリを使うには、`--lib-dir` でそのフォルダを指定します。

```sh
cp target/debug/libtypelisp_front.a ~/lib/typelisp/
typl --lib-dir ~/lib/typelisp -c foo.typl
```

`libtypelisp_front.a` は、そのファイルと同時にビルドした `typl` でしか使えません。`typl` を
ビルドし直したら、コピーも取り直してください。

### その他のオプション

```sh
typl --help        # オプションの一覧を表示する
typl --version     # バージョンを表示する
typl --remove-lib  # 書き出したライブラリを削除する（--others / --all も使える）
```

## 文書

日本語の文書の一覧は [docs/ja/README.md](docs/ja/README.md) にあります。

### チュートリアル

- [入門](docs/ja/tutorial/intro.md)
- [型の基本](docs/ja/tutorial/types.md)
- [トレイト](docs/ja/tutorial/traits.md)
- [マクロ](docs/ja/tutorial/macros.md)
- [エラー処理](docs/ja/tutorial/errors.md)
- [並行処理](docs/ja/tutorial/concurrency.md)

### ガイド

- [モジュールとファイル構成](docs/ja/guide/modules.md)
- [コンパイル](docs/ja/guide/compile.md)
- [ファイル I/O、ストリーム、ネットワーク](docs/ja/guide/io.md)
- [C FFI](docs/ja/guide/ffi.md)
- [エディタ連携](docs/ja/guide/editors.md)
- [Common Lisp から来た人へ](docs/ja/guide/from-common-lisp.md)

### リファレンス

- [構文リファレンス](docs/ja/reference/syntax.md)
- [組み込み関数](docs/ja/reference/functions/README.md)
- [型の一覧](docs/ja/reference/types.md)
- [エラーメッセージ](docs/ja/reference/errors.md)

### エディタ連携

- [Emacs（typelisp-mode）](editor/emacs/README_JP.md)
- [VS Code](editor/vscode/README_JP.md)

## ライセンス

typelisp は、次の2つのライセンスのどちらかを選んで利用できます。

- MIT License（[LICENSE-MIT](LICENSE-MIT)）
- Apache License, Version 2.0（[LICENSE-APACHE](LICENSE-APACHE)）

どちらを選んだ場合も、[LICENSE-EXCEPTION](LICENSE-EXCEPTION) の例外が加わります。`typl -c` や
`compile-file` で作った実行ファイルには typelisp の一部が含まれますが、その部分については
typelisp の著作権表示やライセンス文を添えずに配布できます。

typelisp への貢献は、特に断りのない限り、上と同じ条件（2つのライセンスのどちらか、および例外）で
提供されたものとして扱います。
