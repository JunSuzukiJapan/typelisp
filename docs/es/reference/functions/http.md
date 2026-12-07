<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

Los tipos y funciones de `std::http`: un cliente y un servidor HTTP/1.1. `https` se habla sobre TLS (`tls-connect`
en [Red](network.md)).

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

(http-serve "127.0.0.1" 8080 route)   ; solo vuelve si falla la escucha
```

**Un intercambio por conexión.** Tanto el cliente como el servidor envían `Connection: close` y cierran la conexión
tras la respuesta. No se manejan keep-alive, HTTP/2 ni compresión (`Content-Encoding`).

**Lo que espera es la tarea, no el hilo.** Esperar a conectar, enviar o recibir detiene solo esa tarea (como en
[Red](network.md)). El servidor inicia una tarea por conexión.

## 1. Tipos

| Tipo | Significado |
|---|---|
| `Request` | Una solicitud. Sus campos son `method`, `target` (la ruta y la consulta), `headers` (`Vector<#{string string}>`, en el orden escrito) y `body` (`Vector<int>`) |
| `Response` | Una respuesta. Sus campos son `status` (`int`), `reason`, `headers` y `body` (`Vector<int>`) |
| `HttpError` | El `Err` de un intercambio que falló (sin conexión, el otro lado envió algo que no es HTTP, demasiadas redirecciones, una petición que no se puede enviar). Implementa `Error` |

Un cuerpo son bytes, y `Content-Length` es su número. Para leerlo como cadena use `text`; como JSON, `body-json`.

## 2. Cliente

| Nombre | Forma | Tipo | Descripción |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Envía una solicitud y devuelve la respuesta |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Envía `text` en UTF-8 con `POST`. El `Content-Type` por defecto es `text/plain; charset=utf-8` |

`url` empieza por `http://` o `https://`. Las palabras clave de `http-request`:

| Palabra clave | Por defecto | Significado |
|---|---|---|
| `:headers` | Ninguno | Cabeceras que añadir. `Host`, `User-Agent`, `Connection` y `Content-Length` se añaden solas |
| `:body` | Vacío | El cuerpo que enviar (bytes) |
| `:timeout` | `30.0` | Segundos antes de desistir de conectar |
| `:redirects` | `10` | El máximo de redirecciones que seguir. Por encima, un `Err` |
| `:ca-file` | Ninguno | Los certificados de CA (PEM) con que se comprueba el certificado de un extremo `https`. Si se omite, los del sistema |

Una redirección (301, 302, 303, 307, 308) se sigue hasta su `Location`. Tras un 303, y tras un 301 o 302 a un `POST`,
la siguiente solicitud es un `GET` sin cuerpo (como en los navegadores). 307 y 308 continúan con el mismo método y
cuerpo. `Location` puede ser una URL, una ruta en el mismo servidor (`/new`) o una ruta relativa a la actual (`b`).

Cuando el origen (esquema, host, puerto) del destino de la redirección difiere del original, se quitan las
cabeceras `Authorization`, `Cookie` y `Proxy-Authorization` antes de continuar. Una redirección de `https` a
`http` no se sigue: es un `Err`.

Si el método no es un token, el nombre de una cabecera no es un token, o hay un carácter de control (un salto
de línea, por ejemplo) en el valor de una cabecera o en la ruta de `url`, devuelve `Err` sin enviar nada. Un
salto de línea en un valor no puede añadir cabeceras ni peticiones.

Un cuerpo se lee por su `Content-Length` o en la forma `Transfer-Encoding: chunked`. En una respuesta sin ninguno de
los dos, todo hasta el cierre de la conexión es el cuerpo. La respuesta a `HEAD`, y 204 y 304, no tienen cuerpo.

## 3. Servidor

| Nombre | Forma | Tipo | Descripción |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Escucha en `host` y `port` y llama a `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Inicia una tarea por cada conexión del escucha `l`, lee una solicitud y devuelve la respuesta de `handler` |

Palabras clave:

| Palabra clave | Por defecto | Significado |
|---|---|---|
| `:timeout` | `30.0` | Segundos para que la petición llegue completa, y segundos para enviar la respuesta completa |
| `:max-header-bytes` | `65536` | Máximo de bytes de la línea de petición y las cabeceras juntas |
| `:max-body-bytes` | `10485760` | Máximo de bytes del cuerpo |

Ambas vuelven, con el motivo, solo cuando `accept` falla (por ejemplo, tras cerrar el escucha con `close`). Para un
servidor `https`, pase un escucha de `tls-listen` a `http-serve-on`. Una solicitud que no es HTTP se responde con 400.
Una respuesta recibe `Content-Length` y `Connection: close`.

Una petición que pasa los límites se responde sin entregarla a `handler`: 408 si no ha llegado completa en
`timeout` segundos, 431 si la línea de petición y las cabeceras superan `max-header-bytes`, 413 si el cuerpo
supera `max-body-bytes`. Un `Content-Length` por encima del límite se rechaza en el acto; un cuerpo `chunked`
se cuenta mientras se lee. Si la respuesta no se puede enviar completa en `timeout` segundos, se cierra la
conexión.

Una respuesta devuelta por `handler` que no se puede escribir (un carácter de control en la frase de motivo o
en el valor de una cabecera, un nombre de cabecera que no es un token, un estado que no tiene tres dígitos) no
se envía; al cliente se le responde 500. El cuerpo no dice el motivo. Las demás conexiones siguen.

## 4. Métodos de `Request` y `Response`

| Nombre | Forma | Tipo | Descripción |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | El valor de la cabecera `name`. Los nombres se comparan sin distinguir mayúsculas. La primera si hay varias |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | El cuerpo leído como UTF-8. `None` si no es UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | El cuerpo leído como JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Una respuesta con `status`, su frase de motivo habitual y `text` como cuerpo `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Una respuesta con `value` como cuerpo `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Añade una cabecera y devuelve la respuesta |

Una línea de cabecera se lee un byte por carácter (Latin-1, lo que permite la gramática de HTTP). Para poner caracteres
fuera de ASCII en un valor, el emisor y el receptor deben acordar una codificación.
