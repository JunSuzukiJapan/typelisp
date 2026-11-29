<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Os tipos e funções de `std::json`. Eles leem texto JSON (RFC 8259) e escrevem valores como texto JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Números**: um número sem ponto decimal nem expoente é um `Int` (`int`, sem limite de dígitos e sem
arredondamento); qualquer outro é um `Float` (`f64`). `1` e `1.0` são lidos como valores diferentes e escritos de
volta como `1` e `1.0`.

**Objetos**: os membros ficam na ordem em que foram lidos e são escritos na mesma ordem. Uma chave que aparece
duas vezes fica duas vezes.

## 1. Tipos

| Tipo | Significado |
|---|---|
| `Json` | Um valor JSON. Suas variantes são `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) e `Object` (`Vector<#{string Json}>`: os pares de chave e valor, em ordem) |
| `JsonError` | O `Err` quando o texto lido não é JSON, ou quando um valor não tem a forma que um `from-json` pede. Implementa `Error` |
| `ToJson` | O trait dos tipos que se convertem em `Json`. Seu método é `(to-json x)` |
| `FromJson` | O trait dos tipos que se convertem a partir de `Json`. Seu método é o método estático `(T::from-json j)` |

Um valor `Json` é impresso como seu texto JSON por meio de `print-object` (tanto com `~a` quanto com `~s`).

## 2. Ler

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Lê `s`. Antes e depois do valor só pode haver espaço em branco |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Lê um valor do fluxo `s`, deixando sem ler o que vem depois. Chamar de novo lê o próximo valor |

A mensagem de um erro inclui a linha e a coluna em que o texto deixa de ser JSON
(`` expected a value but found `]` at line 2, column 3 ``). Ambas contam a partir de 1. Em `read-json`, contam a
partir de onde aquela chamada começou a ler.

A profundidade de aninhamento não tem limite. Ler um aninhamento profundo não usa a pilha.

## 3. Escrever

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Escreve o valor sem espaço em branco |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Escreve o valor com cada elemento de um array ou de um objeto em sua própria linha, recuado dois espaços por nível |

Dentro de uma string, só `"`, `\` e caracteres de controle (códigos abaixo de 32) são escapados. Todo outro
caractere é escrito como está. Um `Float` que é NaN ou infinito não tem número JSON, então escrevê-lo causa um pânico.

Para escrever em um fluxo, escreva `(write-string out (to-string j))`.

## 4. Examinar um valor

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | O valor do membro `key` de um objeto; o primeiro quando a chave aparece mais de uma vez. `None` quando não há essa chave e quando o valor não é um objeto |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | O elemento `i` de um array (a partir de 0). `None` fora do seu intervalo e quando o valor não é um array |
| `is-null` | `(is-null j)` | `(Json)→bool` | Se é `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | O valor de um `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | O valor de um `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | O valor de um `Float`; um `Int` convertido em `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | O valor de um `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Os elementos de um `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Os membros de um `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | O membro `key` de um objeto, convertido em `T`. Um membro ausente dá o que a conversão de `null` dá (`None` para um `Option<T>`), e um `Err` para um `T` que não se converte a partir de `null` |

`Json` é uma enumeração, então suas variantes também podem ser distinguidas com `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` e `FromJson`

| Tipo | Resultado de `to-json` | O que `from-json` aceita |
|---|---|---|
| `Json` | O próprio valor | Qualquer coisa |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (cada elemento convertido em `T`) |
| `Option<T>` | `Null` para `None`; para `Some`, o conteúdo convertido | `None` para `Null`; qualquer outra coisa convertida em `T`, em `Some` |

Para um tipo seu, escreva um `impl`. Dentro de `from-json`, `field` converte um membro de cada vez.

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

Quando uma conversão falha, a mensagem vem precedida de onde no valor ela falhou: `[1]` para um elemento de
array, `"y"` para um membro de objeto (`[1]: "y": expected an integer, found a string`).
