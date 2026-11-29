<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Funktioner i `std::encoding`. De omvandlar mellan byte och Base64-text (RFC 4648). Byte är en `Vector<int>` (varje
element 0 till 255), samma form som `string->utf8` returnerar.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Namn | Form | Typ | Beskrivning |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` som Base64-text. Ett element utanför 0 till 255 ger en panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | De byte som Base64-texten `s` står för |
| `Base64Error` | — | `defenum` | `Err` från `base64-decode`. Implementerar `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` som hexadecimal sträng, varje byte som två små siffror (`#(1 171)` är `"01ab"`). Ett element utanför 0 till 255 ger en panic |

Det finns två nyckelordsargument, med samma betydelse för `base64-encode` och `base64-decode`.

| Nyckelord | Standard | Betydelse |
|---|---|---|
| `:url` | `false` | Vid `true` det URL-säkra alfabetet (de två sista siffrorna är `-` `_` i stället för `+` `/`) |
| `:pad` | `true` | Vid `false` läggs inga `=` till som gör längden till en multipel av 4 |

`base64-decode` är strikt: en bytesekvens har exakt en text. Följande är ett `Err`:

- Ett tecken utanför alfabetet (även blanktecken och radbrytningar), eller ett ur ett annat alfabet än det `:url` valde
- För få eller för många `=` med `:pad true`; varje `=` med `:pad false`; ett tecken efter `=`
- En sista siffra vars bitar som ingen byte använder inte är 0 (`Zh==`)

För ett tecken utanför alfabetet innehåller ett fels meddelande dess kolumn (räknad från 1).
