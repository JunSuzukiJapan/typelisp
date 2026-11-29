# Base64

`std::encoding` の関数。バイト列と Base64（RFC 4648）の文字列を変換する。バイト列は `Vector<int>`
（各要素 0〜255）で、`string->utf8` が返すものと同じ形。

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| 名前 | 形式 | 型 | 説明 |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` を Base64 の文字列にする。0〜255 の外の要素は panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Base64 の文字列 `s` が表すバイト列 |
| `Base64Error` | — | `defenum` | `base64-decode` の `Err`。`Error` を実装する |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` を 16 進の文字列にする。1 バイトを小文字 2 桁で書く（`#(1 171)` は `"01ab"`）。0〜255 の外の要素は panic |

キーワード引数は 2 つ。どちらも `base64-encode` と `base64-decode` で同じ意味を持つ。

| キーワード | 既定 | 意味 |
|---|---|---|
| `:url` | `false` | `true` なら URL 安全な字母（最後の 2 つが `+` `/` でなく `-` `_`） |
| `:pad` | `true` | `false` なら長さを 4 の倍数にする `=` を付けない |

`base64-decode` は厳密で、1 つのバイト列には 1 つの文字列だけが対応する。次のものは `Err` になる。

- 字母の外の文字（空白や改行も含む）。`:url` で選んだのと違う字母の文字
- `:pad true` で `=` の数が足りない・多いもの。`:pad false` で `=` があるもの。`=` の後ろの文字
- 最後の桁の、どのバイトにも使われないビットが 0 でないもの（`Zh==`）

エラーのメッセージは、字母の外の文字なら何文字目かを含む（1 から数える）。
