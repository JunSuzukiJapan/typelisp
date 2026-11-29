# 標準ライブラリの追加 — 実装計画

作成: 2026-11-29

正規表現（`std::regex`、[implementation-log.md](implementation-log.md) の 2026-11-29 の節）に続いて、
実用のプログラムで足りなくなりやすいものを足す。対象は次の 6 つ。どれも、今の prelude と組み込みを
名前で検索して見つからなかったもの。

| # | 機能 | モジュール | 実装の場所 |
|---|---|---|---|
| 1 | 外部プロセスの起動 | `std::process` | Rust（`typelisp-rt-posix`）と prelude |
| 2 | JSON | `std::json` | prelude（typelisp） |
| 3 | 日時の書式化と解析 | `std::time` | prelude（typelisp） |
| 4 | Base64 | `std::encoding` | prelude（typelisp） |
| 5 | ハッシュ（SHA-256 など） | `std::digest` | prelude（typelisp）。4 章 E の条件つき |
| 6 | HTTP | `std::http` | prelude（typelisp）、1・2・3 の上 |

検索で見つかったので対象から外したもの: `sort`（安定な挿入ソート、`seq`）、ビット演算
（`logand`/`logior`/`logxor`/`ash`/`lognot`）。

## 1. 方針

- Rust に置くのは Rust でしか書けないものだけで、ほかは typelisp で書く。この 6 つで
  それに当たるのは 1 だけで、残りは typelisp で書く。5 は 4 章 E の条件で Rust になりうる。
- 待つ操作は、タスクを止めてスレッドを止めない。ソケットと同じく readiness で作り、
  `Waiting::Io` で待つ（`typelisp-rt::sched`）。ブロッキングで作ると、後で意味が変わる。
- 失敗は `Result` で返し、型ごとのエラーは prelude の `defenum` にする。組み込みのエラー型
  （`TypeId` の番号表）は増やさない。`RegexError` と同じ形。
- 各段階の終わりは同じ: インタプリタと compile の両方のテスト、AOT の実行ファイルのテストを 1 本、
  日本語のリファレンス、20 言語の訳、`commit-check` の手順（島・prelude・ABI の再生成を含む）。
- ターゲット: 1 は wasm とボードに無い（`RuntimeCrate::Posix`）。2〜6 は typelisp なので、
  使う組み込みがあるターゲットならどこでも動く（6 はソケットを使うので wasm とボードには無い）。

## 2. 段階

依存の順に並べる。決定の中身は 4 章。1〜5 は互いに独立なので、順番は入れ替えてよい。6 だけが 1〜3 の後になる。

### 段階 1: 外部プロセス（`std::process`）

影響が一番大きく、Rust 側にしか置けないので最初にする。

API の案（Go の `os/exec` と Rust の `std::process::Command` に倣う）:

| 名前 | 型 | 意味 |
|---|---|---|
| `Command::new` | `(string)→Command` | 実行するプログラム。シェルは通さない |
| `arg` / `args` | `(Command,string)→Command` / `(Command,Vector<string>)→Command` | 引数を足す |
| `env` / `current-dir` | `(Command,string,string)→Command` / `(Command,string)→Command` | 環境変数と作業ディレクトリ |
| `output` | `(Command)→Result<ProcessOutput,ProcessError>` | 走らせて終わるまで待ち、終了状態・標準出力・標準エラーを返す |
| `status` | `(Command)→Result<ExitStatus,ProcessError>` | 標準入出力を受け継いで走らせ、終了状態だけ返す |
| `spawn` | `(Command)→Result<Child,ProcessError>` | 走らせたまま返す。`stdin`/`stdout`/`stderr` はストリーム、`wait` で終了を待つ |

手が入る場所:

- `typelisp-rt-posix`: `process.rs`（新規）。パイプは non-blocking にし、読み書きはソケットの
  `net-*` と同じく「今できることだけ」をする組み込みにする。待ちは prelude のループが
  `net-wait` と同じ組み込みでタスクを止める。子の終了は `SIGCHLD` の自己パイプを
  `poll_ready`（`os.rs`）で待ち、起きたら `waitpid(WNOHANG)` で刈り取る（4 章 B）。
- ハンドルはストリームの表（`StreamTable`）に置き、`spawn` の子の標準入出力は
  `CharInput`/`CharOutput`/`ByteInput`/`ByteOutput` を実装する。`read-line` などがそのまま効く。
- 組み込みの配線は正規表現と同じ: `well_known.rs`（末尾に追記）、`vocabulary.rs`、
  `typeck/builtins`、インタプリタの `builtins.rs`、`externs.rs`（シムと型の表）。
- 既存の `exit`（`std::process`）と同じモジュールに置く。

完了判定: `output` で `echo` と `sh -c 'exit 3'` の結果が取れる、`spawn` した `cat` に書いて読める、
子を待っている間にほかのタスクが走る（`sleep` するタスクと並べて確かめる）、存在しない
プログラムが `Err` になる。インタプリタ・compile・AOT の 3 経路。

### 段階 2: JSON（`std::json`）

API の案:

| 名前 | 型 | 意味 |
|---|---|---|
| `Json` | `defenum` | `Null` `Bool` `Number` `Str` `Array` `Object` |
| `parse` | `(string)→Result<Json,JsonError>` | 文字列を読む。エラーは行と桁を含む |
| `to-string` / `to-string-pretty` | `(Json)→string` | 書き出す |
| `get` / `ref` 相当 | `(Json,string)→Option<Json>` など | オブジェクトのキー、配列の添字 |
| `ToJson` / `FromJson` | トレイト | ユーザー定義型との変換 |

`ToJson`/`FromJson` は `print-object` と同じく「`impl` を書けば効く」形にする。`defstruct` から
自動で導く仕組み（Rust の `derive`）は、この段階では作らない。

### 段階 3: 日時（`std::time`）

`decode-universal-time`/`encode-universal-time` の上に書く。

- RFC 3339 / ISO 8601 の書き出しと解析（`2026-11-29T10:00:00Z`、`+09:00` のような時差つき）
- `strftime` 風の書式（`%Y-%m-%d %H:%M:%S`）。書式の指示子は最小限に絞り、一覧を文書に載せる
- 時差は既存のタイムゾーンの組み込み（`timezone-offset-seconds`）に従う。タイムゾーン名の
  データベース（`Asia/Tokyo`）は持たない

### 段階 4: Base64（`std::encoding`）

`Vector<int>`（バイト列。`string->utf8` と同じ表し方）と文字列の間の変換。標準と URL 安全の
2 種類、パディングの有無。不正な入力は `Err`。

### 段階 5: ハッシュ

SHA-256、SHA-1、MD5。入力はバイト列、出力はバイト列と 16 進文字列。typelisp で書く前に
`u32` の演算が折り返すかを確かめる（4 章 E）。SHA-1 と MD5 は安全でないことを文書に書く。

### 段階 6: HTTP（`std::http`）

`examples/projects/http` を土台に、ライブラリとして切り出す。

- クライアント: `get`/`post`、ヘッダ、`https` は既存の `tls-connect`。チャンク転送とリダイレクト
- サーバ: 要求を受けて応答を返す関数を渡す形。接続ごとにタスク（既存の例と同じ）
- 本体が JSON のときの補助は段階 2 の上に作る

## 3. 段階ごとに変わる生成物

| 変えるもの | 段階 | 再生成 |
|---|---|---|
| `externs.rs` の `rt_*` の表 | 1 | 島、prelude、ABI |
| prelude の SOURCE | 1〜6 | prelude（島が先に要るときは島から） |
| ランタイムの形（型の表） | 1 | ABI（`regen-abi-version.sh`） |

2〜6 で Rust の組み込みを足さずに済むなら、再生成は prelude だけで済む。

## 4. 決まったこと

2026-11-29 にユーザーが、下の 7 点をすべて推奨どおりにすると決めた。

| # | 問い | 決定 |
|---|---|---|
| A | 外部プロセスの API | Go/Rust 風の `Command`。引数の組み立てとシェルを通さないことが型で分かる |
| B | 子の終了の待ち方 | `SIGCHLD` を自己パイプで `poll` に載せる。出力を閉じた後も走り続ける子を取りこぼさない |
| C | JSON の数 | 整数は `int`（多倍長）、それ以外は `f64`。大きな整数が丸まらない |
| D | JSON のオブジェクトのキーの順番 | 保つ（`Vector` の組で持つ）。書き出しが入力と同じ順になる |
| E | ハッシュの実装場所 | typelisp で書く。ただし `u32` の演算が桁あふれで折り返すことを先に確かめ、折り返さないなら Rust のクレートを包む |
| F | SHA-1 と MD5 | 入れる。安全でないことを文書に書く（Git や古い API との互換に要る） |
| G | HTTP の範囲 | クライアントとサーバの両方 |

## 5. 完了の条件

- 6 段階すべてで、インタプリタと compile のテスト、AOT の実行ファイルのテストが通る
- 日本語のリファレンス（`docs/ja/reference/functions/` の章、`README.md` の `use` の表、
  `types.md`、エラー型の表）と 20 言語の訳
- `scripts/test-parallel.sh` が `ALL TESTS PASSED`、警告 0 の `cargo check`
- 段階ごとに `implementation-log.md` へ経緯を書き、この文書の該当段階を消す。全部終われば
  この文書は消す
