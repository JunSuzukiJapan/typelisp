<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

Typy i funkcje `std::http`: klient i serwer HTTP/1.1. `https` działa przez TLS (`tls-connect` w [Sieci](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; wraca tylko, gdy nasłuch się nie powiedzie
```

**Jedna wymiana na połączenie.** Klient i serwer wysyłają `Connection: close` i zamykają połączenie po odpowiedzi.
Keep-alive, HTTP/2 i kompresja (`Content-Encoding`) nie są obsługiwane.

**Czeka zadanie, nie wątek.** Czekanie na połączenie, wysłanie lub odbiór zatrzymuje tylko to zadanie (jak w
[Sieci](network.md)). Serwer uruchamia jedno zadanie na połączenie.

## 1. Typy

| Typ | Znaczenie |
|---|---|
| `Request` | Żądanie. Pola to `method`, `target` (ścieżka i zapytanie), `headers` (`Vector<#{string string}>`, w kolejności zapisu) i `body` (`Vector<int>`) |
| `Response` | Odpowiedź. Pola to `status` (`int`), `reason`, `headers` i `body` (`Vector<int>`) |
| `HttpError` | `Err` wymiany, która się nie powiodła (brak połączenia, druga strona wysłała coś, co nie jest HTTP, za dużo przekierowań, żądanie, którego nie da się wysłać). Implementuje `Error` |

Treść to bajty, a `Content-Length` to ich liczba. Aby czytać ją jako napis, użyj `text`; jako JSON — `body-json`.

## 2. Klient

| Nazwa | Forma | Typ | Opis |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Wysyła żądanie i zwraca odpowiedź |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Wysyła `text` w UTF-8 metodą `POST`. Domyślny `Content-Type` to `text/plain; charset=utf-8` |

`url` zaczyna się od `http://` lub `https://`. Słowa kluczowe `http-request`:

| Słowo kluczowe | Domyślnie | Znaczenie |
|---|---|---|
| `:headers` | Brak | Nagłówki do dodania. `Host`, `User-Agent`, `Connection` i `Content-Length` dodawane są automatycznie |
| `:body` | Pusta | Treść do wysłania (bajty) |
| `:timeout` | `30.0` | Sekundy do rezygnacji z łączenia |
| `:redirects` | `10` | Maksymalna liczba przekierowań. Powyżej — `Err` |
| `:ca-file` | Brak | Certyfikaty CA (PEM), względem których sprawdzany jest certyfikat strony `https`. Gdy pominięte — systemowe |

Przekierowanie (301, 302, 303, 307, 308) jest śledzone do jego `Location`. Po 303 oraz po 301 lub 302 na `POST` kolejne
żądanie to `GET` bez treści (jak w przeglądarkach). 307 i 308 kontynuują z tą samą metodą i treścią. `Location` może
być adresem URL, ścieżką na tym samym serwerze (`/new`) lub ścieżką względną wobec bieżącej (`b`).

Gdy pochodzenie (schemat, host, port) celu przekierowania różni się od pierwotnego, nagłówki
`Authorization`, `Cookie` i `Proxy-Authorization` są usuwane przed kontynuacją. Przekierowanie z `https` na
`http` nie jest wykonywane: jest to `Err`.

Metoda, która nie jest tokenem, nazwa nagłówka, która nie jest tokenem, lub znak sterujący (na przykład
koniec wiersza) w wartości nagłówka albo w ścieżce `url` powodują zwrócenie `Err` bez wysłania czegokolwiek.
Koniec wiersza w wartości nie może dopisać nagłówków ani żądań.

Treść czytana jest według `Content-Length` albo w postaci `Transfer-Encoding: chunked`. W odpowiedzi bez żadnego z nich
treścią jest wszystko do zamknięcia połączenia. Odpowiedź na `HEAD` oraz 204 i 304 nie mają treści.

## 3. Serwer

| Nazwa | Forma | Typ | Opis |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Nasłuchuje na `host` i `port` i wywołuje `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Uruchamia zadanie dla każdego połączenia na nasłuchu `l`, czyta jedno żądanie i odsyła odpowiedź `handler` |

Słowa kluczowe:

| Słowo kluczowe | Domyślnie | Znaczenie |
|---|---|---|
| `:timeout` | `30.0` | Sekundy na nadejście całego żądania i sekundy na wysłanie całej odpowiedzi |
| `:max-header-bytes` | `65536` | Największa liczba bajtów wiersza żądania i nagłówków razem |
| `:max-body-bytes` | `10485760` | Największa liczba bajtów treści |

Obie wracają, z przyczyną, tylko gdy `accept` się nie powiedzie (na przykład po zamknięciu nasłuchu przez `close`). Dla
serwera `https` przekaż nasłuch z `tls-listen` do `http-serve-on`. Na żądanie, które nie jest HTTP, odpowiedź to 400.
Odpowiedź dostaje `Content-Length` i `Connection: close`.

Żądanie przekraczające limity dostaje odpowiedź bez przekazania go `handler`: 408, jeśli nie nadeszło w
całości w ciągu `timeout` sekund, 431, jeśli wiersz żądania i nagłówki przekraczają `max-header-bytes`, 413,
jeśli treść przekracza `max-body-bytes`. `Content-Length` powyżej limitu jest odrzucane od razu; treść
`chunked` jest liczona podczas czytania. Jeśli odpowiedzi nie da się wysłać w całości w ciągu `timeout`
sekund, połączenie jest zamykane.

Odpowiedź zwrócona przez `handler`, której nie da się zapisać (znak sterujący we frazie przyczyny lub w
wartości nagłówka, nazwa nagłówka niebędąca tokenem, status, który nie ma trzech cyfr), nie jest wysyłana;
klient dostaje 500. Treść nie podaje przyczyny. Pozostałe połączenia działają dalej.

## 4. Metody `Request` i `Response`

| Nazwa | Forma | Typ | Opis |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | Wartość nagłówka `name`. Nazwy porównywane są bez względu na wielkość liter. Pierwszy, jeśli jest ich kilka |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Treść odczytana jako UTF-8. `None`, jeśli to nie UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Treść odczytana jako JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Odpowiedź z `status`, jego zwykłą frazą przyczyny i `text` jako treścią `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Odpowiedź z `value` jako treścią `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Dodaje nagłówek i zwraca odpowiedź |

Wiersz nagłówka czytany jest bajt na znak (Latin-1, na co pozwala gramatyka HTTP). Aby umieścić w wartości znaki spoza
ASCII, nadawca i odbiorca muszą uzgodnić kodowanie.
