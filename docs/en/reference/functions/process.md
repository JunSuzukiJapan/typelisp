<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# External Processes

The types and methods of `std::process`, after Rust's `std::process::Command` and Go's `os/exec`.
A program is started directly, not through a shell, and its arguments arrive exactly as given (nothing
splits them at spaces or expands `$`). When shell features are needed, start `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**What waits is the task, not the thread.** While waiting for a child to exit, and while reading its
output, only that task stops; every other task keeps running (as with sockets; see [Networking](network.md)).

## 1. Types

| Type | Meaning |
|---|---|
| `Command` | The program to start, with its arguments, environment variables, working directory and how its standard streams connect. Made with `Command::new` |
| `Child` | A started child process. What `spawn` returns |
| `Stdio` | How a standard stream connects: `Inherit` (this process's own), `Piped` (through a pipe), `Null` (to nothing) |
| `ExitStatus` | How a child ended: an exit code, or the signal that ended it |
| `ProcessOutput` | The result of `output`. Its fields are `status` (`ExitStatus`), `stdout` and `stderr` (both `string`) |
| `pipe-stream` | A pipe to a child's standard stream (characters). Implements `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | The same pipe as bytes. Implements `ByteInput` `ByteOutput` |
| `ProcessError` | The `Err` when a child could not be started (no such program, no permission to run it, no such directory). Implements `Error` |

## 2. `Command`

The configuring methods change the `Command` itself and return it, so they can be chained.

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | A command that starts `program`. Without a `/` in it, the program is looked up in `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Add one argument |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Add each element of `as` as an argument |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Set the child's environment variable `name`. The other variables are inherited from this process |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Start the child in `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | How standard input, output and error connect |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Start the child and return at once. A stream whose connection was not set is this process's own |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Start the child, wait for it to end, and return how it ended. The default connections are those of `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Start the child, wait for it to end, and return how it ended with what it wrote to standard output and error. Unless set, standard input is `Null` and standard output and error are `Piped` |

`output` reads standard output and standard error at once, so a child that fills one of them does not
stall it. It reads characters; output that is not UTF-8 is read with `spawn` and the byte view of the pipe.

## 3. `Child`

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | The child's standard input, output and error. `Some` only for those connected `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | The byte view of the same pipe |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Wait for the child to end and return how it ended. Calling it again returns the same |
| `kill` | `(kill c)` | `(Child)→()` | End the child (`SIGKILL`). Call `wait` afterwards to know how it ended |
| `id` | `(id c)` | `(Child)→int` | The child's process ID |

A pipe is closed with `close` (not by the GC, as with files). Closing the child's standard input is where
the child reads the end of its input. A child started with `spawn` cannot be cleaned up after by this process
until `wait` is called.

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

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Whether it ended with exit code 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | The exit code. `None` if a signal ended it |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | The number of the signal that ended the child. `None` if it ended with an exit code |

## 5. Where They Are Not Available

External processes are available only in native executables and in `typl`. When compiling for
WebAssembly or a microcontroller board, a program that uses external processes is refused at compile time.
