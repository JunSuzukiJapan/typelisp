<!-- translated-from: docs/ja/reference/types.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Türler

typelisp'in sahip olduğu türler ve her türün gerçekleştirdiği standart trait'ler. Türlerin nasıl yazılacağı
[Sözdizimi Başvurusu 2. bölüm](syntax.md#2-türlerin-yazımı)'dedir; her türün fonksiyonları ve metotları
[Yerleşik Fonksiyonlar](functions/README.md) belgesindedir.

## 1. İlkel türler

| Tür | İçerik | Ayrıntılar |
|---|---|---|
| `int` | Keyfi duyarlıklı bir tamsayı. 63 bite sığdığı sürece anlık değer olarak tutulur ve bunun ötesinde otomatik olarak bignum olur. Türsüz tamsayı sabitlerinin varsayılan türü | [Sayılar 3. bölüm](functions/numbers.md#3-keyfi-duyarlıklı-tamsayılar-int) |
| `i8` `i16` `i32` | İşaretli sabit genişlikli tamsayılar | [Sayılar 1. bölüm](functions/numbers.md#1-sabit-genişlikli-tamsayılar) |
| `u8` `u16` `u32` | İşaretsiz sabit genişlikli tamsayılar | Yukarıdakiyle aynı |
| `f32` `f64` | IEEE-754 kayan noktalı sayılar. Ondalıklı sabitler varsayılan olarak `f64`'tür | [Sayılar 4. bölüm](functions/numbers.md#4-kayan-noktalı-sayılar-f64--f32) |
| `ratio` | En sade biçimde bir rasyonel sayı | [Sayılar 5. bölüm](functions/numbers.md#5-rasyonel-sayılar-ratio) |
| `rational` | Bir `int` ya da `ratio` (CL'nin rational'ı). İki tam sayı üzerinde `/`'in tipi | [Sayılar 5. bölüm](functions/numbers.md#5-rasyonel-sayılar-ratio) |
| `bool` | `true` / `false` | [Sayılar 7. bölüm](functions/numbers.md#7-mantıksal-değerler) |
| `char` | Bir Unicode skaler değeri | [Karakterler](functions/collections.md#2-karakterler-char) |
| `string` | Değiştirilemez bir string | [String'ler](functions/collections.md#1-stringler-string) |
| `symbol` | Bir sembol. Anahtar sözcükler (`:name`) de bu türdendir | [Semboller](functions/sequences.md#3-semboller) |
| `()` | Unit türü. Değeri de `()`'dir | |
| `!` | Never türü. `panic` gibi dönmeyen ifadelerin türü. Herhangi bir türün beklendiği yere konabilir | |
| `ptr` `c-long` `c-ulong` | Yalnızca C'ye ve C'den değer geçirmek için kullanılan sözcükler. Yalnızca `unsafe` içinde değer olabilirler ve görünebilecekleri yerler sınırlıdır | [Sayılar 2. bölüm](functions/numbers.md#2-c-sınırındaki-ham-sözcükler-ptr--c-long--c-ulong) |
| `random-state` | Bir rastgele sayı üretecinin durumu | [Sayılar 12. bölüm](functions/numbers.md#12-rastgele-sayılar) |

64 bitlik bir tamsayı türü yoktur. Genişliğin önemli olmadığı tamsayılar için `int` kullanın.

## 2. Yerleşik jenerik türler

| Tür | İçerik | Ayrıntılar |
|---|---|---|
| `Option<T>` | Var olan ya da olmayan bir değer. `Some` / `None` | [Option ve Result](functions/option-result.md) |
| `Result<T,E>` | Başarı ya da başarısızlık. `Ok` / `Err` | Yukarıdakiyle aynı |
| `Vector<T>` | Büyüyebilen bir dizi | [Vector](functions/collections.md#3-vectort) |
| `HashTable<K,V>` | Bir karma tablo. Anahtarların nasıl karşılaştırılacağını oluşturulurken `:test` belirler; `equal` tablosunda anahtar türü `Hash`'i uygulamalıdır | [HashTable](functions/collections.md#4-hashtablekv) |
| `#{T0 T1 ...}` | Demet (1 ile 12 arası öğe). Öğeler `t::0` ile okunur | [Sözdizimi 2. bölüm](syntax.md#2-türlerin-yazımı) |
| `Task<T>` | Bir task'in tanıtıcısı | [Task'ler](functions/concurrency.md#1-taskt--task-tanıtıcıları) |
| `Thread<T>` | Ayrılmış bir OS thread'inde çalışan bir task'in tanıtıcısı | [Thread](functions/concurrency.md#7-threadt--ayrılmış-os-threadleri) |
| `Chan<T>` | Bir kanal | [Kanallar](functions/concurrency.md#2-chant--kanallar) |

Fonksiyon türleri `(fn (argüman-türleri...) dönüş-türü)`, trait nesneleri `:dyn Trait`, liste türleri ise
`(T U ...)` (`cons-cell<T,cons-cell<U,()>>` ile aynı tür) biçiminde yazılır ([Sözdizimi Başvurusu 2. bölüm](syntax.md#2-türlerin-yazımı)).

## 3. S-ifade verisi

| Tür | İçerik | Ayrıntılar |
|---|---|---|
| `Sexpr` | Boş olmayan bir S-ifade. 19 varyant: `Int`, `I8`'den `U32`'ye, `F32`, `F64`, `Char`, `Bool`, `Sym`, `Str`, `Cons`, `Ratio`, `Path`, `Vector`, `Array`, `Tuple` | [S-ifade verisi](functions/sequences.md#2-s-ifade-verisi-sexpr) |
| `Option<Sexpr>` | Genel olarak S-ifade verisi. Boş liste `()`, `None`'dır | Yukarıdakiyle aynı |

## 4. Standart kütüphanedeki türler

Standart kütüphanenin (prelude) `defstruct` / `defenum` ile tanımladığı türler. Kendi yazdığınız türlerle
aynı şekilde ele alınırlar ve bir `defstruct` ile yapabileceğiniz her şey onlarla da yapılabilir.

| Tür | İçerik | Ayrıntılar |
|---|---|---|
| `cons-cell<A,B>` | Bir çift. `cons`/`car`/`cdr` | [Çiftler](functions/sequences.md#1-çiftler-cons-cellab) |
| `complex` | Bir karmaşık sayı (`f64` bileşenli) | [Sayılar 6. bölüm](functions/numbers.md#6-karmaşık-sayılar-complex) |
| `Array<T>` | Çok boyutlu bir dizi | [Array](functions/collections.md#5-arrayt-çok-boyutlu-diziler) |
| `BitVector` | Sabit uzunluklu bir bit dizisi | [BitVector](functions/collections.md#6-bitvector-bit-vektörleri) |
| `HashSet<T>` | Tekrarsız öğeler topluluğu | [HashSet](functions/collections.md#7-hashsett) |
| `SortedTable<K,V>` | Anahtar sırasında tutulan tablo | [SortedTable](functions/collections.md#8-sortedtablekv) |
| `Deque<T>` | İki ucundan da ekleme ve çıkarma yapılan dizi | [Deque](functions/collections.md#9-dequet) |
| `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` | Her koleksiyonun `iter`'inin döndürdüğü yineleyiciler | [Iter](functions/traits.md#1-iter-traiti-ve-yineleme) |
| `lazy::map-iter<I,A,U>` vb. | `lazy` modülünün fonksiyonlarının döndürdüğü yineleyiciler | [Tembel yineleyiciler](functions/sequences.md#tembel-yineleyiciler-lazy-modülü) |
| `WaitGroup` | N şeyin bitmesini bekleme | [WaitGroup](functions/concurrency.md#4-waitgroup--n-işin-bitmesini-bekleme) |
| `Mutex<T>` | Paylaşılan veri için karşılıklı dışlama | [Mutex](functions/concurrency.md#6-mutext--paylaşılan-veri-için-karşılıklı-dışlama) |
| `Context` | İş birliğine dayalı iptal | [Context](functions/concurrency.md#8-context--iş-birliğine-dayalı-iptal) |
| `pathname` | Parçalara ayrılmış bir dosya adı | [Yol adları](functions/streams-files.md#9-yol-adları-pathname) |
| `file-stream` `binary-file-stream` `string-input-stream` `string-output-stream` `standard-stream` | Akışlar | [Akışlar](functions/streams-files.md#3-somut-akış-türleri) |
| `broadcast-stream` `two-way-stream` `echo-stream` `concatenated-stream` `peek-stream` | Bileşik akışlar | [Bileşik akışlar](functions/streams-files.md#4-bileşik-akışlar) |
| `socket-stream` `socket-byte-stream` `socket-listener` `udp-socket` `datagram` | Ağ | [Ağ](functions/network.md#1-türler) |
| `Regex` `RegexMatch` `Captures` | Düzenli ifadeler | [Düzenli ifadeler](functions/regex.md#1-türler) |
| `Command` `Child` `Stdio` `ExitStatus` `ProcessOutput` `pipe-stream` `pipe-byte-stream` | Harici süreçler | [Harici süreçler](functions/process.md#1-türler) |
| `Json` | Bir JSON değeri | [JSON](functions/json.md#1-türler) |
| `Request` `Response` | Bir HTTP isteği ve yanıtı | [HTTP](functions/http.md#1-türler) |
| `ReadOutcome` | `read-sexpr`'in sonucu. `Datum` / `Eof` | [Akışlar](functions/streams-files.md#6-jenerik-fonksiyonlar-ve-dosya-işlemleri) |
| `universal-time` `internal-time` `decoded-time` | Zaman | [Zaman](functions/system.md#1-zaman) |
| `heap-info` | Heap'in geçerli durumu | [Gerçekleştirim araçları](functions/system.md#51-heap-info-alanları) |

## 5. Hata türleri

`Error` bir tür değil, bir trait'tir ve aşağıdaki türler onu gerçekleştirir. Her çeşit hatayı ele almak
için `:dyn Error` yazın.

| Tür | Şunun ürettiği |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | Dosya ve akış işlemleri |
| `NetError` | Ağ işlemleri |
| `RegexError` | `Regex::new` |
| `ProcessError` | Harici bir süreç başlatma |
| `JsonError` | `Json::parse` / `read-json` / `from-json` |
| `TimeParseError` | `parse-rfc3339` |
| `Base64Error` | `base64-decode` |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve` |
| `SimpleError` | `simple-error` |
| `WrappedError` | `wrap-error` |

Ayrıntılar [Hata Türleri ve Error Trait'i](functions/option-result.md#3-hata-türleri-ve-error-traiti)
bölümündedir.

## 6. Standart trait gerçekleştirmeleri

Hangi türlerin hangi trait'leri gerçekleştirdiği. Her trait'in metotları
[Standart Trait'ler](functions/traits.md) belgesinde ve en sağdaki sütunda listelenen bölümlerdedir.

### 6.1 Karşılaştırma, karma ve yazdırma

| Trait | Gerçekleştiren türler | Ayrıntılar |
|---|---|---|
| `Equal` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `Sexpr` `cons-cell<A,B>` `#{..}` `Option<T>` `Result<T,E>` | [Equal / Ord](functions/traits.md#2-equal--ord-karşılaştırma) |
| `Ord` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `char` `string` `cons-cell<A,B>` `#{..}` | Yukarıdakiyle aynı |
| `Hash` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `ratio` `rational` `bool` `char` `string` `symbol` `#{..}` | [HashTable](functions/collections.md#4-hashtablekv) |
| `print-object` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `#{..}` `Array<T>` `HashSet<T>` `SortedTable<K,V>` `Deque<T>` `Context` `pathname` `universal-time` `internal-time` ve tüm yerleşik hata türleri | [print-object](functions/printing.md#5-print-object-türe-göre-yazdırılan-gösterim) |

`cons-cell<A,B>` ve demetler `#{..}` için trait'ler ile koleksiyonların `print-object`'i, öğe
türleri o trait'i uyguladığında kullanılabilir.

### 6.2 Aritmetik

| Trait | Gerçekleştiren türler |
|---|---|
| `Add` `Sub` `Mul` `Div` `Rem` `Number` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` |
| `Bits` | `int` `i8` `i16` `i32` `u8` `u16` `u32` |

Ayrıntılar [Aritmetik trait'ler](functions/traits.md#3-aritmetik-traitler-add--sub--mul--div--rem--bits--number)
bölümündedir.

### 6.3 Yineleme ve öğe ekleme ile çıkarma

| Trait | Gerçekleştiren türler |
|---|---|
| `Iter` | `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` `Chan<T>` `lazy` modülünün türleri (`lazy::map-iter<I,A,U>` vb.) |
| `Push` | `Vector<T>` `Deque<T>` `Array<T>` `HashSet<T>` |
| `Pop` | `Vector<T>` `Deque<T>` `Array<T>` |

### 6.4 Akışlar

| Tür | Gerçekleştirilen trait'ler |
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

Her akış `Stream`'i gerçekleştirir; girdi akışları ayrıca `InputStream`'i, çıktı akışları ise
`OutputStream`'i gerçekleştirir. `socket-listener` ve `udp-socket` yalnızca `Stream`'i gerçekleştirir
(`close` / `open-stream-p`). Ayrıntılar [Akışlar](functions/streams-files.md#1-trait-hiyerarşisi)
bölümündedir.

### 6.5 Diğerleri

| Trait | Gerçekleştiren türler | Ayrıntılar |
|---|---|---|
| `Error` | 5. bölümdeki tüm hata türleri | [Hata türleri](functions/option-result.md#3-hata-türleri-ve-error-traiti) |
| `Pathish` | `string` `pathname` | [Yol adları](functions/streams-files.md#91-yol-adı-belirleyici-traiti-pathish) |
