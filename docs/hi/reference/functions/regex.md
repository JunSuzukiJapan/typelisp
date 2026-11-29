<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# रेगुलर एक्सप्रेशन

`std::regex` के टाइप और मेथड। सिंटैक्स और अर्थ Rust के `regex` crate के हैं, और मिलान में खोजी
जा रही स्ट्रिंग की लंबाई के अनुपात में समय लगता है। इसी कारण बैकरेफ़रेंस (`\1`) और लुक-अहेड या
लुक-बिहाइंड (`(?=...)` आदि) नहीं हैं।

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

स्ट्रिंग लिटरल के अंदर `\` को `\\` लिखा जाता है (`"\\d"` रेगुलर एक्सप्रेशन `\d` है)।

हर स्थिति एक **अक्षर-स्थिति** है, जो `length`, `ref` और `substring` की तरह ही गिनी जाती है।
जब `(find re "あい 42")` अंकों से मेल खाता है, तो `start` 3 होता है, बाइट गिनती 7 नहीं।

## 1. टाइप

| टाइप | अर्थ |
|---|---|
| `Regex` | कंपाइल किया गया रेगुलर एक्सप्रेशन। `Regex::new` से बनता है |
| `RegexMatch` | एक मिलान: कहाँ शुरू और ख़त्म होता है, और किससे मेल खाया |
| `Captures` | एक मिलान, और हर समूह किससे मेल खाया |
| `RegexError` | जब पैटर्न रेगुलर एक्सप्रेशन न हो तो `Regex::new` का `Err`। `Error` लागू करता है |

एक ही पैटर्न से `Regex::new` को दो बार बुलाने पर पहली बार कंपाइल हुआ एक्सप्रेशन फिर से काम आता है।
लूप के अंदर बनाने से वह दोबारा कंपाइल नहीं होता।

## 2. `Regex`

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | `pattern` को कंपाइल करता है। अगर वह रेगुलर एक्सप्रेशन नहीं है तो `Err`, जिसका संदेश बताता है कि पैटर्न में कहाँ क्या ग़लत है |
| `as-str` | `(as-str re)` | `(Regex)→string` | वह पैटर्न जो कंपाइल हुआ |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | क्या यह `s` में कहीं भी मेल खाता है |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | सबसे बाईं ओर का मिलान |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | सारे मिलान, बाएँ से दाएँ। एक-दूसरे पर चढ़े मिलान नहीं गिने जाते |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | सबसे बाईं ओर का मिलान, और हर समूह किससे मेल खाया |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `find-all` को मिलने वाले हर मिलान का `Captures` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | वह स्ट्रिंग जिसमें सबसे बाईं ओर का मिलान `rep` से बदल दिया गया हो |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | वह स्ट्रिंग जिसमें हर मिलान बदल दिया गया हो |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | मिलानों के बीच के हिस्से। सटे हुए मिलानों के बीच एक ख़ाली स्ट्रिंग रहती है (`string` के `split` की तरह) |

`rep` में `$1` वह है जिससे समूह 1 मेल खाया, `${name}` वह जिससे नामित समूह मेल खाया, और `$$` स्वयं
`$`। `$1x` को `1x` नाम का समूह पढ़ा जाता है और वह ख़ाली स्ट्रिंग बनता है, इसलिए समूह के बाद और
अक्षर लिखने हों तो `${1}x` लिखें।

## 3. `RegexMatch`

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | वह स्थिति जहाँ मिलान शुरू होता है |
| `end` | `(end m)` | `(RegexMatch)→int` | वह स्थिति जहाँ मिलान ख़त्म होता है (उसके आख़िरी अक्षर के ठीक बाद) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | मेल खाया हुआ पाठ |

## 4. `Captures`

समूह 0 पूरा मिलान है; 1 से आगे समूहों को बाईं ओर से गिने गए उनके `(` के क्रम से नंबर दिया जाता है।

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | समूहों की संख्या, समूह 0 सहित |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | समूह `i` किससे मेल खाया। जो समूह मिलान में शामिल नहीं हुआ और जिस नंबर का कोई समूह नहीं, उनके लिए `None` |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | `(?<group>...)` किससे मेल खाया |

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

## 5. जहाँ उपलब्ध नहीं

रेगुलर एक्सप्रेशन उन टार्गेट पर उपलब्ध हैं जिनमें स्टैंडर्ड लाइब्रेरी है (नेटिव, `wasm32-wasip1`,
`wasm32-unknown-unknown`)। माइक्रोकंट्रोलर बोर्ड के लिए कंपाइल करते समय रेगुलर एक्सप्रेशन इस्तेमाल
करने वाला प्रोग्राम कंपाइल के समय ही अस्वीकार कर दिया जाता है।
