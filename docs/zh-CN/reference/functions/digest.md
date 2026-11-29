<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# 摘要

`std::hash` 的函数。计算字节序列（`Vector<int>`，各元素 0〜255）的摘要。结果也是字节序列，要转成十六进制字符串时
使用 `hex-encode`（[Base64](encoding.md)）。

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| 名称 | 形式 | 类型 | 说明 |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256（FIPS 180-4）。32 字节 |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1。20 字节 |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5（RFC 1321）。16 字节 |

0〜255 之外的元素会 panic。

**SHA-1 和 MD5 不安全。** 两者都已知有方法构造出摘要相同的另一个输入。不要用于篡改检测、签名或保存密码，只在既有
格式要求时（Git 的对象名、旧协议）使用。在新确定的地方使用 `sha256`。

`sha256` 也不适合保存密码（计算很快，因此不耐暴力破解）。
