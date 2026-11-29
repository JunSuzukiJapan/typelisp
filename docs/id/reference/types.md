<!-- translated-from: docs/ja/reference/types.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Tipe

Tipe yang dimiliki typelisp, dan trait standar yang diimplementasikan setiap tipe. Cara menulis tipe
ada di [Referensi Sintaks bab 2](syntax.md#2-menulis-tipe); fungsi dan metode tiap tipe ada di
[Fungsi Bawaan](functions/README.md).

## 1. Tipe primitif

| Tipe | Isi | Rincian |
|---|---|---|
| `int` | Bilangan bulat presisi sembarang. Disimpan sebagai nilai langsung selama muat dalam 63 bit, dan otomatis menjadi bignum jika melebihi itu. Tipe bawaan literal bilangan bulat tanpa anotasi | [Bilangan bab 3](functions/numbers.md#3-bilangan-bulat-presisi-sembarang-int) |
| `i8` `i16` `i32` | Bilangan bulat bertanda berlebar tetap | [Bilangan bab 1](functions/numbers.md#1-bilangan-bulat-berlebar-tetap) |
| `u8` `u16` `u32` | Bilangan bulat tak bertanda berlebar tetap | Sama seperti di atas |
| `f32` `f64` | Bilangan floating-point IEEE-754. Literal desimal bawaannya `f64` | [Bilangan bab 4](functions/numbers.md#4-bilangan-floating-point-f64--f32) |
| `ratio` | Bilangan rasional dalam bentuk paling sederhana | [Bilangan bab 5](functions/numbers.md#5-bilangan-rasional-ratio) |
| `rational` | Sebuah `int` atau `ratio` (rational milik CL). Tipe dari `/` pada dua bilangan bulat | [Bilangan bab 5](functions/numbers.md#5-bilangan-rasional-ratio) |
| `bool` | `true` / `false` | [Bilangan bab 7](functions/numbers.md#7-boolean) |
| `char` | Nilai skalar Unicode | [Karakter](functions/collections.md#2-karakter-char) |
| `string` | String yang tidak dapat diubah | [String](functions/collections.md#1-string-string) |
| `symbol` | Simbol. Keyword (`:name`) juga bertipe ini | [Simbol](functions/sequences.md#3-simbol) |
| `()` | Tipe Unit. Nilainya juga `()` | |
| `!` | Tipe Never. Tipe ekspresi yang tidak kembali, seperti `panic`. Dapat ditaruh di tempat tipe apa pun diharapkan | |
| `ptr` `c-long` `c-ulong` | Word yang hanya dipakai untuk mengoper nilai ke dan dari C. Hanya dapat menjadi nilai di dalam `unsafe`, dan tempat kemunculannya terbatas | [Bilangan bab 2](functions/numbers.md#2-word-mentah-pada-batas-dengan-c-ptr--c-long--c-ulong) |
| `random-state` | Keadaan generator bilangan acak | [Bilangan bab 12](functions/numbers.md#12-bilangan-acak) |

Tidak ada tipe bilangan bulat 64 bit. Untuk bilangan bulat yang lebarnya tidak penting, gunakan
`int`.

## 2. Tipe generik bawaan

| Tipe | Isi | Rincian |
|---|---|---|
| `Option<T>` | Nilai yang ada atau tidak. `Some` / `None` | [Option dan Result](functions/option-result.md) |
| `Result<T,E>` | Berhasil atau gagal. `Ok` / `Err` | Sama seperti di atas |
| `Vector<T>` | Larik yang dapat membesar | [Vector](functions/collections.md#3-vectort) |
| `HashTable<K,V>` | Tabel hash. Cara kunci dibandingkan ditentukan oleh `:test` saat dibuat, dan dalam tabel `equal` tipe kunci harus mengimplementasikan `Hash` | [HashTable](functions/collections.md#4-hashtablekv) |
| `#{T0 T1 ...}` | Tuple (1 sampai 12 elemen). Elemen dibaca dengan `t::0` | [Sintaks bab 2](syntax.md#2-menulis-tipe) |
| `Task<T>` | Handle ke sebuah task | [Task](functions/concurrency.md#1-taskt--handle-ke-task) |
| `Thread<T>` | Handle ke task yang berjalan di thread OS khusus | [Thread](functions/concurrency.md#7-threadt--thread-os-khusus) |
| `Chan<T>` | Kanal | [Kanal](functions/concurrency.md#2-chant--kanal) |

Tipe fungsi ditulis `(fn (tipe-argumen...) tipe-kembalian)`, objek trait `:dyn Trait`, dan tipe list
`(T U ...)` (tipe yang sama dengan `cons-cell<T,cons-cell<U,()>>`) ([Referensi Sintaks bab 2](syntax.md#2-menulis-tipe)).

## 3. Data S-expression

| Tipe | Isi | Rincian |
|---|---|---|
| `Sexpr` | S-expression tak kosong. 19 varian: `Int`, `I8` sampai `U32`, `F32`, `F64`, `Char`, `Bool`, `Sym`, `Str`, `Cons`, `Ratio`, `Path`, `Vector`, `Array`, `Tuple` | [Data S-expression](functions/sequences.md#2-data-s-expression-sexpr) |
| `Option<Sexpr>` | Data S-expression secara umum. Daftar kosong `()` adalah `None` | Sama seperti di atas |

## 4. Tipe pada pustaka standar

Tipe yang didefinisikan pustaka standar (prelude) dengan `defstruct` / `defenum`. Tipe-tipe ini
diperlakukan sama seperti tipe yang Anda tulis sendiri, dan semua yang dapat dilakukan dengan
`defstruct` dapat dilakukan dengannya.

| Tipe | Isi | Rincian |
|---|---|---|
| `cons-cell<A,B>` | Sepasang nilai. `cons`/`car`/`cdr` | [Pasangan](functions/sequences.md#1-pasangan-cons-cellab) |
| `complex` | Bilangan kompleks (komponen `f64`) | [Bilangan bab 6](functions/numbers.md#6-bilangan-kompleks-complex) |
| `Array<T>` | Larik multidimensi | [Array](functions/collections.md#5-arrayt-larik-multidimensi) |
| `BitVector` | Urutan bit berpanjang tetap | [BitVector](functions/collections.md#6-bitvector-vektor-bit) |
| `HashSet<T>` | Kumpulan elemen tanpa duplikat | [HashSet](functions/collections.md#7-hashsett) |
| `SortedTable<K,V>` | Tabel yang terurut menurut kunci | [SortedTable](functions/collections.md#8-sortedtablekv) |
| `Deque<T>` | Barisan yang bisa ditambah dan diambil dari kedua ujung | [Deque](functions/collections.md#9-dequet) |
| `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` | Iterator yang dikembalikan oleh `iter` pada tiap koleksi | [Iter](functions/traits.md#1-trait-iter-dan-iterasi) |
| `lazy::map-iter<I,A,U>` dan lain-lain | Iterator yang dikembalikan fungsi-fungsi modul `lazy` | [Iterator malas](functions/sequences.md#iterator-malas-modul-lazy) |
| `WaitGroup` | Menunggu N hal selesai | [WaitGroup](functions/concurrency.md#4-waitgroup--menunggu-n-penyelesaian) |
| `Mutex<T>` | Eksklusi mutual untuk data bersama | [Mutex](functions/concurrency.md#6-mutext--eksklusi-mutual-untuk-data-bersama) |
| `Context` | Pembatalan kooperatif | [Context](functions/concurrency.md#8-context--pembatalan-kooperatif) |
| `pathname` | Nama berkas yang dipecah menjadi bagian-bagian | [Pathname](functions/streams-files.md#9-pathname-pathname) |
| `file-stream` `binary-file-stream` `string-input-stream` `string-output-stream` `standard-stream` | Stream | [Stream](functions/streams-files.md#3-tipe-stream-konkret) |
| `broadcast-stream` `two-way-stream` `echo-stream` `concatenated-stream` `peek-stream` | Stream komposit | [Stream komposit](functions/streams-files.md#4-stream-komposit) |
| `socket-stream` `socket-byte-stream` `socket-listener` `udp-socket` `datagram` | Jaringan | [Jaringan](functions/network.md#1-tipe) |
| `Regex` `RegexMatch` `Captures` | Ekspresi reguler | [Ekspresi reguler](functions/regex.md#1-tipe) |
| `Command` `Child` `Stdio` `ExitStatus` `ProcessOutput` `pipe-stream` `pipe-byte-stream` | Proses eksternal | [Proses eksternal](functions/process.md#1-tipe) |
| `Json` | Sebuah nilai JSON | [JSON](functions/json.md#1-tipe) |
| `Request` `Response` | Permintaan dan respons HTTP | [HTTP](functions/http.md#1-tipe) |
| `ReadOutcome` | Hasil `read-sexpr`. `Datum` / `Eof` | [Stream](functions/streams-files.md#6-fungsi-generik-dan-operasi-berkas) |
| `universal-time` `internal-time` `decoded-time` | Waktu | [Waktu](functions/system.md#1-waktu) |
| `heap-info` | Keadaan heap saat ini | [Alat implementasi](functions/system.md#51-field-heap-info) |

## 5. Tipe kesalahan

`Error` bukan tipe melainkan trait, dan tipe berikut mengimplementasikannya. Untuk menangani
kesalahan jenis apa pun, tulis `:dyn Error`.

| Tipe | Dihasilkan oleh |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | Operasi berkas dan stream |
| `NetError` | Operasi jaringan |
| `RegexError` | `Regex::new` |
| `ProcessError` | Memulai proses eksternal |
| `JsonError` | `Json::parse` / `read-json` / `from-json` |
| `TimeParseError` | `parse-rfc3339` |
| `Base64Error` | `base64-decode` |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve` |
| `SimpleError` | `simple-error` |
| `WrappedError` | `wrap-error` |

Rinciannya ada di [Tipe Kesalahan dan Trait Error](functions/option-result.md#3-tipe-kesalahan-dan-trait-error).

## 6. Implementasi trait standar

Tipe mana yang mengimplementasikan trait mana. Metode tiap trait ada di
[Trait Standar](functions/traits.md) dan di bab-bab yang tercantum pada kolom paling kanan.

### 6.1 Perbandingan, hashing, dan pencetakan

| Trait | Tipe yang mengimplementasikan | Rincian |
|---|---|---|
| `Equal` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `Sexpr` `cons-cell<A,B>` `#{..}` `Option<T>` `Result<T,E>` | [Equal / Ord](functions/traits.md#2-equal--ord-perbandingan) |
| `Ord` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `char` `string` `cons-cell<A,B>` `#{..}` | Sama seperti di atas |
| `Hash` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `ratio` `rational` `bool` `char` `string` `symbol` `#{..}` | [HashTable](functions/collections.md#4-hashtablekv) |
| `print-object` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `#{..}` `Array<T>` `HashSet<T>` `SortedTable<K,V>` `Deque<T>` `Context` `pathname` `universal-time` `internal-time` dan semua tipe kesalahan bawaan | [print-object](functions/printing.md#5-print-object-representasi-cetak-per-tipe) |

Trait milik `cons-cell<A,B>` dan tuple `#{..}`, serta `print-object` milik koleksi, dapat dipakai
bila tipe elemennya mengimplementasikan trait tersebut.

### 6.2 Aritmetika

| Trait | Tipe yang mengimplementasikan |
|---|---|
| `Add` `Sub` `Mul` `Div` `Rem` `Number` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` |
| `Bits` | `int` `i8` `i16` `i32` `u8` `u16` `u32` |

Rinciannya ada di [Trait aritmetika](functions/traits.md#3-trait-aritmetika-add--sub--mul--div--rem--bits--number).

### 6.3 Iterasi serta penambahan dan pengambilan elemen

| Trait | Tipe yang mengimplementasikan |
|---|---|
| `Iter` | `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` `Chan<T>` tipe-tipe modul `lazy` (`lazy::map-iter<I,A,U>` dan lain-lain) |
| `Push` | `Vector<T>` `Deque<T>` `Array<T>` `HashSet<T>` |
| `Pop` | `Vector<T>` `Deque<T>` `Array<T>` |

### 6.4 Stream

| Tipe | Trait yang diimplementasikan |
|---|---|
| `file-stream` | `CharInput` `PeekInput` `CharOutput` |
| `binary-file-stream` | `ByteInput` `ByteOutput` |
| `string-input-stream` | `CharInput` `PeekInput` |
| `string-output-stream` | `CharOutput` |
| `standard-stream` | `CharInput` `PeekInput` `CharOutput` |
| `socket-stream` | `CharInput` `PeekInput` `CharOutput` |
| `socket-byte-stream` | `ByteInput` `ByteOutput` |
| `broadcast-stream` | `CharOutput` |
| `two-way-stream` | `CharInput` `CharOutput` |
| `echo-stream` | `CharInput` |
| `concatenated-stream` | `CharInput` |
| `peek-stream` | `CharInput` `PeekInput` |

Setiap stream mengimplementasikan `Stream`; stream masukan juga mengimplementasikan `InputStream`,
dan stream keluaran `OutputStream`. `socket-listener` dan `udp-socket` hanya mengimplementasikan
`Stream` (`close` / `open-stream-p`). Rinciannya ada di
[Stream](functions/streams-files.md#1-hierarki-trait).

### 6.5 Lainnya

| Trait | Tipe yang mengimplementasikan | Rincian |
|---|---|---|
| `Error` | Semua tipe kesalahan pada bab 5 | [Tipe kesalahan](functions/option-result.md#3-tipe-kesalahan-dan-trait-error) |
| `Pathish` | `string` `pathname` | [Pathname](functions/streams-files.md#91-trait-penunjuk-pathname-pathish) |
