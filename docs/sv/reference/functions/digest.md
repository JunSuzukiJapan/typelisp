<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Kontrollsummor

Funktioner i `std::hash`. De beräknar kontrollsumman av byte (en `Vector<int>`, varje element 0 till 255). Resultatet
är också byte; för att göra en hexadecimal sträng av det används `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Namn | Form | Typ | Beskrivning |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 byte |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 byte |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 byte |

Ett element utanför 0 till 255 ger en panic.

**SHA-1 och MD5 är inte säkra.** För båda finns kända sätt att skapa en annan indata med samma kontrollsumma. Använd
dem inte för att upptäcka manipulation, för signaturer eller för att lagra lösenord; bara där ett befintligt format
kräver dem (Git-objektnamn, äldre protokoll). Där du väljer på nytt, använd `sha256`.

Inte heller `sha256` passar för att lagra lösenord (det är snabbt att beräkna och därför svagt mot totalsökning).
