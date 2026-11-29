<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Resúmenes

Funciones de `std::hash`. Calculan el resumen de unos bytes (un `Vector<int>`, cada elemento de 0 a 255). El
resultado también son bytes; para convertirlo en una cadena hexadecimal, use `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Nombre | Forma | Tipo | Descripción |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 bytes |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 bytes |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 bytes |

Un elemento fuera de 0 a 255 provoca un pánico.

**SHA-1 y MD5 no son seguros.** Para ambos se conocen formas de construir otra entrada con el mismo resumen. No los
use para detectar manipulaciones, para firmas ni para guardar contraseñas; úselos solo donde un formato existente los
pide (nombres de objetos de Git, protocolos antiguos). Donde decida de nuevo, use `sha256`.

`sha256` tampoco sirve para guardar contraseñas (se calcula rápido, así que es débil frente a la fuerza bruta).
