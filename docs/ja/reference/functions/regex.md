# 正規表現

`std::regex` の型とメソッド。構文と意味は Rust の `regex` クレートのもので、マッチにかかる時間は
対象の文字列の長さに比例する。そのため後方参照（`\1`）と先読み・後読み（`(?=...)` など）は無い。

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

文字列リテラルの中では `\` を `\\` と書く（`"\\d"` が正規表現の `\d`）。

位置はすべて**文字の位置**で、`length`・`ref`・`substring` と同じ数え方をする。
`(find re "あい 42")` で数字に当たれば、`start` はバイト数の 7 ではなく 3。

## 1. 型

| 型 | 意味 |
|---|---|
| `Regex` | コンパイルした正規表現。`Regex::new` で作る |
| `RegexMatch` | 1 つのマッチ。どこからどこまでか、何に当たったか |
| `Captures` | 1 つのマッチと、各グループが当たったもの |
| `RegexError` | パターンが正規表現でないときの `Regex::new` の `Err`。`Error` を実装する |

同じパターンを 2 回 `Regex::new` すると、前にコンパイルしたものが使われる。ループの中で作っても
コンパイルし直さない。

## 2. `Regex`

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | `pattern` をコンパイルする。正規表現でなければ `Err` で、メッセージがパターンのどこが悪いかを示す |
| `as-str` | `(as-str re)` | `(Regex)→string` | コンパイルしたパターン |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | `s` のどこかに当たるか |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | 一番左のマッチ |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | すべてのマッチを左から順に。重なるマッチは数えない |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | 一番左のマッチと、各グループが当たったもの |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `find-all` が見つける各マッチの `Captures` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | 一番左のマッチを `rep` に置き換えた文字列 |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | すべてのマッチを置き換えた文字列 |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | マッチとマッチの間の部分。隣り合うマッチの間には空文字列が入る（`string` の `split` と同じ） |

`rep` の中の `$1` はグループ 1 が当たったもの、`${name}` は名前付きグループが当たったもの、
`$$` は `$` そのもの。`$1x` は `1x` という名前のグループと読まれて空文字列になるので、続けて文字を書くなら
`${1}x` と書く。

## 3. `RegexMatch`

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | マッチの始まりの位置 |
| `end` | `(end m)` | `(RegexMatch)→int` | マッチの終わりの位置（最後の文字の次） |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | 当たった文字列 |

## 4. `Captures`

グループ 0 はマッチ全体、1 から先は左から数えた `(` の順。

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | グループの数。グループ 0 を含む |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | グループ `i` が当たったもの。マッチに加わらなかったグループと、存在しない番号は `None` |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | `(?<group>...)` が当たったもの |

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<key>\\w+)=(?<value>\\w+)")
  ((Ok re)
   (doiter (c (iter (captures-all re "a=1 b=2")))
     (println "~a ~a" (name c "key") (name c "value"))))
  ((Err e) (println "~a" (message e))))
;; (Some a) (Some 1)
;; (Some b) (Some 2)
```

## 5. 使えないところ

正規表現は標準ライブラリの入ったターゲットで使える（ネイティブ、`wasm32-wasip1`、
`wasm32-unknown-unknown`）。マイコンのボード向けにコンパイルすると、正規表現を使うプログラムは
コンパイルの時点で断られる。
