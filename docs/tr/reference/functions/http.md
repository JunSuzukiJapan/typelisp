<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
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
| `HttpError` | Başarısız bir alışverişin `Err`'i (bağlantı yok, karşı taraf HTTP olmayan bir şey gönderdi, çok fazla yönlendirme, gönderilemeyen bir istek). `Error`'u uygular |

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

Yönlendirme hedefinin kökeni (şema, ana bilgisayar, port) asıl kökenden farklıysa `Authorization`, `Cookie` ve
`Proxy-Authorization` başlıkları çıkarılarak devam edilir. `https`'ten `http`'ye yönlendirme izlenmez: bu bir
`Err`'dir.

Belirteç olmayan bir yöntem, belirteç olmayan bir başlık adı veya bir başlık değerinde ya da `url`'nin
yolunda bir denetim karakteri (örneğin satır sonu) varsa hiçbir şey gönderilmeden `Err` döner. Bir değerdeki
satır sonu başlık ya da istek ekleyemez.

Gövde `Content-Length`'e göre ya da `Transfer-Encoding: chunked` biçiminde okunur. İkisi de olmayan bir yanıtta bağlantı
kapanana kadarki her şey gövdedir. `HEAD`'e verilen yanıtın ve 204 ile 304'ün gövdesi yoktur.

## 3. Sunucu

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | `host` ve `port` üzerinde dinler ve `http-serve-on` çağırır |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | `l` dinleyicisindeki her bağlantı için bir görev başlatır, bir istek okur ve `handler`'ın yanıtını geri gönderir |

Anahtar sözcükler:

| Anahtar sözcük | Varsayılan | Anlam |
|---|---|---|
| `:timeout` | `30.0` | İsteğin tamamen gelmesi için saniye, yanıtın tamamen gönderilmesi için saniye |
| `:max-header-bytes` | `65536` | İstek satırı ve başlıkların birlikte en fazla bayt sayısı |
| `:max-body-bytes` | `10485760` | Gövdenin en fazla bayt sayısı |

İkisi de yalnızca `accept` başarısız olduğunda (örneğin dinleyici `close` ile kapatıldıktan sonra) nedeniyle birlikte
döner. Bir `https` sunucusu için `http-serve-on`'a bir `tls-listen` dinleyicisi verin. HTTP olmayan bir isteğe 400 ile
yanıt verilir. Yanıta `Content-Length` ve `Connection: close` eklenir.

Sınırları aşan bir istek `handler`'a verilmeden yanıtlanır: `timeout` saniye içinde tamamen gelmediyse 408,
istek satırı ve başlıklar `max-header-bytes`'ı aşarsa 431, gövde `max-body-bytes`'ı aşarsa 413. Sınırın
üstündeki bir `Content-Length` hemen reddedilir; `chunked` gövde okunurken sayılır. Yanıt `timeout` saniye
içinde tamamen gönderilemezse bağlantı kapatılır.

`handler`'ın döndürdüğü, yazılamayan bir yanıt (gerekçe ifadesinde ya da bir başlık değerinde denetim
karakteri, belirteç olmayan bir başlık adı, üç basamaklı olmayan bir durum) gönderilmez; istemciye 500 ile
yanıt verilir. Gövde nedenini söylemez. Diğer bağlantılar sürer.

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
