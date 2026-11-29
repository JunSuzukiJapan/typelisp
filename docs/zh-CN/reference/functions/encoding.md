<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

`std::encoding` 的函数。在字节序列与 Base64（RFC 4648）字符串之间转换。字节序列是 `Vector<int>`（各元素 0〜255），
与 `string->utf8` 返回的形式相同。

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| 名称 | 形式 | 类型 | 说明 |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | 把 `bytes` 转为 Base64 字符串。0〜255 之外的元素会 panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Base64 字符串 `s` 所表示的字节序列 |
| `Base64Error` | — | `defenum` | `base64-decode` 的 `Err`。实现 `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | 把 `bytes` 转为十六进制字符串。每个字节写成 2 位小写数字（`#(1 171)` 为 `"01ab"`）。0〜255 之外的元素会 panic |

关键字参数有 2 个，在 `base64-encode` 和 `base64-decode` 中含义相同。

| 关键字 | 默认值 | 含义 |
|---|---|---|
| `:url` | `false` | 为 `true` 时使用 URL 安全的字母表（最后 2 个是 `-` `_` 而不是 `+` `/`） |
| `:pad` | `true` | 为 `false` 时不添加使长度成为 4 的倍数的 `=` |

`base64-decode` 是严格的，一个字节序列只对应一个字符串。以下情况为 `Err`：

- 字母表之外的字符（包括空白和换行），与 `:url` 所选不同的字母表中的字符
- `:pad true` 时 `=` 的数量不足或过多；`:pad false` 时有 `=`；`=` 后面的字符
- 最后一位中不被任何字节使用的位不为 0（`Zh==`）

若是字母表之外的字符，错误消息包含它是第几个字符（从 1 开始数）。
