<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Функції `std::encoding`. Вони перетворюють байти на текст Base64 (RFC 4648) і назад. Байти — це `Vector<int>`
(кожен елемент від 0 до 255), та сама форма, що її повертає `string->utf8`.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Назва | Форма | Тип | Опис |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` у вигляді тексту Base64. Елемент поза 0–255 спричиняє паніку |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Байти, які позначає текст Base64 `s` |
| `Base64Error` | — | `defenum` | `Err` функції `base64-decode`. Реалізує `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` у вигляді шістнадцяткового рядка, кожен байт — двома малими цифрами (`#(1 171)` — це `"01ab"`). Елемент поза 0–255 спричиняє паніку |

Є два ключові аргументи, з однаковим змістом для `base64-encode` і `base64-decode`.

| Ключове слово | Типово | Значення |
|---|---|---|
| `:url` | `false` | За `true` — абетка, безпечна для URL (останні дві цифри `-` `_` замість `+` `/`) |
| `:pad` | `true` | За `false` не додаються `=`, що доповнюють довжину до кратної 4 |

`base64-decode` суворий: послідовності байтів відповідає рівно один текст. `Err` дають:

- Символ поза абеткою (зокрема пробіли й переведення рядка) або символ іншої абетки, ніж обрано через `:url`
- Замало або забагато `=` за `:pad true`; будь-який `=` за `:pad false`; символ після `=`
- Остання цифра, біти якої, не використані жодним байтом, не дорівнюють 0 (`Zh==`)

Для символу поза абеткою повідомлення про помилку містить його стовпець (рахуючи з 1).
