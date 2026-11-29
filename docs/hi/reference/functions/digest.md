<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# डाइजेस्ट

`std::hash` के फ़ंक्शन। ये बाइट (`Vector<int>`, हर तत्व 0 से 255) का डाइजेस्ट निकालते हैं। परिणाम भी बाइट होते हैं;
उन्हें हेक्साडेसिमल स्ट्रिंग बनाने के लिए `hex-encode` ([Base64](encoding.md)) का उपयोग करें।

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| नाम | फ़ॉर्म | टाइप | विवरण |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4)। 32 बाइट |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1। 20 बाइट |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321)। 16 बाइट |

0 से 255 के बाहर का तत्व panic करता है।

**SHA-1 और MD5 सुरक्षित नहीं हैं।** दोनों के लिए समान डाइजेस्ट वाला दूसरा इनपुट बनाने के तरीके ज्ञात हैं। छेड़छाड़ पकड़ने,
हस्ताक्षर या पासवर्ड रखने के लिए इनका उपयोग न करें; केवल वहाँ करें जहाँ कोई मौजूदा फ़ॉर्मेट इन्हें माँगता है (Git ऑब्जेक्ट
नाम, पुराने प्रोटोकॉल)। जहाँ आप नए सिरे से तय करें, वहाँ `sha256` का उपयोग करें।

`sha256` भी पासवर्ड रखने के लिए उपयुक्त नहीं है (यह जल्दी गणना होता है, इसलिए brute force के सामने कमज़ोर है)।
