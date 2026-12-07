<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

`std::http` 的型別與函式。HTTP/1.1 的用戶端與伺服器。`https` 透過 TLS（[網路](network.md)的 `tls-connect`）通訊。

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

(http-serve "127.0.0.1" 8080 route)   ; 只在監聽失敗時返回
```

**一個連線只進行一次交換。** 用戶端與伺服器都送出 `Connection: close`，並在回應後關閉連線。不處理 keep-alive、HTTP/2
與壓縮（`Content-Encoding`）。

**等待的是任務而不是執行緒。** 等待連線、傳送、接收時，停下的只是該任務（與[網路](network.md)相同）。伺服器為每個連線
啟動一個任務。

## 1. 型別

| 型別 | 意義 |
|---|---|
| `Request` | 請求。欄位為 `method`、`target`（路徑與查詢）、`headers`（`Vector<#{string string}>`，依書寫順序）、`body`（`Vector<int>`） |
| `Response` | 回應。欄位為 `status`（`int`）、`reason`、`headers`、`body`（`Vector<int>`） |
| `HttpError` | 交換失敗時的 `Err`（無法連線、對方送來的不是 HTTP、重新導向過多、傳入了無法送出的請求）。實作了 `Error` |

本文是位元組序列，`Content-Length` 是其位元組數。作為字串讀取時用 `text`，作為 JSON 讀取時用 `body-json`。

## 2. 用戶端

| 名稱 | 形式 | 型別 | 說明 |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | 送出請求並傳回回應 |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | 以 UTF-8 `POST` `text`。`Content-Type` 的預設值為 `text/plain; charset=utf-8` |

`url` 以 `http://` 或 `https://` 開頭。`http-request` 的關鍵字：

| 關鍵字 | 預設值 | 意義 |
|---|---|---|
| `:headers` | 無 | 要加上的標頭。`Host`、`User-Agent`、`Connection`、`Content-Length` 由這邊加上 |
| `:body` | 空 | 要送出的本文（位元組序列） |
| `:timeout` | `30.0` | 放棄連線前的秒數 |
| `:redirects` | `10` | 跟隨重新導向次數的上限。超過則為 `Err` |
| `:ca-file` | 無 | 用於驗證 `https` 對方憑證的 CA 憑證（PEM）。省略時使用系統的 |

重新導向（301、302、303、307、308）跟隨到 `Location`。303 之後，以及對 `POST` 的 301、302 之後，以無本文的 `GET` 繼續
（與瀏覽器相同）。307 與 308 以相同的方法與本文繼續。`Location` 可以是 URL、同一伺服器的路徑（`/new`），或相對於目前
路徑的相對路徑（`b`）。

重新導向目標的來源（協定、主機、連接埠）與原本不同時，去掉標頭 `Authorization`、`Cookie`、
`Proxy-Authorization` 後繼續。從 `https` 到 `http` 的重新導向不跟隨，而是 `Err`。

方法不是 token、標頭名稱不是 token，或標頭的值、`url` 的路徑中有控制字元（換行等）時，什麼也不送出，回傳
`Err`。無法透過在值中放入換行來追加標頭或請求。

本文依 `Content-Length` 的長度或 `Transfer-Encoding: chunked` 的形式讀取。兩者皆無的回應，以直到連線關閉的內容為本文。
對 `HEAD` 的回應以及 204、304 沒有本文。

## 3. 伺服器

| 名稱 | 形式 | 型別 | 說明 |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | 在 `host` 與 `port` 上監聽並 `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | 為監聽 `l` 的每個連線啟動一個任務，讀取一個請求並傳回 `handler` 的回應 |

關鍵字：

| 關鍵字 | 預設值 | 意義 |
|---|---|---|
| `:timeout` | `30.0` | 請求全部到達所需的秒數，以及回應全部送出所需的秒數 |
| `:max-header-bytes` | `65536` | 請求行與標頭合計位元組數的上限 |
| `:max-body-bytes` | `10485760` | 本文位元組數的上限 |

兩者都只在 `accept` 失敗時（如對監聽執行 `close` 後）傳回其原因。`https` 伺服器把 `tls-listen` 的監聽傳給
`http-serve-on`。對不是 HTTP 的請求以 400 回答。回應會加上 `Content-Length` 與 `Connection: close`。

超過上限的請求不交給 `handler` 就回應：`timeout` 秒內沒有全部到達為 408，請求行與標頭超過
`max-header-bytes` 為 431，本文超過 `max-body-bytes` 為 413。`Content-Length` 超過上限時當即拒絕，
`chunked` 則邊讀邊計數。回應無法在 `timeout` 秒內全部送出時，關閉連線。

`handler` 回傳的回應無法寫出（原因片語或標頭的值中有控制字元、標頭名稱不是 token、狀態碼不是 3 位數）時，
不送出它，而以 500 回應。本文中不寫原因。其他連線照常繼續。

## 4. `Request` 與 `Response` 的方法

| 名稱 | 形式 | 型別 | 說明 |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | 標頭 `name` 的值。名稱不區分大小寫。有多個時取第一個 |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | 把本文依 UTF-8 讀取的字串。不是 UTF-8 時為 `None` |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | 把本文依 JSON 讀取的結果（[JSON](json.md)） |
| `new` | `(Response::new status text)` | `(int,string)→Response` | 帶有 `status`、其標準原因片語與 `text/plain; charset=utf-8` 本文 `text` 的回應 |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | 帶有 `application/json` 本文 `value` 的回應 |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | 加上標頭並傳回該回應 |

標頭行把 1 個位元組讀成 1 個字元（HTTP 文法允許的 Latin-1）。要在值中寫 ASCII 以外的字元時，傳送方與接收方需事先約定編碼。
