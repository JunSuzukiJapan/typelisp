<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

`std::encoding` 的函式。在位元組序列與 Base64（RFC 4648）字串之間轉換。位元組序列是 `Vector<int>`（各元素 0〜255），
與 `string->utf8` 傳回的形式相同。

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| 名稱 | 形式 | 型別 | 說明 |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | 把 `bytes` 轉為 Base64 字串。0〜255 之外的元素會 panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Base64 字串 `s` 所表示的位元組序列 |
| `Base64Error` | — | `defenum` | `base64-decode` 的 `Err`。實作 `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | 把 `bytes` 轉為十六進位字串。每個位元組寫成 2 位小寫數字（`#(1 171)` 為 `"01ab"`）。0〜255 之外的元素會 panic |

關鍵字引數有 2 個，在 `base64-encode` 和 `base64-decode` 中意義相同。

| 關鍵字 | 預設值 | 意義 |
|---|---|---|
| `:url` | `false` | 為 `true` 時使用 URL 安全的字母表（最後 2 個是 `-` `_` 而不是 `+` `/`） |
| `:pad` | `true` | 為 `false` 時不加上使長度成為 4 的倍數的 `=` |

`base64-decode` 是嚴格的，一個位元組序列只對應一個字串。以下情況為 `Err`：

- 字母表之外的字元（包括空白與換行），與 `:url` 所選不同的字母表中的字元
- `:pad true` 時 `=` 的數量不足或過多；`:pad false` 時有 `=`；`=` 後面的字元
- 最後一位中不被任何位元組使用的位元不為 0（`Zh==`）

若是字母表之外的字元，錯誤訊息包含它是第幾個字元（從 1 開始數）。
