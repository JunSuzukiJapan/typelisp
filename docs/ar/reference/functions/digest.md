<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# الملخصات

دوال من `std::hash`. تحسب ملخص البايتات (`Vector<int>`، كل عنصر من 0 إلى 255). والناتج بايتات أيضًا؛ ولتحويله إلى
سلسلة ست عشرية استعمل `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| الاسم | الصيغة | النوع | الوصف |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 بايتًا |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 بايتًا |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 بايتًا |

العنصر الخارج عن 0 إلى 255 يسبب ذعرًا (panic).

**SHA-1 وMD5 غير آمنين.** فلكليهما طرق معروفة لصنع مُدخل آخر له الملخص نفسه. لا تستعملهما لكشف العبث ولا
للتواقيع ولا لتخزين كلمات المرور؛ استعملهما فقط حيث يطلبهما شكل قائم (أسماء كائنات Git، والبروتوكولات القديمة).
وحيث تقرر من جديد استعمل `sha256`.

ولا يصلح `sha256` أيضًا لتخزين كلمات المرور (فحسابه سريع، فهو ضعيف أمام التجربة الشاملة).
