<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

`std::encoding` के फ़ंक्शन। ये बाइट और Base64 (RFC 4648) पाठ के बीच बदलते हैं। बाइट एक `Vector<int>` हैं (हर तत्व
0 से 255), वही आकार जो `string->utf8` लौटाता है।

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| नाम | फ़ॉर्म | टाइप | विवरण |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` को Base64 पाठ के रूप में। 0 से 255 के बाहर का तत्व panic करता है |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | वे बाइट जिन्हें Base64 पाठ `s` दर्शाता है |
| `Base64Error` | — | `defenum` | `base64-decode` का `Err`। `Error` लागू करता है |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` को हेक्साडेसिमल स्ट्रिंग के रूप में, हर बाइट दो छोटे अंकों में (`#(1 171)` है `"01ab"`)। 0 से 255 के बाहर का तत्व panic करता है |

दो कीवर्ड आर्ग्युमेंट हैं, `base64-encode` और `base64-decode` दोनों में एक ही अर्थ के साथ।

| कीवर्ड | डिफ़ॉल्ट | अर्थ |
|---|---|---|
| `:url` | `false` | `true` हो तो URL के लिए सुरक्षित वर्णमाला (अंतिम दो अंक `+` `/` के बजाय `-` `_`) |
| `:pad` | `true` | `false` हो तो लंबाई को 4 का गुणज बनाने वाला `=` नहीं जोड़ा जाता |

`base64-decode` सख़्त है: एक बाइट क्रम का ठीक एक पाठ होता है। ये `Err` हैं:

- वर्णमाला के बाहर का वर्ण (रिक्त स्थान और पंक्ति-विराम सहित), या `:url` से चुनी गई के अलावा दूसरी वर्णमाला का वर्ण
- `:pad true` में `=` कम या ज़्यादा; `:pad false` में कोई भी `=`; `=` के बाद का कोई वर्ण
- ऐसा अंतिम अंक जिसके वे बिट जो कोई बाइट उपयोग नहीं करता, 0 न हों (`Zh==`)

वर्णमाला के बाहर के वर्ण के लिए त्रुटि के संदेश में उसका स्तंभ होता है (1 से गिना)।
