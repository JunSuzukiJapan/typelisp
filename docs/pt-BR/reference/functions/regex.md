<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Expressões regulares

Os tipos e métodos de `std::regex`. A sintaxe e o significado são os do crate `regex` do Rust,
e a busca leva tempo proporcional ao comprimento da string examinada. Por isso não há
retrorreferências (`\1`) nem asserções de lookahead ou lookbehind (`(?=...)` e afins).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Dentro de um literal de string, `\` se escreve `\\` (`"\\d"` é a expressão regular `\d`).

Toda posição é uma **posição de caractere**, contada como em `length`, `ref` e
`substring`. Quando `(find re "あい 42")` casa com os dígitos, `start` é 3, não o número de bytes 7.

## 1. Tipos

| Tipo | Significado |
|---|---|
| `Regex` | Uma expressão regular compilada. Criada com `Regex::new` |
| `RegexMatch` | Uma correspondência: onde começa e termina, e o que casou |
| `Captures` | Uma correspondência, e o que cada grupo casou |
| `RegexError` | O `Err` de `Regex::new` quando o padrão não é uma expressão regular. Implementa `Error` |

Chamar `Regex::new` duas vezes com o mesmo padrão reaproveita a expressão compilada na primeira vez.
Criá-la dentro de um laço não a compila de novo.

## 2. `Regex`

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Compila `pattern`. Se não for uma expressão regular, `Err`, cuja mensagem mostra o que está errado e onde no padrão |
| `as-str` | `(as-str re)` | `(Regex)→string` | O padrão que foi compilado |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Se casa em algum lugar de `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | A correspondência mais à esquerda |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Todas as correspondências, da esquerda para a direita. As sobrepostas não contam |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | A correspondência mais à esquerda, e o que cada grupo casou |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | Os `Captures` de cada correspondência que `find-all` encontra |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | A string com a correspondência mais à esquerda substituída por `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | A string com todas as correspondências substituídas |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | As partes entre as correspondências. Correspondências vizinhas deixam uma string vazia entre si (como o `split` de `string`) |

Em `rep`, `$1` é o que o grupo 1 casou, `${name}` o que um grupo nomeado casou e `$$` um `$`
literal. `$1x` é lido como o grupo chamado `1x` e vira uma string vazia; para seguir um grupo com
mais caracteres, escreva `${1}x`.

## 3. `RegexMatch`

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | A posição onde a correspondência começa |
| `end` | `(end m)` | `(RegexMatch)→int` | A posição onde a correspondência termina (logo depois do seu último caractere) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | O texto que casou |

## 4. `Captures`

O grupo 0 é a correspondência inteira; de 1 em diante, os grupos são numerados pelo seu `(` contando da esquerda.

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | O número de grupos, incluindo o grupo 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | O que o grupo `i` casou. `None` para um grupo que não participou da correspondência e para um número que nenhum grupo tem |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | O que `(?<group>...)` casou |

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

## 5. Onde não estão disponíveis

Expressões regulares estão disponíveis nos alvos que têm a biblioteca padrão (nativo,
`wasm32-wasip1`, `wasm32-unknown-unknown`). Ao compilar para uma placa de microcontrolador, um
programa que usa expressões regulares é recusado já na compilação.
