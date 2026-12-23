<!-- translated-from: docs/ja/guide/from-common-lisp.md @ 808be64f6e3fba0756a64e462bf4ebacdf632ed7 -->
# لمبرمجي Common Lisp

ترث typelisp صياغة Common Lisp (واختصارًا CL) وكثيرًا من أسماء دواله، لكنها لغة ذات أنواع ساكنة. ولهذا
لا تعمل شيفرة CL دائمًا كما هي. يجمع هذا الدليل المواضع التي يتعثر فيها عادةً من اعتادوا CL، مع كيفية
إعادة كتابة الشيفرة.

## 1. لا يوجد `nil` ولا `t`

القيمتان المنطقيتان هما `true` و`false`. أما `nil` و`t` فغير معرَّفتين.

```lisp
(if (> x 0) "pos" "non-pos")
(defvar (debug bool) false)
```

- **لا يصلح شرطًا إلا `bool`.** كتابة `0` أو قائمة فارغة كشرط خطأ في الأنواع. ولا توجد قاعدة
  "كل ما عدا nil صحيح".
- **لا يمكن حذف فرع else في `if`.** `(if c x)` خطأ. وعندما لا تحتاج إلى فرع else استخدم
  `when` / `unless`.
- **يُعبَّر عن "لا قيمة" بـ `Option<T>`.** والدالة التي كانت تعيد nil في CL بمعنى "لم يُعثر عليه"
  تعيد هنا `(Some x)` أو `None`.

  ```lisp
  (match (position 3 (iter v))
    ((Some i) (println "found at ~a" i))
    ((None) (println "not found")))
  ```

- القائمة الفارغة `()` هي بحسب السياق إما قيمة النوع Unit (القيمة الراجعة من دالة لا تعيد شيئًا) أو
  القائمة الفارغة في بيانات التعبيرات الرمزية (S-expression). وهي قيمة مختلفة عن `false`.

## 2. كتابة الأنواع

يجب أن يكون لوسائط الدوال وقيمها الراجعة أنواع.

```lisp
(defun area ((w i32) (h i32)) i32
  (* w h))

(defun first-or<T> ((v Vector<T>) (default T)) T      ; دالة عامة (generic)
  (unwrap-or (first (iter v)) default))
```

- لا يمكن كتابة تعريف بلا أنواع مثل `(defun f (x) x)`.
- المتغيرات العامة مثل `defvar` تحتاج أيضًا إلى نوع: `(defvar (count int) 0)`.
- `the` ليست فحصًا وقت التشغيل بل توصيف لفاحص الأنواع.
- **لا توجد طريقة لفحص الأنواع وقت التشغيل.** لا يوجد `typep` ولا `type-of` لأن نوع كل قيمة يتثبت وقت
  الترجمة. ولقبول أحد عدة أنواع اصنع نوع مجموع بـ `defenum` أو استخدم سمة (trait).
- يعرّف `deftype` اسمًا مستعارًا لنوع. ولا يمكن صنع نوع يصف مدى من القيم مثل
  `(deftype small () '(integer 0 9))`.

نوع العدد الصحيح الافتراضي `int` ذو دقة اعتباطية؛ فمثل integer في CL لا يوجد حد أعلى لحجمه. وتوجد أيضًا
الأنواع ذات العرض الثابت من `i8` إلى `i32` ومن `u8` إلى `u32`. ولا يوجد نوع عدد صحيح بعرض ثابت 64 بت.

## 3. الدوال كقيم

لا تفصل typelisp بين مساحتي أسماء الدوال والمتغيرات. ويمكن تمرير اسم دالة كقيمة كما هو. ولا يوجد `#'`
ولا `funcall`. والماكروهات أيضًا في مساحة الأسماء نفسها، فلا يمكن داخل وحدة واحدة أن
يحمل اثنان من دالة ومتغير عام وماكرو الاسم نفسه (بخلاف CL، لا يمكن أن توجد دالة باسم `list` إلى جانب متغير
باسم `list`).

```lisp
(defun twice ((x int)) int (* 2 x))
(defun apply-to ((f (fn (int) int)) (x int)) int
  (f x))                                  ; استدعها مباشرة لا بـ funcall

(apply-to twice 5)                        ; twice وليس #'twice
```

- يمكن أيضًا تمرير الدوال المضمنة مثل `+` و`1+` كقيم كما هي حيث يكون نوع الوسيط ثابتًا، كما في
  `(fn (int) int)`. وعند تمرير إحداها إلى دالة عامة مثل `foldl` أو `map` لا يُعرف `+` أي نوع هو المقصود،
  فغلّفها بـ `lambda`.

  ```lisp
  (apply-to 1+ 5)                                          ; => 6
  (foldl (iter v) (lambda ((acc int) (x int)) int (+ acc x)) 0)
  ```

- تأخذ دوال التسلسلات **المجموعة أولًا والدالة ثانيًا**: `(map it f)` و`(filter it f)` و`(foldl it f init)`.
  وهذا عكس `(mapcar f list)` في CL.
- و`push` أيضًا يأخذ **المجموعة أولًا**: `(push v 3)`. ولا يمكن كتابته بترتيب CL، `(push 3 place)`، لأن
  التابع يُختار بنوع الوسيط الأول وحده (القسم 8).
- لا يمكن لـ `lambda` استخدام `&optional` ولا `&key` (يمكن استخدام `&rest`).
- **لا يمكن استدعاء دالة قبل تعريفها.** في CL يمكنك استدعاء دالة ستعرّفها لاحقًا، أما هنا فيعطي ذلك
  `no such function`. وفي الدوال المتبادلة الاستدعاء أعلن إحداها بـ `defsignature` أولًا.

  ```lisp
  (defsignature odd2 (i32) bool)
  (defun even2 ((n i32)) bool (if (= n 0) true (odd2 (- n 1))))
  (defun odd2 ((n i32)) bool (if (= n 0) false (even2 (- n 1))))
  ```

## 4. القوائم و Vector

ما يقابل قائمة CL هو **بيانات التعبيرات الرمزية (S-expression)** ونوعها `Option<Sexpr>` (والقائمة الفارغة
هي `None`). ولـ `(list 1 2 3)` و`'(a b c)` هذا النوع. وبيانات التعبيرات الرمزية هي ما تعمل عليه الماكرو
و`read`؛ أما لحاوية بيانات عادية فاستخدم **`Vector<T>`**.

| ما تريده | CL | typelisp |
|---|---|---|
| رأس تعبير رمزي وباقيه | `(car xs)` `(cdr xs)` | `(sexpr-car xs)` `(sexpr-cdr xs)` |
| المرور على قائمة تعبير رمزي | `(dolist (x xs) ...)` | المثل |
| تسلسل من عناصر من نوع واحد | قائمة أو متجه | `Vector<T>` |
| زوج | `(cons a b)` | `(cons a b)` (نوعه `cons-cell<A,B>`) |
| التحويل (mapping) | `(mapcar f xs)` | `(map (iter v) f)` |

`car` / `cdr` هما دالتا الوصول للزوج `cons-cell<A,B>` المصنوع بـ `cons`. ولا يمكن استخدامهما على قوائم
التعبيرات الرمزية.

يُكتب `Vector` بالصيغة `#(..)` كالمتجه في CL، ويُطبع أيضًا `#(..)`:

```lisp
(let ((v #(1 2)))
  (push v 3)
  (map (iter v) (lambda ((x int)) int (* x 10))))   ; => #(10 20 30)
```

وثمة ثلاثة فروق عن CL. يجب أن تكون العناصر كلها من النوع نفسه (`#(1 "a")` خطأ نوع). وكل تقييم ينشئ
متجهًا جديدًا، فتغييره لا يؤثر في التقييم التالي (وفي CL تكون نتيجة تعديل قيمة حرفية غير معرَّفة).
و`#()` الفارغ يحتاج إلى نوعه، كما في `(the Vector<int> #())`. والمصفوفة متعددة الأبعاد تُكتب
`#2A((1 2) (3 4))` كما في CL.

تعمل دوال التسلسلات مثل `map` و`filter` و`sort` و`find` على القيم التي تنفّذ السمة `Iter`. مرّر
`Vector` بعد تحويله إلى مكرِّر (iterator) بـ `(iter v)`.

يمكن استعمال `eq` و`eql` و`equalp` مع قيمة من أي نوع، كما في CL. أما `equal` فهو دالة السمة `Equal`، ولا
يُستعمل إلا مع الأنواع التي تنفّذها. وكل نوع مدمج ينفّذها، و`equal` القائمة هو `equal` في CL. ولنوعك الخاص
يحدد `(impl Equal النوع ...)` كيفية مقارنته. والمقارنة التي تستعملها `member` و`find` و`position` و`remove`
وأمثالها افتراضيًا هي `eql`، كما في CL. للبحث عن سلاسل أو قوائم بالمحتوى اكتب `:test equal`، كما في CL (لا
حاجة إلى `#'`):

```lisp
(member "b" (iter #("a" "b")))               ; => false (السلاسل المُنشأة كلٌّ على حدة ليست eql)
(member "b" (iter #("a" "b")) :test equal)   ; => true
```

ويختار `HashTable` أيضًا كيفية مقارنة المفاتيح بـ `:test` عند إنشائه، كما في `make-hash-table` في CL،
والافتراضي `eql`. لمفاتيح السلاسل اكتب `(HashTable::new :test 'equal)`.

## 5. لا توجد قيم متعددة

لا يوجد `values` ولا `multiple-value-bind`. والدوال التي تعيد عدة قيم في CL تعيد هنا زوجًا أو بنية.

| CL | typelisp |
|---|---|
| `(floor 7 2)` → 3, 1 | `(floor-div 7 2)` → قيمة `cons-cell` فيها `car` يساوي 3 و`cdr` يساوي 1 |
| `(decode-universal-time t)` → 9 قيم | بنية `decoded-time` |
| `(read-from-string s)` → القيمة والموضع | تعيد `(read-from-string s)` قيمة `cons-cell` من القيمة والموضع داخل `Result`. وللقيمة وحدها `(read s)` |

## 6. لا توجد متغيرات خاصة (ربط ديناميكي)

يربط `let` دائمًا ربطًا معجميًا (lexical). فإذا أعدت ربط متغير معرَّف بـ `defvar` باستخدام `let` فإن
الدوال المستدعاة من هناك ما زالت ترى القيمة الأصلية.

```lisp
(defvar (*depth* int) 1)
(defun show () () (println "~a" *depth*))
(let ((*depth* 2)) (show))       ; 2 في CL و1 في typelisp
```

ولتغيير متغير تحكم مثل `*print-base*` مؤقتًا استخدم `dlet`. فهو يسند القيمة ويستعيد الأصلية مهما كانت
طريقة مغادرة الجسم.

```lisp
(dlet ((*print-base* 16))
  (format false "~a" 255))       ; => "ff"
```

يعيد `dlet` كتابة المتغير العام نفسه، فليس ربطًا خاصًا بكل خيط (thread).

## 7. نظام الشروط (condition system) غير معتمد

لا يوجد `define-condition` ولا `handler-case` ولا `handler-bind` ولا `restart-case` ولا `error` ولا
`signal`. فهي لا تتلاءم جيدًا مع الأنواع الساكنة. وبدلًا منها يُستخدم هذان لغرضين مختلفين:

- **الإخفاقات القابلة للتعافي تعيد `Result<T,E>`.** يفصل المستدعي بين `Ok` / `Err` بـ `match`. ولا يوجد
  اختصار مثل `?` في Rust.

  ```lisp
(use std::num::parse-int)
  (match (parse-int "42x")
    ((Ok n) n)
    ((Err e) (progn (println "bad input: ~a" (message e)) 0)))
  ```

- **الإخفاقات غير القابلة للتعافي (الأخطاء البرمجية) هي `panic`.** `(panic "message")` وتمرير `None` إلى
  `unwrap` والقسمة على 0 وفهرس خارج النطاق كلها من هذا النوع، ويتوقف البرنامج. وتُنفَّذ عمليات التنظيف في
  `unwind-protect` قبل أن يتوقف.

وتتوحد أنواع الأخطاء بالسمة `Error`، وتعطي `(message e)` الرسالة. وطريقة صنع نوع خطأ خاص بك موجودة في
[Option وResult وأنواع الأخطاء](../reference/functions/option-result.md#3-أنواع-الأخطاء-والسمة-error).
ويمكن استخدام `assert` و`warn` كما في CL.

`catch` / `throw` / `unwind-protect` موجودة. لكن وسم `catch` يقتصر على رمز حرفي غير مُقيَّم
(`'done`)، و`throw` الذي يصل إلى `catch` بالوسم نفسه يحمل نوعًا آخر خطأ.

## 8. لا يوجد CLOS

لا يوجد `defclass` ولا `defgeneric` ولا دمج للتوابع (method combination).

- تُعرَّف أنواع البيانات بـ `defstruct` (البنى) و`defenum` (أنواع المجموع).
- لا يوجد `defmethod`. تُكتب التوابع بـ `defun` مجموعةً لكل نوع في `impl` (بصورة الـ impl الذاتي في Rust نفسها). ويتحدد الهدف **بالنوع الساكن للوسيط الأول** وحده؛ ولا يوجد إرسال متعدد.

  ```lisp
  (defstruct point (x i32) (y i32))

  (impl point
    (defun new ((x i32) (y i32)) point (make-instance 'point :x x :y y))   ; تابع ساكن
    (defun norm2 (self) i32 (+ (* self::x self::x) (* self::y self::y))))  ; تابع

  (norm2 (point::new 3 4))   ; => 25
  ```

- يُكتب التابع الافتراضي المخصص على `t` مع توابع أصناف بعينها باستعمال سمة.

  ```lisp
  (deftrait Describe ()
    (defun describe (self) string))
  (impl Describe int
    (defun describe (self) string "an int"))
  (impl<T> Describe T
    (defun describe (self) string "something"))

  (describe 1)     ; => "an int"
  (describe "s")   ; => "something"
  ```

- إذا أردت كتابة قريبة من `defgeneric` / `defmethod` في CL فيمكنك بناؤها بالماكرو. يتوسع `def-method` التالي إلى `impl` لسمة تحمل اسم التابع نفسه.

  ```lisp
  (defmacro def-generic (name params ret)
    `(deftrait ,name () (defun ,name (self ,@params) ,ret)))

  (defmacro def-method (name params ret &rest body)
    (match params
      ((Some (Sexpr::Cons (Sexpr::Cons var (Sexpr::Cons ty _)) more))
       `(impl ,name ,ty
          (defun ,name (self ,@more) ,ret
            (let ((,var self)) ,@body))))
      (_ (panic "def-method: the first parameter is (name Type)"))))

  (def-generic label ((prefix string)) string)
  (def-method label ((n int) (prefix string)) string
    (format false "~a: int ~a" prefix n))
  (def-method label ((s string) (prefix string)) string
    (format false "~a: string ~a" prefix s))

  (label 1 "a")     ; => "a: int 1"
  (label "x" "b")   ; => "b: string x"
  ```

  `defmethod` كلمة محجوزة، لذلك يحتاج الماكرو إلى اسم آخر. ولا يمكن حذف `def-generic`، وتستعمل كل التوابع ذات الاسم نفسه أنواع المعاملات (ما عدا المعامل الأول) ونوع الإرجاع المصرح بها فيه. وهنا أيضًا لا يحدد الهدف إلا نوع الوسيط الأول.
- ولإعطاء عمليات مشتركة بين الأنواع استخدم السمات (`deftrait` / `impl`). وللقيم التي يتحدد نوعها
  الملموس وقت التشغيل استخدم النوع `:dyn Trait`
  ([مرجع الصياغة 3.9](../reference/syntax.md#39-deftrait--impl--السمات)).

كيف يختلف `defstruct`:

- تُصنع القيم بـ `make-instance` كما في CLOS: `(make-instance 'point :x 1 :y 2)`. ولا يُنشأ `make-point`، ولا
  يوجد خيار `:constructor`. وإن أردت مُنشئًا له اسم، فاكتبه في `impl` تابعًا ساكنًا (`point::new` أعلاه).
- إضافة إلى `(x p)` يمكن كتابة دالة الوصول على الصورة `p::x`. وتُغيَّر بـ `(setf p::x 5)`.
- لا يُنشأ محمول (predicate) مثل `point-p`. ولا يوجد `:conc-name` ولا `:type` ولا `:named`.
- يرث `:include` الحقول فقط؛ ولا يصير النوع نوعًا فرعيًا من الأب.

## 9. وحدات بدلًا من الحزم

لا توجد حزم (packages). ومساحات الأسماء هي الوحدات، والملف وحدة بذاته. اكتب `module::name` بدلًا من
`pkg:symbol`، واجلب الأسماء بـ `use` ([الوحدات وتنظيم الملفات](modules.md)).

الكلمات المفتاحية `:foo` موجودة، وهي كما في CL تُقيَّم إلى نفسها وتنتمي إلى فضاء أسماء الكلمات المفتاحية
`keyword`. فـ `(std::symbol::symbol->string :foo)` تعيد `"foo"`، و`(intern "foo" "keyword")` تعيد `:foo`. والوسيط
الثاني لـ `intern` مسار وحدة بدلًا من اسم حزمة.

## 10. الفروق في القراءة والصياغة

- يُميَّز بين الأحرف الكبيرة والصغيرة. فـ `foo` و`Foo` رمزان مختلفان، ويُطبعان كما قُرئا. قارئ CL
  يحوّل إلى أحرف كبيرة افتراضيًا، أما typelisp فيقرأ الأسماء كما كُتبت، مثل CL حين تكون
  `readtable-case` هي `:preserve`. وتبدأ أسماء الأنواع بحرف كبير (`Option` و`Vector` وغيرهما).
- لا يوجد `#'` (القسم 3). ولا يمكن قراءة ثوابت الأعداد المركبة `#c(...)`؛ اصنع الأعداد المركبة بـ
  `(complex 1.0 2.0)`.
- تُكتب بنود `loop` الموسّعة بكلمات مفتاحية: `(loop :for i :from 1 :to 3 :collect i)`. أما `loop` التي لا
  تبدأ بكلمة مفتاحية فهي حلقة لانهائية بسيطة تُغادَر بـ `(break)` أو `(return value)`. وتغادر `return`
  أعمق حلقة (ولمغادرة دالة استخدم `return-from`).
- وجهة `format` هي `false` (إعادة سلسلة) أو `true` (الخرج القياسي) أو تدفق (stream). وموجِّهات التنسيق هي
  نفسها كما في CL.
- القراءة من سلسلة هي `(read "...")` والقراءة من تدفق هي `(read-sexpr s)`. وكلتاهما تعيد `Result`.
- القيمة الافتراضية لـ `*read-eval*` هي `false` (في CL هي `t`). لا يُقيَّم `#.` في النص المقروء بـ `read`
  وما شابهها إلا حين تكون `true`. أما `#.` في مصدر البرنامج نفسه فيُقيَّم دائمًا. ولقراءة البيانات فقط
  توجد `read-data` التي لا تستخدم `#.` ولا ماكروهات القارئ.
- تفحص `eval` أنواع التعبير المعطى قبل تقييمه وتعيد `Result`. والإشارات الأمامية غير ممكنة كما في
  الشيفرة المصدرية.
- لا يوجد `eval-when`.
- لا تستخدم أسماء الدوال اللاحقتين `?` أو `!`. وتُسمّى المحمولات بـ `-p` / `p` كما في CL (`zerop`
  و`sexpr-null`) أو بـ `is-` في أولها (`is-some`).

## 11. أهم الدوال المختلفة الأسماء

| CL | typelisp |
|---|---|
| `string-upcase` / `string-downcase` | `upcase` / `downcase` |
| `read` (من تدفق) | `read-sexpr` |
| `pathname` | `to-pathname` |
| إصدارات `floor` وأخواتها ذات الوسيطين | `floor-div` `ceiling-div` `round-div` `truncate-div` |
| `mapcar` | `map` (ترتيب الوسائط معكوس؛ القسم 4) |
| `length` (لمتجه) | `len` |
| `hash-table-count` | `count` / `size` |

قائمة الدوال موجودة في [الدوال المضمنة](../reference/functions/README.md).

## 12. أشياء أخرى غير موجودة

- `progv` و`symbol-function` و`symbol-value`
- `*readtable*` و`copy-readtable` و`readtable-case` (أما ماكرو القارئ نفسها فيمكن تعريفها بـ
  `set-macro-character`)
- المسارات المنطقية ومسارات البدل (wildcard)
- `input-stream-p` / `output-stream-p` (اتجاه التدفق يتحدد بنوعه)
