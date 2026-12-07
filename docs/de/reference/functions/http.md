<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

Die Typen und Funktionen von `std::http`: ein HTTP/1.1-Client und -Server. `https` wird über TLS gesprochen
(`tls-connect` in [Netzwerk](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; kehrt nur zurück, wenn das Lauschen fehlschlägt
```

**Ein Austausch pro Verbindung.** Client und Server senden beide `Connection: close` und schließen die Verbindung
nach der Antwort. Keep-Alive, HTTP/2 und Komprimierung (`Content-Encoding`) werden nicht behandelt.

**Es wartet die Task, nicht der Thread.** Das Warten auf Verbindungsaufbau, Senden oder Empfangen hält nur diese
Task an (wie bei [Netzwerk](network.md)). Der Server startet eine Task pro Verbindung.

## 1. Typen

| Typ | Bedeutung |
|---|---|
| `Request` | Eine Anfrage. Ihre Felder sind `method`, `target` (Pfad und Query), `headers` (`Vector<#{string string}>`, in geschriebener Reihenfolge) und `body` (`Vector<int>`) |
| `Response` | Eine Antwort. Ihre Felder sind `status` (`int`), `reason`, `headers` und `body` (`Vector<int>`) |
| `HttpError` | Das `Err` eines fehlgeschlagenen Austauschs (keine Verbindung, die Gegenseite hat etwas geschickt, das kein HTTP ist, zu viele Weiterleitungen, eine Anfrage, die sich nicht senden lässt). Implementiert `Error` |

Ein Body sind Bytes, und `Content-Length` ist ihre Anzahl. Als Zeichenkette liest man ihn mit `text`, als JSON mit
`body-json`.

## 2. Client

| Name | Form | Typ | Beschreibung |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Sendet eine Anfrage und gibt die Antwort zurück |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Sendet `text` als UTF-8 per `POST`. Standard für `Content-Type` ist `text/plain; charset=utf-8` |

`url` beginnt mit `http://` oder `https://`. Die Schlüsselwörter von `http-request`:

| Schlüsselwort | Standard | Bedeutung |
|---|---|---|
| `:headers` | Keine | Zusätzliche Header. `Host`, `User-Agent`, `Connection` und `Content-Length` werden selbst gesetzt |
| `:body` | Leer | Der zu sendende Body (Bytes) |
| `:timeout` | `30.0` | Sekunden, bis der Verbindungsaufbau aufgegeben wird |
| `:redirects` | `10` | Höchstzahl der verfolgten Weiterleitungen. Darüber hinaus ein `Err` |
| `:ca-file` | Keine | Die CA-Zertifikate (PEM), gegen die das Zertifikat einer `https`-Gegenseite geprüft wird. Ohne Angabe die des Systems |

Eine Weiterleitung (301, 302, 303, 307, 308) wird zu ihrem `Location` verfolgt. Nach 303 und nach 301 oder 302 auf ein
`POST` folgt ein `GET` ohne Body (wie in Browsern). 307 und 308 setzen mit derselben Methode und demselben Body fort.
`Location` kann eine URL sein, ein Pfad auf demselben Server (`/new`) oder ein relativer Pfad zum aktuellen (`b`).

Unterscheidet sich der Ursprung (Schema, Host, Port) des Weiterleitungsziels vom ursprünglichen, werden die
Header `Authorization`, `Cookie` und `Proxy-Authorization` vor dem Weitermachen entfernt. Einer Weiterleitung
von `https` nach `http` wird nicht gefolgt: sie ist ein `Err`.

Ist die Methode kein Token, ein Header-Name kein Token oder steht ein Steuerzeichen (etwa ein
Zeilenumbruch) in einem Header-Wert oder im Pfad von `url`, wird nichts gesendet und `Err` zurückgegeben. Ein
Zeilenumbruch in einem Wert kann keine Header oder Anfragen anhängen.

Ein Body wird nach `Content-Length` oder in der Form `Transfer-Encoding: chunked` gelesen. Bei einer Antwort mit
keinem von beiden ist alles bis zum Schließen der Verbindung der Body. Antworten auf `HEAD` sowie 204 und 304 haben
keinen Body.

## 3. Server

| Name | Form | Typ | Beschreibung |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Lauscht auf `host` und `port` und ruft `http-serve-on` auf |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Startet für jede Verbindung am Listener `l` eine Task, liest eine Anfrage und sendet die Antwort von `handler` zurück |

Schlüsselwörter:

| Schlüsselwort | Standard | Bedeutung |
|---|---|---|
| `:timeout` | `30.0` | Sekunden, bis die Anfrage vollständig angekommen ist, und Sekunden, bis die Antwort vollständig gesendet ist |
| `:max-header-bytes` | `65536` | Höchstzahl der Bytes von Anfragezeile und Headern zusammen |
| `:max-body-bytes` | `10485760` | Höchstzahl der Bytes des Rumpfs |

Beide kehren nur mit dem Grund zurück, wenn `accept` fehlschlägt (etwa nachdem der Listener mit `close` geschlossen
wurde). Für einen `https`-Server übergibt man einen `tls-listen`-Listener an `http-serve-on`. Eine Anfrage, die kein
HTTP ist, wird mit 400 beantwortet. Eine Antwort erhält `Content-Length` und `Connection: close`.

Eine Anfrage über den Grenzen wird beantwortet, ohne sie `handler` zu übergeben: 408, wenn sie nicht
innerhalb von `timeout` Sekunden vollständig angekommen ist, 431, wenn Anfragezeile und Header
`max-header-bytes` überschreiten, 413, wenn der Rumpf `max-body-bytes` überschreitet. Eine `Content-Length`
über der Grenze wird sofort abgelehnt; ein `chunked`-Rumpf wird beim Lesen gezählt. Lässt sich die Antwort
nicht innerhalb von `timeout` Sekunden vollständig senden, wird die Verbindung geschlossen.

Eine von `handler` zurückgegebene Antwort, die sich nicht schreiben lässt (ein Steuerzeichen im Grundtext
oder in einem Header-Wert, ein Header-Name, der kein Token ist, ein Status, der nicht dreistellig ist), wird
nicht gesendet; der Client erhält 500. Der Rumpf nennt den Grund nicht. Andere Verbindungen laufen weiter.

## 4. Methoden von `Request` und `Response`

| Name | Form | Typ | Beschreibung |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | Der Wert des Headers `name`. Namen werden ohne Rücksicht auf Groß- und Kleinschreibung verglichen. Bei mehreren der erste |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Der Body als UTF-8 gelesen. `None`, wenn er kein UTF-8 ist |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Der Body als JSON gelesen ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Eine Antwort mit `status`, dessen üblicher Reason-Phrase und `text` als Body vom Typ `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Eine Antwort mit `value` als Body vom Typ `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Fügt einen Header hinzu und gibt die Antwort zurück |

Eine Header-Zeile wird ein Byte pro Zeichen gelesen (Latin-1, wie die Grammatik von HTTP es erlaubt). Für Zeichen
außerhalb von ASCII in einem Wert müssen Sender und Empfänger eine Kodierung vereinbaren.
