<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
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
| `HttpError` | O `Err` de uma troca que falhou (sem conexão, o outro lado enviou algo que não é HTTP, redirecionamentos demais, uma requisição que não pode ser enviada). Implementa `Error` |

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

Quando a origem (esquema, host, porta) do destino do redirecionamento difere da original, os cabeçalhos
`Authorization`, `Cookie` e `Proxy-Authorization` são removidos antes de continuar. Um redirecionamento de
`https` para `http` não é seguido: é um `Err`.

Um método que não é um token, um nome de cabeçalho que não é um token, ou um caractere de controle (uma quebra
de linha, por exemplo) no valor de um cabeçalho ou no caminho de `url` faz retornar `Err` sem enviar nada. Uma
quebra de linha em um valor não consegue acrescentar cabeçalhos ou requisições.

Um corpo é lido pelo seu `Content-Length` ou na forma `Transfer-Encoding: chunked`. Numa resposta sem nenhum dos dois,
tudo até o fechamento da conexão é o corpo. A resposta a `HEAD`, e 204 e 304, não têm corpo.

## 3. Servidor

| Nome | Forma | Tipo | Descrição |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Escuta em `host` e `port` e chama `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Inicia uma tarefa para cada conexão do ouvinte `l`, lê uma requisição e devolve a resposta de `handler` |

Palavras-chave:

| Palavra-chave | Padrão | Significado |
|---|---|---|
| `:timeout` | `30.0` | Segundos para a requisição chegar inteira, e segundos para enviar a resposta inteira |
| `:max-header-bytes` | `65536` | Máximo de bytes da linha de requisição e dos cabeçalhos juntos |
| `:max-body-bytes` | `10485760` | Máximo de bytes do corpo |

Ambas retornam, com o motivo, só quando `accept` falha (por exemplo depois de o ouvinte ser fechado com `close`). Para
um servidor `https`, passe um ouvinte de `tls-listen` a `http-serve-on`. Uma requisição que não é HTTP é respondida com
400. Uma resposta recebe `Content-Length` e `Connection: close`.

Uma requisição além dos limites é respondida sem ser entregue a `handler`: 408 se não chegou inteira em
`timeout` segundos, 431 se a linha de requisição e os cabeçalhos passam de `max-header-bytes`, 413 se o corpo
passa de `max-body-bytes`. Um `Content-Length` acima do limite é recusado na hora; um corpo `chunked` é
contado enquanto é lido. Se a resposta não puder ser enviada inteira em `timeout` segundos, a conexão é
fechada.

Uma resposta devolvida por `handler` que não pode ser escrita (um caractere de controle na frase de motivo ou
no valor de um cabeçalho, um nome de cabeçalho que não é um token, um status que não tem três dígitos) não é
enviada; o cliente recebe 500. O corpo não diz o motivo. As demais conexões continuam.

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
