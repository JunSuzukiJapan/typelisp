<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

دوال من `std::encoding`. تحوّل بين البايتات ونص Base64 (RFC 4648). البايتات قيمة `Vector<int>` (كل عنصر من 0 إلى
255)، وهو الشكل نفسه الذي يعيده `string->utf8`.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| الاسم | الصيغة | النوع | الوصف |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` نصَّ Base64. العنصر الخارج عن 0 إلى 255 يسبب ذعرًا (panic) |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | البايتات التي يمثّلها نص Base64 `s` |
| `Base64Error` | — | `defenum` | قيمة `Err` لـ `base64-decode`. يطبّق `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` سلسلةً ست عشرية، كل بايت برقمين صغيرين (`#(1 171)` هو `"01ab"`). العنصر الخارج عن 0 إلى 255 يسبب ذعرًا |

هناك وسيطان بكلمة مفتاحية، ولهما المعنى نفسه في `base64-encode` و`base64-decode`.

| الكلمة المفتاحية | الافتراضي | المعنى |
|---|---|---|
| `:url` | `false` | إن كانت `true` فالأبجدية الآمنة لعناوين URL (آخر رقمين `-` `_` بدل `+` `/`) |
| `:pad` | `true` | إن كانت `false` فلا يُضاف `=` الذي يجعل الطول من مضاعفات 4 |

`base64-decode` صارم: لكل سلسلة بايتات نص واحد بالضبط. والآتي `Err`:

- محرف خارج الأبجدية (بما فيه المسافات وفواصل الأسطر)، أو محرف من الأبجدية الأخرى غير التي اختارها `:url`
- نقص `=` أو زيادتها مع `:pad true`؛ وأي `=` مع `:pad false`؛ ومحرف بعد `=`
- رقم أخير ليست بتاته التي لا يستعملها أي بايت أصفارًا (`Zh==`)

في حالة المحرف الخارج عن الأبجدية تتضمن رسالة الخطأ رقم عموده (بدءًا من 1).
