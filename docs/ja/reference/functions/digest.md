# ダイジェスト

`std::hash` の関数。バイト列（`Vector<int>`、各要素 0〜255）のダイジェストを計算する。結果もバイト列で、
16 進の文字列にするときは `hex-encode`（[Base64](encoding.md)）を使う。

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| 名前 | 形式 | 型 | 説明 |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256（FIPS 180-4）。32 バイト |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1。20 バイト |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5（RFC 1321）。16 バイト |

0〜255 の外の要素は panic する。

**SHA-1 と MD5 は安全ではない。** どちらも、同じダイジェストになる別の入力を作る方法が知られている。
改ざんの検出、署名、パスワードの保存には使わず、既にある形式が求めるとき（Git のオブジェクト名、
古いプロトコル）にだけ使う。新しく決めるところでは `sha256` を使う。

`sha256` もパスワードの保存には向かない（速く計算できるので、総当たりに弱い）。
