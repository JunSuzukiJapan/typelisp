<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Digests

Functions of `std::hash`. They compute the digest of bytes (a `Vector<int>`, each element 0 to 255). The result is
bytes too; to make it a hexadecimal string, use `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Name | Form | Type | Description |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 bytes |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 bytes |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 bytes |

An element outside 0 to 255 panics.

**SHA-1 and MD5 are not secure.** For both, ways are known to make another input with the same digest. Do not use
them to detect tampering, for signatures or for storing passwords; use them only where an existing format asks for
them (Git object names, older protocols). Where you decide anew, use `sha256`.

`sha256` is not suited to storing passwords either (it is fast to compute, so it is weak against brute force).
