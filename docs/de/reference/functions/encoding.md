<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Funktionen von `std::encoding`. Sie wandeln zwischen Bytes und Base64-Text (RFC 4648) um. Bytes sind ein
`Vector<int>` (jedes Element 0 bis 255), dieselbe Form, die `string->utf8` zurückgibt.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Name | Form | Typ | Beschreibung |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` als Base64-Text. Ein Element außerhalb von 0 bis 255 löst eine Panic aus |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Die Bytes, für die der Base64-Text `s` steht |
| `Base64Error` | — | `defenum` | Das `Err` von `base64-decode`. Implementiert `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` als Hexadezimal-Zeichenkette, jedes Byte als zwei kleine Ziffern (`#(1 171)` ist `"01ab"`). Ein Element außerhalb von 0 bis 255 löst eine Panic aus |

Es gibt zwei Schlüsselwortargumente, mit derselben Bedeutung für `base64-encode` und `base64-decode`.

| Schlüsselwort | Standard | Bedeutung |
|---|---|---|
| `:url` | `false` | Bei `true` das URL-sichere Alphabet (die letzten beiden Ziffern sind `-` `_` statt `+` `/`) |
| `:pad` | `true` | Bei `false` werden keine `=` angehängt, die die Länge zu einem Vielfachen von 4 machen |

`base64-decode` ist streng: Zu einer Bytefolge gibt es genau einen Text. Ein `Err` sind:

- Ein Zeichen außerhalb des Alphabets (auch Leerraum und Zeilenumbrüche) oder eines aus dem anderen Alphabet als dem mit `:url` gewählten
- Zu wenige oder zu viele `=` bei `:pad true`; jedes `=` bei `:pad false`; ein Zeichen nach den `=`
- Eine letzte Ziffer, deren von keinem Byte benutzte Bits nicht 0 sind (`Zh==`)

Bei einem Zeichen außerhalb des Alphabets enthält die Meldung eines Fehlers seine Spalte (ab 1 gezählt).
