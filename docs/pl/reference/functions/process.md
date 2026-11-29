<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Procesy zewnętrzne

Typy i metody `std::process`, wzorowane na `std::process::Command` z Rusta i `os/exec` z Go. Program jest
uruchamiany bezpośrednio, nie przez powłokę, a jego argumenty docierają dokładnie takie, jakie podano (nic
ich nie dzieli na spacjach ani nie rozwija `$`). Gdy potrzebne są funkcje powłoki, uruchamia się `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Czeka zadanie, a nie wątek.** Podczas czekania na zakończenie potomka i czytania jego wyjścia zatrzymuje
się tylko to zadanie; wszystkie pozostałe działają dalej (tak jak przy gniazdach, zob. [Sieć](network.md)).

## 1. Typy

| Typ | Znaczenie |
|---|---|
| `Command` | Program do uruchomienia wraz z argumentami, zmiennymi środowiskowymi, katalogiem roboczym i sposobem połączenia strumieni standardowych. Tworzy się go przez `Command::new` |
| `Child` | Uruchomiony proces potomny. To, co zwraca `spawn` |
| `Stdio` | Jak połączony jest strumień standardowy: `Inherit` (ten tego procesu), `Piped` (przez potok), `Null` (z niczym) |
| `ExitStatus` | Jak zakończył się potomek: kod wyjścia albo sygnał, który go zakończył |
| `ProcessOutput` | Wynik `output`. Pola to `status` (`ExitStatus`), `stdout` i `stderr` (oba `string`) |
| `pipe-stream` | Potok do strumienia standardowego potomka (znaki). Implementuje `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | Ten sam potok jako bajty. Implementuje `ByteInput` `ByteOutput` |
| `ProcessError` | `Err`, gdy nie udało się uruchomić potomka (brak takiego programu, brak uprawnień do uruchomienia, brak takiego katalogu). Implementuje `Error` |

## 2. `Command`

Metody ustawień zmieniają sam `Command` i go zwracają, więc można je łączyć w łańcuch.

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Polecenie uruchamiające `program`. Jeśli nie zawiera `/`, program jest szukany w `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Dodaje jeden argument |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Dodaje każdy element `as` jako argument |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Ustawia zmienną środowiskową `name` potomka. Pozostałe zmienne są dziedziczone z tego procesu |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Uruchamia potomka w `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Jak połączone są standardowe wejście, wyjście i błędy |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Uruchamia potomka i od razu wraca. Strumień, którego połączenia nie ustawiono, jest strumieniem tego procesu |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Uruchamia potomka, czeka na jego zakończenie i zwraca, jak się zakończył. Domyślne połączenia są takie jak w `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Uruchamia potomka, czeka na jego zakończenie i zwraca, jak się zakończył, razem z tym, co zapisał na standardowe wyjście i wyjście błędów. Jeśli nie ustawiono, standardowe wejście to `Null`, a standardowe wyjście i błędy to `Piped` |

`output` czyta standardowe wyjście i wyjście błędów jednocześnie, więc potomek, który zapełni jedno z nich,
nie utknie. Czyta znaki; wyjście, które nie jest w UTF-8, czyta się przez `spawn` i bajtowy widok potoku.

## 3. `Child`

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | Standardowe wejście, wyjście i błędy potomka. `Some` tylko dla tych połączonych przez `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | Bajtowy widok tego samego potoku |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Czeka na zakończenie potomka i zwraca, jak się zakończył. Ponowne wywołanie zwraca to samo |
| `kill` | `(kill c)` | `(Child)→()` | Kończy potomka (`SIGKILL`). Aby dowiedzieć się, jak się zakończył, wywołuje się potem `wait` |
| `id` | `(id c)` | `(Child)→int` | Identyfikator procesu potomka |

Potok zamyka się przez `close` (nie robi tego GC, tak jak przy plikach). Zamknięcie standardowego wejścia
potomka sprawia, że potomek czyta w tym miejscu koniec danych. Po potomku uruchomionym przez `spawn` ten
proces może posprzątać dopiero po wywołaniu `wait`.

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

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Czy zakończył się kodem wyjścia 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | Kod wyjścia. `None`, jeśli zakończył go sygnał |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Numer sygnału, który zakończył potomka. `None`, jeśli zakończył się kodem wyjścia |

## 5. Gdzie nie są dostępne

Procesy zewnętrzne są dostępne tylko w natywnych plikach wykonywalnych i w `typl`. Przy kompilacji na
WebAssembly lub na płytkę z mikrokontrolerem program używający procesów zewnętrznych jest odrzucany już
podczas kompilacji.
