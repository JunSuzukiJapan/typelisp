<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Processus externes

Les types et méthodes de `std::process`, sur le modèle de `std::process::Command` de Rust et d'`os/exec`
de Go. Un programme est lancé directement, pas à travers un shell, et ses arguments arrivent tels quels
(rien ne les coupe aux espaces ni n'expanse `$`). Quand il faut les fonctions du shell, on lance `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**C'est la tâche qui attend, pas le thread.** Pendant qu'on attend la fin d'un enfant et qu'on lit sa
sortie, seule cette tâche s'arrête ; toutes les autres continuent (comme pour les sockets, voir
[Réseau](network.md)).

## 1. Types

| Type | Signification |
|---|---|
| `Command` | Le programme à lancer, avec ses arguments, ses variables d'environnement, son répertoire de travail et la façon dont ses flux standard sont reliés. Se crée avec `Command::new` |
| `Child` | Un processus enfant lancé. Ce que renvoie `spawn` |
| `Stdio` | Comment un flux standard est relié : `Inherit` (celui de ce processus), `Piped` (par un tube), `Null` (à rien) |
| `ExitStatus` | Comment un enfant s'est terminé : un code de sortie, ou le signal qui l'a terminé |
| `ProcessOutput` | Le résultat d'`output`. Ses champs sont `status` (`ExitStatus`), `stdout` et `stderr` (tous deux `string`) |
| `pipe-stream` | Un tube vers un flux standard de l'enfant (caractères). Implémente `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | Le même tube en octets. Implémente `ByteInput` `ByteOutput` |
| `ProcessError` | Le `Err` quand un enfant n'a pas pu être lancé (programme introuvable, pas le droit de l'exécuter, répertoire introuvable). Implémente `Error` |

## 2. `Command`

Les méthodes de réglage modifient le `Command` lui-même et le renvoient, on peut donc les enchaîner.

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Une commande qui lance `program`. S'il ne contient pas de `/`, le programme est cherché dans `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Ajoute un argument |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Ajoute chaque élément de `as` comme argument |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Définit la variable d'environnement `name` de l'enfant. Les autres variables sont héritées de ce processus |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Lance l'enfant dans `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Comment l'entrée, la sortie et l'erreur standard sont reliées |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Lance l'enfant et revient aussitôt. Un flux dont la liaison n'a pas été réglée est celui de ce processus |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Lance l'enfant, attend sa fin et renvoie comment il s'est terminé. Les liaisons par défaut sont celles de `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Lance l'enfant, attend sa fin et renvoie comment il s'est terminé, avec ce qu'il a écrit sur la sortie et l'erreur standard. Sauf réglage, l'entrée standard est `Null` et la sortie et l'erreur standard sont `Piped` |

`output` lit la sortie et l'erreur standard en même temps : un enfant qui remplit l'une des deux ne se
bloque pas. Il lit des caractères ; une sortie qui n'est pas en UTF-8 se lit avec `spawn` et la vue en octets
du tube.

## 3. `Child`

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | L'entrée, la sortie et l'erreur standard de l'enfant. `Some` seulement pour celles reliées par `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | La vue en octets du même tube |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Attend la fin de l'enfant et renvoie comment il s'est terminé. Un nouvel appel renvoie la même chose |
| `kill` | `(kill c)` | `(Child)→()` | Termine l'enfant (`SIGKILL`). Pour savoir comment il s'est terminé, appeler ensuite `wait` |
| `id` | `(id c)` | `(Child)→int` | L'identifiant de processus de l'enfant |

Un tube se ferme avec `close` (pas par le GC, comme pour les fichiers). Fermer l'entrée standard de
l'enfant est ce qui lui fait lire la fin de son entrée. Pour un enfant lancé avec `spawn`, ce processus ne peut
faire le ménage qu'une fois `wait` appelé.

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

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | S'il s'est terminé avec le code de sortie 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | Le code de sortie. `None` si un signal l'a terminé |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Le numéro du signal qui a terminé l'enfant. `None` s'il s'est terminé avec un code de sortie |

## 5. Là où ils ne sont pas disponibles

Les processus externes ne sont disponibles que dans les exécutables natifs et dans `typl`. À la
compilation pour WebAssembly ou pour une carte à microcontrôleur, un programme qui utilise des processus
externes est refusé dès la compilation.
