<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# 摘要

`std::hash` 的函式。計算位元組序列（`Vector<int>`，各元素 0〜255）的摘要。結果也是位元組序列，要轉成十六進位字串時
使用 `hex-encode`（[Base64](encoding.md)）。

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| 名稱 | 形式 | 型別 | 說明 |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256（FIPS 180-4）。32 位元組 |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1。20 位元組 |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5（RFC 1321）。16 位元組 |

0〜255 之外的元素會 panic。

**SHA-1 與 MD5 不安全。** 兩者都已知有方法構造出摘要相同的另一個輸入。不要用於竄改偵測、簽章或儲存密碼，只在既有
格式要求時（Git 的物件名稱、舊協定）使用。在新決定之處使用 `sha256`。

`sha256` 也不適合儲存密碼（計算很快，因此不耐暴力破解）。
