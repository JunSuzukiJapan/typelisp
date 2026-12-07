<!-- translated-from: docs/ja/reference/functions/system.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# Zaman, Ortam ve Gerçekleştirim

Zaman, çalışma zamanı ortamı hakkındaki sorgular, gerçekleştirim araçları, metin ayrıştırma ve
değerlendirme, docstring'ler ve makrolar için fonksiyonlar.

## 1. Zaman

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `universal-time` | — | `defstruct` | İki alan: `day` (1900-01-01'den bu yana gün) ve `second` (o gün içindeki saniye, 0..86399) |
| `internal-time` | — | `defstruct` | İki alan: `second` ve `microsecond` (o saniye içinde, 0..999999) |
| `get-universal-time` | `(get-universal-time)` | `()→universal-time` | CL'nin başlangıç anından (1900-01-01 UTC) bu yana zaman |
| `get-internal-real-time` | `(get-internal-real-time)` | `()→internal-time` | Sürece göre geçen zaman |
| `get-internal-run-time` | `(get-internal-run-time)` | `()→internal-time` | Bu sürecin kullandığı **CPU zamanı** (kullanıcı artı sistem) |
| `internal-time-seconds` | `(internal-time-seconds it)` | `internal-time→f64` | Saniye sayısı olarak. İki okuma arasındaki farkı bildirmek için biçim |
| `internal-time-units-per-second` | — | `int` | `1000000` (mikrosaniye), `microsecond` alanının birimi. CL'deki gibi değer gerçekleştirimin seçimidir |
| `time` | `(time form)` | Makro | `form`'u çalıştırır, gerçek zamanı ve CPU zamanını birer satırda yazdırır ve `form`'un değerini olduğu gibi döndürür |

Gerçek zaman ve CPU zamanı farklı şeyler söyler. Çoğunlukla G/Ç bekleyen işler için ikisi arasında büyük
fark olur ve tam da bilmek istediğiniz şey bu farktır; bu yüzden `time` ikisini de gösterir.

Bir task'i durduran `sleep`, [Task'ler ve Kanallar](concurrency.md#3-yield--sleep--yol-verme)
belgesindedir.

## 2. Tarihleri çözme ve kodlama

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `decoded-time` | — | `defstruct` | **Dokuz alan**: `second` / `minute` / `hour` / `date` / `month` / `year` / `day-of-week` / `daylight-p` / `zone`. CL'nin dokuz dönüş değeri tek bir struct olarak (çoklu değerler yoktur) |
| `decode-universal-time` | `(decode-universal-time ut &optional zone)` | `(universal-time,int)→decoded-time` | Evrensel zamanı takvim bileşenlerine çevirir. `zone`, Greenwich'in batısındaki saat sayısıdır (CL ile aynı yön). **Atlanırsa yerel zamandır** (CL'deki gibi) |
| `encode-universal-time` | `(encode-universal-time sec min hour date month year &optional zone)` | `(int×6,int)→universal-time` | Tersi. `zone` olmadan bağımsız değişkenler **yerel zaman** olarak okunur |
| `get-decoded-time` | `(get-decoded-time)` | `()→decoded-time` | Şimdi, yerel zamanda çözülmüş |
| `timezone-offset-seconds` | `(timezone-offset-seconds day second)` | `(int,int)→Option<int>` | O evrensel zamanda yerel zamanın Greenwich'in batısındaki farkı, **saniye** cinsinden |
| `timezone-daylight-p` | `(timezone-daylight-p day second)` | `(int,int)→Option<bool>` | O evrensel zamanda yaz saati uygulamasının geçerli olup olmadığı |

CL'deki gibi `day-of-week` için **0 Pazartesi ve 6 Pazar'dır**.

**`zone` olmadan yerel zaman kullanılır**, CL'deki gibi. Yerel fark işletim sistemine sorulur; bu yüzden
sonuç makinenin bulunduğu yere bağlıdır. **Açık bir zone vermek sonucu belirlenimci yapar** ve `0`
UTC'dir.

`zone`'un birimi, CL'deki gibi "Greenwich'in batısındaki saat"tir; bu yüzden UTC+9, `-9` olarak okunur.
Ancak **bağımsız değişken bir tamsayıdır ve sonucun `zone` alanı bir `f64`'tür**. Gerçek farklar her
zaman tam saat değildir (Hindistan +5:30, Nepal +5:45) ve bildirilen değeri yuvarlamak sessizce bir
yalan söylemek olurdu. Elle yazdığınız bir zone tam sayıda saattir; bu yüzden bağımsız değişken `int`'tir.

`zone` verildiğinde `daylight-p` `false`'tur ve `zone`, CL'nin belirttiği gibi tam olarak verilen
değerdir (*Bir time-zone verilirse yaz saati bilgisi yok sayılır*).
`zone` atlanarak yaz saati içindeki bir zaman okunursa `daylight-p` `true` olur ve `zone`, yaz saati katılmamış standart farktır (CL'deki gibi: New York temmuzda da `5.0`'dır).

Bir yaz saati geçişinin içine düşen yerel zaman, baştan beri benzersiz değildir ve CL hangisinin
alınacağını söylemez. `encode-universal-time`, böyle bir zaman için iki yanıttan birini döndürür.

### 2.1 Metin olarak tarih ve saat

`std::time` fonksiyonları. Bir tarih ve saati metin olarak yazar, RFC 3339 metnini (`2026-11-29T10:00:00Z`) okur.

```lisp
(use std::time::format-time std::time::format-rfc3339 std::time::parse-rfc3339)

(let ((dt (decode-universal-time (encode-universal-time 0 30 10 29 11 2026 0) -9)))
  (println "~a" (format-rfc3339 dt))                  ; 2026-11-29T19:30:00+09:00
  (println "~a" (format-time dt "%Y/%m/%d %H:%M")))   ; 2026/11/29 19:30

(match (parse-rfc3339 "2026-11-29T19:30:00+09:00")
  ((Ok ut) (println "~a" (format-rfc3339 (decode-universal-time ut 0))))   ; 2026-11-29T10:30:00Z
  ((Err e) (println "~a" (message e))))
```

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `format-time` | `(format-time dt fmt)` | `(decoded-time,string)→string` | Her yönergesi `dt`'nin bir parçasıyla değiştirilmiş `fmt`. Yönergeler aşağıdaki tablodadır |
| `format-rfc3339` | `(format-rfc3339 dt)` | `(decoded-time)→string` | RFC 3339 biçimi. Fark 0 ise `Z` ile, değilse `+09:00` gibi bir farkla biter |
| `parse-rfc3339` | `(parse-rfc3339 s)` | `(string)→Result<universal-time,TimeParseError>` | Bir RFC 3339 metninin adlandırdığı an. Fark hesaba katılır ve evrensel zaman elde edilir |
| `TimeParseError` | — | `defenum` | `parse-rfc3339`'un `Err`'i. `Error`'u gerçekler |

`format-time` yönergeleri:

| Yönerge | Anlam | Örnek |
|---|---|---|
| `%Y` | Yıl (4 basamak) | `2026` |
| `%m` | Ay (2 basamak) | `11` |
| `%d` | Gün (2 basamak) | `29` |
| `%H` | Saat (2 basamak, 0-23) | `19` |
| `%M` | Dakika (2 basamak) | `30` |
| `%S` | Saniye (2 basamak) | `00` |
| `%j` | Yılın günü (3 basamak; 1 Ocak `001`) | `333` |
| `%a` | Kısaltılmış haftanın günü | `Sun` |
| `%b` | Kısaltılmış ay | `Nov` |
| `%z` | Fark | `+0900` |
| `%:z` | İki noktalı fark | `+09:00` |
| `%%` | `%`'nin kendisi | `%` |

Başka her yönerge paniğe yol açar (biçim, onu yazanın hatasıdır, çalışma zamanındaki bir girdi değildir). Gün ve
ay adları yalnızca İngilizce kısaltmalardır, her dilde aynıdır.

Fark, `dt`'nin taşıdığı farktır (`decode-universal-time`'a verilen `zone`; verilmezse yerel saat).

`parse-rfc3339`, `yıl-ay-günTsaat:dakika:saniye` ve ardından `Z` ya da `+saat:dakika`/`-saat:dakika` farkını
kabul eder. `T` aynı zamanda `t` ya da boşluk, `Z` de `z` olabilir. Saniyeden sonraki kesir (`.25`) okunur ve atılır
(evrensel zaman tam saniye sayar). Var olmayan bir tarih (`2023-02-29`), aralık dışı saat, dakika ya da saniye,
artık saniye (`60`) ve 1900-01-01T00:00:00Z'den önceki bir an `Err`'dir. Hata mesajı sütunu içerir (1'den sayılır).

## 3. Çalışma zamanı ortamı

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `command-line-args` | `(command-line-args)` | `()→Vector<string>` | Komut satırı. **0. eleman program adıdır** |
| `getenv` | `(getenv name)` | `string→Option<string>` | Bir ortam değişkeni. Ayarlı değilse ya da UTF-8 değilse `None` |
| `home-directory` | `(home-directory)` | `()→Option<string>` | `$HOME`. `user-homedir-pathname`'in temeli ([Yol adları](streams-files.md#92-fonksiyonlar)) |
| `lisp-implementation-type` | `(lisp-implementation-type)` | `()→string` | `"typelisp"` |
| `lisp-implementation-version` | `(lisp-implementation-version)` | `()→string` | Gerçekleştirimin sürümü |
| `machine-type` | `(machine-type)` | `()→string` | CPU mimarisi (`x86_64` / `aarch64` …). **Derleme hedefinin** değeri |
| `machine-instance` | `(machine-instance)` | `()→Option<string>` | Host adı |
| `machine-version` | `(machine-version)` | `()→Option<string>` | **Şu anda çalışan** donanımın adı (`Apple M1` / `Intel(R) Xeon(R) …`). Belirlenemediği yerde `None` |
| `software-type` | `(software-type)` | `()→string` | İşletim sistemi (`macos` / `linux` …) |
| `software-version` | `(software-version)` | `()→Option<string>` | İşletim sistemi sürümü (`uname -r`, örneğin `24.6.0`) |
| `short-site-name` | `(short-site-name)` | `()→Option<string>` | Kurulum yerinin kısa bir adı. **Her zaman `None`** |
| `long-site-name` | `(long-site-name)` | `()→Option<string>` | Aynı şekilde, uzun bir ad. **Her zaman `None`** |

`Option` döndürenler, CL'nin `NIL`'e izin verdiği öğelerdir (*ya da böyle bir ad belirlenemiyorsa nil*).
POSIX'te site adlarını kaydedecek bir yer yoktur; bu yüzden her zaman `None`'dır; SBCL de aynısını
döndürür. `machine-type` ile `machine-version` arasındaki farka dikkat edin: birincisi bu ikili dosyanın
**derlendiği** mimaridir, ikincisi onu şu anda **çalıştıran** yongadır.

`command-line-args`'ın 0. elemanı, `typl script.typl a b` için betiğin yoludur ve `./prog a b` olarak
çalıştırılan bir AOT çalıştırılabilir dosyası için çalıştırılabilir dosyanın kendisidir. **Her iki
çalıştırma yolu da aynı bağımsız değişkenleri aynı indekslerde okur** (`typl`, bunları iletmeden önce
kendi adını ve `--heap-cells` gibi seçenekleri kaldırır).

## 4. Kullanıcıya sorma

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `y-or-n-p` | `(y-or-n-p question)` | `string→bool` | Tek bir `y` / `n` alır. Biri gelene kadar yeniden sorar |
| `yes-or-no-p` | `(yes-or-no-p question)` | `string→bool` | Kullanıcıya `yes` / `no`'yu harf harf yazdırır. Hatanın pahalı olduğu sorular için |

İkisi de `*standard-input*`'tan okur. Yeniden sormayı yalnızca girdinin sonu durdurur ve o zaman sonuç
`false`'tur.

## 5. Gerçekleştirim araçları (CLHS 25.2)

Gerçekleştirimin kendisi hakkındaki soruları yanıtladığı katman. `heap-info` / `room` / `dribble`
sıradan fonksiyonlardır; `trace` / `untrace` / `step` / `disassemble` / `ed` **özel formlardır**
(`trace` / `untrace` / `disassemble` / `ed` bir tanımın *adını*, `step` ise bir *formu* alır; hepsi
değerlendirilmez).

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `heap-info` | `(heap-info)` | `()→heap-info` | Heap'in geçerli durumu bir struct olarak. `room`'un yazdırdığı sayıların aynısı |
| `room` | `(room &optional verbose)` | `(bool)→()` | `heap-info`'yu `*standard-output*`'a bildirir. `(room true)` daha fazla ayrıntı verir |
| `dribble` | `(dribble &optional path)` | `(string)→Result<(),FileError>` | Oturumun çıktısını `path`'e kaydetmeye başlar / bağımsız değişkensiz çağrıldığında kaydı durdurur |
| `trace` | `(trace name...)` | `Sexpr` | Adı verilen tanımların çağrılarını `*trace-output*`'a bildirir. Şu anda izlenen adların listesini döndürür |
| `untrace` | `(untrace name...)` | `Sexpr` | Bildirmeyi durdurur. **Bağımsız değişken olmadan hepsini kaldırır** |
| `step` | `(step form)` | `form`'un türü | `form`'u değerlendirir ve her çağrıda durup sorar |
| `disassemble` | `(disassemble name [llvm])` | `()` | O tanımın neye dönüştüğünü yazdırır. Varsayılan olarak host makine kodu, `true` ile LLVM IR |
| `ed` | `(ed)` / `(ed name)` / `(ed "path")` | `Result<(),FileError>` | `$VISUAL` / `$EDITOR`'ı başlatır. Bir ad verilirse o tanımın yazıldığı satırı açar |

`trace`/`untrace`/`step`/`disassemble` yalnızca yorumlayıcıya özgüdür ve onları çağıran fonksiyonlar
derlenemez ([Sözdizimi Başvurusu 10. bölüm](../syntax.md#10-derleme)).

### 5.1 `heap-info` alanları

| Alan | Tür | İçerik |
|---|---|---|
| `capacity` / `live` / `free` | `int` | Tüm cons arenası ve dökümü. Her zaman `live + free = capacity` |
| `symbols` / `strings` / `boxes` | `int` | Heap'in diğer üç nesne türünün geçerli sayıları |
| `gc-count` | `int` | Gerçekleştirim başladığından beri toplama sayısı |
| `growable` | `bool` | Arenanın hâlâ büyüyüp büyüyemeyeceği |

Alanların hepsi `int`'tir (`growable` hariç). Büyüme sınırı (`typl --heap-cells` açıklamasına bakın)
bildirilmez; çünkü okuyucunun bilmek istediği, hâlâ büyüyüp büyüyemeyeceğidir (`growable`).

### 5.2 `trace` / `step` neyi görebilir, neyi göremez

- **Gövdesi derlenmiş tanımlar da, yorumlanan çağrı yerlerinden görülebilir.**
- **Derlenmiş kodun *içindeki* çağrı yerleri görülemez.** Derlenmiş gövdesi olan bir adı izlemek, bunu
  söyleyen tek satırlık bir not ekler. SBCL'in yerel çağrılar için anlattığı aynı kısıtlama.
- **Closure değerleri üzerinden yapılan çağrılar (`funcall`/`apply`) görülemez.** Closure'ların adı yoktur.
- **Jenerik tanımlar kapsanmaz.** Her tür için bir kopya, kullanıldığı her yerde yapılır; bu yüzden
  adlandırılacak tek bir gövde yoktur (`compile` reddettiğinde olduğu gibi aynı neden ve aynı ifade).

`step`'in komutları `s` (bu çağrının içine gir; boş bir satır da aynısını yapar), `n` (bu çağrıyı
atla), `c` (buradan sonra sormayı bırak) ve `q`'dur (iptal). **Standart girdi bir terminal değilse
`step` yalnızca `form`'u değerlendirir**: CLHS'nin açıkça izin verdiği dejenere bir davranış; böylece
betikler ve testler kimsenin yanıtlayamayacağı bir istemde takılmaz.

`ed`'in `$VISUAL` / `$EDITOR`'ı boşluklardan bölünür; bu yüzden `EDITOR="code -w"` çalışır. İkisi de
ayarlı değilse sonuç `Err`'dir: `vi`'yi tahmin etmez. Satır numarası, `+N` biçiminde ilk olarak geçirilir.

`dribble`, oturumun çıktısının süreçten çıktığı üç yolun hepsini kaydeder: `print`/`println`/`format`'ın
yazdıkları, standart çıktıya bağlı akışlara yazılanlar ve REPL'e yazılan satırlar ile REPL'in geri
yazdırdığı değerler.

## 6. Ayrıştırma ve değerlendirme

Bunların hepsi çalışma zamanından gelen metni ve veriyi ele alır (programın kendisinin denetlemediği);
bu yüzden başarısızlıkta panic olmak yerine bir `Result`'ın `Err`'ini döndürürler. Hata türleri işlem
başına somut türlerdir ([Hata türleri](option-result.md#3-hata-türleri-ve-error-traiti)).

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `parse-int` | `(parse-int s &key radix junk-allowed)` | `string→Result<int,ParseIntError>` | CL'nin `parse-integer`'ı. Baştaki ve sondaki boşlukları atlar (`trim` ile aynı küme), en çok bir `+`/`-` işareti, sonra `radix` tabanında (varsayılan 10, 2 ile 36; 10'un üzerindeki basamaklar iki harf büyüklüğünde de) basamakları okur. Basamak sayısına sınır yoktur (`int`). Artakalan diğer karakterler `Err` verir. `:junk-allowed true` ile ilk basamak olmayan karakterde durur ve geri kalanı yok sayar, ancak tek bir basamak bile yoksa `Err` verir (CL'nin `nil`'ine karşılık gelir). CL'nin ikinci değerini (okumanın bittiği konum) döndürmez. Aralık dışı bir `radix` panic olur (metindeki değil, çağıranın hatası) |
| `parse-float` | `(parse-float s)` | `string→Result<f64,ParseFloatError>` | Bir kayan noktalı sayı. `inf`/`nan` de kabul eder |
| `read` | `(read s)` | `string→Result<Option<Sexpr>,ReadError>` | `s`'den bir `Sexpr` okur (kaynak kodu okuyanla aynı okuyucuyla). Dengesiz parantezler, sonlandırılmamış string'ler vb. `Err` verir. Bir akıştan okumak `read-sexpr`'dir ([Akışlar](streams-files.md#6-jenerik-fonksiyonlar-ve-dosya-işlemleri)). `#.` yalnızca `*read-eval*` `true` iken değerlendirilir; varsayılan olarak `Err` verir. |
| `read-from-string` | `(read-from-string s [start])` | `(string,int)→Result<cons-cell<Option<Sexpr>,int>,ReadError>` | `read` artı **okumanın bittiği konum**. `(car r)` değer, `(cdr r)` okunacak sonraki karakterin konumudur. `start` varsayılan olarak 0'dır |
| `read-from-string-preserving-whitespace` | Yukarıdakiyle aynı | Yukarıdakiyle aynı | Aynısı, ancak veriyi bitiren boşluğu tüketmez. Fark döndürülen konumda görünür |
| `read-data` | `(read-data s)` | `string→Result<Option<Sexpr>,ReadError>` | `s`'den bir veri okur. Yalnızca standart sözdizimini okur: ne `#.` ne de okuyucu makroları (`set-macro-character` ve benzerleriyle kaydedilenler) kullanılır. `#.`, `*read-eval*` ne derse desin `Err` verir. Hiçbir şey çalıştırmaz; dışarıdan gelen metni okumak için kullanılacak işlev budur. `std::reader` içindedir: `(use std::reader::read-data)` |
| `eval` | `(eval form)` | `Option<Sexpr>→Result<Option<Sexpr>,EvalError>` | `form`'un türlerini çalışma zamanında denetler ve değerlendirir. CL'nin `eval`'ini izler |

CL, `read-from-string`'ten **iki değer** (değer ve konum) döndürür, ancak bu dilde çoklu değerler
yoktur; bu yüzden tek bir `cons-cell` döndürür. Konuma sahip olmak, bir string'i her seferinde bir veri
olarak okumayı yeniden tarama değil, bir döngü yapar:

```lisp
(let ((s "1 2 3") (i 0) (going true))
  (while going
    (match (read-from-string s i)
      ((Ok p) (progn (println "~s" (car p)) (setf i (cdr p))
                     (if (>= i (length s)) (progn (setf going false) ()) ()) ()))
      ((Err e) (progn (setf going false) ())))))
```

`preserving-whitespace`'in yarattığı fark **bir boşluk karakteridir**: CL'nin `read`'i veriyi bitiren
boşluğu tüketir ve `read-preserving-whitespace` onu bırakır. `(read-from-string "12 34")` 3 konumunu
döndürür ve koruyan sürüm 2 döndürür.

Okuyucunun kabul ettiği sayı sözdizimi [Sözdizimi Başvurusu 1. bölüm](../syntax.md#1-sözcüksel-öğeler)'dedir.
`*print-radix*`'in ([Yazdırma](printing.md#62-taban-ve-okunabilirlik)) yazdırdığı şey olduğu
gibi geri okunabilir. CL'nin `*read-base*`'i yoktur.

### 6.1 `eval` ne demektir

CLHS `eval`'ini izler: **geçerli global ortamda** (global fonksiyonlar, değişkenler, türler ve makrolar;
çalışma zamanında eklenen tanımlar dahil) ve **boş sözcüksel ortamda** (çağıranın `let`/`lambda`
yerel bağlamaları görünmez) değerlendirir. Hem ifadeler hem tanımlar
(`defun`/`defvar`/`defstruct`/`defenum`/`defmacro`) değerlendirilebilir ve tanımlar global ortama hemen ve
kalıcı olarak kaydedilir.

```lisp
(eval (unwrap (read "(+ 40 2)")))                 ; => (Ok 42)
(defvar (x i32) 10)
(eval (unwrap (read "(+ x 5)")))                  ; => (Ok 15)  ; the global x is visible
(eval (unwrap (read "(defun sq ((n i32)) i32 (* n n))")))  ; => (Ok sq)  ; returns the defined name
(eval (unwrap (read "(sq 9)")))                   ; => (Ok 81)  ; the definition just made is visible
```

- **Dönüş değeri**: bir ifade için sonuç bir `Option<Sexpr>` olarak; bir tanım için tanımlanan adın sembolü
  (CL'deki gibi). Sonucu kullanmak için `Sexpr`'i `match` ile ayrıştırın
  (`(Int n)`/`(Str s)`/…).
- **Statik türlerden kaynaklanan farklar (önemli)**: CL sonucun gerçek değerini döndürür, ancak bu dilde
  dönüş türü yalnızca tekdüze olarak `Result<Option<Sexpr>,EvalError>` olabilir. Ayrıca **statik olarak
  yazılmış kod, `eval`'in çalışma zamanında tanımladığı adlara ileri başvuru yapamaz**: doğrudan bir
  dosyaya yazılan bir `(sq 9)`, `sq`'yu tanımlayan `eval` çalışmadan önce denetlenir ve "tanımsızdır".
  Ancak **sonraki `eval`'ler onu görebilir** (tür denetimleri çalışma zamanında, tanımdan sonra çalışır).
  REPL her seferinde bir satırı denetler ve çalıştırır; bu yüzden `eval` ile tanımlanan bir ad sonraki
  satırdan doğrudan çağrılabilir.
- **Hatalar**: tür hataları ve sözdizimi hataları `Err` döndürür (panic olmaz). Değerlendirilen koddaki
  **çalışma zamanı panic'leri** (sıfıra bölme vb.) doğrudan yazılmış koddaki gibi yayılır. Aradaki
  herhangi bir `unwind-protect` temizliği çalışır
  ([Sözdizimi Başvurusu 8. bölüm](../syntax.md#8-yerel-olmayan-çıkışlar-catch--throw--unwind-protect)).
- **Ad alanı**: `typl file.typl` ile ve bir AOT çalıştırılabilir dosyasının içinde çalıştırıldığında
  `eval`, betiğin modülünün ad alanında değerlendirir (betiğin kendi globalleri görünür). REPL kök ad
  alanında değerlendirir.
- **Derleme**: hem `read` hem `eval` derlenebilir. AOT çalıştırılabilir dosyalarında nasıl ele
  alındıkları ve sonuçları (eval'e geçirilen formlar yorumlanır)
  [Sözdizimi Başvurusu 10.2](../syntax.md#102-aot-çalıştırılabilir-dosyalarda-eval)'dedir.

## 7. Docstring'ler / `documentation`

`defun`/`impl` metotları/`defmacro`/`defvar`/`defconstant`/`defstruct`/`defenum`/
`deftype`/`deftrait` docstring taşıyabilir. Konum, her biri için CL'nin kuralını izler:

| Form | Docstring'in konumu |
|---|---|
| `defun` / `impl` metotları / `defmacro` | Gövdenin başında (dönüş türünden ve `:where` yan tümcesinden sonra). Yalnızca en az bir gövde formu izlediğinde; tek başına bir string dönüş değeri olarak kalır |
| `defvar` / `defconstant` | Başlangıç değerinden **sonra**: `(defvar (name Type) value "doc")` |
| `defstruct` / `defenum` | Adın **hemen ardından**, alanlardan/varyantlardan önce |
| `deftype` | Adın **hemen ardından**, türden önce: `(deftype meters "doc" i32)` |
| `deftrait` | Üst trait listesinin hemen ardından, öğelerden önce. Tüm trait için bir tane. **Varsayılan gerçekleştirmesi olan metotlar** kendi docstring'lerini gövdelerinden hemen önce koyabilir |

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `documentation` | `(documentation name)` | (özel form; `name` çıplak bir semboldür ya da `Type::method`)→`Option<string>` | `name`'in docstring'ini döndürür |

`quote`/`compile` gibi `documentation` da bir özel formdur (`name`'i değerlendirilmemiş bir ad olarak
okur). CL'nin `(documentation 'name 'function)`'ından farklı olarak bir tür bağımsız değişkeni almaz;
bunun yerine çıplak bir adı **değişken → fonksiyon → tür → trait → makro** sırasıyla çözümler (bir ifade
olarak değerlendirilen çıplak bir tanımlayıcıyla aynı öncelik). `Type::method` biçimi, ilişkili ya da
statik bir metodun docstring'ini arar.

```lisp
(defun square ((n i32)) i32
  "Returns n squared."
  (* n n))

(unwrap-or (documentation square) "no docs")   ; => "Returns n squared."

(defstruct point
  "A 2D point."
  (x i32)
  (y i32))

(unwrap-or (documentation point) "no docs")    ; => "A 2D point."
```

**Değer denetim zamanında belirlenir**: ad hiçbir tanıma çözümlenmiyorsa bu bir denetim zamanı hatasıdır
(tanımsız bir değişkene başvurmak gibi). Çözümleniyor ama docstring yoksa sonuç `Option::None`'dır.

**Kapsanmayanlar**:

- `(setf documentation)` (bir docstring'i çalışma zamanında değiştirmek) yoktur.
- Modül nitelikli serbest adlar (`mod::name`; `Type::method` desteklenir) desteklenmez.
- Bir `deftrait` içindeki **gövdesiz** bir metot bildiriminin docstring'i olamaz. Sondaki bir string
  sabiti, bir varsayılan gerçekleştirmenin gövdesi (dönüş değeri) olurdu; bu yüzden ikisini ayırt etmenin
  bir yolu yoktur.

Dil sunucusunun (`typl-lsp`) üzerine gelme özelliği de docstring'leri gösterir.

## 8. Makrolar

Makroların nasıl tanımlanacağı
[Sözdizimi Başvurusu 3.14](../syntax.md#314-defmacro--makro-tanımları)'tedir.

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `gensym` | `(gensym)` / `(gensym prefix)` | `(&optional string)→symbol` | Yeni bir sembol. Adı `" <prefix><n>"`'dir; burada `n`, `*gensym-counter*`'dır. Baştaki bir boşluk kaynakta yazılamaz; bu yüzden üretilen bağlamalar yazılmış adlarla asla çakışmaz |
| `*gensym-counter*` | Değişken | `int` | `gensym`'in sonraki kullandığı sayı. CL'deki gibi okunabilir ve ayarlanabilir |
| `macroexpand-1` | `(macroexpand-1 form)` / `(macroexpand-1 form env)` | `(Option<Sexpr> &optional Environment)→Result<Option<Sexpr>,EvalError>` | Bir makro çağrısını ya da bir sembol makrosunu bir adım açar. `None` "ikisi de değil" demektir |
| `macroexpand` | `(macroexpand form)` / `(macroexpand form env)` | `(Option<Sexpr> &optional Environment)→Result<Option<Sexpr>,EvalError>` | İkisi de olmayana kadar tekrarlar |
| `define-symbol-macro` | `(define-symbol-macro name expansion)` | tanım formu | Global bir sembol makrosu. Aşağıya bakın |

`macroexpand-1` bir `Option` döndürür. CL "açılıp açılmadığını" ikinci bir dönüş değeri olarak bildirir,
ancak çoklu değerler yoktur; bu yüzden bu rolü `None` oynar. **Kendi çağrısına açılan bir makro asla bir
makro olmayanla karıştırılamaz.** Bir adımlık açılım, tür denetleyicisinin kullandığıyla aynıdır; bu
yüzden programın gördüğü ile denetleyicinin gördüğü asla ayrışmaz.

```lisp
(defmacro twice (x) `(+ ,x ,x))
(macroexpand-1 '(twice 5))   ; => (Ok (+ 5 5))
(macroexpand-1 '(+ 1 2))     ; => (Ok ())      ; none shows as the empty list (Option<Sexpr> is transparent)
(macroexpand '(when true 1)) ; => (Ok (if true (progn 1 ()) ()))
```

`env` verilmezse yalnızca modülün tanımları görülür (CL'nin boş sözcüksel ortamı). Bir makro
gövdesinin `&environment` ile aldığı ortam ([Sözdizimi Başvurusu
3.14](../syntax.md#314-defmacro--makro-tanımları)) verilirse, o makro çağrısını saran `macrolet`
makroları ve `symbol-macrolet` sembol makroları da açılır. Çağrıyı saran bir yerel değişken, aynı
adlı global bir makroyu gizler.

```lisp
(defmacro expanded (form &environment env)
  (match (macroexpand form env)
    ((Ok e) `(quote ,e))
    ((Err _) ''error)))

(macrolet ((sq (x) `(* ,x ,x)))
  (expanded (sq 4)))                 ; => (* 4 4)
(symbol-macrolet ((head (car q)))
  (expanded head))                   ; => (car q)
```

Ortamın türü `std::eval::Environment`'tir. Değer yalnızca onu alan makro çalışırken kullanılabilir
(CL'deki gibi); sonradan verilirse sonuç bir `Err` olur.

`define-symbol-macro` global bir sembol makrosu tanımlar (`symbol-macrolet`'in global karşılığı).
Ad, yazıldığı yerde açılımla değiştirilir ve `setf` de açılıma yazar. Ad, fonksiyonlar, global
değişkenler ve makrolarla aynı ad alanındadır; `pub` ile modülün dışından `mm::name` biçiminde
kullanılabilir. Yerel bir değişken bağlaması aynı adlı sembol makrosunu gizler. Açılım, adın
yazıldığı yerde denetlenir; bu yüzden tanım yapıldığında henüz var olmayan adlar içerebilir.

```lisp
(defvar (counter int) 0)
(define-symbol-macro c counter)
(setf c 5)                           ; counter 5 olur
(+ c 1)                              ; => 6
(let ((c 1)) c)                      ; => 1
(macroexpand-1 'c)                   ; => (Ok counter)
```

CL'de olup bu dilde olmayanlar: `eval-when` (`:compile-toplevel`/`:load-toplevel`/`:execute` her zaman
çakışır; bu yüzden seçilecek bir ayrım yoktur), `define-compiler-macro`, `load-time-value`,
`make-symbol`/`copy-symbol`/`gentemp` (internlenmemiş semboller; bağlamalar adla aranır; bu yüzden
kazanılacak bir şey olmazdı).

## 9. Yerel makro bağlamaları (`macrolet` / `symbol-macrolet`)

İkisi de **değer olmayan adları** sözcüksel olarak bağlayan özel formlardır. Çalışma zamanında hiçbir şey
kalmaz: derlenen şey gövdenin açılmış biçimidir.

```lisp
(macrolet ((twice (x) `(+ ,x ,x)))
  (twice 21))                       ; => 42

(let ((v (the Vector<i32> (Vector::new))))
  (progn (push v 7)
    (symbol-macrolet ((head (get v 0)))
      (progn (setf head 42) head))))  ; => 42
```

- Bir `macrolet` bağlaması, aynı adlı global bir makroyu **yalnızca gövde süresince** gizler. Lambda
  listesi `defmacro`'dakiyle aynıdır (`&optional`/`&rest`/`&key`).
- **Aynı `macrolet`'in kardeşleri, *gövdelerinden* birbirlerini göremez** (CL'deki gibi; `labels`'tan
  fark budur). Açılımlar kullanım yerinde denetlenir; bu yüzden `earlier`'ın `(later ...)`'e açılması
  çalışır: ikisi de o yerde görünür.
- Bir `symbol-macrolet` adı ortama sıradan bir bağlama olarak girer. Bu yüzden iç bir `let` aynı adı gizler
  ve dıştaki bir değişken gizlenir: CL'nin kuralları olduğu gibi çıkar.
- **`setf` açılıma yazar.** `(setf head 42)`, `(setf (get v 0) 42)`'dir.
- Açılımlar **kullanım yerinin ortamında** denetlenir (bağlama yerinin değil).

## 10. Diğer

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `assert` | `(assert test)` / `(assert test msg)` | `(bool[,string])→()` | False ise panic olur. Mesaj olmadan `assertion failed: <yazıldığı gibi sınama>` (bir makro olduğundan ifadenin kendisini adlandırabilir). CL'nin yeniden başlatmaları (restart) bu dilde yoktur |
| `assert-equal` | `(assert-equal left right)` / `(assert-equal left right msg)` | `(T,T[,string])→()`; `T`, `Equal` ve `print-object`'i uygular | İkisi `equal`'a göre eşit değilse iki tarafı da yazdırarak panic yapar (iki satır, `  left: ...` / ` right: ...`). İlk satır mesaj yoksa `assertion failed: <yazıldığı haliyle ifade>`, varsa `msg`'dir. Esas olarak `#[test]` fonksiyonlarının içinde kullanılır ([Sözdizimi](../syntax.md)). Rust'ın `assert_eq!`'i |
| `warn` | `(warn control args...)` | `(string,...)→()` | `*error-output*`'a `WARNING: ` önekli bir satır yazar ve **devam eder**. Bir `Result` döndürmeden ve programı bitirmeden bir şeyi bildirmenin yolu |
| `dlet` | `(dlet ((*var* val)...) body...)` | — | Globalleri yalnızca `body` süresince değiştirir ve çıkışta geri yükler. CL bunu `let` olarak yazar, ancak bu dilde `let` her zaman sözcüksel olarak bağlar; bu yüzden ayrı ad (aynı adlı Emacs Lisp makrosuyla aynı rol). Gövdeden nasıl çıkılırsa çıkılsın geri yükler: normal tamamlanma, `throw`, `panic`, `break`/`return`. **Task başına bir bağlama değildir** |
| `with-standard-io-syntax` | `(with-standard-io-syntax body...)` | — | `body`'yi her yazıcı denetim değişkeni standart değerinde ve `*read-eval*` `false` olarak ayarlı çalıştırır ([Yazdırma](printing.md#6-ne-kadarının-yazdırılacağını-denetleme)) |
| `exit` | `(exit code)` | `int→!` | Süreci bitirir |
| `dump` | `(dump path)` | `string→bool` | Geçerli ortamı (tür bilgisi artı derlenmiş gövdeler) tek bir dosyaya yazar. `typl --image <path>` ondan yeniden başlar. Yalnızca yorumlayıcıya özgü ([Sözdizimi Başvurusu 10.1](../syntax.md#101-dumplar)) |

## 11. Bir mikrodenetleyicinin kesmeleri (`std::board`)

`(use std::board::enable-interrupt)` gibi bir `use` ile içeri alın. Kesme işleyicisinin nasıl yazılacağı [sözdizimi başvurusu 3.17](../syntax.md#317-interruptn--exceptionname--kesme-işleyicileri) içindedir.

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `enable-interrupt` | `(enable-interrupt n)` | `int→()` | Çevre birimi kesmesi `n`'nin (0 ile 239 arası) gelmesini sağlar. Mikrodenetleyici dışında bir çalışma zamanı hatası (`typl -c` altında bir derleme hatası) |
| `disable-interrupt` | `(disable-interrupt n)` | `int→()` | Kesme `n`'nin artık gelmemesini sağlar. Mikrodenetleyici dışında `enable-interrupt` gibi |

## 12. Hata ayıklama (`std::dbg`)

`(use std::dbg::llvm-size-of)` gibi bir `use` ile alınır.

| Ad | Biçim | Tür | Açıklama |
|---|---|---|---|
| `llvm-size-of` | `(llvm-size-of expr)` | `A→u32` | Derlenmiş kodun `expr` değerini kaç baytta tuttuğu. LLVM, derleyicinin değere verdiği LLVM türünün boyutunu, kodun çalıştığı hedef için sayar. `expr` değerlendirilir. Yorumlayıcıda çalıştırılırsa çalışma zamanı hatası |

`size-of-val` türün belirlediği boyutu, `llvm-size-of` ise derlenmiş kodun gerçekten kullandığı boyutu verir. İkisi farklıysa derleyici değerin genişliğini yanlış biliyordur.

```lisp
(use std::dbg::llvm-size-of)
(defun widths ((x i8)) ()
  (println "~a ~a ~a" (llvm-size-of x) (llvm-size-of (as u32 x)) (llvm-size-of (< x 0))))
(compile widths)
(widths 1)                          ; 1 4 1 yazdırır
```

Yığındaki bir değer (`string`, bir `defstruct` türü vb.) ve bir `int`, değerin yerini ya da değerin kendisini temsil eden bir sözcük kaplar.
