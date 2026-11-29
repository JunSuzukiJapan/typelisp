<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Resumos

Funções de `std::hash`. Calculam o resumo de bytes (um `Vector<int>`, cada elemento de 0 a 255). O resultado também
são bytes; para transformá-lo em string hexadecimal, use `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Nome | Forma | Tipo | Descrição |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 bytes |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 bytes |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 bytes |

Um elemento fora de 0 a 255 causa um pânico.

**SHA-1 e MD5 não são seguros.** Para ambos se conhecem maneiras de construir outra entrada com o mesmo resumo. Não
os use para detectar adulteração, em assinaturas ou para guardar senhas; use-os só onde um formato existente os pede
(nomes de objetos do Git, protocolos antigos). Onde você decidir do zero, use `sha256`.

`sha256` também não serve para guardar senhas (é rápido de calcular, portanto fraco contra força bruta).
