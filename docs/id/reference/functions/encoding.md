<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Fungsi `std::encoding`. Fungsi ini mengubah antara byte dan teks Base64 (RFC 4648). Byte berupa `Vector<int>` (setiap
elemen 0 sampai 255), bentuk yang sama dengan yang dikembalikan `string->utf8`.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Nama | Bentuk | Tipe | Deskripsi |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` sebagai teks Base64. Elemen di luar 0 sampai 255 menyebabkan panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Byte yang dinyatakan teks Base64 `s` |
| `Base64Error` | — | `defenum` | `Err` dari `base64-decode`. Mengimplementasikan `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` sebagai string heksadesimal, tiap byte dua digit huruf kecil (`#(1 171)` adalah `"01ab"`). Elemen di luar 0 sampai 255 menyebabkan panic |

Ada dua argumen kata kunci, dengan arti yang sama untuk `base64-encode` dan `base64-decode`.

| Kata kunci | Bawaan | Arti |
|---|---|---|
| `:url` | `false` | Bila `true`, alfabet aman-URL (dua digit terakhir `-` `_`, bukan `+` `/`) |
| `:pad` | `true` | Bila `false`, `=` yang membuat panjangnya kelipatan 4 tidak ditambahkan |

`base64-decode` ketat: satu deret byte punya tepat satu teks. Yang berikut adalah `Err`:

- Karakter di luar alfabet (termasuk spasi dan pindah baris), atau karakter dari alfabet lain selain yang dipilih `:url`
- `=` yang kurang atau lebih dengan `:pad true`; `=` apa pun dengan `:pad false`; karakter setelah `=`
- Digit terakhir yang bit-bitnya yang tidak dipakai byte mana pun bukan 0 (`Zh==`)

Untuk karakter di luar alfabet, pesan galat memuat kolomnya (dihitung dari 1).
