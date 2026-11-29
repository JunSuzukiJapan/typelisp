<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Externa processer

Typerna och metoderna i `std::process`, efter förebild av Rusts `std::process::Command` och Gos `os/exec`.
Ett program startas direkt, inte genom ett skal, och dess argument kommer fram precis som de gavs (inget
delar dem vid mellanslag eller expanderar `$`). Behövs skalets funktioner startar man `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Det som väntar är tasken, inte tråden.** Medan man väntar på att ett barn ska avslutas och medan man
läser dess utdata stannar bara den tasken; alla andra tasks fortsätter att köra (som med socketar, se
[Nätverk](network.md)).

## 1. Typer

| Typ | Betydelse |
|---|---|
| `Command` | Programmet som ska startas, med dess argument, miljövariabler, arbetskatalog och hur dess standardströmmar kopplas. Skapas med `Command::new` |
| `Child` | En startad barnprocess. Det som `spawn` returnerar |
| `Stdio` | Hur en standardström kopplas: `Inherit` (den här processens egen), `Piped` (genom ett rör), `Null` (till ingenting) |
| `ExitStatus` | Hur ett barn avslutades: en slutkod, eller signalen som avslutade det |
| `ProcessOutput` | Resultatet av `output`. Fälten är `status` (`ExitStatus`), `stdout` och `stderr` (båda `string`) |
| `pipe-stream` | Ett rör till en av barnets standardströmmar (tecken). Implementerar `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | Samma rör som byte. Implementerar `ByteInput` `ByteOutput` |
| `ProcessError` | `Err` när ett barn inte kunde startas (inget sådant program, ingen behörighet att köra det, ingen sådan katalog). Implementerar `Error` |

## 2. `Command`

Inställningsmetoderna ändrar själva `Command` och returnerar det, så de kan kedjas.

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Ett kommando som startar `program`. Utan `/` i namnet söks programmet i `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Lägger till ett argument |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Lägger till varje element i `as` som argument |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Sätter barnets miljövariabel `name`. Övriga variabler ärvs från den här processen |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Startar barnet i `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Hur standard in, ut och fel kopplas |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Startar barnet och returnerar direkt. En ström vars koppling inte ställts in är den här processens egen |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Startar barnet, väntar tills det avslutas och returnerar hur det avslutades. Standardkopplingarna är desamma som för `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Startar barnet, väntar tills det avslutas och returnerar hur det avslutades tillsammans med vad det skrev till standard ut och fel. Om inget annat ställts in är standard in `Null` och standard ut och fel `Piped` |

`output` läser standard ut och standard fel samtidigt, så ett barn som fyller den ena fastnar inte. Den läser
tecken; utdata som inte är UTF-8 läser man med `spawn` och rörets bytevy.

## 3. `Child`

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | Barnets standard in, ut och fel. `Some` bara för dem som kopplats med `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | Bytevyn av samma rör |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Väntar tills barnet avslutas och returnerar hur det avslutades. Ett nytt anrop returnerar samma sak |
| `kill` | `(kill c)` | `(Child)→()` | Avslutar barnet (`SIGKILL`). Anropa `wait` efteråt för att få veta hur det avslutades |
| `id` | `(id c)` | `(Child)→int` | Barnets process-ID |

Ett rör stängs med `close` (inte av GC, som med filer). Att stänga barnets standard in är det som får
barnet att läsa slutet på sin indata. För ett barn som startats med `spawn` kan den här processen inte städa
efter det förrän `wait` har anropats.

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

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Om det avslutades med slutkod 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | Slutkoden. `None` om en signal avslutade det |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Numret på signalen som avslutade barnet. `None` om det avslutades med en slutkod |

## 5. Där de inte finns

Externa processer finns bara i native körbara filer och i `typl`. Vid kompilering för WebAssembly eller
ett mikrokontrollerkort avvisas ett program som använder externa processer redan vid kompileringen.
