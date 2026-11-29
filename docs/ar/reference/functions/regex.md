<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# التعابير النمطية

أنواع `std::regex` وطرائقه. الصياغة والمعنى هما ما في حزمة Rust `regex`، والمطابقة تستغرق وقتًا
يتناسب مع طول السلسلة المبحوث فيها. لذلك لا توجد إحالات خلفية (`\1`) ولا نظر أمامي أو خلفي
(`(?=...)` وما شابه).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

داخل سلسلة حرفية تُكتب `\` على هيئة `\\` (`"\\d"` هو التعبير النمطي `\d`).

كل موضع هو **موضع حرف**، ويُعدّ كما في `length` و`ref` و`substring`. حين يطابق
`(find re "あい 42")` الأرقام يكون `start` هو 3، لا عدد البايتات 7.

## 1. الأنواع

| النوع | المعنى |
|---|---|
| `Regex` | تعبير نمطي مُصرَّف. يُنشأ بـ `Regex::new` |
| `RegexMatch` | مطابقة واحدة: أين تبدأ وأين تنتهي وما الذي طابقته |
| `Captures` | مطابقة واحدة وما طابقته كل مجموعة |
| `RegexError` | قيمة `Err` من `Regex::new` حين لا يكون النمط تعبيرًا نمطيًا. ينفّذ `Error` |

استدعاء `Regex::new` مرتين بالنمط نفسه يعيد استعمال التعبير المُصرَّف في المرة الأولى.
إنشاؤه داخل حلقة لا يعيد تصريفه.

## 2. `Regex`

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | يصرّف `pattern`. إن لم يكن تعبيرًا نمطيًا فالنتيجة `Err`، وتبيّن رسالته ما الخطأ وأين في النمط |
| `as-str` | `(as-str re)` | `(Regex)→string` | النمط الذي صُرِّف |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | هل يطابق في أي مكان من `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | المطابقة الأقرب إلى اليسار |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | كل المطابقات من اليسار إلى اليمين. المطابقات المتداخلة لا تُحسب |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | المطابقة الأقرب إلى اليسار وما طابقته كل مجموعة |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | قيم `Captures` لكل مطابقة يجدها `find-all` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | السلسلة بعد استبدال المطابقة الأقرب إلى اليسار بـ `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | السلسلة بعد استبدال كل المطابقات |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | الأجزاء الواقعة بين المطابقات. بين مطابقتين متجاورتين تبقى سلسلة فارغة (كما في `split` الخاص بـ `string`) |

في `rep` يكون `$1` ما طابقته المجموعة 1، و`${name}` ما طابقته مجموعة مسمّاة، و`$$` الحرف `$`
نفسه. يُقرأ `$1x` على أنه المجموعة المسمّاة `1x` فيصير سلسلة فارغة، لذا لإلحاق حروف بعد مجموعة
يُكتب `${1}x`.

## 3. `RegexMatch`

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | الموضع الذي تبدأ فيه المطابقة |
| `end` | `(end m)` | `(RegexMatch)→int` | الموضع الذي تنتهي فيه المطابقة (بعد آخر حرف فيها مباشرة) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | النص المطابَق |

## 4. `Captures`

المجموعة 0 هي المطابقة كاملة؛ ومن 1 فصاعدًا تُرقَّم المجموعات بحسب `(` الخاصة بها عدًّا من اليسار.

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | عدد المجموعات، بما فيها المجموعة 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | ما طابقته المجموعة `i`. `None` لمجموعة لم تشارك في المطابقة، ولرقم لا تحمله أي مجموعة |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | ما طابقه `(?<group>...)` |

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<key>\\w+)=(?<value>\\w+)")
  ((Ok re)
   (doiter (c (iter (captures-all re "a=1 b=2")))
     (println "~a ~a" (name c "key") (name c "value"))))
  ((Err e) (println "~a" (message e))))
;; (Some a) (Some 1)
;; (Some b) (Some 2)
```

## 5. حيث لا تتوفر

التعابير النمطية متاحة على الأهداف التي فيها المكتبة القياسية (الأصلي، `wasm32-wasip1`،
`wasm32-unknown-unknown`). عند التصريف للوحة متحكم دقيق يُرفض البرنامج الذي يستعمل التعابير
النمطية في وقت التصريف.
