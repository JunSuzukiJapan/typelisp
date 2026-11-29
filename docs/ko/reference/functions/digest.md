<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# 다이제스트

`std::hash`의 함수. 바이트열(`Vector<int>`, 각 요소 0~255)의 다이제스트를 계산합니다. 결과도 바이트열이며, 16진
문자열로 만들 때는 `hex-encode`([Base64](encoding.md))를 씁니다.

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| 이름 | 형식 | 타입 | 설명 |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256(FIPS 180-4). 32바이트 |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20바이트 |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5(RFC 1321). 16바이트 |

0~255 밖의 요소는 panic합니다.

**SHA-1과 MD5는 안전하지 않습니다.** 둘 다 같은 다이제스트가 되는 다른 입력을 만드는 방법이 알려져 있습니다. 변조
탐지, 서명, 비밀번호 저장에는 쓰지 말고, 이미 있는 형식이 요구할 때(Git의 객체 이름, 오래된 프로토콜)에만 쓰십시오.
새로 정하는 곳에서는 `sha256`을 씁니다.

`sha256`도 비밀번호 저장에는 맞지 않습니다(빨리 계산되므로 무차별 대입에 약함).
