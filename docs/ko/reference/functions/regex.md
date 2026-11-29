<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# 정규 표현식

`std::regex`의 타입과 메서드. 문법과 의미는 Rust의 `regex` 크레이트를 따르며, 매칭에 드는 시간은
대상 문자열의 길이에 비례한다. 그래서 역참조(`\1`)와 전방·후방 탐색(`(?=...)` 등)은 없다.

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

문자열 리터럴 안에서는 `\`를 `\\`로 쓴다(`"\\d"`가 정규 표현식 `\d`).

위치는 모두 **문자 위치**이며 `length`·`ref`·`substring`과 같은 방식으로 센다.
`(find re "あい 42")`가 숫자에 매칭되면 `start`는 바이트 수인 7이 아니라 3이다.

## 1. 타입

| 타입 | 의미 |
|---|---|
| `Regex` | 컴파일한 정규 표현식. `Regex::new`로 만든다 |
| `RegexMatch` | 매칭 하나. 어디서 어디까지인지, 무엇에 매칭됐는지 |
| `Captures` | 매칭 하나와, 각 그룹이 매칭한 것 |
| `RegexError` | 패턴이 정규 표현식이 아닐 때 `Regex::new`의 `Err`. `Error`를 구현한다 |

같은 패턴으로 `Regex::new`를 두 번 호출하면 처음에 컴파일한 것을 다시 쓴다. 루프 안에서 만들어도
다시 컴파일하지 않는다.

## 2. `Regex`

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | `pattern`을 컴파일한다. 정규 표현식이 아니면 `Err`이고, 메시지가 패턴의 어디가 잘못됐는지 보여 준다 |
| `as-str` | `(as-str re)` | `(Regex)→string` | 컴파일한 패턴 |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | `s`의 어딘가에 매칭되는지 |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | 가장 왼쪽의 매칭 |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | 모든 매칭을 왼쪽부터 차례로. 겹치는 매칭은 세지 않는다 |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | 가장 왼쪽의 매칭과, 각 그룹이 매칭한 것 |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `find-all`이 찾는 각 매칭의 `Captures` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | 가장 왼쪽의 매칭을 `rep`로 바꾼 문자열 |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | 모든 매칭을 바꾼 문자열 |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | 매칭과 매칭 사이의 부분. 이웃한 매칭 사이에는 빈 문자열이 들어간다(`string`의 `split`과 같다) |

`rep` 안의 `$1`은 그룹 1이 매칭한 것, `${name}`은 이름 붙은 그룹이 매칭한 것, `$$`는 `$` 자체.
`$1x`는 `1x`라는 이름의 그룹으로 읽혀 빈 문자열이 되므로, 그룹 뒤에 문자를 이어 쓰려면 `${1}x`라고
쓴다.

## 3. `RegexMatch`

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | 매칭이 시작하는 위치 |
| `end` | `(end m)` | `(RegexMatch)→int` | 매칭이 끝나는 위치(마지막 문자의 다음) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | 매칭된 문자열 |

## 4. `Captures`

그룹 0은 매칭 전체이고, 1부터는 왼쪽부터 센 `(`의 순서다.

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | 그룹의 수. 그룹 0을 포함한다 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | 그룹 `i`가 매칭한 것. 매칭에 참여하지 않은 그룹과 존재하지 않는 번호는 `None` |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | `(?<group>...)`가 매칭한 것 |

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<key>\\w+)=(?<value>\\w+)")
  ((Ok re)
   (doiter (c (iter (captures-all re "a=1 b=2")))
     (println "~a ~a" (name c "key") (name c "value"))))
  ((Err e) (println "~a" (message e))))
;; (Some a) (Some 1)
;; (Some b) (Some 2)
```

## 5. 쓸 수 없는 곳

정규 표현식은 표준 라이브러리가 있는 타깃(네이티브, `wasm32-wasip1`, `wasm32-unknown-unknown`)에서
쓸 수 있다. 마이크로컨트롤러 보드용으로 컴파일하면 정규 표현식을 쓰는 프로그램은 컴파일 시점에
거부된다.
