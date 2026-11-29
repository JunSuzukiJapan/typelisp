<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Funzioni di `std::encoding`. Convertono tra byte e testo Base64 (RFC 4648). I byte sono un `Vector<int>` (ogni
elemento da 0 a 255), la stessa forma che restituisce `string->utf8`.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Nome | Forma | Tipo | Descrizione |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` come testo Base64. Un elemento fuori da 0 a 255 causa un panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | I byte rappresentati dal testo Base64 `s` |
| `Base64Error` | — | `defenum` | L'`Err` di `base64-decode`. Implementa `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` come stringa esadecimale, ogni byte con due cifre minuscole (`#(1 171)` è `"01ab"`). Un elemento fuori da 0 a 255 causa un panic |

Ci sono due argomenti con parola chiave, con lo stesso significato per `base64-encode` e `base64-decode`.

| Parola chiave | Predefinito | Significato |
|---|---|---|
| `:url` | `false` | Se `true`, l'alfabeto sicuro per gli URL (le ultime due cifre sono `-` `_` invece di `+` `/`) |
| `:pad` | `true` | Se `false`, non si aggiungono gli `=` che rendono la lunghezza multipla di 4 |

`base64-decode` è rigoroso: una sequenza di byte ha esattamente un testo. Sono un `Err`:

- Un carattere fuori dall'alfabeto (spazi e a capo compresi), o uno dell'altro alfabeto rispetto a quello scelto con `:url`
- Troppi o troppo pochi `=` con `:pad true`; qualsiasi `=` con `:pad false`; un carattere dopo gli `=`
- Un'ultima cifra i cui bit non usati da alcun byte non sono 0 (`Zh==`)

Per un carattere fuori dall'alfabeto, il messaggio di un errore include la sua colonna (contata da 1).
