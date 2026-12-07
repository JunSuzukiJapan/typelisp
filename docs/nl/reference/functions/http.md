<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

De typen en functies van `std::http`: een HTTP/1.1-client en -server. `https` wordt over TLS gesproken (`tls-connect`
in [Netwerk](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; keert alleen terug als luisteren mislukt
```

**Eén uitwisseling per verbinding.** Client en server sturen allebei `Connection: close` en sluiten de verbinding na
het antwoord. Keep-alive, HTTP/2 en compressie (`Content-Encoding`) worden niet behandeld.

**Wat wacht is de taak, niet de thread.** Wachten op verbinden, verzenden of ontvangen houdt alleen die taak aan (zoals
bij [Netwerk](network.md)). De server start één taak per verbinding.

## 1. Types

| Type | Betekenis |
|---|---|
| `Request` | Een verzoek. De velden zijn `method`, `target` (pad en query), `headers` (`Vector<#{string string}>`, in geschreven volgorde) en `body` (`Vector<int>`) |
| `Response` | Een antwoord. De velden zijn `status` (`int`), `reason`, `headers` en `body` (`Vector<int>`) |
| `HttpError` | De `Err` van een mislukte uitwisseling (geen verbinding, de andere kant stuurde iets dat geen HTTP is, te veel omleidingen, een verzoek dat niet verstuurd kan worden). Implementeert `Error` |

Een body bestaat uit bytes, en `Content-Length` is hun aantal. Om hem als string te lezen gebruik je `text`; als JSON,
`body-json`.

## 2. Client

| Naam | Vorm | Type | Beschrijving |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Stuurt een verzoek en geeft het antwoord terug |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Stuurt `text` als UTF-8 met `POST`. Standaard is `Content-Type` `text/plain; charset=utf-8` |

`url` begint met `http://` of `https://`. De sleutelwoorden van `http-request`:

| Sleutelwoord | Standaard | Betekenis |
|---|---|---|
| `:headers` | Geen | Toe te voegen headers. `Host`, `User-Agent`, `Connection` en `Content-Length` worden voor je toegevoegd |
| `:body` | Leeg | De te versturen body (bytes) |
| `:timeout` | `30.0` | Seconden voordat verbinden wordt opgegeven |
| `:redirects` | `10` | Het maximum aantal te volgen omleidingen. Daarboven een `Err` |
| `:ca-file` | Geen | De CA-certificaten (PEM) waartegen het certificaat van een `https`-tegenpartij wordt gecontroleerd. Zonder opgave die van het systeem |

Een omleiding (301, 302, 303, 307, 308) wordt naar haar `Location` gevolgd. Na een 303, en na een 301 of 302 op een
`POST`, is het volgende verzoek een `GET` zonder body (zoals browsers doen). 307 en 308 gaan door met dezelfde methode en
body. `Location` kan een URL zijn, een pad op dezelfde server (`/new`) of een pad relatief aan het huidige (`b`).

Als de oorsprong (schema, host, poort) van het omleidingsdoel verschilt van de oorspronkelijke, worden de
headers `Authorization`, `Cookie` en `Proxy-Authorization` weggelaten voordat het verder gaat. Een omleiding
van `https` naar `http` wordt niet gevolgd: die is een `Err`.

Een methode die geen token is, een headernaam die geen token is, of een stuurteken (bijvoorbeeld een
regeleinde) in een headerwaarde of in het pad van `url` laat het `Err` teruggeven zonder iets te versturen.
Een regeleinde in een waarde kan geen headers of verzoeken toevoegen.

Een body wordt gelezen volgens `Content-Length` of in de vorm `Transfer-Encoding: chunked`. Bij een antwoord met geen
van beide is alles tot het sluiten van de verbinding de body. Het antwoord op `HEAD`, en 204 en 304, hebben geen body.

## 3. Server

| Naam | Vorm | Type | Beschrijving |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Luistert op `host` en `port` en roept `http-serve-on` aan |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Start voor elke verbinding op de luisteraar `l` een taak, leest één verzoek en stuurt het antwoord van `handler` terug |

Trefwoorden:

| Sleutelwoord | Standaard | Betekenis |
|---|---|---|
| `:timeout` | `30.0` | Seconden tot het verzoek volledig binnen is, en seconden tot het antwoord volledig verstuurd is |
| `:max-header-bytes` | `65536` | Hoogste aantal bytes van de verzoekregel en de headers samen |
| `:max-body-bytes` | `10485760` | Hoogste aantal bytes van de body |

Beide keren alleen terug, met de reden, wanneer `accept` mislukt (bijvoorbeeld nadat de luisteraar met `close` is
gesloten). Voor een `https`-server geef je een luisteraar van `tls-listen` aan `http-serve-on`. Een verzoek dat geen HTTP
is, krijgt 400. Een antwoord krijgt `Content-Length` en `Connection: close`.

Een verzoek boven de grenzen wordt beantwoord zonder het aan `handler` te geven: 408 als het niet binnen
`timeout` seconden volledig binnen is, 431 als de verzoekregel en de headers `max-header-bytes` overschrijden,
413 als de body `max-body-bytes` overschrijdt. Een `Content-Length` boven de grens wordt meteen geweigerd; een
`chunked` body wordt tijdens het lezen geteld. Als het antwoord niet binnen `timeout` seconden volledig
verstuurd kan worden, wordt de verbinding gesloten.

Een antwoord van `handler` dat niet geschreven kan worden (een stuurteken in de reden of in een headerwaarde,
een headernaam die geen token is, een status die geen drie cijfers heeft) wordt niet verstuurd; de client
krijgt 500. De body zegt niet waarom. Andere verbindingen gaan door.

## 4. Methoden van `Request` en `Response`

| Naam | Vorm | Type | Beschrijving |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | De waarde van de header `name`. Namen worden vergeleken zonder op hoofdletters te letten. De eerste als er meerdere zijn |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | De body gelezen als UTF-8. `None` als hij geen UTF-8 is |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | De body gelezen als JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Een antwoord met `status`, de gebruikelijke reason phrase daarvan en `text` als body van type `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Een antwoord met `value` als body van type `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Voegt een header toe en geeft het antwoord terug |

Een headerregel wordt één byte per teken gelezen (Latin-1, wat de grammatica van HTTP toestaat). Voor tekens buiten
ASCII in een waarde moeten zender en ontvanger een codering afspreken.
