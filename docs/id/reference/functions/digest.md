<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Digest

Fungsi `std::hash`. Fungsi ini menghitung digest dari byte (`Vector<int>`, setiap elemen 0 sampai 255). Hasilnya juga
byte; untuk menjadikannya string heksadesimal, pakai `hex-encode` ([Base64](encoding.md)).

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| Nama | Bentuk | Tipe | Deskripsi |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4). 32 byte |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1. 20 byte |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321). 16 byte |

Elemen di luar 0 sampai 255 menyebabkan panic.

**SHA-1 dan MD5 tidak aman.** Untuk keduanya sudah diketahui cara membuat masukan lain dengan digest yang sama. Jangan
pakai keduanya untuk mendeteksi perubahan, tanda tangan, atau menyimpan kata sandi; pakai hanya bila format yang sudah
ada memintanya (nama objek Git, protokol lama). Bila Anda memutuskan dari awal, pakai `sha256`.

`sha256` pun tidak cocok untuk menyimpan kata sandi (cepat dihitung, sehingga lemah terhadap serangan coba-coba).
