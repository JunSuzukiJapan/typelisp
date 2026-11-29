<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Регулярні вирази

Типи й методи `std::regex`. Синтаксис і зміст — як у крейті `regex` мови Rust, а пошук триває
час, пропорційний довжині рядка, що переглядається. Тому немає зворотних посилань (`\1`) і немає
переглядів уперед і назад (`(?=...)` тощо).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Усередині рядкового літерала `\` пишуть як `\\` (`"\\d"` — це регулярний вираз `\d`).

Кожна позиція — це **позиція символу**, що рахується так само, як у `length`, `ref` і
`substring`. Коли `(find re "あい 42")` знаходить цифри, `start` дорівнює 3, а не 7 (кількості байтів).

## 1. Типи

| Тип | Значення |
|---|---|
| `Regex` | Скомпільований регулярний вираз. Створюється через `Regex::new` |
| `RegexMatch` | Один збіг: де він починається й закінчується і що збіглося |
| `Captures` | Один збіг і те, що збіглося з кожною групою |
| `RegexError` | `Err` від `Regex::new`, коли шаблон не є регулярним виразом. Реалізує `Error` |

Повторний виклик `Regex::new` з тим самим шаблоном використовує вираз, скомпільований першого разу.
Створення його в циклі не компілює його знову.

## 2. `Regex`

| Назва | Використання | Тип | Значення |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Компілює `pattern`. Якщо це не регулярний вираз — `Err`, повідомлення якого показує, що і де в шаблоні не так |
| `as-str` | `(as-str re)` | `(Regex)→string` | Скомпільований шаблон |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Чи є збіг будь-де в `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | Найлівіший збіг |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Усі збіги зліва направо. Ті, що перекриваються, не враховуються |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | Найлівіший збіг і те, що збіглося з кожною групою |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `Captures` кожного збігу, який знаходить `find-all` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | Рядок, у якому найлівіший збіг замінено на `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | Рядок, у якому замінено всі збіги |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Частини між збігами. Між сусідніми збігами лишається порожній рядок (як у `split` для `string`) |

У `rep` `$1` — те, що збіглося з групою 1, `${name}` — те, що збіглося з іменованою групою, а
`$$` — сам символ `$`. `$1x` читається як група з іменем `1x` і дає порожній рядок, тож щоб після
групи йшли ще символи, пишуть `${1}x`.

## 3. `RegexMatch`

| Назва | Використання | Тип | Значення |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | Позиція, де починається збіг |
| `end` | `(end m)` | `(RegexMatch)→int` | Позиція, де закінчується збіг (одразу після його останнього символу) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Текст, що збігся |

## 4. `Captures`

Група 0 — увесь збіг; починаючи з 1 групи нумеруються за їхньою `(` зліва направо.

| Назва | Використання | Тип | Значення |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Кількість груп, включно з групою 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Те, що збіглося з групою `i`. `None` для групи, що не брала участі у збігу, і для номера, якого немає в жодної групи |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Те, що збіглося з `(?<group>...)` |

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

## 5. Де вони недоступні

Регулярні вирази доступні на цільових платформах зі стандартною бібліотекою (нативно,
`wasm32-wasip1`, `wasm32-unknown-unknown`). Під час компіляції для плати з мікроконтролером програму,
що використовує регулярні вирази, відхиляють уже на етапі компіляції.
