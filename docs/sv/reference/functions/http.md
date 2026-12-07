<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

Typerna och funktionerna i `std::http`: en HTTP/1.1-klient och -server. `https` talas över TLS (`tls-connect` i
[Nätverk](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; återvänder bara om lyssnandet misslyckas
```

**Ett utbyte per anslutning.** Både klienten och servern skickar `Connection: close` och stänger anslutningen efter
svaret. Keep-alive, HTTP/2 och komprimering (`Content-Encoding`) hanteras inte.

**Det som väntar är uppgiften, inte tråden.** Att vänta på att ansluta, skicka eller ta emot stoppar bara den uppgiften
(som i [Nätverk](network.md)). Servern startar en uppgift per anslutning.

## 1. Typer

| Typ | Betydelse |
|---|---|
| `Request` | En begäran. Fälten är `method`, `target` (sökväg och fråga), `headers` (`Vector<#{string string}>`, i skriven ordning) och `body` (`Vector<int>`) |
| `Response` | Ett svar. Fälten är `status` (`int`), `reason`, `headers` och `body` (`Vector<int>`) |
| `HttpError` | `Err` för ett utbyte som misslyckades (ingen anslutning, motparten skickade något som inte är HTTP, för många omdirigeringar, en begäran som inte går att skicka). Implementerar `Error` |

En kropp är byte, och `Content-Length` är deras antal. För att läsa den som sträng används `text`; som JSON,
`body-json`.

## 2. Klient

| Namn | Form | Typ | Beskrivning |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Skickar en begäran och returnerar svaret |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Skickar `text` som UTF-8 med `POST`. Standard för `Content-Type` är `text/plain; charset=utf-8` |

`url` börjar med `http://` eller `https://`. Nyckelorden i `http-request`:

| Nyckelord | Standard | Betydelse |
|---|---|---|
| `:headers` | Inga | Huvuden att lägga till. `Host`, `User-Agent`, `Connection` och `Content-Length` läggs till åt dig |
| `:body` | Tom | Kroppen att skicka (byte) |
| `:timeout` | `30.0` | Sekunder innan anslutningsförsöket ges upp |
| `:redirects` | `10` | Högsta antalet omdirigeringar att följa. Därutöver ett `Err` |
| `:ca-file` | Inga | CA-certifikaten (PEM) som en `https`-motparts certifikat kontrolleras mot. Utelämnat: systemets |

En omdirigering (301, 302, 303, 307, 308) följs till sitt `Location`. Efter en 303, och efter en 301 eller 302 på en
`POST`, är nästa begäran en `GET` utan kropp (som i webbläsare). 307 och 308 fortsätter med samma metod och kropp.
`Location` kan vara en URL, en sökväg på samma server (`/new`) eller en sökväg relativ till den aktuella (`b`).

När omdirigeringsmålets ursprung (schema, värd, port) skiljer sig från det ursprungliga tas huvudena
`Authorization`, `Cookie` och `Proxy-Authorization` bort innan det fortsätter. En omdirigering från `https`
till `http` följs inte: den är ett `Err`.

En metod som inte är en token, ett huvudnamn som inte är en token, eller ett styrtecken (till exempel en
radbrytning) i ett huvudvärde eller i sökvägen i `url` gör att `Err` returneras utan att något skickas. En
radbrytning i ett värde kan inte lägga till huvuden eller begäranden.

En kropp läses efter sin `Content-Length` eller i formen `Transfer-Encoding: chunked`. I ett svar med ingetdera är allt
fram till att anslutningen stängs kroppen. Svaret på `HEAD`, och 204 och 304, har ingen kropp.

## 3. Server

| Namn | Form | Typ | Beskrivning |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Lyssnar på `host` och `port` och anropar `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Startar en uppgift för varje anslutning på lyssnaren `l`, läser en begäran och skickar tillbaka svaret från `handler` |

Nyckelord:

| Nyckelord | Standard | Betydelse |
|---|---|---|
| `:timeout` | `30.0` | Sekunder tills begäran har kommit fram helt, och sekunder tills svaret har skickats helt |
| `:max-header-bytes` | `65536` | Största antal byte för begäranraden och huvudena tillsammans |
| `:max-body-bytes` | `10485760` | Största antal byte för kroppen |

Båda återvänder, med orsaken, bara när `accept` misslyckas (till exempel när lyssnaren har stängts med `close`). För en
`https`-server skickar man en lyssnare från `tls-listen` till `http-serve-on`. En begäran som inte är HTTP besvaras med
400. Ett svar får `Content-Length` och `Connection: close`.

En begäran över gränserna besvaras utan att lämnas till `handler`: 408 om den inte har kommit fram helt inom
`timeout` sekunder, 431 om begäranraden och huvudena överskrider `max-header-bytes`, 413 om kroppen
överskrider `max-body-bytes`. En `Content-Length` över gränsen avvisas direkt; en `chunked` kropp räknas
medan den läses. Om svaret inte kan skickas helt inom `timeout` sekunder stängs anslutningen.

Ett svar från `handler` som inte går att skriva (ett styrtecken i orsaksfrasen eller i ett huvudvärde, ett
huvudnamn som inte är en token, en status som inte har tre siffror) skickas inte; klienten får 500. Kroppen
säger inte varför. Andra anslutningar fortsätter.

## 4. Metoder för `Request` och `Response`

| Namn | Form | Typ | Beskrivning |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | Värdet av huvudet `name`. Namn jämförs utan hänsyn till skiftläge. Det första om det finns flera |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Kroppen läst som UTF-8. `None` om den inte är UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Kroppen läst som JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Ett svar med `status`, dess vanliga orsaksfras och `text` som kropp av typen `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Ett svar med `value` som kropp av typen `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Lägger till ett huvud och returnerar svaret |

En huvudrad läses en byte per tecken (Latin-1, vilket HTTP:s grammatik tillåter). För tecken utanför ASCII i ett värde
måste sändare och mottagare komma överens om en kodning.
