<!-- translated-from: docs/ja/reference/functions/http.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# HTTP

I tipi e le funzioni di `std::http`: un client e un server HTTP/1.1. `https` passa su TLS (`tls-connect` in
[Rete](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; ritorna solo se l'ascolto fallisce
```

**Uno scambio per connessione.** Client e server inviano entrambi `Connection: close` e chiudono la connessione dopo
la risposta. Keep-alive, HTTP/2 e compressione (`Content-Encoding`) non sono gestiti.

**Ad aspettare è il task, non il thread.** L'attesa di connessione, invio o ricezione ferma solo quel task (come in
[Rete](network.md)). Il server avvia un task per connessione.

## 1. Tipi

| Tipo | Significato |
|---|---|
| `Request` | Una richiesta. I campi sono `method`, `target` (percorso e query), `headers` (`Vector<#{string string}>`, nell'ordine scritto) e `body` (`Vector<int>`) |
| `Response` | Una risposta. I campi sono `status` (`int`), `reason`, `headers` e `body` (`Vector<int>`) |
| `HttpError` | L'`Err` quando uno scambio fallisce (connessione impossibile, l'altra parte ha inviato qualcosa che non è HTTP, troppi reindirizzamenti). Implementa `Error` |

Un corpo è fatto di byte, e `Content-Length` ne è il numero. Per leggerlo come stringa si usa `text`; come JSON,
`body-json`.

## 2. Client

| Nome | Forma | Tipo | Descrizione |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Invia una richiesta e restituisce la risposta |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Invia `text` in UTF-8 con `POST`. Il `Content-Type` predefinito è `text/plain; charset=utf-8` |

`url` inizia con `http://` o `https://`. Le parole chiave di `http-request`:

| Parola chiave | Predefinito | Significato |
|---|---|---|
| `:headers` | Nessuno | Intestazioni da aggiungere. `Host`, `User-Agent`, `Connection` e `Content-Length` vengono aggiunte da sé |
| `:body` | Vuoto | Il corpo da inviare (byte) |
| `:timeout` | `30.0` | Secondi prima di rinunciare a connettersi |
| `:redirects` | `10` | Il massimo di reindirizzamenti da seguire. Oltre, un `Err` |
| `:ca-file` | Nessuno | I certificati CA (PEM) con cui si verifica il certificato di un'altra parte `https`. Se omesso, quelli del sistema |

Un reindirizzamento (301, 302, 303, 307, 308) si segue fino al suo `Location`. Dopo un 303, e dopo un 301 o 302 a un
`POST`, la richiesta seguente è un `GET` senza corpo (come nei browser). 307 e 308 proseguono con lo stesso metodo e
corpo. `Location` può essere un URL, un percorso sullo stesso server (`/new`) o un percorso relativo a quello attuale (`b`).

Un corpo si legge secondo il suo `Content-Length` o nella forma `Transfer-Encoding: chunked`. In una risposta senza
nessuno dei due, tutto fino alla chiusura della connessione è il corpo. La risposta a `HEAD`, e 204 e 304, non hanno corpo.

## 3. Server

| Nome | Forma | Tipo | Descrizione |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler)` | `(string,int,(fn (Request) Response))→HttpError` | Si mette in ascolto su `host` e `port` e chiama `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler)` | `(socket-listener,(fn (Request) Response))→HttpError` | Avvia un task per ogni connessione sull'ascoltatore `l`, legge una richiesta e restituisce la risposta di `handler` |

Entrambe ritornano, con il motivo, solo quando `accept` fallisce (per esempio dopo aver chiuso l'ascoltatore con
`close`). Per un server `https` si passa a `http-serve-on` un ascoltatore di `tls-listen`. A una richiesta che non è HTTP
si risponde 400. Una risposta riceve `Content-Length` e `Connection: close`.

## 4. Metodi di `Request` e `Response`

| Nome | Forma | Tipo | Descrizione |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | Il valore dell'intestazione `name`. I nomi si confrontano senza distinguere maiuscole e minuscole. La prima se ce ne sono più |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Il corpo letto come UTF-8. `None` se non è UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Il corpo letto come JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Una risposta con `status`, la sua frase di motivo consueta e `text` come corpo `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Una risposta con `value` come corpo `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Aggiunge un'intestazione e restituisce la risposta |

Una riga d'intestazione si legge un byte per carattere (Latin-1, come consente la grammatica di HTTP). Per mettere
caratteri fuori da ASCII in un valore, mittente e destinatario devono accordarsi su una codifica.
