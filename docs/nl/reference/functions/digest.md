<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Digests

Functies van `std::hash`. Ze berekenen de digest van bytes (een `Vector<int>`, elk element 0 tot 255). Het resultaat
zijn ook bytes; om er een hexadecimale string van te maken gebruik je `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Naam | Vorm | Type | Beschrijving |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 bytes |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 bytes |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 bytes |

Een element buiten 0 tot 255 geeft een panic.

**SHA-1 en MD5 zijn niet veilig.** Voor beide zijn manieren bekend om een andere invoer met dezelfde digest te maken.
Gebruik ze niet om knoeien te ontdekken, voor handtekeningen of om wachtwoorden op te slaan; alleen waar een bestaand
formaat erom vraagt (Git-objectnamen, oudere protocollen). Waar je opnieuw kiest, gebruik `sha256`.

Ook `sha256` is niet geschikt om wachtwoorden op te slaan (het is snel te berekenen en dus zwak tegen uitproberen).
