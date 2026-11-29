<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Condensés

Fonctions de `std::hash`. Elles calculent le condensé d'octets (un `Vector<int>`, chaque élément de 0 à 255). Le
résultat est aussi des octets ; pour en faire une chaîne hexadécimale, utilisez `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Nom | Forme | Type | Description |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 octets |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 octets |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 octets |

Un élément hors de 0 à 255 provoque une panique.

**SHA-1 et MD5 ne sont pas sûrs.** Pour les deux, on sait fabriquer une autre entrée de même condensé. Ne les
utilisez pas pour détecter une altération, pour des signatures ni pour stocker des mots de passe ; seulement là où un
format existant les demande (noms d'objets Git, anciens protocoles). Là où vous décidez, utilisez `sha256`.

`sha256` ne convient pas non plus au stockage de mots de passe (il se calcule vite, donc résiste mal à la force brute).
