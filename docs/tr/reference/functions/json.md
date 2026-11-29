<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

`std::json` türleri ve fonksiyonları. JSON (RFC 8259) metnini okur, değerleri JSON metni olarak yazar.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Sayılar**: ondalık noktası ve üssü olmayan bir sayı `Int`'tir (`int`; basamak sayısında sınır yoktur,
yuvarlanmaz); diğer her sayı `Float`'tur (`f64`). `1` ile `1.0` farklı değerler olarak okunur ve `1` ile `1.0`
olarak geri yazılır.

**Nesneler**: üyeler okundukları sırayla tutulur ve aynı sırayla yazılır. İki kez geçen bir anahtar iki kez
tutulur.

## 1. Türler

| Tür | Anlamı |
|---|---|
| `Json` | Bir JSON değeri. Varyantları `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) ve `Object` (`Vector<#{string Json}>`: sırayla anahtar ve değer çiftleri) |
| `JsonError` | Okunan metin JSON değilse ya da bir değer `from-json`'un istediği biçimde değilse dönen `Err`. `Error`'u gerçekler |
| `ToJson` | `Json`'a dönüştürülebilen türlerin trait'i. Metodu `(to-json x)` |
| `FromJson` | `Json`'dan dönüştürülebilen türlerin trait'i. Metodu statik metot `(T::from-json j)` |

Bir `Json` değeri `print-object` ile JSON metni olarak yazdırılır (hem `~a` hem `~s` ile).

## 2. Okuma

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | `s`'yi okur. Değerin önünde ve arkasında yalnızca boşluk olabilir |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | `s` akışından bir değer okur, ardından geleni okunmamış bırakır. Yeniden çağırmak sonraki değeri okur |

Bir hatanın mesajı, metnin JSON olmaktan çıktığı satırı ve sütunu içerir
(`` expected a value but found `]` at line 2, column 3 ``). İkisi de 1'den sayılır. `read-json` için, o çağrının
okumaya başladığı yerden sayılır.

İç içe geçmenin derinliğinde sınır yoktur. Derin iç içe geçmeyi okumak yığın kullanmaz.

## 3. Yazma

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Değeri boşluksuz yazar |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Değeri, bir dizinin ya da nesnenin her öğesi kendi satırında, her düzey için iki boşluk girintili olarak yazar |

Bir dizenin içinde yalnızca `"`, `\` ve denetim karakterleri (32'den küçük kodlar) kaçışlanır. Diğer her karakter
olduğu gibi yazılır. NaN ya da sonsuz olan bir `Float`'un JSON sayısı yoktur; onu yazmak paniğe yol açar.

Bir akışa yazmak için `(write-string out (to-string j))` yazılır.

## 4. Bir Değeri İncelemek

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | Bir nesnenin `key` üyesinin değeri; anahtar birden fazla geçiyorsa ilki. Böyle bir anahtar yoksa ve değer nesne değilse `None` |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | Bir dizinin `i`. öğesi (0'dan). Aralığın dışında ve değer dizi değilse `None` |
| `is-null` | `(is-null j)` | `(Json)→bool` | `null` olup olmadığı |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | Bir `Bool`'un değeri |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | Bir `Int`'in değeri |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | Bir `Float`'un değeri; bir `Int`'in `f64`'e dönüştürülmüşü |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | Bir `Str`'nin değeri |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Bir `Array`'in öğeleri |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Bir `Object`'in üyeleri |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Bir nesnenin `key` üyesi, `T`'ye dönüştürülmüş olarak. Eksik bir üye, `null`'ın dönüştürülmesinin verdiğini verir (`Option<T>` için `None`); `null`'dan dönüştürülemeyen bir `T` için `Err` |

`Json` bir enum olduğundan varyantları `match` ile de ayırt edilebilir.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` ve `FromJson`

| Tür | `to-json`'un sonucu | `from-json`'un kabul ettiği |
|---|---|---|
| `Json` | Kendisi | Her şey |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (her öğe `T`'ye dönüştürülür) |
| `Option<T>` | `None` için `Null`; `Some` için içeriğinin dönüştürülmüşü | `Null` için `None`; diğer her şey `T`'ye dönüştürülüp `Some` içinde |

Kendi türünüz için bir `impl` yazın. `from-json` içinde `field`, üyeleri birer birer dönüştürür.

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

Bir dönüştürme başarısız olduğunda mesajının önüne değerin neresinde başarısız olduğu eklenir: dizi öğesi için
`[1]`, nesne üyesi için `"y"` (`[1]: "y": expected an integer, found a string`).
