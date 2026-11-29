<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Düzenli ifadeler

`std::regex`'in türleri ve metotları. Sözdizimi ve anlam Rust'ın `regex` crate'ininkilerdir ve
eşleştirme, aranan dizginin uzunluğuyla orantılı zaman alır. Bu yüzden geri başvuru (`\1`) ve
ileriye/geriye bakma (`(?=...)` vb.) yoktur.

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Bir dizgi sabitinin içinde `\`, `\\` olarak yazılır (`"\\d"`, `\d` düzenli ifadesidir).

Her konum bir **karakter konumudur** ve `length`, `ref`, `substring` ile aynı biçimde sayılır.
`(find re "あい 42")` rakamlarla eşleştiğinde `start` bayt sayısı olan 7 değil, 3'tür.

## 1. Türler

| Tür | Anlamı |
|---|---|
| `Regex` | Derlenmiş bir düzenli ifade. `Regex::new` ile oluşturulur |
| `RegexMatch` | Tek bir eşleşme: nerede başlayıp bittiği ve neyle eşleştiği |
| `Captures` | Tek bir eşleşme ve her grubun neyle eşleştiği |
| `RegexError` | Desen bir düzenli ifade değilse `Regex::new`'in `Err`'i. `Error`'ı gerçekleştirir |

`Regex::new` aynı desenle iki kez çağrılırsa ilk seferde derlenen ifade yeniden kullanılır.
Döngü içinde oluşturmak onu yeniden derlemez.

## 2. `Regex`

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | `pattern`'i derler. Düzenli ifade değilse `Err`; iletisi desenin neresinin neden yanlış olduğunu gösterir |
| `as-str` | `(as-str re)` | `(Regex)→string` | Derlenen desen |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | `s` içinde herhangi bir yerde eşleşip eşleşmediği |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | En soldaki eşleşme |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Tüm eşleşmeler, soldan sağa. Örtüşen eşleşmeler sayılmaz |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | En soldaki eşleşme ve her grubun neyle eşleştiği |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `find-all`'ın bulduğu her eşleşmenin `Captures`'ı |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | En soldaki eşleşmesi `rep` ile değiştirilmiş dizgi |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | Tüm eşleşmeleri değiştirilmiş dizgi |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Eşleşmeler arasındaki parçalar. Bitişik eşleşmelerin arasında boş bir dizgi kalır (`string`'in `split`'i gibi) |

`rep` içinde `$1` 1. grubun eşleştiği metin, `${name}` adlandırılmış bir grubun eşleştiği metin,
`$$` ise `$` karakterinin kendisidir. `$1x`, `1x` adlı grup olarak okunur ve boş dizgi olur; bir
grubun ardından başka karakterler yazmak için `${1}x` yazılır.

## 3. `RegexMatch`

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | Eşleşmenin başladığı konum |
| `end` | `(end m)` | `(RegexMatch)→int` | Eşleşmenin bittiği konum (son karakterinin hemen ardı) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Eşleşen metin |

## 4. `Captures`

Grup 0 eşleşmenin tamamıdır; 1'den itibaren gruplar soldan sayılan `(` sırasına göre numaralanır.

| Ad | Kullanım | Tür | Anlamı |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Grup sayısı, grup 0 dahil |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | `i`. grubun eşleştiği metin. Eşleşmeye katılmayan grup ve hiçbir grubun sahip olmadığı numara için `None` |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | `(?<group>...)`'un eşleştiği metin |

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

## 5. Kullanılamadıkları yerler

Düzenli ifadeler standart kütüphanesi olan hedeflerde kullanılabilir (yerel, `wasm32-wasip1`,
`wasm32-unknown-unknown`). Bir mikrodenetleyici kartı için derlerken, düzenli ifade kullanan bir
program daha derleme sırasında reddedilir.
