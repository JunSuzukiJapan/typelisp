<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

`std::http` 的类型和函数。HTTP/1.1 的客户端和服务器。`https` 通过 TLS（[网络](network.md)的 `tls-connect`）通信。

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

(http-serve "127.0.0.1" 8080 route)   ; 只在监听失败时返回
```

**一个连接只进行一次交换。** 客户端和服务器都发送 `Connection: close`，并在响应后关闭连接。不处理 keep-alive、HTTP/2
和压缩（`Content-Encoding`）。

**等待的是任务而不是线程。** 等待连接、发送、接收时，停下的只是该任务（与[网络](network.md)相同）。服务器为每个连接
启动一个任务。

## 1. 类型

| 类型 | 含义 |
|---|---|
| `Request` | 请求。字段为 `method`、`target`（路径和查询）、`headers`（`Vector<#{string string}>`，按书写顺序）、`body`（`Vector<int>`） |
| `Response` | 响应。字段为 `status`（`int`）、`reason`、`headers`、`body`（`Vector<int>`） |
| `HttpError` | 交互失败时的 `Err`（无法连接、对方发来的不是 HTTP、重定向过多、传入了无法发送的请求）。实现了 `Error` |

正文是字节序列，`Content-Length` 是其字节数。作为字符串读取时用 `text`，作为 JSON 读取时用 `body-json`。

## 2. 客户端

| 名称 | 形式 | 类型 | 说明 |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | 发送请求并返回响应 |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | 以 UTF-8 `POST` `text`。`Content-Type` 的默认值为 `text/plain; charset=utf-8` |

`url` 以 `http://` 或 `https://` 开头。`http-request` 的关键字：

| 关键字 | 默认值 | 含义 |
|---|---|---|
| `:headers` | 无 | 要添加的首部。`Host`、`User-Agent`、`Connection`、`Content-Length` 由这边添加 |
| `:body` | 空 | 要发送的正文（字节序列） |
| `:timeout` | `30.0` | 放弃连接前的秒数 |
| `:redirects` | `10` | 跟随重定向次数的上限。超过则为 `Err` |
| `:ca-file` | 无 | 用于验证 `https` 对方证书的 CA 证书（PEM）。省略时使用系统的 |

重定向（301、302、303、307、308）跟随到 `Location`。303 之后，以及对 `POST` 的 301、302 之后，以无正文的 `GET` 继续
（与浏览器相同）。307 和 308 以相同的方法和正文继续。`Location` 可以是 URL、同一服务器的路径（`/new`），或相对于当前
路径的相对路径（`b`）。

重定向目标的源（协议、主机、端口）与原来不同时，去掉头部 `Authorization`、`Cookie`、`Proxy-Authorization`
后继续。从 `https` 到 `http` 的重定向不跟随，而是 `Err`。

方法不是 token、头部名称不是 token，或头部的值、`url` 的路径中有控制字符（换行等）时，什么也不发送，返回
`Err`。无法通过在值中放入换行来追加头部或请求。

正文按 `Content-Length` 的长度或 `Transfer-Encoding: chunked` 的形式读取。两者都没有的响应，以直到连接关闭的内容为正文。
对 `HEAD` 的响应以及 204、304 没有正文。

## 3. 服务器

| 名称 | 形式 | 类型 | 说明 |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | 在 `host` 和 `port` 上监听并 `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | 为监听 `l` 的每个连接启动一个任务，读取一个请求并返回 `handler` 的响应 |

关键字：

| 关键字 | 默认值 | 含义 |
|---|---|---|
| `:timeout` | `30.0` | 请求全部到达所需的秒数，以及响应全部发送完所需的秒数 |
| `:max-header-bytes` | `65536` | 请求行和头部合计字节数的上限 |
| `:max-body-bytes` | `10485760` | 正文字节数的上限 |

两者都只在 `accept` 失败时（如对监听执行 `close` 后）返回其原因。`https` 服务器把 `tls-listen` 的监听传给
`http-serve-on`。对不是 HTTP 的请求以 400 回答。响应会加上 `Content-Length` 和 `Connection: close`。

超过上限的请求不交给 `handler` 就作答：`timeout` 秒内没有全部到达为 408，请求行和头部超过
`max-header-bytes` 为 431，正文超过 `max-body-bytes` 为 413。`Content-Length` 超过上限时当即拒绝，
`chunked` 则边读边计数。响应无法在 `timeout` 秒内全部发送完时，关闭连接。

`handler` 返回的响应无法写出（原因短语或头部的值中有控制字符、头部名称不是 token、状态码不是 3 位数）时，
不发送它，而以 500 作答。正文中不写原因。其他连接照常继续。

## 4. `Request` 与 `Response` 的方法

| 名称 | 形式 | 类型 | 说明 |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | 首部 `name` 的值。名称不区分大小写。有多个时取第一个 |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | 把正文按 UTF-8 读取的字符串。不是 UTF-8 时为 `None` |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | 把正文按 JSON 读取的结果（[JSON](json.md)） |
| `new` | `(Response::new status text)` | `(int,string)→Response` | 带有 `status`、其标准原因短语和 `text/plain; charset=utf-8` 正文 `text` 的响应 |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | 带有 `application/json` 正文 `value` 的响应 |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | 添加首部并返回该响应 |

首部行把 1 个字节读作 1 个字符（HTTP 文法允许的 Latin-1）。要在值中写 ASCII 之外的字符时，发送方和接收方需事先约定编码。
