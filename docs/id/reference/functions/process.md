<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Proses eksternal

Tipe dan metode `std::process`, mengikuti `std::process::Command` dari Rust dan `os/exec` dari Go. Program
dijalankan langsung, tidak melalui shell, dan argumennya sampai persis seperti yang diberikan (tidak ada yang
memecahnya di spasi atau mengembangkan `$`). Bila perlu fitur shell, jalankan `sh -c`.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Yang menunggu adalah tugas, bukan thread.** Selama menunggu anak selesai dan selama membaca keluarannya,
hanya tugas itu yang berhenti; semua tugas lain tetap berjalan (seperti pada soket, lihat [Jaringan](network.md)).

## 1. Tipe

| Tipe | Arti |
|---|---|
| `Command` | Program yang akan dijalankan, beserta argumen, variabel lingkungan, direktori kerja, dan cara aliran standarnya tersambung. Dibuat dengan `Command::new` |
| `Child` | Proses anak yang sudah dijalankan. Yang dikembalikan `spawn` |
| `Stdio` | Cara aliran standar tersambung: `Inherit` (milik proses ini sendiri), `Piped` (melalui pipa), `Null` (ke tidak ada apa-apa) |
| `ExitStatus` | Bagaimana anak berakhir: kode keluar, atau sinyal yang mengakhirinya |
| `ProcessOutput` | Hasil `output`. Kolomnya `status` (`ExitStatus`), `stdout`, dan `stderr` (keduanya `string`) |
| `pipe-stream` | Pipa ke salah satu aliran standar anak (karakter). Mengimplementasikan `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | Pipa yang sama sebagai byte. Mengimplementasikan `ByteInput` `ByteOutput` |
| `ProcessError` | `Err` saat anak tidak dapat dijalankan (program tidak ada, tidak ada izin menjalankannya, direktori tidak ada). Mengimplementasikan `Error` |

## 2. `Command`

Metode pengaturan mengubah `Command` itu sendiri lalu mengembalikannya, sehingga dapat dirangkai.

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | Perintah yang menjalankan `program`. Tanpa `/` di dalamnya, program dicari di `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Menambahkan satu argumen |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | Menambahkan tiap elemen `as` sebagai argumen |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Mengatur variabel lingkungan `name` milik anak. Variabel lainnya diwarisi dari proses ini |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Menjalankan anak di `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Cara masukan, keluaran, dan galat standar tersambung |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Menjalankan anak dan langsung kembali. Aliran yang sambungannya tidak diatur adalah milik proses ini sendiri |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Menjalankan anak, menunggunya selesai, dan mengembalikan bagaimana ia berakhir. Sambungan bawaannya sama dengan `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Menjalankan anak, menunggunya selesai, dan mengembalikan bagaimana ia berakhir beserta apa yang ditulisnya ke keluaran dan galat standar. Bila tidak diatur, masukan standar adalah `Null` dan keluaran serta galat standar adalah `Piped` |

`output` membaca keluaran standar dan galat standar sekaligus, sehingga anak yang memenuhi salah satunya tidak
macet. Yang dibaca adalah karakter; keluaran yang bukan UTF-8 dibaca dengan `spawn` dan tampilan byte pipa.

## 3. `Child`

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | Masukan, keluaran, dan galat standar anak. `Some` hanya untuk yang tersambung dengan `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | Tampilan byte dari pipa yang sama |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Menunggu anak selesai dan mengembalikan bagaimana ia berakhir. Memanggilnya lagi mengembalikan hal yang sama |
| `kill` | `(kill c)` | `(Child)→()` | Mengakhiri anak (`SIGKILL`). Untuk mengetahui bagaimana ia berakhir, panggil `wait` sesudahnya |
| `id` | `(id c)` | `(Child)→int` | ID proses anak |

Pipa ditutup dengan `close` (bukan oleh GC, sama seperti berkas). Menutup masukan standar anak adalah tempat
anak membaca akhir masukannya. Proses ini baru dapat membereskan sisa anak yang dijalankan dengan `spawn`
setelah `wait` dipanggil.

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

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Apakah berakhir dengan kode keluar 0 |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | Kode keluar. `None` bila sinyal yang mengakhirinya |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Nomor sinyal yang mengakhiri anak. `None` bila ia berakhir dengan kode keluar |

## 5. Di mana tidak tersedia

Proses eksternal hanya tersedia di berkas eksekusi native dan di `typl`. Saat mengompilasi untuk WebAssembly
atau papan mikrokontroler, program yang memakai proses eksternal ditolak pada saat kompilasi.
