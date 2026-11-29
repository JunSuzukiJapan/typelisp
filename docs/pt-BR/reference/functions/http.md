<!-- translated-from: docs/ja/reference/functions/http.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# HTTP

Os tipos e funções de `std::http`: um cliente e um servidor HTTP/1.1. `https` é falado sobre TLS (`tls-connect` em
[Rede](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; só retorna se a escuta falhar
```

**Uma troca por conexão.** Cliente e servidor enviam `Connection: close` e fecham a conexão depois da resposta.
Keep-alive, HTTP/2 e compressão (`Content-Encoding`) não são tratados.

**Quem espera é a tarefa, não a thread.** Esperar para conectar, enviar ou receber para só aquela tarefa (como em
[Rede](network.md)). O servidor inicia uma tarefa por conexão.

## 1. Tipos

| Tipo | Significado |
|---|---|
| `Request` | Uma requisição. Seus campos são `method`, `target` (o caminho e a consulta), `headers` (`Vector<#{string string}>`, na ordem escrita) e `body` (`Vector<int>`) |
| `Response` | Uma resposta. Seus campos são `status` (`int`), `reason`, `headers` e `body` (`Vector<int>`) |
| `HttpError` | O `Err` quando uma troca falha (não conecta, o outro lado enviou algo que não é HTTP, redirecionamentos demais). Implementa `Error` |

Um corpo são bytes, e `Content-Length` é a contagem deles. Para lê-lo como string, use `text`; como JSON, `body-json`.

## 2. Cliente

| Nome | Forma | Tipo | Descrição |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Envia uma requisição e retorna a resposta |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Envia `text` em UTF-8 por `POST`. O `Content-Type` padrão é `text/plain; charset=utf-8` |

`url` começa com `http://` ou `https://`. As palavras-chave de `http-request`:

| Palavra-chave | Padrão | Significado |
|---|---|---|
| `:headers` | Nenhum | Cabeçalhos a acrescentar. `Host`, `User-Agent`, `Connection` e `Content-Length` são postos para você |
| `:body` | Vazio | O corpo a enviar (bytes) |
| `:timeout` | `30.0` | Segundos antes de desistir de conectar |
| `:redirects` | `10` | O máximo de redirecionamentos seguidos. Além disso, um `Err` |
| `:ca-file` | Nenhum | Os certificados de CA (PEM) com que o certificado de um lado `https` é verificado. Se omitido, os do sistema |

Um redirecionamento (301, 302, 303, 307, 308) é seguido até seu `Location`. Depois de um 303, e depois de um 301 ou 302
para um `POST`, a próxima requisição é um `GET` sem corpo (como nos navegadores). 307 e 308 continuam com o mesmo método
e corpo. `Location` pode ser uma URL, um caminho no mesmo servidor (`/new`) ou um caminho relativo ao atual (`b`).

Um corpo é lido pelo seu `Content-Length` ou na forma `Transfer-Encoding: chunked`. Numa resposta sem nenhum dos dois,
tudo até o fechamento da conexão é o corpo. A resposta a `HEAD`, e 204 e 304, não têm corpo.

## 3. Servidor

| Nome | Forma | Tipo | Descrição |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler)` | `(string,int,(fn (Request) Response))→HttpError` | Escuta em `host` e `port` e chama `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler)` | `(socket-listener,(fn (Request) Response))→HttpError` | Inicia uma tarefa para cada conexão do ouvinte `l`, lê uma requisição e devolve a resposta de `handler` |

Ambas retornam, com o motivo, só quando `accept` falha (por exemplo depois de o ouvinte ser fechado com `close`). Para
um servidor `https`, passe um ouvinte de `tls-listen` a `http-serve-on`. Uma requisição que não é HTTP é respondida com
400. Uma resposta recebe `Content-Length` e `Connection: close`.

## 4. Métodos de `Request` e `Response`

| Nome | Forma | Tipo | Descrição |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | O valor do cabeçalho `name`. Os nomes são comparados sem diferenciar maiúsculas. O primeiro, se houver vários |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | O corpo lido como UTF-8. `None` se não for UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | O corpo lido como JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Uma resposta com `status`, sua frase de motivo usual e `text` como corpo `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Uma resposta com `value` como corpo `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Acrescenta um cabeçalho e retorna a resposta |

Uma linha de cabeçalho é lida um byte por caractere (Latin-1, o que a gramática do HTTP permite). Para pôr caracteres
fora do ASCII num valor, quem envia e quem recebe devem combinar uma codificação.
