<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Funções de `std::encoding`. Convertem entre bytes e texto Base64 (RFC 4648). Os bytes são um `Vector<int>` (cada
elemento de 0 a 255), a mesma forma que `string->utf8` retorna.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Nome | Forma | Tipo | Descrição |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` como texto Base64. Um elemento fora de 0 a 255 causa um pânico |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Os bytes que o texto Base64 `s` representa |
| `Base64Error` | — | `defenum` | O `Err` de `base64-decode`. Implementa `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` como string hexadecimal, cada byte com dois dígitos minúsculos (`#(1 171)` é `"01ab"`). Um elemento fora de 0 a 255 causa um pânico |

Há dois argumentos de palavra-chave, com o mesmo significado para `base64-encode` e `base64-decode`.

| Palavra-chave | Padrão | Significado |
|---|---|---|
| `:url` | `false` | Se `true`, o alfabeto seguro para URL (os dois últimos dígitos são `-` `_` em vez de `+` `/`) |
| `:pad` | `true` | Se `false`, não se acrescenta o `=` que torna o comprimento múltiplo de 4 |

`base64-decode` é estrito: uma sequência de bytes tem exatamente um texto. São um `Err`:

- Um caractere fora do alfabeto (inclusive espaços e quebras de linha), ou um do outro alfabeto que não o escolhido com `:url`
- Poucos ou muitos `=` com `:pad true`; qualquer `=` com `:pad false`; um caractere depois dos `=`
- Um último dígito cujos bits que nenhum byte usa não são 0 (`Zh==`)

Para um caractere fora do alfabeto, a mensagem de um erro inclui a coluna (contada a partir de 1).
