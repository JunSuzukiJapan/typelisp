<!-- translated-from: docs/ja/reference/functions/http.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# HTTP

Типи й функції `std::http`: клієнт і сервер HTTP/1.1. `https` працює поверх TLS (`tls-connect` у
[Мережі](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; повертається, лише якщо не вдалося слухати
```

**Один обмін на з'єднання.** І клієнт, і сервер надсилають `Connection: close` і закривають з'єднання після відповіді.
Keep-alive, HTTP/2 і стиснення (`Content-Encoding`) не підтримуються.

**Чекає задача, а не потік.** Очікування з'єднання, надсилання чи отримання зупиняє лише цю задачу (як у
[Мережі](network.md)). Сервер запускає по задачі на з'єднання.

## 1. Типи

| Тип | Значення |
|---|---|
| `Request` | Запит. Поля: `method`, `target` (шлях і запит), `headers` (`Vector<#{string string}>`, у порядку запису) і `body` (`Vector<int>`) |
| `Response` | Відповідь. Поля: `status` (`int`), `reason`, `headers` і `body` (`Vector<int>`) |
| `HttpError` | `Err`, коли обмін не вдався (немає з'єднання, інша сторона надіслала не HTTP, забагато перенаправлень). Реалізує `Error` |

Тіло — це байти, а `Content-Length` — їх кількість. Щоб прочитати його як рядок, використовуйте `text`; як JSON —
`body-json`.

## 2. Клієнт

| Назва | Форма | Тип | Опис |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Надсилає запит і повертає відповідь |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Надсилає `text` в UTF-8 методом `POST`. Типовий `Content-Type` — `text/plain; charset=utf-8` |

`url` починається з `http://` або `https://`. Ключові слова `http-request`:

| Ключове слово | Типово | Значення |
|---|---|---|
| `:headers` | Немає | Заголовки, які треба додати. `Host`, `User-Agent`, `Connection` і `Content-Length` додаються самі |
| `:body` | Порожньо | Тіло для надсилання (байти) |
| `:timeout` | `30.0` | Секунди до відмови від з'єднання |
| `:redirects` | `10` | Найбільша кількість перенаправлень. Понад неї — `Err` |
| `:ca-file` | Немає | Сертифікати ЦС (PEM), за якими перевіряється сертифікат сторони `https`. Якщо не вказано — системні |

Перенаправлення (301, 302, 303, 307, 308) відстежується до його `Location`. Після 303, а також після 301 або 302 на
`POST` наступний запит — `GET` без тіла (як у браузерах). 307 і 308 продовжують з тим самим методом і тілом. `Location`
може бути URL, шляхом на тому самому сервері (`/new`) або шляхом відносно поточного (`b`).

Тіло читається за `Content-Length` або у формі `Transfer-Encoding: chunked`. У відповіді без жодного з них тілом є все
до закриття з'єднання. Відповідь на `HEAD`, а також 204 і 304 не мають тіла.

## 3. Сервер

| Назва | Форма | Тип | Опис |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler)` | `(string,int,(fn (Request) Response))→HttpError` | Слухає на `host` і `port` і викликає `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler)` | `(socket-listener,(fn (Request) Response))→HttpError` | Запускає задачу на кожне з'єднання слухача `l`, читає один запит і надсилає відповідь `handler` |

Обидві повертаються, з причиною, лише коли `accept` не вдається (наприклад, після закриття слухача через `close`). Для
сервера `https` передайте в `http-serve-on` слухача з `tls-listen`. На запит, що не є HTTP, відповідають 400.
Відповідь отримує `Content-Length` і `Connection: close`.

## 4. Методи `Request` і `Response`

| Назва | Форма | Тип | Опис |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | Значення заголовка `name`. Імена порівнюються без урахування регістру. Перше, якщо їх кілька |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Тіло, прочитане як UTF-8. `None`, якщо це не UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Тіло, прочитане як JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Відповідь зі `status`, його звичайною фразою причини й `text` як тілом `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Відповідь із `value` як тілом `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Додає заголовок і повертає відповідь |

Рядок заголовка читається по байту на символ (Latin-1, що допускає граматика HTTP). Щоб помістити в значення символи
поза ASCII, відправник і отримувач мають домовитися про кодування.
