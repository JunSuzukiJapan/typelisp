<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

`std::encoding`의 함수. 바이트열과 Base64(RFC 4648) 문자열을 변환합니다. 바이트열은 `Vector<int>`(각 요소 0~255)로,
`string->utf8`이 돌려주는 것과 같은 형태입니다.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| 이름 | 형식 | 타입 | 설명 |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes`를 Base64 문자열로 만듭니다. 0~255 밖의 요소는 panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Base64 문자열 `s`가 나타내는 바이트열 |
| `Base64Error` | — | `defenum` | `base64-decode`의 `Err`. `Error`를 구현합니다 |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes`를 16진 문자열로 만듭니다. 1바이트를 소문자 2자리로 씁니다(`#(1 171)`은 `"01ab"`). 0~255 밖의 요소는 panic |

키워드 인수는 2개입니다. 둘 다 `base64-encode`와 `base64-decode`에서 같은 뜻입니다.

| 키워드 | 기본값 | 의미 |
|---|---|---|
| `:url` | `false` | `true`이면 URL 안전 문자 집합(마지막 2개가 `+` `/`가 아니라 `-` `_`) |
| `:pad` | `true` | `false`이면 길이를 4의 배수로 만드는 `=`를 붙이지 않음 |

`base64-decode`는 엄격해서, 하나의 바이트열에는 하나의 문자열만 대응합니다. 다음은 `Err`가 됩니다.

- 문자 집합 밖의 문자(공백과 줄바꿈 포함). `:url`로 고른 것과 다른 문자 집합의 문자
- `:pad true`에서 `=`의 수가 모자라거나 많은 것. `:pad false`에서 `=`가 있는 것. `=` 뒤의 문자
- 마지막 자리에서 어느 바이트에도 쓰이지 않는 비트가 0이 아닌 것(`Zh==`)

오류 메시지는 문자 집합 밖의 문자이면 몇 번째 문자인지를 포함합니다(1부터 셈).
