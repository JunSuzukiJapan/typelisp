<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

`std::json`의 타입과 함수. JSON(RFC 8259) 텍스트를 읽고, 값을 JSON 텍스트로 씁니다.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**수**: 소수점도 지수도 없는 수는 `Int`(`int`. 자릿수에 제한이 없고 반올림하지 않음), 그 밖의 수는
`Float`(`f64`)가 됩니다. `1`과 `1.0`은 다른 값으로 읽히고, 다시 쓸 때도 `1`과 `1.0` 그대로입니다.

**객체**: 멤버는 읽은 순서대로 보관하고, 쓸 때도 같은 순서입니다. 같은 키가 두 번 나오면 둘 다 보관합니다.

## 1. 타입

| 타입 | 의미 |
|---|---|
| `Json` | JSON 값. 변형은 `Null`, `Bool`(`bool`), `Int`(`int`), `Float`(`f64`), `Str`(`string`), `Array`(`Vector<Json>`), `Object`(`Vector<#{string Json}>`. 키와 값의 쌍을 순서대로 늘어놓은 것) |
| `JsonError` | JSON이 아닌 텍스트를 읽었을 때, 또는 `from-json`이 요구하는 형태가 아닌 값을 변환했을 때의 `Err`. `Error`를 구현합니다 |
| `ToJson` | `Json`으로 변환할 수 있는 타입의 트레이트. 메서드는 `(to-json x)` |
| `FromJson` | `Json`에서 변환할 수 있는 타입의 트레이트. 메서드는 정적 메서드 `(T::from-json j)` |

`Json` 값은 `print-object`로 JSON 텍스트로 출력됩니다(`~a`와 `~s` 모두).

## 2. 읽기

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | `s`를 읽습니다. 값의 앞뒤에는 공백만 올 수 있습니다 |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | 스트림 `s`에서 값을 하나 읽고, 그 뒤는 읽지 않고 남깁니다. 이어서 호출하면 다음 값을 읽습니다 |

오류 메시지에는 JSON이 아니게 된 위치의 줄과 열이 들어 있습니다
(`` expected a value but found `]` at line 2, column 3 ``). 둘 다 1부터 셉니다. `read-json`의 위치는 그 호출이
읽기 시작한 곳부터 셉니다.

중첩 깊이에 제한은 없습니다. 깊은 중첩을 읽어도 스택을 쓰지 않습니다.

## 3. 쓰기

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | 공백 없이 씁니다 |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | 배열과 객체의 요소를 한 줄에 하나씩, 깊이마다 공백 2개로 들여 써서 씁니다 |

문자열 안에서 바꿔 쓰는 것은 `"`, `\`, 제어 문자(코드 32 미만)뿐입니다. 그 밖의 문자는 그대로 씁니다. `Float`가
NaN이나 무한대이면 해당하는 JSON 수가 없으므로 panic합니다.

스트림에 쓸 때는 `(write-string out (to-string j))`라고 씁니다.

## 4. 값 살펴보기

| 이름 | 쓰는 법 | 타입 | 의미 |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | 객체의 멤버 `key`의 값. 같은 키가 여럿이면 첫 번째. 키가 없을 때, 객체가 아닐 때는 `None` |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | 배열의 `i`번째(0부터). 범위 밖이거나 배열이 아닐 때는 `None` |
| `is-null` | `(is-null j)` | `(Json)→bool` | `null`인지 |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | `Bool`의 값 |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | `Int`의 값 |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | `Float`의 값. `Int`이면 `f64`로 바꾼 것 |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | `Str`의 값 |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | `Array`의 요소 |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | `Object`의 멤버 |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | 객체의 멤버 `key`를 `T`로 변환한 것. 멤버가 없을 때는 `null`을 변환한 결과(`Option<T>`이면 `None`), `null`에서 변환할 수 없는 `T`이면 `Err` |

`Json`은 열거형이므로 `match`로 변형마다 나누어서도 읽을 수 있습니다.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson`과 `FromJson`

| 타입 | `to-json`의 결과 | `from-json`이 받는 것 |
|---|---|---|
| `Json` | 그대로 | 무엇이든 |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array`(요소는 각각 `T`로 변환) |
| `Option<T>` | `None`은 `Null`, `Some`은 내용을 변환한 것 | `Null`은 `None`, 그 밖에는 `T`로 변환해 `Some` |

자신의 타입에는 `impl`을 씁니다. `from-json` 안에서는 `field`를 쓰면 멤버별로 변환할 수 있습니다.

```lisp
(use std::json::Json std::json::JsonError std::json::ToJson std::json::FromJson)

(defstruct Point (x int) (y int))

(impl ToJson Point
  (defmethod to-json (self) Json
    (let ((ms (the Vector<#{string Json}> (Vector::new))))
      (push ms (tuple "x" (to-json self::x)))
      (push ms (tuple "y" (to-json self::y)))
      (Json::Object ms))))

(impl FromJson Point
  (defmethod from-json ((j Json)) Result<Point, JsonError>
    (match (field j "x")
      ((Err e) (Result::Err e))
      ((Ok x) (match (field j "y")
                ((Err e) (Result::Err e))
                ((Ok y) (Result::Ok (make-instance 'Point :x x :y y))))))))

(match (Json::parse "[{\"x\": 1, \"y\": 2}, {\"x\": 3, \"y\": 4}]")
  ((Ok j)
   (match (the Result<Vector<Point>, JsonError> (Vector::from-json j))
     ((Ok ps) (println "~a" (to-json ps)))   ; [{"x":1,"y":2},{"x":3,"y":4}]
     ((Err e) (println "~a" (message e)))))
  ((Err e) (println "~a" (message e))))
```

변환에 실패했을 때의 메시지는 값 안의 어디에서 실패했는지를 앞에 붙입니다. 배열의 요소는 `[1]`, 객체의 멤버는
`"y"`로 씁니다(`[1]: "y": expected an integer, found a string`).
