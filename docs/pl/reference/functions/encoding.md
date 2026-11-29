<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Funkcje `std::encoding`. Zamieniają bajty na tekst Base64 (RFC 4648) i z powrotem. Bajty to `Vector<int>` (każdy
element od 0 do 255), ten sam kształt, który zwraca `string->utf8`.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Nazwa | Forma | Typ | Opis |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` jako tekst Base64. Element spoza 0–255 powoduje panikę |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Bajty, które oznacza tekst Base64 `s` |
| `Base64Error` | — | `defenum` | `Err` funkcji `base64-decode`. Implementuje `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` jako napis szesnastkowy, każdy bajt jako dwie małe cyfry (`#(1 171)` to `"01ab"`). Element spoza 0–255 powoduje panikę |

Są dwa argumenty kluczowe, o tym samym znaczeniu w `base64-encode` i `base64-decode`.

| Słowo kluczowe | Domyślnie | Znaczenie |
|---|---|---|
| `:url` | `false` | Przy `true` alfabet bezpieczny dla URL (dwie ostatnie cyfry to `-` `_` zamiast `+` `/`) |
| `:pad` | `true` | Przy `false` nie dodaje się `=`, które dopełniają długość do wielokrotności 4 |

`base64-decode` jest ścisły: ciąg bajtów ma dokładnie jeden tekst. `Err` dają:

- Znak spoza alfabetu (także białe znaki i końce wierszy) albo znak z innego alfabetu niż wybrany przez `:url`
- Za mało lub za dużo `=` przy `:pad true`; każde `=` przy `:pad false`; znak po `=`
- Ostatnia cyfra, której bity nieużywane przez żaden bajt nie są 0 (`Zh==`)

Dla znaku spoza alfabetu komunikat błędu zawiera jego kolumnę (liczoną od 1).
