# HTTP

`std::http` の型と関数。HTTP/1.1 のクライアントとサーバ。`https` は TLS（[ネットワーク](network.md)の
`tls-connect`）で話す。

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

(http-serve "127.0.0.1" 8080 route)   ; 待ち受けに失敗したときだけ戻る
```

**1 つの接続で 1 回のやり取り。** クライアントもサーバも `Connection: close` を送り、応答の後に接続を
閉じる。keep-alive、HTTP/2、圧縮（`Content-Encoding`）は扱わない。

**待つのはタスクであってスレッドではない。** 接続・送信・受信の待ちで止まるのはそのタスクだけ
（[ネットワーク](network.md)と同じ）。サーバは接続ごとにタスクを 1 つ立てる。

## 1. 型

| 型 | 意味 |
|---|---|
| `Request` | 要求。欄は `method`、`target`（パスとクエリ）、`headers`（`Vector<#{string string}>`。書かれた順）、`body`（`Vector<int>`） |
| `Response` | 応答。欄は `status`（`int`）、`reason`、`headers`、`body`（`Vector<int>`） |
| `HttpError` | やり取りに失敗したときの `Err`（接続できない、相手が HTTP でないものを送った、リダイレクトが多すぎる、送れない要求を渡した）。`Error` を実装する |

本文はバイト列で、`Content-Length` はそのバイト数。文字列として読むときは `text`、JSON として読むときは
`body-json` を使う。

## 2. クライアント

| 名前 | 形式 | 型 | 説明 |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | 要求を送り、応答を返す |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | `text` を UTF-8 で `POST` する。`Content-Type` の既定は `text/plain; charset=utf-8` |

`url` は `http://` か `https://` で始まる。`http-request` のキーワード:

| キーワード | 既定 | 意味 |
|---|---|---|
| `:headers` | 無し | 足す頭部。`Host`、`User-Agent`、`Connection`、`Content-Length` はこちらで付ける |
| `:body` | 空 | 送る本文（バイト列） |
| `:timeout` | `30.0` | 接続を諦めるまでの秒数 |
| `:redirects` | `10` | たどるリダイレクトの回数の上限。超えると `Err` |
| `:ca-file` | 無し | `https` の相手の証明書を確かめる CA 証明書（PEM）。省けばシステムのもの |

リダイレクト（301、302、303、307、308）は `Location` へたどる。303 の後と、`POST` への 301・302 の後は、
本文の無い `GET` で続ける（ブラウザと同じ）。307 と 308 は同じメソッドと本文で続ける。`Location` は
URL、同じサーバのパス（`/new`）、今のパスからの相対（`b`）のどれでもよい。

リダイレクト先のオリジン（スキーム、ホスト、ポート）が元と違うときは、頭部 `Authorization`、`Cookie`、
`Proxy-Authorization` を外して続ける。`https` から `http` へのリダイレクトはたどらず `Err` にする。

メソッドがトークンでない、または頭部の名前がトークンでない、または頭部の値・`url` のパスに制御文字
（改行など）があるときは、何も送らずに `Err` を返す。値に改行を入れて頭部や要求を継ぎ足すことはできない。

本文は `Content-Length` の長さか、`Transfer-Encoding: chunked` の形で読む。どちらも無い応答は、接続が
閉じるまでを本文とする。`HEAD` への応答と 204、304 には本文が無い。

## 3. サーバ

| 名前 | 形式 | 型 | 説明 |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | `host` と `port` で待ち受けて `http-serve-on` する |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | 待ち受け `l` の接続ごとにタスクを立て、要求を 1 つ読んで `handler` の応答を返す |

キーワード:

| キーワード | 既定 | 意味 |
|---|---|---|
| `:timeout` | `30.0` | 要求が届き終わるまでの秒数と、応答を送り終えるまでの秒数 |
| `:max-header-bytes` | `65536` | 要求行と頭部を合わせたバイト数の上限 |
| `:max-body-bytes` | `10485760` | 本文のバイト数の上限 |

どちらも `accept` が失敗したとき（待ち受けを `close` したときなど）にだけ、その理由を返して戻る。
`https` のサーバは `tls-listen` の待ち受けを `http-serve-on` に渡す。HTTP でない要求には 400 で答える。
応答には `Content-Length` と `Connection: close` を付ける。

上限を超えた要求は `handler` に渡さずに答える。`timeout` 秒のうちに届き終わらなければ 408、要求行と頭部が
`max-header-bytes` を超えれば 431、本文が `max-body-bytes` を超えれば 413。本文の長さは `Content-Length`
が上限を超えていればその時点で断り、`chunked` なら読みながら数える。応答を `timeout` 秒のうちに送り終え
られなければ、接続を閉じる。

`handler` の返した応答が書けないもの（理由句か頭部の値に制御文字がある、頭部の名前がトークンでない、
状態コードが 3 桁でない）なら、それは送らずに 500 で答える。本文に理由は書かない。他の接続はそのまま
続く。

## 4. `Request` と `Response` のメソッド

| 名前 | 形式 | 型 | 説明 |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | 頭部 `name` の値。名前の大文字小文字は区別しない。複数あれば最初のもの |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | 本文を UTF-8 として読んだ文字列。UTF-8 でなければ `None` |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | 本文を JSON として読んだもの（[JSON](json.md)） |
| `new` | `(Response::new status text)` | `(int,string)→Response` | `status` と、その標準の理由句と、`text/plain; charset=utf-8` の本文 `text` の応答 |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | `application/json` の本文 `value` の応答 |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | 頭部を足し、その応答を返す |

頭部の行は 1 バイトを 1 文字として読む（HTTP の文法が許す Latin-1）。値に ASCII の外の文字を書きたい
ときは、送る側と受ける側で符号化を決めておく。
