<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Externe processen

De typen en methoden van `std::process`, naar het voorbeeld van Rusts `std::process::Command` en Go's
`os/exec`. Een programma wordt direct gestart, niet via een shell, en zijn argumenten komen precies zo aan als
ze gegeven zijn (niets splitst ze op spaties of breidt `$` uit). Zijn shellfuncties nodig, start dan `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Wat wacht is de taak, niet de thread.** Terwijl er op het einde van een kind wordt gewacht en zijn uitvoer
wordt gelezen, stopt alleen die taak; alle andere taken blijven lopen (zoals bij sockets, zie
[Netwerk](network.md)).

## 1. Types

| Type | Betekenis |
|---|---|
| `Command` | Het te starten programma, met zijn argumenten, omgevingsvariabelen, werkmap en hoe zijn standaardstromen verbonden zijn. Gemaakt met `Command::new` |
| `Child` | Een gestart kindproces. Wat `spawn` teruggeeft |
| `Stdio` | Hoe een standaardstroom verbonden is: `Inherit` (die van dit proces), `Piped` (via een pipe), `Null` (met niets) |
| `ExitStatus` | Hoe een kind eindigde: een exitcode, of het signaal dat het beëindigde |
| `ProcessOutput` | Het resultaat van `output`. De velden zijn `status` (`ExitStatus`), `stdout` en `stderr` (beide `string`) |
| `pipe-stream` | Een pipe naar een standaardstroom van het kind (tekens). Implementeert `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | Dezelfde pipe als bytes. Implementeert `ByteInput` `ByteOutput` |
| `ProcessError` | De `Err` als een kind niet gestart kon worden (geen zulk programma, geen toestemming om het uit te voeren, geen zulke map). Implementeert `Error` |

## 2. `Command`

De instelmethoden veranderen het `Command` zelf en geven het terug, zodat je ze kunt koppelen.

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Een commando dat `program` start. Zonder `/` erin wordt het programma in `PATH` gezocht |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Voegt één argument toe |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Voegt elk element van `as` als argument toe |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Zet de omgevingsvariabele `name` van het kind. De andere variabelen erft het van dit proces |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Start het kind in `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Hoe standaardinvoer, -uitvoer en -fout verbonden zijn |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Start het kind en keert meteen terug. Een stroom waarvan de verbinding niet is ingesteld, is die van dit proces |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Start het kind, wacht tot het eindigt en geeft terug hoe het eindigde. De standaardverbindingen zijn die van `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Start het kind, wacht tot het eindigt en geeft terug hoe het eindigde, met wat het naar standaarduitvoer en -fout schreef. Tenzij ingesteld is standaardinvoer `Null` en zijn standaarduitvoer en -fout `Piped` |

`output` leest standaarduitvoer en standaardfout tegelijk, zodat een kind dat een van beide vol schrijft
niet vastloopt. Het leest tekens; uitvoer die geen UTF-8 is, lees je met `spawn` en de byteweergave van de pipe.

## 3. `Child`

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | Standaardinvoer, -uitvoer en -fout van het kind. `Some` alleen voor die met `Piped` verbonden zijn |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | De byteweergave van dezelfde pipe |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Wacht tot het kind eindigt en geeft terug hoe het eindigde. Nogmaals aanroepen geeft hetzelfde |
| `kill` | `(kill c)` | `(Child)→()` | Beëindigt het kind (`SIGKILL`). Roep daarna `wait` aan om te weten hoe het eindigde |
| `id` | `(id c)` | `(Child)→int` | Het proces-ID van het kind |

Een pipe sluit je met `close` (niet door de GC, net als bij bestanden). Sluit je de standaardinvoer van het
kind, dan leest het kind daar het einde van zijn invoer. Voor een kind dat met `spawn` is gestart, kan dit proces
pas opruimen als `wait` is aangeroepen.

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

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Of het met exitcode 0 eindigde |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | De exitcode. `None` als een signaal het beëindigde |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Het nummer van het signaal dat het kind beëindigde. `None` als het met een exitcode eindigde |

## 5. Waar ze niet beschikbaar zijn

Externe processen zijn alleen beschikbaar in native uitvoerbare bestanden en in `typl`. Bij compileren
voor WebAssembly of een microcontrollerbord wordt een programma dat externe processen gebruikt al bij het
compileren geweigerd.
