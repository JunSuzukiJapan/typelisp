<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# Harici süreçler

Rust'ın `std::process::Command`'ı ve Go'nun `os/exec`'i örnek alınarak `std::process`'in türleri ve
metotları. Program bir kabuk üzerinden değil doğrudan başlatılır ve argümanları verildiği gibi ulaşır (hiçbir
şey onları boşluklarda bölmez ya da `$`'ı genişletmez). Kabuğun özellikleri gerektiğinde `sh -c` başlatılır.

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**Bekleyen iş parçacığı değil görevdir.** Bir çocuğun bitmesi beklenirken ve çıktısı okunurken yalnızca o
görev durur; diğer tüm görevler çalışmaya devam eder (soketlerde olduğu gibi, bkz. [Ağ](network.md)).

## 1. Türler

| Tür | Anlamı |
|---|---|
| `Command` | Başlatılacak program; argümanları, ortam değişkenleri, çalışma dizini ve standart akışlarının nasıl bağlanacağıyla birlikte. `Command::new` ile oluşturulur |
| `Child` | Başlatılmış bir çocuk süreç. `spawn`'ın döndürdüğü şey |
| `Stdio` | Bir standart akışın nasıl bağlandığı: `Inherit` (bu sürecin kendi akışı), `Piped` (bir boru üzerinden), `Null` (hiçbir şeye) |
| `ExitStatus` | Bir çocuğun nasıl bittiği: bir çıkış kodu ya da onu bitiren sinyal |
| `ProcessOutput` | `output`'un sonucu. Alanları `status` (`ExitStatus`), `stdout` ve `stderr` (ikisi de `string`) |
| `pipe-stream` | Çocuğun bir standart akışına giden boru (karakterler). `CharInput` `PeekInput` `CharOutput`'u gerçekleştirir |
| `pipe-byte-stream` | Aynı borunun bayt hâli. `ByteInput` `ByteOutput`'u gerçekleştirir |
| `ProcessError` | Bir çocuk başlatılamadığında dönen `Err` (böyle bir program yok, çalıştırma izni yok, böyle bir dizin yok). `Error`'ı gerçekleştirir |

## 2. `Command`

Ayar metotları `Command`'ın kendisini değiştirir ve onu döndürür, böylece zincirlenebilirler.

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | `program`'ı başlatan bir komut. İçinde `/` yoksa program `PATH`'te aranır |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | Bir argüman ekler |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | `as`'ın her öğesini argüman olarak ekler |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | Çocuğun `name` ortam değişkenini ayarlar. Diğer değişkenler bu süreçten devralınır |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | Çocuğu `dir` içinde başlatır |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | Standart girdi, çıktı ve hatanın nasıl bağlanacağı |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | Çocuğu başlatır ve hemen döner. Bağlantısı ayarlanmamış bir akış bu sürecin kendi akışıdır |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | Çocuğu başlatır, bitmesini bekler ve nasıl bittiğini döndürür. Varsayılan bağlantılar `spawn`'ınkilerdir |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | Çocuğu başlatır, bitmesini bekler ve nasıl bittiğini, standart çıktıya ve hataya yazdıklarıyla birlikte döndürür. Ayarlanmamışsa standart girdi `Null`, standart çıktı ve hata `Piped`'dir |

`output` standart çıktıyı ve standart hatayı aynı anda okur; bu yüzden bunlardan birini dolduran bir çocuk
takılıp kalmaz. Karakter okur; UTF-8 olmayan çıktı `spawn` ve borunun bayt görünümüyle okunur.

## 3. `Child`

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | Çocuğun standart girdisi, çıktısı ve hatası. Yalnızca `Piped` ile bağlananlar için `Some` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | Aynı borunun bayt görünümü |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | Çocuğun bitmesini bekler ve nasıl bittiğini döndürür. Yeniden çağırmak aynısını döndürür |
| `kill` | `(kill c)` | `(Child)→()` | Çocuğu bitirir (`SIGKILL`). Nasıl bittiğini öğrenmek için ardından `wait` çağrılır |
| `id` | `(id c)` | `(Child)→int` | Çocuğun süreç kimliği |

Bir boru `close` ile kapatılır (dosyalarda olduğu gibi GC kapatmaz). Çocuğun standart girdisini kapatmak,
çocuğun girdisinin sonunu orada okumasını sağlar. `spawn` ile başlatılan bir çocuğun ardını bu süreç ancak
`wait` çağrıldıktan sonra toplayabilir.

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

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | Çıkış kodu 0 ile bitip bitmediği |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | Çıkış kodu. Bir sinyal bitirdiyse `None` |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | Çocuğu bitiren sinyalin numarası. Bir çıkış koduyla bittiyse `None` |

## 5. Kullanılamadıkları yerler

Harici süreçler yalnızca yerel çalıştırılabilir dosyalarda ve `typl`'de kullanılabilir. WebAssembly ya da
bir mikrodenetleyici kartı için derlerken, harici süreç kullanan bir program daha derleme sırasında reddedilir.
