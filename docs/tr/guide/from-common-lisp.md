<!-- translated-from: docs/ja/guide/from-common-lisp.md @ 808be64f6e3fba0756a64e462bf4ebacdf632ed7 -->
# Common Lisp Programcıları İçin

typelisp, Common Lisp'in (CL) sözdizimini ve fonksiyon adlarının çoğunu devralır, ancak statik tür
denetimli bir dildir. Bu nedenle CL kodu her zaman yazıldığı gibi çalışmaz. Bu kılavuz, CL'ye
alışkın kişilerin sık takıldığı noktaları, kodun nasıl yeniden yazılacağıyla birlikte toplar.

## 1. `nil` ve `t` yoktur

Mantıksal değerler `true` ve `false`'tur. `nil` ve `t` tanımlı değildir.

```lisp
(if (> x 0) "pos" "non-pos")
(defvar (debug bool) false)
```

- **Yalnızca bir `bool` koşul olabilir.** Koşul olarak `0` ya da boş bir liste yazmak tür hatasıdır.
  "nil dışındaki her şey doğrudur" diye bir kural yoktur.
- **`if`'in else dalı atlanamaz.** `(if c x)` bir hatadır. Else dalına gerek olmadığında
  `when` / `unless` kullanın.
- **"Değer yok", `Option<T>` ile ifade edilir.** CL'de "bulunamadı" anlamında nil döndüren bir
  fonksiyon burada `(Some x)` ya da `None` döndürür.

  ```lisp
  (match (position 3 (iter v))
    ((Some i) (println "found at ~a" i))
    ((None) (println "not found")))
  ```

- Boş liste `()`, bağlama göre ya Unit türünün değeridir (hiçbir şey döndürmeyen bir fonksiyonun
  dönüş değeri) ya da S-ifade verisinin boş listesidir. `false`'tan farklı bir değerdir.

## 2. Türleri yazma

Fonksiyon bağımsız değişkenlerinin ve dönüş değerlerinin türleri olmalıdır.

```lisp
(defun area ((w i32) (h i32)) i32
  (* w h))

(defun first-or<T> ((v Vector<T>) (default T)) T      ; a generic function
  (unwrap-or (first (iter v)) default))
```

- `(defun f (x) x)` gibi türsüz bir tanım yazılamaz.
- `defvar` gibi global değişkenlerin de türü gerekir: `(defvar (count int) 0)`.
- `the`, çalışma zamanı denetimi değil, tür denetleyicisi için bir ek açıklamadır.
- **Türleri çalışma zamanında incelemenin bir yolu yoktur.** `typep` ya da `type-of` yoktur, çünkü
  her değerin türü derleme zamanında sabitlenir. Birkaç türden birini kabul etmek için `defenum`
  ile bir toplam tür yapın ya da bir trait kullanın.
- `deftype` bir tür takma adı tanımlar. `(deftype small () '(integer 0 9))` gibi bir değer aralığını
  betimleyen bir tür yapılamaz.

Varsayılan tamsayı türü `int` keyfi duyarlıklıdır; CL'nin integer'ı gibi boyutunun üst sınırı yoktur.
`i8`'den `i32`'ye ve `u8`'den `u32`'ye sabit genişlikli türler de vardır. 64 bit sabit genişlikli bir
tamsayı türü yoktur.

## 3. Değer olarak fonksiyonlar

typelisp, fonksiyonların ve değişkenlerin ad alanlarını ayırmaz. Bir fonksiyonun adı olduğu gibi
değer olarak geçirilebilir. `#'` ve `funcall` yoktur. Makrolar da aynı ad alanını paylaşır, bu yüzden bir modül içinde
fonksiyon, global değişken ve makrodan ikisi aynı adı taşıyamaz (CL'den farklı olarak `list` adlı bir
fonksiyonun yanında `list` adlı bir değişken olamaz).

```lisp
(defun twice ((x int)) int (* 2 x))
(defun apply-to ((f (fn (int) int)) (x int)) int
  (f x))                                  ; call it directly, not with funcall

(apply-to twice 5)                        ; twice, not #'twice
```

- `+` ve `1+` gibi yerleşik fonksiyonlar da, bağımsız değişkenin türünün `(fn (int) int)` gibi
  sabit olduğu yerlerde olduğu gibi değer olarak geçirilebilir. Onlardan birini `foldl` ya da `map`
  gibi jenerik bir fonksiyona geçirirken hangi türün `+`'sının kastedildiği bilinmez; bu yüzden onu
  bir `lambda` içine sarın.

  ```lisp
  (apply-to 1+ 5)                                          ; => 6
  (foldl (iter v) (lambda ((acc int) (x int)) int (+ acc x)) 0)
  ```

- Dizi fonksiyonları **önce koleksiyonu, sonra fonksiyonu** alır: `(map it f)`, `(filter it f)`,
  `(foldl it f init)`. Bu, CL'nin `(mapcar f list)`'inin tersidir.
- `push` da **önce koleksiyonu** alır: `(push v 3)`. CL'nin `(push 3 place)` sırasıyla yazılamaz, çünkü bir
  metot yalnızca ilk argümanın türüne göre seçilir (8. bölüm).
- `lambda`, `&optional` ya da `&key` kullanamaz (`&rest` kullanılabilir).
- **Bir fonksiyon tanımlanmadan önce çağrılamaz.** CL'de sonradan tanımlayacağınız bir fonksiyonu
  çağırabilirsiniz, ancak burada bu `no such function` hatasını verir. Karşılıklı özyinelemeli
  fonksiyonlar için birini önce `defsignature` ile bildirin.

  ```lisp
  (defsignature odd2 (i32) bool)
  (defun even2 ((n i32)) bool (if (= n 0) true (odd2 (- n 1))))
  (defun odd2 ((n i32)) bool (if (= n 0) false (even2 (- n 1))))
  ```

## 4. Listeler ve Vector

CL listesine karşılık gelen şey, türü `Option<Sexpr>` olan **S-ifade verisidir** (boş liste
`None`'dur). `(list 1 2 3)` ve `'(a b c)` bu türdedir. S-ifade verisi, makroların ve `read`'in
çalıştığı şeydir; sıradan bir veri kabı için **`Vector<T>`** kullanın.

| İstediğiniz | CL | typelisp |
|---|---|---|
| Bir S-ifadenin başı ve geri kalanı | `(car xs)` `(cdr xs)` | `(sexpr-car xs)` `(sexpr-cdr xs)` |
| Bir S-ifade listesinde gezinme | `(dolist (x xs) ...)` | Aynısı |
| Tek türden elemanlar dizisi | Bir liste ya da vektör | `Vector<T>` |
| Bir çift | `(cons a b)` | `(cons a b)` (türü `cons-cell<A,B>`'dir) |
| Eşleme | `(mapcar f xs)` | `(map (iter v) f)` |

`car` / `cdr`, `cons` ile yapılan `cons-cell<A,B>` çiftinin erişimcileridir. S-ifade listelerinde
kullanılamazlar.

Bir `Vector`, CL'deki bir vektör gibi `#(..)` ile yazılır ve `#(..)` olarak yazdırılır:

```lisp
(let ((v #(1 2)))
  (push v 3)
  (map (iter v) (lambda ((x int)) int (* x 10))))   ; => #(10 20 30)
```

CL'den üç farkı vardır. Tüm elemanlar aynı türde olmalıdır (`#(1 "a")` bir tür hatasıdır). Her
değerlendirme yeni bir vektör oluşturur, bu yüzden onu değiştirmek bir sonraki değerlendirmeyi
etkilemez (CL'de bir literali değiştirmenin sonucu tanımsızdır). Boş bir `#()`,
`(the Vector<int> #())` gibi türüyle yazılmalıdır. Çok boyutlu bir dizi, CL'deki gibi
`#2A((1 2) (3 4))` olarak yazılır.

`map`, `filter`, `sort` ve `find` gibi dizi fonksiyonları, `Iter` trait'ini gerçekleştiren değerler
üzerinde çalışır. Bir `Vector`'ü `(iter v)` ile yineleyiciye çevirdikten sonra geçirin.

`eq`, `eql` ve `equalp`, CL'deki gibi her türden değerde kullanılabilir. `equal`, `Equal` trait'inin
metodudur ve yalnızca onu uygulayan türlerde kullanılabilir. Her yerleşik tür onu uygular ve bir listenin
`equal`'ı CL'in `equal`'ıdır. Kendi türünüz için `(impl Equal tür ...)` yazmak, nasıl karşılaştırılacağını
belirler. `member`, `find`, `position`, `remove` ve benzerlerinin varsayılan olarak kullandığı
karşılaştırma, CL'deki gibi `eql`'dir. Dizgeleri ya da listeleri içeriğe göre aramak için CL'deki gibi
`:test equal` yazılır (`#'` gerekmez):

```lisp
(member "b" (iter #("a" "b")))               ; => false (ayrı oluşturulmuş dizgeler eql değildir)
(member "b" (iter #("a" "b")) :test equal)   ; => true
```

`HashTable` da CL'in `make-hash-table`'ı gibi anahtarların nasıl karşılaştırılacağını oluşturulurken
`:test` ile seçer ve varsayılan `eql`'dir. Dizge anahtarlar için `(HashTable::new :test 'equal)` yazılır.

## 5. Çoklu değerler yoktur

`values` ve `multiple-value-bind` yoktur. CL'de birkaç değer döndüren fonksiyonlar burada bir çift
ya da bir struct döndürür.

| CL | typelisp |
|---|---|
| `(floor 7 2)` → 3, 1 | `(floor-div 7 2)` → `car`'ı 3 ve `cdr`'si 1 olan bir `cons-cell` |
| `(decode-universal-time t)` → 9 değer | Bir `decoded-time` struct'ı |
| `(read-from-string s)` → değer, konum | `(read-from-string s)`, bir `Result` içinde değer ile konumun `cons-cell`'ini döndürür. Yalnızca değer için `(read s)` |

## 6. Özel değişkenler (dinamik bağlama) yoktur

`let` her zaman sözcüksel olarak bağlar. `defvar` ile tanımlanmış bir değişkeni `let` ile yeniden
bağlarsanız, oradan çağrılan fonksiyonlar yine özgün değeri görür.

```lisp
(defvar (*depth* int) 1)
(defun show () () (println "~a" *depth*))
(let ((*depth* 2)) (show))       ; 2 in CL, 1 in typelisp
```

`*print-base*` gibi bir denetim değişkenini geçici olarak değiştirmek için `dlet` kullanın. Değeri
atar ve gövdeden nasıl çıkılırsa çıkılsın özgün değeri geri yükler.

```lisp
(dlet ((*print-base* 16))
  (format false "~a" 255))       ; => "ff"
```

`dlet`, global değişkenin kendisini yeniden yazar; bu yüzden thread başına bir bağlama değildir.

## 7. Koşul sistemi benimsenmemiştir

`define-condition`, `handler-case`, `handler-bind`, `restart-case`, `error` ve `signal` yoktur.
Bunlar statik tür denetimiyle kötü uyuşur. Bunun yerine şu ikisi farklı amaçlarla kullanılır:

- **Kurtarılabilir başarısızlıklar `Result<T,E>` döndürür.** Çağıran `Ok` / `Err`'i `match` ile
  ayırır. Rust'ın `?`'si gibi bir kısayol yoktur.

  ```lisp
(use std::num::parse-int)
  (match (parse-int "42x")
    ((Ok n) n)
    ((Err e) (progn (println "bad input: ~a" (message e)) 0)))
  ```

- **Kurtarılamayan başarısızlıklar (hatalar) `panic`'tir.** `(panic "message")`, `unwrap`'a `None`
  geçirmek, 0'a bölmek ve aralık dışı bir indeks bu türdendir ve program durur. `unwind-protect`'in
  temizliği durmadan önce çalışır.

Hata türleri `Error` trait'iyle birleştirilir ve `(message e)` mesajı verir. Kendi hata türünüzü
yapma yolu
[Option, Result ve Hata Türleri](../reference/functions/option-result.md#3-hata-türleri-ve-error-traiti)
belgesindedir. `assert` ve `warn` CL'deki gibi kullanılabilir.

`catch` / `throw` / `unwind-protect` vardır. Ancak `catch` etiketi değerlendirilmeyen bir sembol
değişmeziyle (`'done`) sınırlıdır ve aynı etiketli, başka bir tür taşıyan bir `catch`'e ulaşan `throw`
bir hatadır.

## 8. CLOS yoktur

`defclass`, `defgeneric` ya da metot kombinasyonu yoktur.

- Veri türleri `defstruct` (struct'lar) ve `defenum` (toplam türler) ile tanımlanır.
- `defmethod` yoktur. Metotlar `defun` ile, her tür için bir `impl` içinde toplanarak yazılır (Rust'ın içsel impl'iyle aynı biçim). Hedef yalnızca **ilk argümanın statik türüne** göre belirlenir; çoklu gönderim yoktur.

  ```lisp
  (defstruct point (x i32) (y i32))

  (impl point
    (defun new ((x i32) (y i32)) point (make-instance 'point :x x :y y))   ; statik metot
    (defun norm2 (self) i32 (+ (* self::x self::x) (* self::y self::y))))  ; metot

  (norm2 (point::new 3 4))   ; => 25
  ```

- `t` üzerine özelleştirilmiş varsayılan metot ile belirli sınıfların metotları birlikte bir trait ile yazılır.

  ```lisp
  (deftrait Describe ()
    (defun describe (self) string))
  (impl Describe int
    (defun describe (self) string "an int"))
  (impl<T> Describe T
    (defun describe (self) string "something"))

  (describe 1)     ; => "an int"
  (describe "s")   ; => "something"
  ```

- CL'nin `defgeneric` / `defmethod` biçimine yakın bir yazım isterseniz bunu makrolarla kurabilirsiniz. Aşağıdaki `def-method`, metotla aynı adı taşıyan bir trait'in `impl`'ine açılır.

  ```lisp
  (defmacro def-generic (name params ret)
    `(deftrait ,name () (defun ,name (self ,@params) ,ret)))

  (defmacro def-method (name params ret &rest body)
    (match params
      ((Some (Sexpr::Cons (Sexpr::Cons var (Sexpr::Cons ty _)) more))
       `(impl ,name ,ty
          (defun ,name (self ,@more) ,ret
            (let ((,var self)) ,@body))))
      (_ (panic "def-method: the first parameter is (name Type)"))))

  (def-generic label ((prefix string)) string)
  (def-method label ((n int) (prefix string)) string
    (format false "~a: int ~a" prefix n))
  (def-method label ((s string) (prefix string)) string
    (format false "~a: string ~a" prefix s))

  (label 1 "a")     ; => "a: int 1"
  (label "x" "b")   ; => "b: string x"
  ```

  `defmethod` ayrılmış bir sözcüktür, bu yüzden makroya başka bir ad gerekir. `def-generic` atlanamaz; aynı adlı metotların hepsi orada bildirilen parametre türlerini (ilk parametre dışında) ve dönüş türünü kullanır. Burada da hedefi yalnızca ilk argümanın türü belirler.
- Türler arasında ortak işlemler vermek için trait'leri (`deftrait` / `impl`) kullanın. Somut türü
  çalışma zamanında belirlenen değerler için `:dyn Trait` türünü kullanın
  ([Sözdizimi Başvurusu 3.9](../reference/syntax.md#39-deftrait--impl--traitler)).

`defstruct`'ın farkları:

- Değerler CLOS'taki gibi `make-instance` ile oluşturulur: `(make-instance 'point :x 1 :y 2)`. `make-point`
  oluşturulmaz ve `:constructor` seçeneği yoktur. Adlandırılmış bir yapıcı istiyorsanız onu `impl`'e statik
  metot olarak yazın (yukarıdaki `point::new`).
- `(x p)`'nin yanı sıra bir erişimci `p::x` olarak yazılabilir. `(setf p::x 5)` ile değiştirin.
- Hiçbir yüklem (`point-p`) oluşturulmaz. `:conc-name`, `:type` ya da `:named` yoktur.
- `:include` yalnızca slotları miras alır; tür, ebeveynin bir alt türü olmaz.

## 9. Paketler yerine modüller

Paketler yoktur. Ad alanları modüllerdir ve bir dosya kendi başına bir modüldür. `pkg:symbol` yerine
`module::name` yazın ve adları `use` ile getirin ([Modüller ve Dosya Düzeni](modules.md)).

`:foo` anahtar sözcükleri vardır ve CL'deki gibi kendi kendilerine değerlendirilir ve anahtar sözcük ad
alanı `keyword`'e aittir. `(std::symbol::symbol->string :foo)`, `"foo"`; `(intern "foo" "keyword")` ise `:foo`
döndürür. `intern`'in ikinci argümanı, paket adı yerine bir modül yoludur.

## 10. Okuma ve sözdizimindeki farklar

- Büyük ve küçük harf ayrılır. `foo` ile `Foo` farklı sembollerdir ve okundukları gibi
  yazdırılırlar. CL'nin okuyucusu varsayılan olarak büyük harfe çevirir; typelisp ise adları
  yazıldığı gibi okur, `readtable-case` değeri `:preserve` olan CL gibi. Tür adları büyük harfle
  başlar (`Option`, `Vector` vb.).
- `#'` yoktur (bölüm 3). `#c(...)` karmaşık sayı sabitleri okunamaz; karmaşık sayıları
  `(complex 1.0 2.0)` ile yapın.
- Genişletilmiş `loop`'un yan tümceleri anahtar sözcüklerle yazılır:
  `(loop :for i :from 1 :to 3 :collect i)`. Anahtar sözcükle başlamayan bir `loop`, `(break)` ya da
  `(return value)` ile çıkılan basit bir sonsuz döngüdür. `return` en içteki döngüden çıkar (bir
  fonksiyondan çıkmak için `return-from` kullanın).
- `format`'ın hedefi `false` (bir string döndür), `true` (standart çıktı) ya da bir akıştır. Biçim
  yönergeleri CL'dekiyle aynıdır.
- Bir string'den okumak `(read "...")`, bir akıştan okumak `(read-sexpr s)`'tir. İkisi de bir
  `Result` döndürür.
- `*read-eval*`'in varsayılanı `false`'tur (CL'de `t`). `read` ve benzerleriyle okunan metindeki `#.` ancak
  `true` olduğunda değerlendirilir. Programın kendi kaynağındaki `#.` her zaman değerlendirilir. Yalnızca
  veri okumak için ne `#.` ne de okuyucu makrolarını kullanan `read-data` vardır.
- `eval`, verilen ifadeyi değerlendirmeden önce türlerini denetler ve bir `Result` döndürür. İleri
  başvurular, kaynak kodda olduğu gibi mümkün değildir.
- `eval-when` yoktur.
- Fonksiyon adları `?` ya da `!` sonekleri kullanmaz. Yüklemler CL'deki gibi `-p` / `p` ile
  (`zerop`, `sexpr-null`) ya da öne `is-` konarak (`is-some`) adlandırılır.

## 11. Farklı adlara sahip başlıca fonksiyonlar

| CL | typelisp |
|---|---|
| `string-upcase` / `string-downcase` | `upcase` / `downcase` |
| `read` (bir akıştan) | `read-sexpr` |
| `pathname` | `to-pathname` |
| `floor` ve benzerlerinin iki bağımsız değişkenli sürümleri | `floor-div` `ceiling-div` `round-div` `truncate-div` |
| `mapcar` | `map` (bağımsız değişken sırası ters; bölüm 4) |
| `length` (bir vektörün) | `len` |
| `hash-table-count` | `count` / `size` |

Fonksiyonların listesi [Yerleşik Fonksiyonlar](../reference/functions/README.md) belgesindedir.

## 12. Var olmayan diğer şeyler

- `progv`, `symbol-function`, `symbol-value`
- `*readtable*` ile `copy-readtable`, `readtable-case` (okuyucu makroların kendileri
  `set-macro-character` ile tanımlanabilir)
- Mantıksal yol adları ve joker karakterli yol adları
- `input-stream-p` / `output-stream-p` (bir akışın yönü türüyle belirlenir)
