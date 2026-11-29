<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Procesos externos

Los tipos y métodos de `std::process`, siguiendo `std::process::Command` de Rust y `os/exec` de Go. Un
programa se inicia directamente, no a través de un shell, y sus argumentos llegan tal cual (nada los parte
por los espacios ni expande `$`). Cuando se necesitan las funciones del shell, se inicia `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Quien espera es la tarea, no el hilo.** Mientras se espera a que un hijo termine y mientras se lee su
salida, solo se detiene esa tarea; todas las demás siguen ejecutándose (igual que con los sockets; véase
[Red](network.md)).

## 1. Tipos

| Tipo | Significado |
|---|---|
| `Command` | El programa que se va a iniciar, con sus argumentos, variables de entorno, directorio de trabajo y la forma en que se conectan sus flujos estándar. Se crea con `Command::new` |
| `Child` | Un proceso hijo iniciado. Lo que devuelve `spawn` |
| `Stdio` | Cómo se conecta un flujo estándar: `Inherit` (el de este proceso), `Piped` (por una tubería), `Null` (a nada) |
| `ExitStatus` | Cómo terminó un hijo: un código de salida, o la señal que lo terminó |
| `ProcessOutput` | El resultado de `output`. Sus campos son `status` (`ExitStatus`), `stdout` y `stderr` (ambos `string`) |
| `pipe-stream` | Una tubería a un flujo estándar del hijo (caracteres). Implementa `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | La misma tubería como bytes. Implementa `ByteInput` `ByteOutput` |
| `ProcessError` | El `Err` cuando no se pudo iniciar un hijo (no existe el programa, no hay permiso para ejecutarlo, no existe el directorio). Implementa `Error` |

## 2. `Command`

Los métodos de configuración modifican el propio `Command` y lo devuelven, así que se pueden encadenar.

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Un comando que inicia `program`. Si no contiene `/`, el programa se busca en `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Añade un argumento |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Añade cada elemento de `as` como argumento |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Establece la variable de entorno `name` del hijo. Las demás variables se heredan de este proceso |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Inicia el hijo en `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Cómo se conectan la entrada, la salida y el error estándar |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Inicia el hijo y vuelve enseguida. Un flujo cuya conexión no se estableció es el de este proceso |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Inicia el hijo, espera a que termine y devuelve cómo terminó. Las conexiones por defecto son las de `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Inicia el hijo, espera a que termine y devuelve cómo terminó junto con lo que escribió en la salida y el error estándar. Si no se establecen, la entrada estándar es `Null` y la salida y el error estándar son `Piped` |

`output` lee la salida y el error estándar a la vez, así que un hijo que llene uno de ellos no se queda
atascado. Lee caracteres; la salida que no es UTF-8 se lee con `spawn` y la vista en bytes de la tubería.

## 3. `Child`

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | La entrada, la salida y el error estándar del hijo. `Some` solo para los conectados con `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | La vista en bytes de la misma tubería |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Espera a que el hijo termine y devuelve cómo terminó. Llamarlo otra vez devuelve lo mismo |
| `kill` | `(kill c)` | `(Child)→()` | Termina el hijo (`SIGKILL`). Para saber cómo terminó, se llama después a `wait` |
| `id` | `(id c)` | `(Child)→int` | El ID de proceso del hijo |

Una tubería se cierra con `close` (no la cierra el GC, igual que con los archivos). Cerrar la entrada
estándar del hijo es lo que le hace leer el final de su entrada. Este proceso no puede liberar lo que queda de
un hijo iniciado con `spawn` hasta que se llama a `wait`.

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

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Si terminó con el código de salida 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | El código de salida. `None` si lo terminó una señal |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | El número de la señal que terminó el hijo. `None` si terminó con un código de salida |

## 5. Dónde no están disponibles

Los procesos externos solo están disponibles en ejecutables nativos y en `typl`. Al compilar para
WebAssembly o para una placa de microcontrolador, un programa que usa procesos externos se rechaza en tiempo
de compilación.
