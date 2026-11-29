<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Функции `std::encoding`. Они преобразуют байты в текст Base64 (RFC 4648) и обратно. Байты — это `Vector<int>`
(каждый элемент от 0 до 255), та же форма, что возвращает `string->utf8`.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Имя | Форма | Тип | Описание |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` в виде текста Base64. Элемент вне 0–255 вызывает панику |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Байты, которые обозначает текст Base64 `s` |
| `Base64Error` | — | `defenum` | `Err` функции `base64-decode`. Реализует `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` в виде шестнадцатеричной строки, каждый байт — двумя строчными цифрами (`#(1 171)` — это `"01ab"`). Элемент вне 0–255 вызывает панику |

Есть два ключевых аргумента, с одинаковым смыслом для `base64-encode` и `base64-decode`.

| Ключевое слово | По умолчанию | Значение |
|---|---|---|
| `:url` | `false` | При `true` — алфавит, безопасный для URL (последние две цифры `-` `_` вместо `+` `/`) |
| `:pad` | `true` | При `false` не добавляются `=`, дополняющие длину до кратной 4 |

`base64-decode` строг: последовательности байтов соответствует ровно один текст. `Err` дают:

- Символ вне алфавита (в том числе пробелы и переводы строк) или символ другого алфавита, чем выбран через `:url`
- Слишком мало или слишком много `=` при `:pad true`; любой `=` при `:pad false`; символ после `=`
- Последняя цифра, у которой биты, не используемые ни одним байтом, не равны 0 (`Zh==`)

Для символа вне алфавита сообщение об ошибке содержит его столбец (считая с 1).
