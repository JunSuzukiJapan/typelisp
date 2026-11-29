<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Processos externos

Os tipos e métodos de `std::process`, no modelo de `std::process::Command` do Rust e de `os/exec` do Go.
Um programa é iniciado diretamente, não por um shell, e seus argumentos chegam exatamente como foram dados
(nada os divide nos espaços nem expande `$`). Quando é preciso usar recursos do shell, inicie `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Quem espera é a tarefa, não a thread.** Enquanto se espera um filho terminar e enquanto se lê sua
saída, só essa tarefa para; todas as outras continuam rodando (como nos sockets; veja [Rede](network.md)).

## 1. Tipos

| Tipo | Significado |
|---|---|
| `Command` | O programa a iniciar, com seus argumentos, variáveis de ambiente, diretório de trabalho e o modo como seus fluxos padrão se conectam. Criado com `Command::new` |
| `Child` | Um processo filho iniciado. O que `spawn` devolve |
| `Stdio` | Como um fluxo padrão se conecta: `Inherit` (o deste processo), `Piped` (por um pipe), `Null` (a nada) |
| `ExitStatus` | Como um filho terminou: um código de saída, ou o sinal que o terminou |
| `ProcessOutput` | O resultado de `output`. Os campos são `status` (`ExitStatus`), `stdout` e `stderr` (ambos `string`) |
| `pipe-stream` | Um pipe para um fluxo padrão do filho (caracteres). Implementa `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | O mesmo pipe como bytes. Implementa `ByteInput` `ByteOutput` |
| `ProcessError` | O `Err` quando não foi possível iniciar um filho (o programa não existe, sem permissão para executá-lo, o diretório não existe). Implementa `Error` |

## 2. `Command`

Os métodos de configuração alteram o próprio `Command` e o devolvem, então podem ser encadeados.

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Um comando que inicia `program`. Sem `/` nele, o programa é procurado no `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Adiciona um argumento |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Adiciona cada elemento de `as` como argumento |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Define a variável de ambiente `name` do filho. As demais variáveis são herdadas deste processo |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Inicia o filho em `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Como a entrada, a saída e o erro padrão se conectam |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Inicia o filho e retorna na hora. Um fluxo cuja conexão não foi definida é o deste processo |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Inicia o filho, espera ele terminar e devolve como terminou. As conexões padrão são as de `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Inicia o filho, espera ele terminar e devolve como terminou junto com o que escreveu na saída e no erro padrão. Se não forem definidos, a entrada padrão é `Null` e a saída e o erro padrão são `Piped` |

`output` lê a saída e o erro padrão ao mesmo tempo, então um filho que encha um deles não trava. Ele lê
caracteres; uma saída que não é UTF-8 é lida com `spawn` e a visão em bytes do pipe.

## 3. `Child`

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | A entrada, a saída e o erro padrão do filho. `Some` só para os conectados com `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | A visão em bytes do mesmo pipe |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Espera o filho terminar e devolve como terminou. Chamar de novo devolve o mesmo |
| `kill` | `(kill c)` | `(Child)→()` | Termina o filho (`SIGKILL`). Para saber como terminou, chame `wait` depois |
| `id` | `(id c)` | `(Child)→int` | O ID de processo do filho |

Um pipe é fechado com `close` (não pelo GC, como nos arquivos). Fechar a entrada padrão do filho é o que
faz o filho ler o fim da sua entrada. Este processo só consegue liberar o que resta de um filho iniciado com
`spawn` depois que `wait` é chamado.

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

| Nome | Uso | Tipo | Significado |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Se terminou com código de saída 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | O código de saída. `None` se um sinal o terminou |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | O número do sinal que terminou o filho. `None` se terminou com um código de saída |

## 5. Onde não estão disponíveis

Processos externos só estão disponíveis em executáveis nativos e no `typl`. Ao compilar para
WebAssembly ou para uma placa de microcontrolador, um programa que usa processos externos é recusado já na
compilação.
