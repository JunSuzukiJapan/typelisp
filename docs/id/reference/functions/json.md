<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Tipe dan fungsi `std::json`. Keduanya membaca teks JSON (RFC 8259) dan menulis nilai sebagai teks JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Bilangan**: bilangan tanpa titik desimal dan tanpa eksponen adalah `Int` (`int`, tanpa batas jumlah digit dan
tanpa pembulatan); selain itu `Float` (`f64`). `1` dan `1.0` dibaca sebagai nilai yang berbeda dan ditulis kembali
sebagai `1` dan `1.0`.

**Objek**: anggota disimpan menurut urutan dibacanya dan ditulis dengan urutan yang sama. Kunci yang muncul dua
kali disimpan dua kali.

## 1. Tipe

| Tipe | Arti |
|---|---|
| `Json` | Sebuah nilai JSON. Variannya `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`), dan `Object` (`Vector<#{string Json}>`: pasangan kunci dan nilai, berurutan) |
| `JsonError` | `Err` ketika teks yang dibaca bukan JSON, atau ketika sebuah nilai tidak berbentuk seperti yang diminta `from-json`. Mengimplementasikan `Error` |
| `ToJson` | Trait untuk tipe yang dapat diubah menjadi `Json`. Metodenya `(to-json x)` |
| `FromJson` | Trait untuk tipe yang dapat diubah dari `Json`. Metodenya metode statis `(T::from-json j)` |

Nilai `Json` dicetak sebagai teks JSON-nya melalui `print-object` (baik dengan `~a` maupun `~s`).

## 2. Membaca

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Membaca `s`. Sebelum dan sesudah nilai hanya boleh ada spasi |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Membaca satu nilai dari stream `s` dan membiarkan yang berikutnya belum dibaca. Memanggilnya lagi membaca nilai berikutnya |

Pesan galat memuat baris dan kolom tempat teks berhenti menjadi JSON
(`` expected a value but found `]` at line 2, column 3 ``). Keduanya dihitung dari 1. Untuk `read-json`, dihitung
dari tempat panggilan itu mulai membaca.

Kedalaman sarang tidak dibatasi. Membaca sarang yang dalam tidak memakai stack.

## 3. Menulis

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Menulis nilai tanpa spasi |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Menulis nilai dengan setiap elemen array atau objek pada barisnya sendiri, diindentasi dua spasi per tingkat |

Di dalam string, hanya `"`, `\`, dan karakter kendali (kode di bawah 32) yang di-escape. Karakter lain ditulis apa
adanya. `Float` yang NaN atau tak hingga tidak punya bilangan JSON, sehingga menulisnya menyebabkan panic.

Untuk menulis ke stream, tulis `(write-string out (to-string j))`.

## 4. Memeriksa Nilai

| Nama | Penggunaan | Tipe | Arti |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Nilai anggota `key` dari objek; yang pertama bila kunci muncul lebih dari sekali. `None` bila kunci tidak ada dan bila nilainya bukan objek |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Elemen ke-`i` dari array (mulai 0). `None` di luar rentangnya dan bila nilainya bukan array |
| `is-null` | `(is-null j)` | `(Json)→bool` | Apakah nilainya `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Nilai `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Nilai `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Nilai `Float`; atau `Int` yang diubah ke `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Nilai `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Elemen `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Anggota `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Anggota `key` dari objek, diubah menjadi `T`. Anggota yang tidak ada menghasilkan apa yang dihasilkan pengubahan `null` (`None` untuk `Option<T>`), dan `Err` untuk `T` yang tidak dapat diubah dari `null` |

`Json` adalah enum, jadi variannya juga dapat dibedakan dengan `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` dan `FromJson`

| Tipe | Hasil `to-json` | Yang diterima `from-json` |
|---|---|---|
| `Json` | Dirinya sendiri | Apa saja |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (setiap elemen diubah menjadi `T`) |
| `Option<T>` | `Null` untuk `None`; untuk `Some`, isinya yang diubah | `None` untuk `Null`; selain itu diubah menjadi `T`, dalam `Some` |

Untuk tipe Anda sendiri, tulis `impl`. Di dalam `from-json`, `field` mengubah satu anggota sekali jalan.

```lisp
(use std::json::Json std::json::JsonError std::json::ToJson std::json::FromJson)

(defstruct Point (x int) (y int))

(impl ToJson Point
  (defmethod to-json (self) Json
    (let ((ms (the Vector<#{string Json}> (Vector::new))))
      (push ms (tuple "x" (to-json self::x)))
      (push ms (tuple "y" (to-json self::y)))
      (Json::Object ms))))

(impl FromJson Point
  (defmethod from-json ((j Json)) Result<Point, JsonError>
    (match (field j "x")
      ((Err e) (Result::Err e))
      ((Ok x) (match (field j "y")
                ((Err e) (Result::Err e))
                ((Ok y) (Result::Ok (make-instance 'Point :x x :y y))))))))

(match (Json::parse "[{\"x\": 1, \"y\": 2}, {\"x\": 3, \"y\": 4}]")
  ((Ok j)
   (match (the Result<Vector<Point>, JsonError> (Vector::from-json j))
     ((Ok ps) (println "~a" (to-json ps)))   ; [{"x":1,"y":2},{"x":3,"y":4}]
     ((Err e) (println "~a" (message e)))))
  ((Err e) (println "~a" (message e))))
```

Ketika pengubahan gagal, pesannya diawali dengan tempat kegagalan di dalam nilai: `[1]` untuk elemen array,
`"y"` untuk anggota objek (`[1]: "y": expected an integer, found a string`).
