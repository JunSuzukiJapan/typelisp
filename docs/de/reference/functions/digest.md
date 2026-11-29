<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Digests

Funktionen von `std::hash`. Sie berechnen den Digest von Bytes (ein `Vector<int>`, jedes Element 0 bis 255). Das
Ergebnis sind ebenfalls Bytes; als Hexadezimal-Zeichenkette erhält man es mit `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Name | Form | Typ | Beschreibung |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 Bytes |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 Bytes |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 Bytes |

Ein Element außerhalb von 0 bis 255 löst eine Panic aus.

**SHA-1 und MD5 sind nicht sicher.** Für beide sind Wege bekannt, eine andere Eingabe mit demselben Digest zu
erzeugen. Verwende sie nicht, um Manipulation zu erkennen, für Signaturen oder zum Speichern von Passwörtern, sondern
nur, wo ein bestehendes Format sie verlangt (Git-Objektnamen, ältere Protokolle). Wo du neu entscheidest, nimm `sha256`.

Auch `sha256` eignet sich nicht zum Speichern von Passwörtern (es ist schnell zu berechnen und daher anfällig für
Ausprobieren).
