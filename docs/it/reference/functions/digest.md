<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Digest

Funzioni di `std::hash`. Calcolano il digest di byte (un `Vector<int>`, ogni elemento da 0 a 255). Anche il risultato
sono byte; per farne una stringa esadecimale si usa `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Nome | Forma | Tipo | Descrizione |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 byte |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 byte |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 byte |

Un elemento fuori da 0 a 255 causa un panic.

**SHA-1 e MD5 non sono sicuri.** Per entrambi sono noti modi per costruire un altro input con lo stesso digest. Non
usarli per rilevare manomissioni, per firme o per conservare password; usarli solo dove un formato esistente li
richiede (nomi degli oggetti Git, protocolli vecchi). Dove si decide da capo, usare `sha256`.

Neanche `sha256` è adatto a conservare password (si calcola in fretta, quindi è debole contro la forza bruta).
