<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

أنواع `std::json` ودواله. تقرأ نص JSON (RFC 8259) وتكتب القيم نصَّ JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**الأعداد**: العدد الذي ليس فيه فاصلة عشرية ولا أُس هو `Int` (`int`، بلا حد لعدد أرقامه ولا تقريب)، وأي عدد
آخر هو `Float` (`f64`). يُقرأ `1` و`1.0` قيمتين مختلفتين ويُكتبان من جديد `1` و`1.0`.

**الكائنات**: تُحفظ الأعضاء بالترتيب الذي قُرئت به وتُكتب بالترتيب نفسه. والمفتاح الذي يظهر مرتين يُحفظ مرتين.

## 1. الأنواع

| النوع | المعنى |
|---|---|
| `Json` | قيمة JSON. متغيراتها `Null` و`Bool` (`bool`) و`Int` (`int`) و`Float` (`f64`) و`Str` (`string`) و`Array` (`Vector<Json>`) و`Object` (`Vector<#{string Json}>`: أزواج المفتاح والقيمة بالترتيب) |
| `JsonError` | قيمة `Err` حين لا يكون النص المقروء JSON، أو حين لا تكون القيمة على الشكل الذي يطلبه `from-json`. يطبّق `Error` |
| `ToJson` | سمة الأنواع التي تتحول إلى `Json`. دالتها `(to-json x)` |
| `FromJson` | سمة الأنواع التي تتحول من `Json`. دالتها الدالة الساكنة `(T::from-json j)` |

تُطبع قيمة `Json` نصَّ JSON الخاص بها عبر `print-object` (مع `~a` ومع `~s` كليهما).

## 2. القراءة

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | تقرأ `s`. لا يجوز قبل القيمة وبعدها إلا المسافات البيضاء |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | تقرأ قيمة واحدة من المجرى `s` وتترك ما بعدها دون قراءة. استدعاؤها مرة أخرى يقرأ القيمة التالية |

تتضمن رسالة الخطأ السطر والعمود اللذين يكفّ النص عندهما عن أن يكون JSON
(`` expected a value but found `]` at line 2, column 3 ``). يُعدّ كلاهما من 1. وفي `read-json` يُعدّان من حيث
بدأ ذلك الاستدعاء القراءة.

لا حد لعمق التداخل. وقراءة التداخل العميق لا تستعمل المكدس.

## 3. الكتابة

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | تكتب القيمة بلا مسافات بيضاء |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | تكتب القيمة وكل عنصر من عناصر المصفوفة أو الكائن على سطر مستقل، بإزاحة مسافتين لكل مستوى |

داخل السلسلة لا يُهرَّب إلا `"` و`\` ومحارف التحكم (الرموز الأقل من 32). وكل محرف آخر يُكتب كما هو. وقيمة
`Float` التي هي NaN أو لانهاية ليس لها عدد في JSON، فكتابتها تسبب ذعرًا (panic).

للكتابة في مجرى اكتب `(write-string out (to-string j))`.

## 4. فحص القيمة

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | قيمة العضو `key` في كائن؛ الأولى إن تكرر المفتاح. `None` إن لم يوجد المفتاح وإن لم تكن القيمة كائنًا |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | العنصر `i` من مصفوفة (بدءًا من 0). `None` خارج مداها وإن لم تكن القيمة مصفوفة |
| `is-null` | `(is-null j)` | `(Json)→bool` | هل هي `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | قيمة `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | قيمة `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | قيمة `Float`؛ أو `Int` محوَّلًا إلى `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | قيمة `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | عناصر `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | أعضاء `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | العضو `key` في كائن محوَّلًا إلى `T`. العضو الغائب يعطي ما يعطيه تحويل `null` (`None` لـ `Option<T>`)، ويعطي `Err` لنوع `T` لا يتحوّل من `null` |

`Json` تعداد، فيمكن أيضًا التمييز بين متغيراته بـ `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` و`FromJson`

| النوع | ناتج `to-json` | ما يقبله `from-json` |
|---|---|---|
| `Json` | القيمة نفسها | أي شيء |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`، `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (يُحوَّل كل عنصر إلى `T`) |
| `Option<T>` | `Null` لـ `None`؛ ولـ `Some` محتواها محوَّلًا | `None` لـ `Null`؛ وكل ما سواه يُحوَّل إلى `T` داخل `Some` |

لنوعك الخاص اكتب `impl`. وداخل `from-json` يحوّل `field` عضوًا واحدًا في كل مرة.

```lisp
(use std::json::Json std::json::JsonError std::json::ToJson std::json::FromJson)

(defstruct Point (x int) (y int))

(impl ToJson Point
  (defmethod to-json (self) Json
    (let ((ms (the Vector<#{string Json}> (Vector::new))))
      (push ms (tuple "x" (to-json self::x)))
      (push ms (tuple "y" (to-json self::y)))
      (Json::Object ms))))

(impl FromJson Point
  (defmethod from-json ((j Json)) Result<Point, JsonError>
    (match (field j "x")
      ((Err e) (Result::Err e))
      ((Ok x) (match (field j "y")
                ((Err e) (Result::Err e))
                ((Ok y) (Result::Ok (make-instance 'Point :x x :y y))))))))

(match (Json::parse "[{\"x\": 1, \"y\": 2}, {\"x\": 3, \"y\": 4}]")
  ((Ok j)
   (match (the Result<Vector<Point>, JsonError> (Vector::from-json j))
     ((Ok ps) (println "~a" (to-json ps)))   ; [{"x":1,"y":2},{"x":3,"y":4}]
     ((Err e) (println "~a" (message e)))))
  ((Err e) (println "~a" (message e))))
```

حين يفشل التحويل تسبق رسالتَه الموضعُ الذي فشل فيه داخل القيمة: `[1]` لعنصر مصفوفة، و`"y"` لعضو كائن
(`[1]: "y": expected an integer, found a string`).
