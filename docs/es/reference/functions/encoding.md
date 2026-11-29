<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Funciones de `std::encoding`. Convierten entre bytes y texto Base64 (RFC 4648). Los bytes son un `Vector<int>`
(cada elemento de 0 a 255), la misma forma que devuelve `string->utf8`.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Nombre | Forma | Tipo | Descripción |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` como texto Base64. Un elemento fuera de 0 a 255 provoca un pánico |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Los bytes que representa el texto Base64 `s` |
| `Base64Error` | — | `defenum` | El `Err` de `base64-decode`. Implementa `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` como cadena hexadecimal, cada byte con dos dígitos en minúscula (`#(1 171)` es `"01ab"`). Un elemento fuera de 0 a 255 provoca un pánico |

Hay dos argumentos de palabra clave, con el mismo significado en `base64-encode` y `base64-decode`.

| Palabra clave | Valor por defecto | Significado |
|---|---|---|
| `:url` | `false` | Si es `true`, el alfabeto seguro para URL (los dos últimos dígitos son `-` `_` en lugar de `+` `/`) |
| `:pad` | `true` | Si es `false`, no se añade el `=` que hace la longitud múltiplo de 4 |

`base64-decode` es estricto: una secuencia de bytes tiene exactamente un texto. Son un `Err`:

- Un carácter fuera del alfabeto (incluidos espacios y saltos de línea), o uno del otro alfabeto distinto del elegido con `:url`
- Demasiados o demasiado pocos `=` con `:pad true`; cualquier `=` con `:pad false`; un carácter tras los `=`
- Un último dígito cuyos bits que ningún byte usa no son 0 (`Zh==`)

Para un carácter fuera del alfabeto, el mensaje de un error incluye su columna (contada desde 1).
