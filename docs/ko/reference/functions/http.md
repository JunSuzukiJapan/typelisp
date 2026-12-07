<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

`std::http`의 타입과 함수. HTTP/1.1 클라이언트와 서버입니다. `https`는 TLS([네트워크](network.md)의 `tls-connect`)로
통신합니다.

```lisp
(use std::http::http-get)

(match (http-get "https://example.com/")
  ((Ok r) (println "~a ~a" r::status (text r)))
  ((Err e) (println "~a" (message e))))
```

```lisp
(use std::http::Request std::http::Response std::http::http-serve)

(defun route ((r Request)) Response
  (if (equal r::target "/")
      (Response::new 200 "hello\n")
      (Response::new 404 "not found\n")))

(http-serve "127.0.0.1" 8080 route)   ; 대기에 실패했을 때만 돌아옴
```

**연결 하나에 한 번의 교환.** 클라이언트와 서버 모두 `Connection: close`를 보내고, 응답 뒤에 연결을 닫습니다.
keep-alive, HTTP/2, 압축(`Content-Encoding`)은 다루지 않습니다.

**기다리는 것은 스레드가 아니라 태스크입니다.** 연결·송신·수신을 기다리는 동안 멈추는 것은 그 태스크뿐입니다
([네트워크](network.md)와 같음). 서버는 연결마다 태스크를 하나 띄웁니다.

## 1. 타입

| 타입 | 의미 |
|---|---|
| `Request` | 요청. 필드는 `method`, `target`(경로와 쿼리), `headers`(`Vector<#{string string}>`. 쓴 순서), `body`(`Vector<int>`) |
| `Response` | 응답. 필드는 `status`(`int`), `reason`, `headers`, `body`(`Vector<int>`) |
| `HttpError` | 주고받기에 실패했을 때의 `Err`(접속할 수 없음, 상대가 HTTP가 아닌 것을 보냄, 리다이렉트가 너무 많음, 보낼 수 없는 요청을 넘김). `Error`를 구현한다 |

본문은 바이트열이며, `Content-Length`는 그 바이트 수입니다. 문자열로 읽을 때는 `text`, JSON으로 읽을 때는
`body-json`을 씁니다.

## 2. 클라이언트

| 이름 | 형식 | 타입 | 설명 |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | 요청을 보내고 응답을 돌려줍니다 |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | `text`를 UTF-8로 `POST`합니다. `Content-Type`의 기본값은 `text/plain; charset=utf-8` |

`url`은 `http://`나 `https://`로 시작합니다. `http-request`의 키워드:

| 키워드 | 기본값 | 의미 |
|---|---|---|
| `:headers` | 없음 | 추가할 헤더. `Host`, `User-Agent`, `Connection`, `Content-Length`는 이쪽에서 붙입니다 |
| `:body` | 빈 것 | 보낼 본문(바이트열) |
| `:timeout` | `30.0` | 연결을 포기할 때까지의 초 수 |
| `:redirects` | `10` | 따라갈 리다이렉트 횟수의 상한. 넘으면 `Err` |
| `:ca-file` | 없음 | `https` 상대의 인증서를 확인할 CA 인증서(PEM). 생략하면 시스템의 것 |

리다이렉트(301, 302, 303, 307, 308)는 `Location`으로 따라갑니다. 303 뒤와, `POST`에 대한 301·302 뒤에는 본문 없는
`GET`으로 이어갑니다(브라우저와 같음). 307과 308은 같은 메서드와 본문으로 이어갑니다. `Location`은 URL, 같은 서버의
경로(`/new`), 현재 경로로부터의 상대 경로(`b`) 중 어느 것이든 됩니다.

리다이렉트 대상의 출처(스킴, 호스트, 포트)가 원래와 다르면 헤더 `Authorization`, `Cookie`,
`Proxy-Authorization`을 빼고 이어 간다. `https`에서 `http`로의 리다이렉트는 따라가지 않고 `Err`로 한다.

메서드가 토큰이 아니거나, 헤더 이름이 토큰이 아니거나, 헤더 값 또는 `url`의 경로에 제어 문자(줄바꿈 등)가
있으면 아무것도 보내지 않고 `Err`를 돌려준다. 값에 줄바꿈을 넣어 헤더나 요청을 덧붙일 수는 없다.

본문은 `Content-Length`의 길이나 `Transfer-Encoding: chunked`의 형태로 읽습니다. 둘 다 없는 응답은 연결이 닫힐
때까지를 본문으로 합니다. `HEAD`에 대한 응답과 204, 304에는 본문이 없습니다.

## 3. 서버

| 이름 | 형식 | 타입 | 설명 |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | `host`와 `port`에서 대기하며 `http-serve-on`합니다 |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | 대기 소켓 `l`의 연결마다 태스크를 띄우고, 요청을 하나 읽어 `handler`의 응답을 돌려줍니다 |

키워드:

| 키워드 | 기본값 | 의미 |
|---|---|---|
| `:timeout` | `30.0` | 요청이 다 도착할 때까지의 초 수와, 응답을 다 보낼 때까지의 초 수 |
| `:max-header-bytes` | `65536` | 요청 줄과 헤더를 합친 바이트 수의 상한 |
| `:max-body-bytes` | `10485760` | 본문 바이트 수의 상한 |

둘 다 `accept`가 실패했을 때(대기 소켓을 `close`했을 때 등)에만 그 이유를 돌려주고 돌아옵니다. `https` 서버는
`tls-listen`의 대기 소켓을 `http-serve-on`에 넘깁니다. HTTP가 아닌 요청에는 400으로 답합니다. 응답에는
`Content-Length`와 `Connection: close`를 붙입니다.

상한을 넘은 요청은 `handler`에 넘기지 않고 답한다. `timeout`초 안에 다 도착하지 않으면 408, 요청 줄과
헤더가 `max-header-bytes`를 넘으면 431, 본문이 `max-body-bytes`를 넘으면 413. 본문 길이는
`Content-Length`가 상한을 넘으면 그 시점에서 거절하고, `chunked`이면 읽으면서 센다. 응답을 `timeout`초
안에 다 보내지 못하면 연결을 닫는다.

`handler`가 돌려준 응답이 쓸 수 없는 것(이유 구나 헤더 값에 제어 문자가 있음, 헤더 이름이 토큰이 아님,
상태 코드가 세 자리가 아님)이면 그것은 보내지 않고 500으로 답한다. 본문에 이유는 쓰지 않는다. 다른 연결은
그대로 이어진다.

## 4. `Request`와 `Response`의 메서드

| 이름 | 형식 | 타입 | 설명 |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | 헤더 `name`의 값. 이름의 대소문자는 구별하지 않습니다. 여럿이면 첫 번째 |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | 본문을 UTF-8로 읽은 문자열. UTF-8이 아니면 `None` |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | 본문을 JSON으로 읽은 것([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | `status`, 그 표준 이유 구, `text/plain; charset=utf-8`의 본문 `text`로 된 응답 |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | `application/json`의 본문 `value`로 된 응답 |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | 헤더를 추가하고 그 응답을 돌려줍니다 |

헤더의 줄은 1바이트를 1문자로 읽습니다(HTTP 문법이 허용하는 Latin-1). 값에 ASCII 밖의 문자를 쓰려면 보내는 쪽과
받는 쪽이 부호화를 정해 두어야 합니다.
