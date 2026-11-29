<!-- translated-from: docs/ja/reference/functions/encoding.md @ e98021669b5a4a3e14a199cec5165b9d37eab35c -->
# Base64

Functies van `std::encoding`. Ze zetten om tussen bytes en Base64-tekst (RFC 4648). Bytes zijn een `Vector<int>`
(elk element 0 tot 255), dezelfde vorm die `string->utf8` teruggeeft.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Naam | Vorm | Type | Beschrijving |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` als Base64-tekst. Een element buiten 0 tot 255 geeft een panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | De bytes waar de Base64-tekst `s` voor staat |
| `Base64Error` | — | `defenum` | De `Err` van `base64-decode`. Implementeert `Error` |

Er zijn twee sleutelwoordargumenten, met dezelfde betekenis voor `base64-encode` en `base64-decode`.

| Sleutelwoord | Standaard | Betekenis |
|---|---|---|
| `:url` | `false` | Bij `true` het URL-veilige alfabet (de laatste twee cijfers zijn `-` `_` in plaats van `+` `/`) |
| `:pad` | `true` | Bij `false` worden geen `=` toegevoegd die de lengte een veelvoud van 4 maken |

`base64-decode` is streng: bij een bytereeks hoort precies één tekst. Een `Err` zijn:

- Een teken buiten het alfabet (ook witruimte en regeleinden), of een uit het andere alfabet dan wat `:url` koos
- Te weinig of te veel `=` bij `:pad true`; elke `=` bij `:pad false`; een teken na de `=`
- Een laatste cijfer waarvan de bits die geen byte gebruikt niet 0 zijn (`Zh==`)

Bij een teken buiten het alfabet bevat de melding van een fout de kolom (geteld vanaf 1).
