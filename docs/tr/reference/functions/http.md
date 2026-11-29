<!-- translated-from: docs/ja/reference/functions/http.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# HTTP

`std::http` türleri ve fonksiyonları: bir HTTP/1.1 istemcisi ve sunucusu. `https`, TLS üzerinden konuşulur
([Ağ](network.md) içindeki `tls-connect`).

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

(http-serve "127.0.0.1" 8080 route)   ; yalnızca dinleme başarısız olursa döner
```

**Bağlantı başına bir alışveriş.** İstemci de sunucu da `Connection: close` gönderir ve yanıttan sonra bağlantıyı
kapatır. Keep-alive, HTTP/2 ve sıkıştırma (`Content-Encoding`) ele alınmaz.

**Bekleyen iş parçacığı değil görevdir.** Bağlanmayı, göndermeyi ya da almayı beklemek yalnızca o görevi durdurur
([Ağ](network.md)'daki gibi). Sunucu her bağlantı için bir görev başlatır.

## 1. Türler

| Tür | Anlamı |
|---|---|
| `Request` | Bir istek. Alanları `method`, `target` (yol ve sorgu), `headers` (`Vector<#{string string}>`, yazıldığı sırayla) ve `body` (`Vector<int>`) |
| `Response` | Bir yanıt. Alanları `status` (`int`), `reason`, `headers` ve `body` (`Vector<int>`) |
| `HttpError` | Bir alışveriş başarısız olduğunda dönen `Err` (bağlanılamadı, karşı taraf HTTP olmayan bir şey gönderdi, çok fazla yönlendirme). `Error`'u gerçekler |

Gövde bayttır ve `Content-Length` onların sayısıdır. Dize olarak okumak için `text`, JSON olarak okumak için
`body-json` kullanılır.

## 2. İstemci

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Bir istek gönderir ve yanıtı döndürür |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | `text`'i UTF-8 olarak `POST` eder. Varsayılan `Content-Type` `text/plain; charset=utf-8`'dir |

`url`, `http://` ya da `https://` ile başlar. `http-request`'in anahtar sözcükleri:

| Anahtar sözcük | Varsayılan | Anlam |
|---|---|---|
| `:headers` | Yok | Eklenecek başlıklar. `Host`, `User-Agent`, `Connection` ve `Content-Length` sizin için eklenir |
| `:body` | Boş | Gönderilecek gövde (baytlar) |
| `:timeout` | `30.0` | Bağlanmaktan vazgeçmeden önceki saniye |
| `:redirects` | `10` | İzlenecek en fazla yönlendirme sayısı. Fazlası `Err`'dir |
| `:ca-file` | Yok | Bir `https` karşı tarafının sertifikasının karşılaştırıldığı CA sertifikaları (PEM). Verilmezse sistemin |

Bir yönlendirme (301, 302, 303, 307, 308) `Location`'una izlenir. 303'ten sonra ve bir `POST`'a gelen 301 ya da 302'den
sonra sonraki istek gövdesiz bir `GET`'tir (tarayıcılardaki gibi). 307 ve 308 aynı yöntem ve gövdeyle devam eder.
`Location` bir URL, aynı sunucuda bir yol (`/new`) ya da geçerli yola göre bir yol (`b`) olabilir.

Gövde `Content-Length`'e göre ya da `Transfer-Encoding: chunked` biçiminde okunur. İkisi de olmayan bir yanıtta bağlantı
kapanana kadarki her şey gövdedir. `HEAD`'e verilen yanıtın ve 204 ile 304'ün gövdesi yoktur.

## 3. Sunucu

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler)` | `(string,int,(fn (Request) Response))→HttpError` | `host` ve `port` üzerinde dinler ve `http-serve-on` çağırır |
| `http-serve-on` | `(http-serve-on l handler)` | `(socket-listener,(fn (Request) Response))→HttpError` | `l` dinleyicisindeki her bağlantı için bir görev başlatır, bir istek okur ve `handler`'ın yanıtını geri gönderir |

İkisi de yalnızca `accept` başarısız olduğunda (örneğin dinleyici `close` ile kapatıldıktan sonra) nedeniyle birlikte
döner. Bir `https` sunucusu için `http-serve-on`'a bir `tls-listen` dinleyicisi verin. HTTP olmayan bir isteğe 400 ile
yanıt verilir. Yanıta `Content-Length` ve `Connection: close` eklenir.

## 4. `Request` ve `Response` metotları

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | `name` başlığının değeri. Adlar büyük-küçük harf gözetmeden karşılaştırılır. Birden fazlaysa ilki |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | UTF-8 olarak okunan gövde. UTF-8 değilse `None` |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | JSON olarak okunan gövde ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | `status`, onun olağan neden ifadesi ve `text/plain; charset=utf-8` gövdesi olarak `text` içeren bir yanıt |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | `application/json` gövdesi olarak `value` içeren bir yanıt |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Bir başlık ekler ve yanıtı döndürür |

Bir başlık satırı her bayt bir karakter olarak okunur (HTTP dilbilgisinin izin verdiği Latin-1). Bir değere ASCII
dışı karakter koymak için gönderen ve alan bir kodlamada anlaşmalıdır.
