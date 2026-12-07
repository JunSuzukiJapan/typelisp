<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

أنواع `std::http` ودواله: عميل وخادم HTTP/1.1. ويُتكلَّم `https` فوق TLS (`tls-connect` في [الشبكة](network.md)).

```lisp
(use std::http::http-get)

(match (http-get "https://example.com/")
  ((Ok r) (println "~a ~a" r::status (text r)))
  ((Err e) (println "~a" (message e))))
```

```lisp
(use std::http::Request std::http::Response std::http::http-serve)

(defun route ((r Request)) Response
  (if (equal r::target "/")
      (Response::new 200 "hello\n")
      (Response::new 404 "not found\n")))

(http-serve "127.0.0.1" 8080 route)   ; لا يعود إلا إذا فشل الاستماع
```

**تبادل واحد لكل اتصال.** يرسل العميل والخادم كلاهما `Connection: close` ويغلقان الاتصال بعد الاستجابة. ولا يُدعَم
keep-alive ولا HTTP/2 ولا الضغط (`Content-Encoding`).

**الذي ينتظر هو المهمة لا الخيط.** انتظار الاتصال أو الإرسال أو الاستقبال يوقف تلك المهمة وحدها (كما في
[الشبكة](network.md)). ويبدأ الخادم مهمة لكل اتصال.

## 1. الأنواع

| النوع | المعنى |
|---|---|
| `Request` | طلب. حقوله `method` و`target` (المسار والاستعلام) و`headers` (`Vector<#{string string}>` بترتيب كتابتها) و`body` (`Vector<int>`) |
| `Response` | استجابة. حقولها `status` (`int`) و`reason` و`headers` و`body` (`Vector<int>`) |
| `HttpError` | `Err` تبادل فشل (لا اتصال، أرسل الطرف الآخر شيئًا ليس HTTP، إعادات توجيه كثيرة جدًا، طلب لا يمكن إرساله). يطبّق `Error` |

المتن بايتات، و`Content-Length` عددها. ولقراءته سلسلةً استعمل `text`، ولقراءته JSON استعمل `body-json`.

## 2. العميل

| الاسم | الصيغة | النوع | الوصف |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | ترسل طلبًا وتعيد الاستجابة |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | ترسل `text` بترميز UTF-8 بالطريقة `POST`. قيمة `Content-Type` الافتراضية `text/plain; charset=utf-8` |

يبدأ `url` بـ `http://` أو `https://`. الكلمات المفتاحية لـ `http-request`:

| الكلمة المفتاحية | الافتراضي | المعنى |
|---|---|---|
| `:headers` | لا شيء | ترويسات تُضاف. أما `Host` و`User-Agent` و`Connection` و`Content-Length` فتُضاف تلقائيًّا |
| `:body` | فارغ | المتن المُرسَل (بايتات) |
| `:timeout` | `30.0` | الثواني قبل التخلي عن الاتصال |
| `:redirects` | `10` | أقصى عدد لإعادات التوجيه المتتبَّعة. وما زاد عليه `Err` |
| `:ca-file` | لا شيء | شهادات سلطة التصديق (PEM) التي تُفحَص بها شهادة الطرف في `https`. وإن أُغفلت فشهادات النظام |

تُتبَع إعادة التوجيه (301، 302، 303، 307، 308) إلى `Location` الخاص بها. وبعد 303، وبعد 301 أو 302 لطلب `POST`، يكون
الطلب التالي `GET` بلا متن (كما تفعل المتصفحات). أما 307 و308 فتستمران بالطريقة والمتن نفسيهما. ويمكن أن يكون
`Location` عنوان URL، أو مسارًا على الخادم نفسه (`/new`)، أو مسارًا نسبيًّا إلى المسار الحالي (`b`).

إذا اختلف أصل وجهة إعادة التوجيه (المخطط، المضيف، المنفذ) عن الأصل الأول، تُحذف الترويسات `Authorization`
و`Cookie` و`Proxy-Authorization` قبل المتابعة. ولا تُتَّبع إعادة التوجيه من `https` إلى `http`: إنها `Err`.

إذا لم تكن الطريقة رمزًا (token)، أو لم يكن اسم ترويسة رمزًا، أو كان في قيمة ترويسة أو في مسار `url` محرف
تحكم (فاصل أسطر مثلًا)، يُعاد `Err` دون إرسال شيء. لا يمكن لفاصل أسطر في قيمة أن يضيف ترويسات أو طلبات.

يُقرأ المتن بحسب `Content-Length` أو بصيغة `Transfer-Encoding: chunked`. وفي استجابة ليس فيها أيٌّ منهما يكون المتن كل
ما يصل حتى إغلاق الاتصال. ولا متن للاستجابة على `HEAD` ولا لـ 204 و304.

## 3. الخادم

| الاسم | الصيغة | النوع | الوصف |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | تستمع على `host` و`port` ثم تستدعي `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | تبدأ مهمة لكل اتصال على المستمع `l`، وتقرأ طلبًا واحدًا، وتعيد استجابة `handler` |

الكلمات المفتاحية:

| الكلمة المفتاحية | الافتراضي | المعنى |
|---|---|---|
| `:timeout` | `30.0` | الثواني حتى يصل الطلب كاملًا، والثواني حتى يُرسَل الرد كاملًا |
| `:max-header-bytes` | `65536` | أقصى عدد بايتات لسطر الطلب والترويسات معًا |
| `:max-body-bytes` | `10485760` | أقصى عدد بايتات للمتن |

لا تعود أيٌّ منهما، مع السبب، إلا حين يفشل `accept` (كأن يُغلَق المستمع بـ `close`). ولخادم `https` مرّر مستمعًا من
`tls-listen` إلى `http-serve-on`. ويُجاب الطلب الذي ليس HTTP بـ 400. وتُضاف إلى الاستجابة `Content-Length`
و`Connection: close`.

الطلب الذي يتجاوز الحدود يُجاب دون تسليمه إلى `handler`: 408 إن لم يصل كاملًا خلال `timeout` ثانية، و431
إن تجاوز سطر الطلب والترويسات `max-header-bytes`، و413 إن تجاوز المتن `max-body-bytes`. يُرفض
`Content-Length` الذي يتجاوز الحد فورًا؛ ويُعدّ المتن `chunked` أثناء قراءته. إن تعذّر إرسال الرد كاملًا خلال
`timeout` ثانية يُغلق الاتصال.

الرد الذي أعاده `handler` ولا يمكن كتابته (محرف تحكم في عبارة السبب أو في قيمة ترويسة، اسم ترويسة ليس رمزًا،
رمز حالة ليس من ثلاثة أرقام) لا يُرسَل؛ ويُجاب العميل بـ 500. لا يذكر المتن السبب. وتستمر الاتصالات الأخرى.

## 4. دوال `Request` و`Response`

| الاسم | الصيغة | النوع | الوصف |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | قيمة الترويسة `name`. تُقارن الأسماء بلا تفريق بين الحروف الكبيرة والصغيرة. والأولى إن تعددت |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | المتن مقروءًا بترميز UTF-8. و`None` إن لم يكن UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | المتن مقروءًا JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | استجابة بـ `status` وعبارة سببه المعتادة و`text` متنًا من النوع `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | استجابة بـ `value` متنًا من النوع `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | تضيف ترويسة وتعيد الاستجابة |

يُقرأ سطر الترويسة بايتًا لكل محرف (Latin-1، وهو ما تجيزه قواعد HTTP). ولوضع محارف خارج ASCII في قيمة، يجب أن يتفق
المرسل والمستقبل على ترميز.
