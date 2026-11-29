<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Processi esterni

I tipi e i metodi di `std::process`, sul modello di `std::process::Command` di Rust e di `os/exec` di Go.
Un programma viene avviato direttamente, non attraverso una shell, e i suoi argomenti arrivano così come
sono (niente li divide agli spazi né espande `$`). Quando servono le funzioni della shell, si avvia `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Ad attendere è il task, non il thread.** Mentre si attende la fine di un figlio e mentre se ne legge
l'output, si ferma solo quel task; tutti gli altri continuano (come per i socket, vedi [Rete](network.md)).

## 1. Tipi

| Tipo | Significato |
|---|---|
| `Command` | Il programma da avviare, con i suoi argomenti, le variabili d'ambiente, la directory di lavoro e il modo in cui sono collegati i suoi flussi standard. Si crea con `Command::new` |
| `Child` | Un processo figlio avviato. Ciò che restituisce `spawn` |
| `Stdio` | Come è collegato un flusso standard: `Inherit` (quello di questo processo), `Piped` (tramite una pipe), `Null` (a niente) |
| `ExitStatus` | Come è terminato un figlio: un codice di uscita, o il segnale che l'ha terminato |
| `ProcessOutput` | Il risultato di `output`. I campi sono `status` (`ExitStatus`), `stdout` e `stderr` (entrambi `string`) |
| `pipe-stream` | Una pipe verso un flusso standard del figlio (caratteri). Implementa `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | La stessa pipe come byte. Implementa `ByteInput` `ByteOutput` |
| `ProcessError` | L'`Err` quando non è stato possibile avviare un figlio (programma inesistente, nessun permesso di esecuzione, directory inesistente). Implementa `Error` |

## 2. `Command`

I metodi di configurazione modificano il `Command` stesso e lo restituiscono, quindi si possono concatenare.

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Un comando che avvia `program`. Se non contiene `/`, il programma viene cercato in `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Aggiunge un argomento |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Aggiunge ogni elemento di `as` come argomento |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Imposta la variabile d'ambiente `name` del figlio. Le altre variabili sono ereditate da questo processo |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Avvia il figlio in `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Come sono collegati input, output ed errore standard |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Avvia il figlio e ritorna subito. Un flusso di cui non è stato impostato il collegamento è quello di questo processo |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Avvia il figlio, ne attende la fine e restituisce come è terminato. I collegamenti predefiniti sono quelli di `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Avvia il figlio, ne attende la fine e restituisce come è terminato insieme a ciò che ha scritto su output ed errore standard. Se non impostati, l'input standard è `Null` e output ed errore standard sono `Piped` |

`output` legge output ed errore standard contemporaneamente, quindi un figlio che ne riempie uno non
resta bloccato. Legge caratteri; un output che non è UTF-8 si legge con `spawn` e la vista a byte della pipe.

## 3. `Child`

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | Input, output ed errore standard del figlio. `Some` solo per quelli collegati con `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | La vista a byte della stessa pipe |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Attende la fine del figlio e restituisce come è terminato. Chiamarlo di nuovo restituisce lo stesso |
| `kill` | `(kill c)` | `(Child)→()` | Termina il figlio (`SIGKILL`). Per sapere come è terminato, chiamare poi `wait` |
| `id` | `(id c)` | `(Child)→int` | L'ID di processo del figlio |

Una pipe si chiude con `close` (non la chiude il GC, come per i file). Chiudere l'input standard del figlio
è ciò che gli fa leggere la fine del suo input. Per un figlio avviato con `spawn`, questo processo può fare
pulizia solo dopo che è stato chiamato `wait`.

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

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Se è terminato con codice di uscita 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | Il codice di uscita. `None` se l'ha terminato un segnale |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Il numero del segnale che ha terminato il figlio. `None` se è terminato con un codice di uscita |

## 5. Dove non sono disponibili

I processi esterni sono disponibili solo negli eseguibili nativi e in `typl`. Compilando per WebAssembly
o per una scheda a microcontrollore, un programma che usa processi esterni viene rifiutato già in
compilazione.
