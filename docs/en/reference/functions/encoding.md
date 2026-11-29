<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Functions of `std::encoding`. They convert between bytes and Base64 (RFC 4648) text. Bytes are a `Vector<int>`
(each element 0 to 255), the same shape `string->utf8` returns.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Name | Form | Type | Description |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` as Base64 text. An element outside 0 to 255 panics |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | The bytes the Base64 text `s` stands for |
| `Base64Error` | — | `defenum` | The `Err` of `base64-decode`. Implements `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` as a hexadecimal string, each byte as two lowercase digits (`#(1 171)` is `"01ab"`). An element outside 0 to 255 panics |

There are two keyword arguments, with the same meaning for `base64-encode` and `base64-decode`.

| Keyword | Default | Meaning |
|---|---|---|
| `:url` | `false` | When `true`, the URL-safe alphabet (the last two digits are `-` `_` instead of `+` `/`) |
| `:pad` | `true` | When `false`, no `=` is added to make the length a multiple of 4 |

`base64-decode` is strict: one byte string has exactly one text. These are an `Err`:

- A character outside the alphabet (whitespace and line breaks included), or one of the other alphabet than `:url` chose
- Too few or too many `=` with `:pad true`; any `=` with `:pad false`; a character after the `=`
- A last digit whose bits that no byte uses are not 0 (`Zh==`)

For a character outside the alphabet, an error's message includes its column (counted from 1).
