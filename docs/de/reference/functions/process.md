<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Externe Prozesse

Die Typen und Methoden von `std::process`, nach dem Vorbild von Rusts `std::process::Command` und Gos
`os/exec`. Ein Programm wird direkt gestartet, nicht über eine Shell, und seine Argumente kommen genau so
an, wie sie übergeben wurden (nichts teilt sie an Leerzeichen oder expandiert `$`). Braucht man Funktionen
der Shell, startet man `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Es wartet die Task, nicht der Thread.** Während auf das Ende eines Kindes gewartet und seine Ausgabe
gelesen wird, hält nur diese Task an; alle anderen Tasks laufen weiter (wie bei Sockets, siehe
[Netzwerk](network.md)).

## 1. Typen

| Typ | Bedeutung |
|---|---|
| `Command` | Das zu startende Programm mit seinen Argumenten, Umgebungsvariablen, seinem Arbeitsverzeichnis und der Art, wie seine Standardströme verbunden sind. Erzeugt mit `Command::new` |
| `Child` | Ein gestarteter Kindprozess. Das, was `spawn` zurückgibt |
| `Stdio` | Wie ein Standardstrom verbunden ist: `Inherit` (der dieses Prozesses), `Piped` (über eine Pipe), `Null` (mit nichts) |
| `ExitStatus` | Wie ein Kind geendet hat: ein Exit-Code oder das Signal, das es beendet hat |
| `ProcessOutput` | Das Ergebnis von `output`. Die Felder sind `status` (`ExitStatus`), `stdout` und `stderr` (beide `string`) |
| `pipe-stream` | Eine Pipe zu einem Standardstrom des Kindes (Zeichen). Implementiert `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | Dieselbe Pipe als Bytes. Implementiert `ByteInput` `ByteOutput` |
| `ProcessError` | Das `Err`, wenn ein Kind nicht gestartet werden konnte (kein solches Programm, keine Berechtigung zum Ausführen, kein solches Verzeichnis). Implementiert `Error` |

## 2. `Command`

Die Einstellungsmethoden ändern das `Command` selbst und geben es zurück, sodass man sie verketten kann.

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Ein Befehl, der `program` startet. Ohne `/` darin wird das Programm in `PATH` gesucht |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Fügt ein Argument hinzu |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Fügt jedes Element von `as` als Argument hinzu |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Setzt die Umgebungsvariable `name` des Kindes. Die übrigen Variablen erbt es von diesem Prozess |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Startet das Kind in `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Wie Standardeingabe, -ausgabe und -fehler verbunden sind |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Startet das Kind und kehrt sofort zurück. Ein Strom, dessen Verbindung nicht festgelegt wurde, ist der dieses Prozesses |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Startet das Kind, wartet auf sein Ende und gibt zurück, wie es geendet hat. Die Standardverbindungen sind die von `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Startet das Kind, wartet auf sein Ende und gibt zurück, wie es geendet hat, samt dem, was es auf Standardausgabe und -fehler geschrieben hat. Wenn nicht festgelegt, ist die Standardeingabe `Null` und Standardausgabe und -fehler sind `Piped` |

`output` liest Standardausgabe und Standardfehler gleichzeitig, sodass ein Kind, das einen davon füllt,
nicht hängen bleibt. Es liest Zeichen; Ausgabe, die kein UTF-8 ist, liest man mit `spawn` und der Byte-Sicht
der Pipe.

## 3. `Child`

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | Standardeingabe, -ausgabe und -fehler des Kindes. `Some` nur für die mit `Piped` verbundenen |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | Die Byte-Sicht derselben Pipe |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Wartet, bis das Kind endet, und gibt zurück, wie es geendet hat. Ein erneuter Aufruf gibt dasselbe zurück |
| `kill` | `(kill c)` | `(Child)→()` | Beendet das Kind (`SIGKILL`). Um zu erfahren, wie es geendet hat, ruft man danach `wait` auf |
| `id` | `(id c)` | `(Child)→int` | Die Prozess-ID des Kindes |

Eine Pipe wird mit `close` geschlossen (nicht vom GC, wie bei Dateien). Schließt man die Standardeingabe
des Kindes, liest das Kind dort das Ende seiner Eingabe. Für ein mit `spawn` gestartetes Kind kann dieser
Prozess erst aufräumen, wenn `wait` aufgerufen wurde.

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

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Ob es mit Exit-Code 0 geendet hat |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | Der Exit-Code. `None`, wenn ein Signal es beendet hat |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Die Nummer des Signals, das das Kind beendet hat. `None`, wenn es mit einem Exit-Code geendet hat |

## 5. Wo sie nicht verfügbar sind

Externe Prozesse gibt es nur in nativen ausführbaren Dateien und in `typl`. Beim Kompilieren für
WebAssembly oder eine Mikrocontroller-Platine wird ein Programm, das externe Prozesse verwendet, schon beim
Kompilieren abgelehnt.
