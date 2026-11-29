<!-- translated-from: docs/ja/reference/functions/option-result.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Option, Result, 오류 타입

## 1. `Option<T>` / `Result<T,E>`

생성자: `Option<T>`는 `(Some T)` / `None`. `Result<T,E>`는 `(Ok T)` / `(Err E)`. `E`는 어떤 타입이든 된다. 내장 구체 오류
타입도, `defstruct`/`defenum`으로 직접 쓴 타입도 똑같이 들어간다(3장).

| 이름 | 형식 | Option | Result | 설명 |
|---|---|---|---|---|
| `unwrap` | `(unwrap self)` | `Option<T>→T` | `Result<T,E>→T` | 값을 꺼낸다. `None`/`Err`이면 panic |
| `unwrap-or` | `(unwrap-or self default)` | `(Option<T>,T)→T` | `(Result<T,E>,T)→T` | 값, 또는 기본값 |
| `is-some` | `(is-some self)` | `Option<T>→bool` | — | `Some`인지 |
| `is-none` | `(is-none self)` | `Option<T>→bool` | — | `None`인지 |
| `is-ok` | `(is-ok self)` | — | `Result<T,E>→bool` | `Ok`인지 |
| `is-err` | `(is-err self)` | — | `Result<T,E>→bool` | `Err`인지 |
| `expect` | `(expect self msg)` | `(Option<T>,string)→T` | `(Result<T,E>,string)→T` | 값을 꺼낸다. `None`/`Err`이면 `msg`로 panic |
| `unwrap-or-else` | `(unwrap-or-else self f)` | `(Option<T>,fn()→T)→T` | `(Result<T,E>,fn(E)→T)→T` | 값, 또는 `f`의 결과. `f`는 `None`/`Err`일 때만 호출된다 |
| `map` | `(map self f)` | `(Option<T>,fn(T)→U)→Option<U>` | `(Result<T,E>,fn(T)→U)→Result<U,E>` | `Some`/`Ok`의 내용에 `f`를 적용한다 |
| `map-err` | `(map-err self f)` | — | `(Result<T,E>,fn(E)→F)→Result<T,F>` | `Err`의 내용에 `f`를 적용한다 |
| `and-then` | `(and-then self f)` | `(Option<T>,fn(T)→Option<U>)→Option<U>` | `(Result<T,E>,fn(T)→Result<U,E>)→Result<U,E>` | `Some`/`Ok`이면 내용을 `f`에 넘기고 그 결과를 돌려준다 |
| `or-else` | `(or-else self f)` | `(Option<T>,fn()→Option<T>)→Option<T>` | `(Result<T,E>,fn(E)→Result<T,F>)→Result<T,F>` | `None`/`Err`이면 `f`의 결과를 돌려준다 |
| `ok-or` | `(ok-or self e)` | `(Option<T>,E)→Result<T,E>` | — | `(Some v)`를 `(Ok v)`로, `None`을 `(Err e)`로 바꾼다 |

생성자 `Some`/`None`/`Ok`/`Err`는 `use` 없이 어느 모듈에서나 맨 이름으로 쓸 수 있다.
`Option::Some`처럼 타입 이름을 붙여 쓸 수도 있다.

분기는 `match`로 명시하거나, 위의 `map`/`and-then` 등으로 잇는다. Rust의 `?`에 해당하는 구문은 없다.

`Option`/`Result`의 `map`은 메서드이며, [시퀀스](sequences.md)의 `map`과는 별개다. 첫 번째 인수의 타입이 `Option`/`Result`이면
이쪽이 호출된다.

`->` 매크로는 값을 다음 식들의 첫 번째 인수로 차례로 넘긴다(Clojure의 `->`와 같다). `(-> x (f a) (g b))`는 `(g (f x a) b)`가 된다.
괄호 없는 이름 `h`는 `(h x)`로 취급한다. 메서드는 첫 번째 인수가 수신자이므로 컴비네이터를 그대로 이을 수 있다:

```lisp
(use std::num::ParseIntError std::num::parse-int)
(defun half ((n int)) Option<int>
  (if (= 0 (mod n 2)) (Option::Some (truncate n 2)) (Option::None)))

(-> (Option::Some 8)
    (and-then half)                          ; (Some 4)
    (and-then half)                          ; (Some 2)
    (map (lambda ((x int)) int (* x 10)))    ; (Some 20)
    (unwrap-or 0))                           ; => 20

(-> (parse-int "x")
    (map-err (lambda ((e ParseIntError)) string (message e)))
    (unwrap-or-else (lambda ((m string)) int (length m))))
```

## 2. `Option<T>`의 실행 시 표현

Rust와 마찬가지로 **`Option<T>`는 보통 상자를 만들지 않는다**. `Some v`는 `v` 그 자체이고 `None`은 빈 리스트의 값이며,
할당도 간접 참조도 없다. `Option<Sexpr>`(빈 리스트가 `None`), `Option<int>`, `Option<string>`, `Option<my-struct>`,
`Option<f64>`, `Option<(fn ...)>`이 모두 이 형태이다.

상자를 쓰는 것은 `T`의 값을 빈 리스트의 값과 구별할 수 없을 때뿐이다.

| `T` | 표현 | 이유 |
|---|---|---|
| `Option<U>`(중첩) | 상자 | 안쪽의 `None`이 바깥쪽의 `None`과 같은 값이 되어 버린다 |
| `()` | 상자 | `()`의 값은 빈 리스트의 값 그 자체이다 |
| `ptr` / `c-long` / `c-ulong` | 상자 | 비트 전부가 값이라 구별할 여지가 없다 |
| 그 밖 | 상자 없음 | — |

표현은 타입만으로 정해지며 값에서 읽을 수는 없다. 출력할 때는 정적 타입에서 `(Some ...)`/`None`을 다시 만들므로
`(format false "~a" opt)`는 `(Some 1)`을 출력한다. 제한은 두 가지이다.

- **`:dyn Trait`에 넣을 수 없다**(`(impl Speak Option<int> ...)`를 쓴 `Option<int>`의 값을 `:dyn Speak`에 넘기면 오류).
- `Sexpr`에서의 `(the Option<T> ...)` 다운캐스트는 **생성자를 지정한다**: `(the Option<int> (Some x))` /
  `(the Option<int> (None))`. 값 전체를 묶는 형식 `(the Option<int> o)`는 오류이다.

## 3. 오류 타입과 `Error` 트레이트

Rust의 `std::error::Error`를 따라 **`Error`는 타입이 아니라 트레이트이다**. 오류를 나타내는 구체 타입은 용도마다 따로
있고, 각각 `Error`를 구현한다.

| 타입 | 만드는 곳 |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | 파일과 스트림 조작([스트림과 파일](streams-files.md)) |
| `NetError` | 네트워크 조작([네트워크](network.md)) |
| `RegexError` | `Regex::new`([정규 표현식](regex.md)) |
| `ProcessError` | 외부 프로세스 실행([외부 프로세스](process.md)) |
| `JsonError` | `Json::parse` / `read-json` / `from-json`([JSON](json.md)) |
| `TimeParseError` | `parse-rfc3339`([문자열과의 변환](system.md#21-문자열과의-변환)) |
| `Base64Error` | `base64-decode`([Base64](encoding.md)) |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve`([HTTP](http.md)) |
| `SimpleError` | `(SimpleError::new msg)` / `(simple-error msg)`. CL의 `simple-error`. 무엇이 일어났는지만 말하고 싶을 때의 기본 선택 |
| `WrappedError` | `(wrap-error msg cause)`. 자신의 메시지와 원인을 함께 가지는 타입. `Error` 트레이트에 `source`가 있는 이유 |

`ParseIntError`부터 `HttpError`까지는 각각 "메시지 문자열 하나를 가진 변형 하나뿐인 열거형"이며, 타입 이름과 변형 이름이
같다(`(match e ((ParseIntError m) m))`, 만들 때는 `(ParseIntError::ParseIntError "...")`). 특별한 것은 없으며,
`(defstruct my-err (...))` / `(defenum my-err ...)`로 직접 쓴 오류 타입과 똑같이 다루어진다.

| 이름 | 형식 | 타입 | 설명 |
|---|---|---|---|
| `message` | `(message e)` | `Self→string` | 오류 메시지(`Error` 트레이트의 메서드) |
| `source` | `(source e)` | `Self→Option<:dyn Error>` | 이 오류가 감싸는 원인. 없으면 `None`(Rust의 `Error::source`) |
| `as-dyn-error` | `(as-dyn-error r)` | `Result<T,E>→Result<T,:dyn Error>`(`E`는 `Error`를 구현) | 구체 오류 타입을 트레이트 객체로 넓힌다 |
| `describe-error` | `(describe-error e)` | `E→string`(`E`는 `Error`를 구현) | 메시지와 `source`를 따라가며 찾은 원인의 사슬. 원인마다 한 줄. CL에는 대응하는 것이 없다(Rust의 "caused by") |

직접 만든 오류 타입에 `Error`를 구현하면 내장 오류와 **똑같이** 다룰 수 있다.

```lisp
(use std::num::ParseIntError)
(defstruct io-err (path string))
(impl Error io-err
  (defmethod message (self) string (append "io failed: " self::path))
  (defmethod source (self) Option<:dyn Error> (Option::None)))

(defun open-it ((p string)) Result<i32, io-err>          ; 구체 타입을 그대로 E에 넣는다
  (if (equal p "") (Result::Err (make-instance 'io-err :path "<empty>")) (Result::Ok 3)))

(defun describe ((e :dyn Error)) string (message e))     ; 어떤 종류든 똑같이 다룬다
(describe (make-instance 'io-err :path "/etc/app.conf"))
(describe (ParseIntError::ParseIntError "boom"))
```

여러 오류 타입을 하나의 `Result`에 모으려면 `Result<T, :dyn Error>`(Rust의 `Box<dyn Error>`에 해당)를 쓰고, 구체 오류는
`as-dyn-error`로 넓힌다. `?`가 없으므로 이 변환은 명시적으로 쓴다.

```lisp
(use std::error::as-dyn-error std::num::parse-int)
(defun run ((s string)) Result<i32, :dyn Error>
  (match (as-dyn-error (parse-int s))            ; ParseIntError -> :dyn Error
    ((Ok n) (as-dyn-error (open-it (if (= n 0) "" "f"))))   ; io-err -> :dyn Error
    ((Err e) (Result::Err e))))
```

**타입과 트레이트는 하나의 이름공간을 공유한다**(Rust와 같다). 하나의 모듈 안에서 `defstruct`/`defenum`과 트레이트는 같은
이름을 가질 수 없고, 타입 위치에 트레이트 이름을 쓰면 "`error` is a trait, not a type — write `:dyn error`"로 보고된다.

복구할 수 없는 실패는 `panic`으로 나타낸다. `panic`과 `catch`/`throw`는
[문법 레퍼런스](../syntax.md#8-비지역-탈출catch--throw--unwind-protect), 오류 처리 방침은
[같은 문서의 9장](../syntax.md#9-오류-처리-방침)을 참고한다.
