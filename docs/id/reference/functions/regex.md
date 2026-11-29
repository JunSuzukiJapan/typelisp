<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Ekspresi reguler

Tipe dan metode `std::regex`. Sintaks dan maknanya adalah milik crate `regex` dari Rust, dan
pencocokan memakan waktu sebanding dengan panjang string yang dicari. Karena itu tidak ada
referensi balik (`\1`) maupun look-ahead atau look-behind (`(?=...)` dan sejenisnya).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Di dalam literal string, `\` ditulis sebagai `\\` (`"\\d"` adalah ekspresi reguler `\d`).

Setiap posisi adalah **posisi karakter**, dihitung sama seperti `length`, `ref`, dan
`substring`. Saat `(find re "あい 42")` cocok dengan angkanya, `start` bernilai 3, bukan jumlah byte 7.

## 1. Tipe

| Tipe | Arti |
|---|---|
| `Regex` | Ekspresi reguler yang sudah dikompilasi. Dibuat dengan `Regex::new` |
| `RegexMatch` | Satu kecocokan: di mana mulai dan berakhir, dan apa yang dicocokkan |
| `Captures` | Satu kecocokan, dan apa yang dicocokkan tiap grup |
| `RegexError` | `Err` dari `Regex::new` saat pola bukan ekspresi reguler. Mengimplementasikan `Error` |

Memanggil `Regex::new` dua kali dengan pola yang sama memakai ulang ekspresi yang dikompilasi pertama kali.
Membuatnya di dalam perulangan tidak mengompilasinya lagi.

## 2. `Regex`

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Mengompilasi `pattern`. Jika bukan ekspresi reguler, `Err`, yang pesannya menunjukkan apa yang salah di bagian mana dari pola |
| `as-str` | `(as-str re)` | `(Regex)→string` | Pola yang dikompilasi |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Apakah cocok di bagian mana pun dari `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | Kecocokan paling kiri |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Semua kecocokan, dari kiri ke kanan. Kecocokan yang tumpang tindih tidak dihitung |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | Kecocokan paling kiri, dan apa yang dicocokkan tiap grup |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `Captures` dari tiap kecocokan yang ditemukan `find-all` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | String dengan kecocokan paling kirinya diganti `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | String dengan semua kecocokan diganti |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Bagian-bagian di antara kecocokan. Kecocokan yang bersebelahan menyisakan string kosong di antaranya (seperti `split` milik `string`) |

Di dalam `rep`, `$1` adalah yang dicocokkan grup 1, `${name}` yang dicocokkan grup bernama, dan `$$`
adalah `$` itu sendiri. `$1x` dibaca sebagai grup bernama `1x` dan menjadi string kosong, jadi untuk
menambahkan karakter setelah grup, tulis `${1}x`.

## 3. `RegexMatch`

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | Posisi tempat kecocokan dimulai |
| `end` | `(end m)` | `(RegexMatch)→int` | Posisi tempat kecocokan berakhir (tepat setelah karakter terakhirnya) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Teks yang dicocokkan |

## 4. `Captures`

Grup 0 adalah seluruh kecocokan; mulai dari 1, grup diberi nomor menurut `(`-nya dihitung dari kiri.

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Jumlah grup, termasuk grup 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Yang dicocokkan grup `i`. `None` untuk grup yang tidak ikut dalam kecocokan dan untuk nomor yang tidak dimiliki grup mana pun |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Yang dicocokkan `(?<group>...)` |

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<key>\\w+)=(?<value>\\w+)")
  ((Ok re)
   (doiter (c (iter (captures-all re "a=1 b=2")))
     (println "~a ~a" (name c "key") (name c "value"))))
  ((Err e) (println "~a" (message e))))
;; (Some a) (Some 1)
;; (Some b) (Some 2)
```

## 5. Di mana tidak tersedia

Ekspresi reguler tersedia pada target yang memiliki pustaka standar (native, `wasm32-wasip1`,
`wasm32-unknown-unknown`). Saat mengompilasi untuk papan mikrokontroler, program yang memakai
ekspresi reguler ditolak pada saat kompilasi.
