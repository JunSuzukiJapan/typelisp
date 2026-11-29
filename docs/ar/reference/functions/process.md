<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# العمليات الخارجية

أنواع `std::process` وطرائقه، على نمط `std::process::Command` في Rust و`os/exec` في Go. يُشغَّل البرنامج
مباشرةً لا عبر صدفة، وتصل وسائطه كما أُعطيت تمامًا (لا شيء يقسمها عند المسافات أو يوسّع `$`). وحين تلزم
ميزات الصدفة يُشغَّل `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**الذي ينتظر هو المهمة لا الخيط.** أثناء انتظار انتهاء الابن وأثناء قراءة مخرجاته تتوقف تلك المهمة وحدها،
وتستمر كل المهام الأخرى في العمل (كما في المقابس، انظر [الشبكات](network.md)).

## 1. الأنواع

| النوع | المعنى |
|---|---|
| `Command` | البرنامج المراد تشغيله مع وسائطه ومتغيرات بيئته ومجلد عمله وطريقة توصيل تدفقاته القياسية. يُنشأ بـ `Command::new` |
| `Child` | عملية ابن جرى تشغيلها. ما يعيده `spawn` |
| `Stdio` | طريقة توصيل تدفق قياسي: `Inherit` (تدفق هذه العملية نفسه)، `Piped` (عبر أنبوب)، `Null` (إلى لا شيء) |
| `ExitStatus` | كيف انتهى الابن: رمز خروج، أو الإشارة التي أنهته |
| `ProcessOutput` | نتيجة `output`. حقولها `status` (`ExitStatus`) و`stdout` و`stderr` (كلاهما `string`) |
| `pipe-stream` | أنبوب إلى أحد التدفقات القياسية للابن (حروف). ينفّذ `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | الأنبوب نفسه على هيئة بايتات. ينفّذ `ByteInput` `ByteOutput` |
| `ProcessError` | قيمة `Err` حين يتعذر تشغيل الابن (لا يوجد برنامج بهذا الاسم، لا إذن بتشغيله، لا يوجد هذا المجلد). ينفّذ `Error` |

## 2. `Command`

طرائق الضبط تغيّر `Command` نفسه وتعيده، فيمكن سلسلتها.

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | أمر يشغّل `program`. إن لم يحتوِ على `/` يُبحث عن البرنامج في `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | يضيف وسيطًا واحدًا |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | يضيف كل عنصر من `as` وسيطًا |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | يضبط متغير البيئة `name` للابن. وتُورَث بقية المتغيرات من هذه العملية |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | يشغّل الابن في `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | طريقة توصيل الإدخال والإخراج والخطأ القياسية |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | يشغّل الابن ويعود فورًا. التدفق الذي لم يُضبط توصيله هو تدفق هذه العملية نفسه |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | يشغّل الابن وينتظر انتهاءه ويعيد كيف انتهى. التوصيلات الافتراضية هي توصيلات `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | يشغّل الابن وينتظر انتهاءه ويعيد كيف انتهى مع ما كتبه إلى الإخراج والخطأ القياسيين. ما لم يُضبط، يكون الإدخال القياسي `Null` والإخراج والخطأ القياسيان `Piped` |

يقرأ `output` الإخراج القياسي والخطأ القياسي في آن واحد، فلا يتعطل ابن يملأ أحدهما. وهو يقرأ حروفًا؛ أما
المخرجات التي ليست UTF-8 فتُقرأ بـ `spawn` وبالعرض البايتي للأنبوب.

## 3. `Child`

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | الإدخال والإخراج والخطأ القياسية للابن. `Some` فقط لما وُصّل بـ `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | العرض البايتي للأنبوب نفسه |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | ينتظر انتهاء الابن ويعيد كيف انتهى. استدعاؤه مرة أخرى يعيد النتيجة نفسها |
| `kill` | `(kill c)` | `(Child)→()` | ينهي الابن (`SIGKILL`). ولمعرفة كيف انتهى يُستدعى `wait` بعده |
| `id` | `(id c)` | `(Child)→int` | معرّف عملية الابن |

يُغلق الأنبوب بـ `close` (لا يغلقه جامع المهملات، كما في الملفات). إغلاق الإدخال القياسي للابن هو ما يجعله
يقرأ عنده نهاية إدخاله. ولا تستطيع هذه العملية التنظيف بعد ابن شُغّل بـ `spawn` إلا بعد استدعاء `wait`.

```lisp
(use std::process::Command std::process::Stdio)

(match (spawn (stdout (stdin (Command::new "sort") (Stdio::Piped)) (Stdio::Piped)))
  ((Ok c)
   (match (stdin c)
     ((Some i) (write-line i "pear") (write-line i "apple") (close i))
     ((None) ()))
   (match (stdout c)
     ((Some o) (print "~a" (read-all o)) (close o))
     ((None) ()))
   (println "~a" (wait c)))
  ((Err e) (println "~a" (message e))))
;; apple
;; pear
;; exit code 0
```

## 4. `ExitStatus`

| الاسم | الاستخدام | النوع | المعنى |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | هل انتهى برمز الخروج 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | رمز الخروج. `None` إن أنهته إشارة |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | رقم الإشارة التي أنهت الابن. `None` إن انتهى برمز خروج |

## 5. حيث لا تتوفر

العمليات الخارجية متاحة فقط في الملفات التنفيذية الأصلية وفي `typl`. عند التصريف لـ WebAssembly أو للوحة
متحكم دقيق يُرفض البرنامج الذي يستعمل العمليات الخارجية في وقت التصريف.
