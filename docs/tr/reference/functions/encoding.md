<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

`std::encoding` fonksiyonları. Baytlar ile Base64 (RFC 4648) metni arasında dönüştürür. Baytlar bir `Vector<int>`'tir
(her öğe 0 ile 255 arası), `string->utf8`'in döndürdüğü biçimle aynı.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes`'ın Base64 metni. 0-255 dışındaki bir öğe paniğe yol açar |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Base64 metni `s`'nin temsil ettiği baytlar |
| `Base64Error` | — | `defenum` | `base64-decode`'un `Err`'i. `Error`'u gerçekler |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes`'ın onaltılık dizesi; her bayt iki küçük basamakla (`#(1 171)`, `"01ab"` olur). 0-255 dışındaki bir öğe paniğe yol açar |

İki anahtar sözcük argümanı vardır; `base64-encode` ve `base64-decode` için anlamları aynıdır.

| Anahtar sözcük | Varsayılan | Anlam |
|---|---|---|
| `:url` | `false` | `true` ise URL için güvenli alfabe (son iki basamak `+` `/` yerine `-` `_`) |
| `:pad` | `true` | `false` ise uzunluğu 4'ün katı yapan `=` eklenmez |

`base64-decode` katıdır: bir bayt dizisinin tam olarak bir metni vardır. Şunlar `Err`'dir:

- Alfabe dışı bir karakter (boşluk ve satır sonları dahil) ya da `:url` ile seçilenden başka alfabenin bir karakteri
- `:pad true` iken eksik ya da fazla `=`; `:pad false` iken herhangi bir `=`; `=`'den sonra gelen bir karakter
- Hiçbir baytın kullanmadığı bitleri 0 olmayan son basamak (`Zh==`)

Alfabe dışı bir karakter için hata mesajı onun sütununu içerir (1'den sayılır).
