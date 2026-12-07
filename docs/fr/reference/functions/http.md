<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

Les types et fonctions de `std::http` : un client et un serveur HTTP/1.1. `https` passe par TLS (`tls-connect` dans
[Réseau](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; ne revient que si l'écoute échoue
```

**Un échange par connexion.** Le client comme le serveur envoient `Connection: close` et ferment la connexion après la
réponse. Le keep-alive, HTTP/2 et la compression (`Content-Encoding`) ne sont pas pris en charge.

**C'est la tâche qui attend, pas le fil d'exécution.** Attendre une connexion, un envoi ou une réception n'arrête que
cette tâche (comme dans [Réseau](network.md)). Le serveur lance une tâche par connexion.

## 1. Types

| Type | Signification |
|---|---|
| `Request` | Une requête. Ses champs sont `method`, `target` (chemin et requête), `headers` (`Vector<#{string string}>`, dans l'ordre écrit) et `body` (`Vector<int>`) |
| `Response` | Une réponse. Ses champs sont `status` (`int`), `reason`, `headers` et `body` (`Vector<int>`) |
| `HttpError` | Le `Err` d'un échange qui a échoué (pas de connexion, l'autre côté a envoyé autre chose que du HTTP, trop de redirections, une requête impossible à envoyer). Implémente `Error` |

Un corps est fait d'octets, et `Content-Length` en est le nombre. Pour le lire en chaîne, utilisez `text` ; en JSON,
`body-json`.

## 2. Client

| Nom | Forme | Type | Description |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Envoie une requête et renvoie la réponse |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Envoie `text` en UTF-8 par `POST`. Le `Content-Type` par défaut est `text/plain; charset=utf-8` |

`url` commence par `http://` ou `https://`. Les mots-clés de `http-request` :

| Mot-clé | Défaut | Sens |
|---|---|---|
| `:headers` | Aucun | En-têtes à ajouter. `Host`, `User-Agent`, `Connection` et `Content-Length` sont ajoutés pour vous |
| `:body` | Vide | Le corps à envoyer (octets) |
| `:timeout` | `30.0` | Secondes avant d'abandonner la connexion |
| `:redirects` | `10` | Le nombre maximal de redirections suivies. Au-delà, un `Err` |
| `:ca-file` | Aucun | Les certificats d'AC (PEM) contre lesquels le certificat d'un pair `https` est vérifié. Si omis, ceux du système |

Une redirection (301, 302, 303, 307, 308) est suivie vers son `Location`. Après un 303, et après un 301 ou 302 en
réponse à un `POST`, la requête suivante est un `GET` sans corps (comme dans les navigateurs). 307 et 308 continuent
avec la même méthode et le même corps. `Location` peut être une URL, un chemin sur le même serveur (`/new`) ou un
chemin relatif au chemin courant (`b`).

Quand l'origine (schéma, hôte, port) de la cible de la redirection diffère de l'origine de départ, les
en-têtes `Authorization`, `Cookie` et `Proxy-Authorization` sont retirés avant de continuer. Une redirection de
`https` vers `http` n'est pas suivie : c'est un `Err`.

Une méthode qui n'est pas un token, un nom d'en-tête qui n'est pas un token, ou un caractère de contrôle (un
saut de ligne, par exemple) dans une valeur d'en-tête ou dans le chemin de `url` fait renvoyer `Err` sans rien
envoyer. Un saut de ligne dans une valeur ne peut pas ajouter d'en-têtes ni de requêtes.

Un corps est lu selon son `Content-Length` ou sous la forme `Transfer-Encoding: chunked`. Pour une réponse sans l'un
ni l'autre, tout jusqu'à la fermeture de la connexion est le corps. La réponse à `HEAD`, ainsi que 204 et 304, n'ont pas
de corps.

## 3. Serveur

| Nom | Forme | Type | Description |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Écoute sur `host` et `port` et appelle `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Lance une tâche pour chaque connexion sur l'écouteur `l`, lit une requête et renvoie la réponse de `handler` |

Mots-clés :

| Mot-clé | Défaut | Sens |
|---|---|---|
| `:timeout` | `30.0` | Secondes pour que la requête arrive en entier, et secondes pour envoyer la réponse en entier |
| `:max-header-bytes` | `65536` | Nombre maximal d'octets de la ligne de requête et des en-têtes réunis |
| `:max-body-bytes` | `10485760` | Nombre maximal d'octets du corps |

Les deux ne reviennent, avec la raison, que quand `accept` échoue (par exemple une fois l'écouteur fermé par `close`).
Pour un serveur `https`, passez un écouteur `tls-listen` à `http-serve-on`. Une requête qui n'est pas du HTTP reçoit
une réponse 400. Une réponse reçoit `Content-Length` et `Connection: close`.

Une requête qui dépasse les limites reçoit une réponse sans être confiée à `handler` : 408 si elle n'est pas
arrivée en entier en `timeout` secondes, 431 si la ligne de requête et les en-têtes dépassent
`max-header-bytes`, 413 si le corps dépasse `max-body-bytes`. Un `Content-Length` au-delà de la limite est
refusé aussitôt ; un corps `chunked` est compté pendant la lecture. Si la réponse ne peut pas être envoyée en
entier en `timeout` secondes, la connexion est fermée.

Une réponse renvoyée par `handler` qui ne peut pas être écrite (un caractère de contrôle dans la phrase de
raison ou dans une valeur d'en-tête, un nom d'en-tête qui n'est pas un token, un statut qui n'a pas trois
chiffres) n'est pas envoyée ; le client reçoit 500. Le corps ne dit pas pourquoi. Les autres connexions
continuent.

## 4. Méthodes de `Request` et `Response`

| Nom | Forme | Type | Description |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | La valeur de l'en-tête `name`. Les noms sont comparés sans tenir compte de la casse. Le premier s'il y en a plusieurs |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Le corps lu en UTF-8. `None` s'il n'est pas en UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Le corps lu en JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Une réponse avec `status`, sa phrase de raison habituelle et `text` comme corps `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Une réponse avec `value` comme corps `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Ajoute un en-tête et renvoie la réponse |

Une ligne d'en-tête est lue un octet par caractère (Latin-1, ce que permet la grammaire de HTTP). Pour mettre des
caractères hors ASCII dans une valeur, l'émetteur et le récepteur doivent convenir d'un codage.
