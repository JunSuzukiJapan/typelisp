<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

Типы и функции `std::http`: клиент и сервер HTTP/1.1. `https` работает поверх TLS (`tls-connect` в
[Сети](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; возвращается, только если не удалось слушать
```

**Один обмен на соединение.** И клиент, и сервер отправляют `Connection: close` и закрывают соединение после ответа.
Keep-alive, HTTP/2 и сжатие (`Content-Encoding`) не поддерживаются.

**Ждёт задача, а не поток.** Ожидание соединения, отправки или приёма останавливает только эту задачу (как в
[Сети](network.md)). Сервер запускает по задаче на соединение.

## 1. Типы

| Тип | Смысл |
|---|---|
| `Request` | Запрос. Поля: `method`, `target` (путь и запрос), `headers` (`Vector<#{string string}>`, в порядке записи) и `body` (`Vector<int>`) |
| `Response` | Ответ. Поля: `status` (`int`), `reason`, `headers` и `body` (`Vector<int>`) |
| `HttpError` | `Err` неудавшегося обмена (нет соединения, другая сторона прислала не HTTP, слишком много перенаправлений, запрос, который нельзя отправить). Реализует `Error` |

Тело — это байты, а `Content-Length` — их число. Чтобы прочитать его как строку, используйте `text`; как JSON —
`body-json`.

## 2. Клиент

| Имя | Форма | Тип | Описание |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Отправляет запрос и возвращает ответ |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Отправляет `text` в UTF-8 методом `POST`. `Content-Type` по умолчанию — `text/plain; charset=utf-8` |

`url` начинается с `http://` или `https://`. Ключевые слова `http-request`:

| Ключевое слово | По умолчанию | Значение |
|---|---|---|
| `:headers` | Нет | Добавляемые заголовки. `Host`, `User-Agent`, `Connection` и `Content-Length` добавляются автоматически |
| `:body` | Пусто | Отправляемое тело (байты) |
| `:timeout` | `30.0` | Секунды до отказа от соединения |
| `:redirects` | `10` | Наибольшее число перенаправлений. Сверх него — `Err` |
| `:ca-file` | Нет | Сертификаты УЦ (PEM), по которым проверяется сертификат стороны `https`. Если не указано — системные |

Перенаправление (301, 302, 303, 307, 308) отслеживается до его `Location`. После 303, а также после 301 или 302 на
`POST` следующий запрос — `GET` без тела (как в браузерах). 307 и 308 продолжают с тем же методом и телом. `Location`
может быть URL, путём на том же сервере (`/new`) или путём относительно текущего (`b`).

Если источник (схема, хост, порт) цели перенаправления отличается от исходного, заголовки `Authorization`,
`Cookie` и `Proxy-Authorization` убираются перед продолжением. Перенаправление с `https` на `http` не
выполняется: это `Err`.

Если метод не является токеном, имя заголовка не является токеном или в значении заголовка либо в пути `url`
есть управляющий символ (например, перевод строки), возвращается `Err` и ничего не отправляется. Перевод строки
в значении не может добавить заголовки или запросы.

Тело читается по `Content-Length` или в форме `Transfer-Encoding: chunked`. В ответе без того и другого телом считается
всё до закрытия соединения. У ответа на `HEAD`, а также у 204 и 304 тела нет.

## 3. Сервер

| Имя | Форма | Тип | Описание |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Слушает на `host` и `port` и вызывает `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Запускает задачу на каждое соединение слушателя `l`, читает один запрос и отправляет ответ `handler` |

Ключевые слова:

| Ключевое слово | По умолчанию | Значение |
|---|---|---|
| `:timeout` | `30.0` | Секунды на то, чтобы запрос пришёл целиком, и секунды на то, чтобы ответ был отправлен целиком |
| `:max-header-bytes` | `65536` | Наибольшее число байтов строки запроса и заголовков вместе |
| `:max-body-bytes` | `10485760` | Наибольшее число байтов тела |

Обе возвращаются, с причиной, только когда `accept` не удаётся (например, после закрытия слушателя через `close`). Для
сервера `https` передайте в `http-serve-on` слушателя из `tls-listen`. На запрос, который не является HTTP, отвечают 400.
Ответ получает `Content-Length` и `Connection: close`.

На запрос сверх ограничений отвечают, не передавая его `handler`: 408, если он не пришёл целиком за `timeout`
секунд, 431, если строка запроса и заголовки превышают `max-header-bytes`, 413, если тело превышает
`max-body-bytes`. `Content-Length` сверх ограничения отклоняется сразу; тело `chunked` считается по мере
чтения. Если ответ нельзя отправить целиком за `timeout` секунд, соединение закрывается.

Ответ, возвращённый `handler`, который нельзя записать (управляющий символ в поясняющей фразе или значении
заголовка, имя заголовка, не являющееся токеном, код состояния не из трёх цифр), не отправляется; клиенту
отвечают 500. Причина в теле не указывается. Остальные соединения продолжают работать.

## 4. Методы `Request` и `Response`

| Имя | Форма | Тип | Описание |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | Значение заголовка `name`. Имена сравниваются без учёта регистра. Первое, если их несколько |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Тело, прочитанное как UTF-8. `None`, если это не UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Тело, прочитанное как JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Ответ со `status`, его обычной фразой причины и `text` в качестве тела `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Ответ с `value` в качестве тела `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Добавляет заголовок и возвращает ответ |

Строка заголовка читается по байту на символ (Latin-1, что допускает грамматика HTTP). Чтобы поместить в значение
символы вне ASCII, отправителю и получателю нужно договориться о кодировке.
