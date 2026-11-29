<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Özetler

`std::hash` fonksiyonları. Baytların (`Vector<int>`, her öğe 0 ile 255 arası) özetini hesaplar. Sonuç da bayttır;
onaltılık dizeye çevirmek için `hex-encode` ([Base64](encoding.md)) kullanılır.

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 bayt |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 bayt |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 bayt |

0-255 dışındaki bir öğe paniğe yol açar.

**SHA-1 ve MD5 güvenli değildir.** İkisi için de aynı özeti veren başka bir girdi üretmenin yolları bilinmektedir.
Değişiklik tespiti, imza ya da parola saklama için kullanmayın; yalnızca var olan bir biçim istediğinde kullanın (Git
nesne adları, eski protokoller). Yeniden karar verdiğiniz yerde `sha256` kullanın.

`sha256` de parola saklamaya uygun değildir (hızlı hesaplanır, bu yüzden kaba kuvvete karşı zayıftır).
