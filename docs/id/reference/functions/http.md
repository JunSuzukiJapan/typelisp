<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

Tipe dan fungsi `std::http`: klien dan server HTTP/1.1. `https` berjalan di atas TLS (`tls-connect` di
[Jaringan](network.md)).

```lisp
(use std::http::http-get)

(match (http-get "https://example.com/")
  ((Ok r) (println "~a ~a" r::status (text r)))
  ((Err e) (println "~a" (message e))))
```

```lisp
(use std::http::Request std::http::Response std::http::http-serve)

(defun route ((r Request)) Response
  (if (equal r::target "/")
      (Response::new 200 "hello\n")
      (Response::new 404 "not found\n")))

(http-serve "127.0.0.1" 8080 route)   ; hanya kembali bila gagal mendengarkan
```

**Satu pertukaran per koneksi.** Klien maupun server mengirim `Connection: close` dan menutup koneksi setelah respons.
Keep-alive, HTTP/2, dan kompresi (`Content-Encoding`) tidak ditangani.

**Yang menunggu adalah tugas, bukan thread.** Menunggu tersambung, mengirim, atau menerima hanya menghentikan tugas itu
(seperti di [Jaringan](network.md)). Server memulai satu tugas per koneksi.

## 1. Tipe

| Tipe | Arti |
|---|---|
| `Request` | Permintaan. Kolomnya `method`, `target` (path dan query), `headers` (`Vector<#{string string}>`, menurut urutan ditulis), dan `body` (`Vector<int>`) |
| `Response` | Respons. Kolomnya `status` (`int`), `reason`, `headers`, dan `body` (`Vector<int>`) |
| `HttpError` | `Err` dari pertukaran yang gagal (tidak ada koneksi, pihak lain mengirim sesuatu yang bukan HTTP, terlalu banyak pengalihan, permintaan yang tidak bisa dikirim). Mengimplementasikan `Error` |

Body berupa byte, dan `Content-Length` adalah jumlahnya. Untuk membacanya sebagai string, pakai `text`; sebagai JSON,
`body-json`.

## 2. Klien

| Nama | Bentuk | Tipe | Deskripsi |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | Mengirim permintaan dan mengembalikan respons |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | Mengirim `text` sebagai UTF-8 dengan `POST`. `Content-Type` bawaan `text/plain; charset=utf-8` |

`url` diawali `http://` atau `https://`. Kata kunci `http-request`:

| Kata kunci | Bawaan | Arti |
|---|---|---|
| `:headers` | Tidak ada | Header tambahan. `Host`, `User-Agent`, `Connection`, dan `Content-Length` ditambahkan otomatis |
| `:body` | Kosong | Body yang dikirim (byte) |
| `:timeout` | `30.0` | Detik sebelum menyerah menyambung |
| `:redirects` | `10` | Jumlah pengalihan terbanyak yang diikuti. Lebih dari itu `Err` |
| `:ca-file` | Tidak ada | Sertifikat CA (PEM) untuk memeriksa sertifikat pihak `https`. Bila tidak diberikan, milik sistem |

Pengalihan (301, 302, 303, 307, 308) diikuti ke `Location`-nya. Setelah 303, dan setelah 301 atau 302 untuk `POST`,
permintaan berikutnya adalah `GET` tanpa body (seperti peramban). 307 dan 308 berlanjut dengan metode dan body yang sama.
`Location` dapat berupa URL, path di server yang sama (`/new`), atau path relatif terhadap path sekarang (`b`).

Bila asal (skema, host, port) tujuan pengalihan berbeda dari asal semula, header `Authorization`, `Cookie`,
dan `Proxy-Authorization` dibuang sebelum melanjutkan. Pengalihan dari `https` ke `http` tidak diikuti: itu
`Err`.

Metode yang bukan token, nama header yang bukan token, atau karakter kontrol (misalnya pindah baris) di nilai
header atau di path `url` membuatnya mengembalikan `Err` tanpa mengirim apa pun. Pindah baris di sebuah nilai
tidak bisa menambahkan header atau permintaan.

Body dibaca menurut `Content-Length` atau dalam bentuk `Transfer-Encoding: chunked`. Pada respons tanpa keduanya, semua
hingga koneksi ditutup adalah body. Respons untuk `HEAD`, serta 204 dan 304, tidak punya body.

## 3. Server

| Nama | Bentuk | Tipe | Deskripsi |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | Mendengarkan di `host` dan `port` lalu `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | Memulai tugas untuk setiap koneksi pada listener `l`, membaca satu permintaan, dan mengirim kembali respons `handler` |

Kata kunci:

| Kata kunci | Bawaan | Arti |
|---|---|---|
| `:timeout` | `30.0` | Detik sampai permintaan tiba seluruhnya, dan detik sampai respons terkirim seluruhnya |
| `:max-header-bytes` | `65536` | Batas byte baris permintaan dan header bersama-sama |
| `:max-body-bytes` | `10485760` | Batas byte badan |

Keduanya hanya kembali, beserta alasannya, ketika `accept` gagal (misalnya setelah listener ditutup dengan `close`).
Untuk server `https`, berikan listener dari `tls-listen` ke `http-serve-on`. Permintaan yang bukan HTTP dijawab 400.
Respons diberi `Content-Length` dan `Connection: close`.

Permintaan yang melewati batas dijawab tanpa diserahkan ke `handler`: 408 bila belum tiba seluruhnya dalam
`timeout` detik, 431 bila baris permintaan dan header melebihi `max-header-bytes`, 413 bila badan melebihi
`max-body-bytes`. `Content-Length` di atas batas langsung ditolak; badan `chunked` dihitung sambil dibaca. Bila
respons tidak bisa terkirim seluruhnya dalam `timeout` detik, koneksi ditutup.

Respons dari `handler` yang tidak bisa ditulis (karakter kontrol di frasa alasan atau nilai header, nama
header yang bukan token, status yang bukan tiga digit) tidak dikirim; klien dijawab 500. Badannya tidak
menyebut alasannya. Koneksi lain tetap berjalan.

## 4. Metode `Request` dan `Response`

| Nama | Bentuk | Tipe | Deskripsi |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | Nilai header `name`. Nama dibandingkan tanpa membedakan huruf besar dan kecil. Yang pertama bila ada beberapa |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | Body dibaca sebagai UTF-8. `None` bila bukan UTF-8 |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | Body dibaca sebagai JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | Respons dengan `status`, frasa alasan bakunya, dan `text` sebagai body `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | Respons dengan `value` sebagai body `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | Menambahkan header dan mengembalikan respons |

Baris header dibaca satu byte per karakter (Latin-1, yang diizinkan tata bahasa HTTP). Untuk memasukkan karakter di
luar ASCII ke sebuah nilai, pengirim dan penerima harus menyepakati penyandiannya.
