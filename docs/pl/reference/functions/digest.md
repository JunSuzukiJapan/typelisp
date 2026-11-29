<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Skróty

Funkcje `std::hash`. Obliczają skrót bajtów (`Vector<int>`, każdy element od 0 do 255). Wynik też jest bajtami; aby
zamienić go na napis szesnastkowy, użyj `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Nazwa | Forma | Typ | Opis |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 bajty |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 bajtów |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 bajtów |

Element spoza 0–255 powoduje panikę.

**SHA-1 i MD5 nie są bezpieczne.** Dla obu znane są sposoby utworzenia innego wejścia o tym samym skrócie. Nie używaj
ich do wykrywania zmian, do podpisów ani do przechowywania haseł; tylko tam, gdzie wymaga ich istniejący format (nazwy
obiektów Gita, starsze protokoły). Tam, gdzie decydujesz od nowa, używaj `sha256`.

`sha256` także nie nadaje się do przechowywania haseł (liczy się szybko, więc jest słaby wobec ataku siłowego).
