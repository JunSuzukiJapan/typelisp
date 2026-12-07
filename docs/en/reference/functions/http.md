<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

The types and functions of `std::http`: an HTTP/1.1 client and server. `https` is spoken over TLS (`tls-connect`
in [Networking](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; returns only if listening fails
```

**One exchange per connection.** Both the client and the server send `Connection: close` and close the connection
after the response. Keep-alive, HTTP/2 and compression (`Content-Encoding`) are not handled.

**What waits is the task, not the thread.** Waiting to connect, send or receive stops only that task (as in
[Networking](network.md)). The server starts one task per connection.

## 1. Types

| Type | Meaning |
|---|---|
| `Request` | A request. Its fields are `method`, `target` (the path and query), `headers` (`Vector<#{string string}>`, in the order written) and `body` (`Vector<int>`) |
| `Response` | A response. Its fields are `status` (`int`), `reason`, `headers` and `body` (`Vector<int>`) |
| `HttpError` | The `Err` of an exchange that failed (no connection, the other side sent something that is not HTTP, too many redirects, a request that cannot be sent). Implements `Error` |

A body is bytes, and `Content-Length` is their count. To read it as a string use `text`; as JSON, `body-json`.

## 2. Client

| Name | Form | Type | Description |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Send a request and return the response |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | `POST` `text` as UTF-8. The default `Content-Type` is `text/plain; charset=utf-8` |

`url` begins with `http://` or `https://`. The keywords of `http-request`:

| Keyword | Default | Meaning |
|---|---|---|
| `:headers` | None | Headers to add. `Host`, `User-Agent`, `Connection` and `Content-Length` are added for you |
| `:body` | Empty | The body to send (bytes) |
| `:timeout` | `30.0` | Seconds before giving up on connecting |
| `:redirects` | `10` | The most redirects to follow. Beyond it is an `Err` |
| `:ca-file` | None | The CA certificates (PEM) an `https` peer's certificate is checked against. When omitted, the system's |

A redirect (301, 302, 303, 307, 308) is followed to its `Location`. After a 303, and after a 301 or 302 to a `POST`,
the next request is a `GET` without a body (as browsers do). 307 and 308 continue with the same method and body. The
`Location` may be a URL, a path on the same server (`/new`), or a path relative to the current one (`b`).

When the redirect's origin (scheme, host, port) differs from the original one, the headers `Authorization`,
`Cookie` and `Proxy-Authorization` are dropped before going on. A redirect from `https` to `http` is not
followed: it is an `Err`.

A method that is not a token, a header name that is not a token, or a control character (a line break,
for example) in a header value or in the path of `url` makes it return `Err` without sending anything. A
line break in a value cannot add headers or requests.

A body is read by its `Content-Length` or in the form of `Transfer-Encoding: chunked`. A response with neither has
everything up to the close of the connection as its body. A response to `HEAD`, and 204 and 304, have no body.

## 3. Server

| Name | Form | Type | Description |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Listen on `host` and `port` and `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Start a task for each connection on the listener `l`, read one request, and send back `handler`'s response |

Keywords:

| Keyword | Default | Meaning |
|---|---|---|
| `:timeout` | `30.0` | Seconds for the request to arrive in full, and seconds for the response to be sent in full |
| `:max-header-bytes` | `65536` | Most bytes the request line and the headers may take together |
| `:max-body-bytes` | `10485760` | Most bytes the body may take |

Both return, with the reason, only when `accept` fails (for example once the listener is `close`d). For an `https`
server, pass a `tls-listen` listener to `http-serve-on`. A request that is not HTTP is answered 400. A response gets
`Content-Length` and `Connection: close`.

A request past the limits is answered without being handed to `handler`: 408 if it has not arrived in
full within `timeout` seconds, 431 if the request line and headers exceed `max-header-bytes`, 413 if the
body exceeds `max-body-bytes`. A `Content-Length` over the limit is refused at once; a `chunked` body is
counted as it is read. A response that cannot be sent in full within `timeout` seconds has its connection
closed.

A response `handler` returned that cannot be written (a control character in the reason or a header
value, a header name that is not a token, a status that is not three digits) is not sent; the client is
answered 500. The body does not say why. Other connections go on.

## 4. Methods of `Request` and `Response`

| Name | Form | Type | Description |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | The value of the header `name`. Names are compared without regard to case. The first, if there are several |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | The body read as UTF-8. `None` if it is not UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | The body read as JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | A response with `status`, its standard reason phrase, and `text` as a `text/plain; charset=utf-8` body |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | A response with `value` as an `application/json` body |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Add a header and return the response |

A header line is read one byte to a character (Latin-1, which HTTP's grammar allows). To put characters outside
ASCII in a value, agree on an encoding between the sender and the receiver.
