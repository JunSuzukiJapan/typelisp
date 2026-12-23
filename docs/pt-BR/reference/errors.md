<!-- translated-from: docs/ja/reference/errors.md @ 5afb97eccb764715e8dc752b1444cec1bc0dde97 -->
# Mensagens de erro

O que significam as principais mensagens de erro do `typl` e como corrigi-las.

## 1. Como ler um erro

Os erros são escritos na saída de erro padrão nesta forma:

```text
error: arquivo:linha:coluna: tipo: mensagem
```

O `tipo` diz quando o erro foi encontrado.

| Tipo | Quando | Significado |
|---|---|---|
| `type error` | Antes da execução (na verificação) | Um erro de tipos ou de nomes. Essa forma não é executada |
| (sem tipo) | Na leitura ou na verificação | Um erro de sintaxe como parênteses desbalanceados, ou um nome que não é encontrado |
| `panic` | Durante a execução | Uma falha irrecuperável. O programa para depois de executar a limpeza de `unwind-protect` |

As linhas que começam com `warning:` são avisos, e o processamento continua.

`arquivo:linha:coluna` aponta para a expressão com o erro. Para um erro em tempo de execução que acontece
dentro de uma função da biblioteca padrão, aponta para o lugar onde o programa chamou essa função. Alguns
erros não têm posição (como `error: panic: ...`).

Exemplo:

```text
error: main.typl:1:24: type error: type mismatch: expected `i32`, found `string`
```

Significa que a expressão da linha 1, coluna 24 de `main.typl` era uma `string` onde se esperava um `i32`.

## 2. Erros na verificação

Erros encontrados antes da execução. A forma não é executada até que sejam corrigidos.

### 2.1 Tipos

| Mensagem | Significado e correção |
|---|---|
| ``type mismatch: expected `T`, found `U` `` | Há uma expressão do tipo `U` onde se precisa do tipo `T`. Não há conversões implícitas; para números, converta com `(as T x)`. `int` e `i32` também são tipos diferentes |
| ``integer literal 300 is out of range for u8 (0..=255)`` | O literal não cabe no tipo. Se quiser recortá-lo, escreva `(as u8 300)` |
| ``unknown type `foo`: no type of that name is visible here. ...`` | Não há tipo com esse nome. Defina o tipo antes da primeira forma que o usa (tipos não têm declaração antecipada). Se você quis dizer uma variável de tipo, escreva-a em uma posição de declaração como `<foo>` depois do nome da função ([Referência de sintaxe 3.6](syntax.md#36-defstruct--estruturas-tipos-definidos-pelo-usuário)) |
| ``cannot infer type argument `t` for `Vector::new` `` | Não é possível determinar um argumento de tipo. Escreva o tipo com `the`, como em `(the Vector<int> (Vector::new))` |
| ``non-exhaustive match on `color`: 1/2 variants covered`` | O `match` não trata todas as variantes. Adicione ramos para as variantes que faltam, ou um ramo `_` |
| ``type `pt` does not implement trait `std::cmp::Equal` required by `:where` clause on type parameter `T` `` | A função exige um trait que o tipo que você passou não implementa. Escreva `(impl Equal pt ...)` ([Traits padrão](functions/traits.md)) |
| ``equal: `pt` does not implement `Equal` `` | `equal` foi escrito para um tipo que não implementa `Equal`. Escreva `(impl Equal pt ...)`, ou use `eq`/`eql`, que comparam por identidade, ou `equalp`, que compara por estrutura |
| ``` `sq` does not implement `shape`, so it cannot be used as `:dyn shape` ``` | Um valor de um tipo que não implementa o trait foi passado onde se espera um `:dyn`. Escreva o `impl` |
| ``` `error` is a trait, not a type — write `:dyn error` for a trait object ``` | Um nome de trait foi escrito onde vai um tipo. Escreva `:dyn Error` |
| ``if: (if cond then else)`` | O `if` tem a forma errada. `if` exige um ramo else. Quando não precisar dele, use `when` |

### 2.2 Nomes

| Mensagem | Significado e correção |
|---|---|
| `no such function: bar` | Não há função nem método com esse nome. Confira a grafia |
| ``no method `upcase` for type `int` (the type of the first argument, which selects the method); `upcase` is a method of `char`, `string` `` | Os métodos são selecionados pelo tipo do primeiro argumento. Existe um método com esse nome, mas não para o tipo do primeiro argumento (`int` aqui). O fim da mensagem lista os tipos que têm o método (para um método escrito para uma instância, a instância, como `box<int>`) |
| ``no method `twice` for type `box<string>` (the first parameter of the function this value is expected to be, which selects the method); `twice` is a method of `box<int>` `` | Um método passado como valor é escolhido pelo tipo do primeiro parâmetro do tipo de função como o qual é passado. Esse tipo (aqui `box<string>`) não tem um método com esse nome. O fim da mensagem lista os tipos que o têm |
| `unbound variable: y` | Não há variável com esse nome. Confira a grafia e o escopo do vínculo (ela está sendo usada fora do seu `let`?) |
| ``cannot define variable `f`: a function of that name already exists here — a name has one meaning, whether a function, a variable or a macro`` | Foi dado o mesmo nome a duas entre uma função, uma variável global e uma macro num mesmo módulo. Renomeie uma delas ([Referência de sintaxe 3.10](syntax.md#310-module--use--namespaces)) |
| ``` `point` has no static method `new`; a struct's methods are written in its `impl`, ...``` | Nenhum `new` é gerado para uma estrutura. Crie o valor com `make-instance` ou escreva um `new` em `impl` ([Referência de sintaxe 3.5](syntax.md#35-impl--métodos-de-um-tipo)) |
| `impl: a method is written (defun name (params...) ReturnType body...), or (pub defun ...) to make it public` | Falta `defun` num item de `impl` ou `deftrait`. Escreva `(defun name (self) ...)`, não `(name (self) ...)` ([Referência de sintaxe 3.5](syntax.md#35-impl--métodos-de-um-tipo)) |
| ``defmethod: there is no `defmethod`; a method is a `defun` inside an `impl` — ...`` | Foi escrito `defmethod`. Escreva um método como um `defun` dentro de um `impl`; para dar a vários tipos um método com o mesmo nome, ou acrescentar um a um tipo da biblioteca padrão, use um trait ([Referência de sintaxe 3.5](syntax.md#35-impl--métodos-de-um-tipo)) |
| ``defstruct: (:constructor ...) is gone — ...`` | Não existe a opção `:constructor`. O construtor é escrito em `impl` como método estático |
| ``method box::m: `box` has a `m` for every instantiation already, so an `impl` of `box<int>` cannot define its own ...`` | Um método de um mesmo nome foi escrito tanto num `impl` cujos parâmetros de tipo são variáveis (`Box<T>`) quanto no `impl` de uma instância (`Box<int>`), em qualquer ordem. Mantenha só um deles ([Referência de sintaxe 3.5](syntax.md#35-impl--métodos-de-um-tipo)) |
| ``impl show box<int>: `box` implements `show` for every instantiation already, ...`` | O mesmo trait foi implementado para `Box<T>` e para `Box<int>`. Mantenha só um deles |
| ``use: unresolved `nosuch` `` | O módulo indicado em `use` não foi encontrado. Para saber como os nomes de arquivo correspondem aos caminhos de módulo, consulte [Referência de sintaxe 3.11](syntax.md#311-arquivos-e-módulos-projetos-com-vários-arquivos) |
| `unresolved path: c::hidden` | O módulo existe, mas o nome não, ou não é visível porque falta `pub` |
| `circular module dependency: a -> b -> a` | Os módulos se usam mutuamente com `use`. Mova a parte compartilhada para um módulo separado |
| ``return-from: no enclosing block named `nope` `` | Nenhum `block` com o nome dado a `return-from` o envolve. O bloco de uma função só pode ser usado dentro dessa função |

### 2.3 Chamadas

| Mensagem | Significado e correção |
|---|---|
| `f: expected 1 argument(s), got 2` | O número de argumentos não bate |
| `f: unknown keyword argument :b` | Foi passado um argumento de palavra-chave que a função não tem |
| `circle: expected 1 field(s), got 2` | O número de valores passados a uma variante de enum não corresponde ao número de campos dessa variante |
| ``make-instance point: slot `y` is not given and has no default`` | Um campo sem valor padrão não foi dado a `make-instance` |
| ``make-instance point: no slot `z` (its slots are `x`, `y`)`` | Foi dado um campo que a estrutura não tem |
| ``make-instance geo::pt: slot `secret` is not `pub`, so it can be given only inside module `geo` `` | Um campo que não é `pub` foi dado fora do módulo que define o tipo. Peça a esse módulo um construtor `pub` |
| ``` `box::make` is written for `box<int>`, `box<string>`; the type the call is expected to return picks one, ...``` | Os `impl` de várias instâncias têm um método estático com esse nome, e nada decide qual chamar. Indique o tipo esperado, como em `(the Box<int> (Box::make))` |
| ``compile: `box::twice` is written for more than one instantiation of `box`; name one: ...`` | Um método escrito por instância foi passado a `compile`, `trace`, `documentation` e afins só pelo nome do tipo. Escreva a instância, como em `box<int>::twice` |
| ``setf: cannot assign to constant `k` `` | Houve atribuição a um nome definido com `defconstant`. Se ele precisa mudar, use `defvar` |
| ``defsignature: `later` has no definition in this file — a declaration promises one`` | Uma função declarada com `defsignature` não está definida |
| ``format: ~/nosuch/ calls what (nosuch arg colon at) with arg a `string` would: no such function: nosuch`` | A chamada `(nosuch arg colon at)` escrita nesse lugar não pode ser resolvida. Defina um método do tipo do argumento ou uma função ([Diretivas de formato, capítulo 5](functions/format.md#5-name)) |
| ``format: ~/brief/ can be handed an element of a list argument, whose type is only `Sexpr` — ...`` | Um `~/name/` foi escrito onde recebe os elementos de uma lista, como dentro de `~{`. O tipo dos elementos não decide o que chamar |

## 3. Erros de leitura

| Mensagem | Significado e correção |
|---|---|
| `unexpected end of input while reading a list` | Falta um parêntese de fechamento. A posição aponta onde a leitura terminou (como o fim do arquivo), então procure o parêntese de abertura |

## 4. Erros em tempo de execução (panic)

| Mensagem | Significado e correção |
|---|---|
| `panic: divide by zero` | Divisão por zero com inteiros ou racionais. A divisão por zero em ponto flutuante não causa panic; dá `inf`/`NaN` |
| `panic: unwrap: called on None` | `unwrap` foi aplicado a `None`. Trate o caso `None` com `match` ou `unwrap-or` |
| `panic: Vector: index 5 out of bounds` | Um índice fora do intervalo. Verifique o comprimento com `len`, ou use uma função que devolva `None` fora do intervalo (`nth`, `pop` etc.) |
| `panic: an integer argument does not fit a fixnum` | Um `int` que não cabe em 63 bits foi passado a um argumento que recebe um índice ou uma contagem |
| `throw: no enclosing (catch 'oops) for this throw` | Um `throw` foi executado sem nenhum `catch` envolvente com a mesma etiqueta |
| ``panic: throw: `oops` carries `...`, but the nearest (catch 'oops) carries `...` `` | Um `throw` chegou a um `catch` da mesma tag que carrega outro tipo |
| `panic: <message>` | O programa chamou `(panic "<message>")`. Um `assert` que falha dá `assertion failed: ...` |

Um `panic` para o processo inteiro mesmo quando acontece dentro de uma tarefa
([Referência de sintaxe 12.4](syntax.md#124-interação-com-outros-recursos)). Expresse com `Result` as falhas
das quais você quer se recuperar ([capítulo 9 da Referência de sintaxe](syntax.md#9-política-de-tratamento-de-erros)).

## 5. Avisos

| Mensagem | Significado |
|---|---|
| ``warning: redefining function `f` `` | Uma função com o mesmo nome foi definida de novo. A definição posterior passa a valer. Aparece normalmente quando você corrige uma definição no REPL |
