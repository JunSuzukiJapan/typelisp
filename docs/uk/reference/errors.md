<!-- translated-from: docs/ja/reference/errors.md @ 5afb97eccb764715e8dc752b1444cec1bc0dde97 -->
# Повідомлення про помилки

Що означають основні повідомлення про помилки від `typl` і як їх виправити.

## 1. Як читати помилку

Помилки пишуться в стандартний потік помилок у такому вигляді:

```text
error: file:line:column: kind: message
```

`kind` (вид) показує, коли помилку було виявлено.

| Вид | Коли | Значення |
|---|---|---|
| `type error` | До запуску (під час перевірки) | Помилка в типах або іменах. Ця форма не виконується |
| (без виду) | Під час читання або перевірки | Синтаксична помилка, як-от незбалансовані дужки, або ім'я, яке не вдається знайти |
| `panic` | Під час виконання | Невідновлюваний збій. Програма зупиняється після виконання очищення `unwind-protect` |

Рядки, що починаються з `warning:`, — це попередження, обробка триває.

`file:line:column` вказує на вираз із помилкою. Для помилки під час виконання, що трапляється всередині
функції стандартної бібліотеки, воно вказує на місце, де програма викликала цю функцію. Деякі помилки
не мають позиції (як-от `error: panic: ...`).

Приклад:

```text
error: main.typl:1:24: type error: type mismatch: expected `i32`, found `string`
```

Це означає, що вираз у рядку 1, стовпці 24 файлу `main.typl` був `string` там, де очікувався `i32`.

## 2. Помилки під час перевірки

Помилки, виявлені до запуску. Форма не виконується, доки їх не виправлено.

### 2.1 Типи

| Повідомлення | Значення та виправлення |
|---|---|
| ``type mismatch: expected `T`, found `U` `` | Вираз типу `U` стоїть там, де потрібен тип `T`. Неявних перетворень немає; для чисел перетворюйте через `(as T x)`. `int` і `i32` теж різні типи |
| ``integer literal 300 is out of range for u8 (0..=255)`` | Літерал не вміщується в тип. Якщо ви хочете його обрізати, напишіть `(as u8 300)` |
| ``unknown type `foo`: no type of that name is visible here. ...`` | Типу з такою назвою немає. Визначайте тип до першої форми, що його використовує (в типів немає випереджального оголошення). Якщо ви мали на увазі змінну типу, запишіть її на місці оголошення, як-от `<foo>` після назви функції ([Довідник із синтаксису 3.6](syntax.md#36-defstruct--структури-користувацькі-типи)) |
| ``cannot infer type argument `t` for `Vector::new` `` | Аргумент типу не вдається визначити. Запишіть тип через `the`, як-от `(the Vector<int> (Vector::new))` |
| ``non-exhaustive match on `color`: 1/2 variants covered`` | `match` не обробляє кожен варіант. Додайте гілки для відсутніх варіантів або гілку `_` |
| ``type `pt` does not implement trait `std::cmp::Equal` required by `:where` clause on type parameter `T` `` | Функція вимагає трейт, якого не реалізує переданий вами тип. Напишіть `(impl Equal pt ...)` ([Стандартні трейти](functions/traits.md)) |
| ``equal: `pt` does not implement `Equal` `` | `equal` написано для типу, який не реалізує `Equal`. Напишіть `(impl Equal pt ...)` або використайте `eq`/`eql`, що порівнюють за ідентичністю, чи `equalp`, що порівнює за структурою |
| ``` `sq` does not implement `shape`, so it cannot be used as `:dyn shape` ``` | Значення типу, що не реалізує трейт, передано туди, де очікується `:dyn`. Напишіть `impl` |
| ``` `error` is a trait, not a type — write `:dyn error` for a trait object ``` | Назву трейта записано там, де має стояти тип. Напишіть `:dyn Error` |
| ``if: (if cond then else)`` | `if` має неправильну форму. `if` вимагає гілки else. Коли вона не потрібна, використовуйте `when` |

### 2.2 Імена

| Повідомлення | Значення та виправлення |
|---|---|
| `no such function: bar` | Функції чи методу з такою назвою немає. Перевірте написання |
| ``no method `upcase` for type `int` (the type of the first argument, which selects the method); `upcase` is a method of `char`, `string` `` | Методи вибираються за типом першого аргументу. Метод із такою назвою існує, але не для типу першого аргументу (тут `int`). Наприкінці повідомлення перелічено типи, що мають цей метод (для методу, написаного для однієї конкретизації, — сама конкретизація, наприклад `box<int>`) |
| ``no method `twice` for type `box<string>` (the first parameter of the function this value is expected to be, which selects the method); `twice` is a method of `box<int>` `` | Метод, переданий як значення, вибирається за типом першого параметра того функціонального типу, як який його передають. Цей тип (тут `box<string>`) не має методу з такою назвою. Наприкінці повідомлення перелічено типи, що його мають |
| `unbound variable: y` | Змінної з такою назвою немає. Перевірте написання та область дії зв'язування (чи не використано її поза своїм `let`?) |
| ``cannot define variable `f`: a function of that name already exists here — a name has one meaning, whether a function, a variable or a macro`` | В одному модулі двом із функції, глобальної змінної та макросу дано одне ім'я. Перейменуйте одне з них ([Довідник із синтаксису 3.10](syntax.md#310-module--use--простори-імен)) |
| ``` `point` has no static method `new`; a struct's methods are written in its `impl`, ...``` | Для структури `new` не генерується. Створіть значення через `make-instance` або напишіть `new` в `impl` ([Довідник із синтаксису 3.5](syntax.md#35-impl--методи-типу)) |
| `impl: a method is written (defun name (params...) ReturnType body...), or (pub defun ...) to make it public` | В елементі `impl` або `deftrait` немає `defun`. Пишіть `(defun name (self) ...)`, а не `(name (self) ...)` ([Довідник із синтаксису 3.5](syntax.md#35-impl--методи-типу)) |
| ``defmethod: there is no `defmethod`; a method is a `defun` inside an `impl` — ...`` | Написано `defmethod`. Метод пишеться як `defun` усередині `impl`; щоб дати кільком типам метод з одним ім'ям або додати метод типу стандартної бібліотеки, використовуйте трейт ([Довідник із синтаксису 3.5](syntax.md#35-impl--методи-типу)) |
| ``defstruct: (:constructor ...) is gone — ...`` | Опції `:constructor` немає. Конструктор пишеться в `impl` як статичний метод |
| ``method box::m: `box` has a `m` for every instantiation already, so an `impl` of `box<int>` cannot define its own ...`` | Метод з однією назвою написано і в `impl`, де параметри типу — змінні (`Box<T>`), і в `impl` конкретизації (`Box<int>`), у будь-якому порядку. Залиште лише один ([Довідник із синтаксису 3.5](syntax.md#35-impl--методи-типу)) |
| ``impl show box<int>: `box` implements `show` for every instantiation already, ...`` | Той самий трейт реалізовано і для `Box<T>`, і для `Box<int>`. Залиште лише одну реалізацію |
| ``use: unresolved `nosuch` `` | Модуль, названий у `use`, не знайдено. Як імена файлів відповідають шляхам модулів, див. [Довідник із синтаксису 3.11](syntax.md#311-файли-та-модулі-багатофайлові-проєкти) |
| `unresolved path: c::hidden` | Модуль існує, але імені немає, або воно невидиме, бо не має `pub` |
| `circular module dependency: a -> b -> a` | Модулі підключають один одного через `use`. Винесіть спільну частину в окремий модуль |
| ``return-from: no enclosing block named `nope` `` | Жоден `block` із назвою, переданою в `return-from`, його не охоплює. Блок функції можна використовувати лише всередині цієї функції |

### 2.3 Виклики

| Повідомлення | Значення та виправлення |
|---|---|
| `f: expected 1 argument(s), got 2` | Кількість аргументів не збігається |
| `f: unknown keyword argument :b` | Передано іменований аргумент, якого функція не має |
| `circle: expected 1 field(s), got 2` | Кількість значень, переданих варіанту переліку, не збігається з кількістю його полів |
| ``make-instance point: slot `y` is not given and has no default`` | У `make-instance` не задано поле без значення за замовчуванням |
| ``make-instance point: no slot `z` (its slots are `x`, `y`)`` | Задано поле, якого немає в структурі |
| ``make-instance geo::pt: slot `secret` is not `pub`, so it can be given only inside module `geo` `` | Поле без `pub` задано поза модулем, де визначено тип. Попросіть цей модуль надати конструктор із `pub` |
| ``` `box::make` is written for `box<int>`, `box<string>`; the type the call is expected to return picks one, ...``` | В `impl` кількох конкретизацій є статичний метод із такою назвою, і ніщо не визначає, який викликати. Вкажіть очікуваний тип, як у `(the Box<int> (Box::make))` |
| ``compile: `box::twice` is written for more than one instantiation of `box`; name one: ...`` | Метод, написаний для конкретизації, передано в `compile`, `trace`, `documentation` тощо лише за назвою типу. Пишіть конкретизацію, як у `box<int>::twice` |
| ``setf: cannot assign to constant `k` `` | Присвоєно назві, визначеній через `defconstant`. Якщо її потрібно змінювати, використовуйте `defvar` |
| ``defsignature: `later` has no definition in this file — a declaration promises one`` | Функцію, оголошену через `defsignature`, не визначено |
| ``format: ~/nosuch/ calls what (nosuch arg colon at) with arg a `string` would: no such function: nosuch`` | Виклик `(nosuch arg colon at)`, записаний у цьому місці, не розв'язується. Визначте метод типу аргументу або функцію ([Директиви формату, розділ 5](functions/format.md#5-name)) |
| ``format: ~/brief/ can be handed an element of a list argument, whose type is only `Sexpr` — ...`` | `~/name/` записано там, де він отримує елементи списку, наприклад усередині `~{`. За типом елементів не можна визначити, що викликати |

## 3. Помилки читання

| Повідомлення | Значення та виправлення |
|---|---|
| `unexpected end of input while reading a list` | Бракує закривальної дужки. Позиція вказує на місце, де читання закінчилося (наприклад, кінець файлу), тож шукайте відкривальну дужку |

## 4. Помилки під час виконання (panic)

| Повідомлення | Значення та виправлення |
|---|---|
| `panic: divide by zero` | Ділення на нуль для цілих чи раціональних чисел. Ділення на нуль для чисел з рухомою комою не спричиняє panic; воно дає `inf`/`NaN` |
| `panic: unwrap: called on None` | `unwrap` застосовано до `None`. Обробіть випадок `None` через `match` або `unwrap-or` |
| `panic: Vector: index 5 out of bounds` | Індекс поза межами. Перевірте довжину через `len` або використайте функцію, що повертає `None` поза межами (`nth`, `pop` тощо) |
| `panic: an integer argument does not fit a fixnum` | В аргумент, що приймає індекс або кількість, передано `int`, який не вміщується в 63 біти |
| `throw: no enclosing (catch 'oops) for this throw` | `throw` виконався без охоплювального `catch` із тим самим тегом |
| ``panic: throw: `oops` carries `...`, but the nearest (catch 'oops) carries `...` `` | `throw` досяг `catch` з тією ж міткою, який несе інший тип |
| `panic: <message>` | Програма викликала `(panic "<message>")`. Невдалий `assert` дає `assertion failed: ...` |

`panic` зупиняє весь процес, навіть коли виникає всередині задачі
([Довідник із синтаксису 12.4](syntax.md#124-взаємодія-з-іншими-можливостями)). Збої, від яких ви хочете
відновлюватися, виражайте через `Result` ([Довідник із синтаксису, розділ 9](syntax.md#9-політика-обробки-помилок)).

## 5. Попередження

| Повідомлення | Значення |
|---|---|
| ``warning: redefining function `f` `` | Функцію з такою самою назвою визначено знову. Діє пізніше визначення. Зазвичай з'являється, коли ви виправляєте визначення в REPL |
