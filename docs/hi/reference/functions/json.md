<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

`std::json` के टाइप और फ़ंक्शन। ये JSON (RFC 8259) पाठ पढ़ते हैं और मानों को JSON पाठ के रूप में लिखते हैं।

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**संख्याएँ**: जिस संख्या में न दशमलव बिंदु हो न घातांक, वह `Int` (`int`, अंकों की कोई सीमा नहीं, कोई
पूर्णांकन नहीं) है; बाकी हर संख्या `Float` (`f64`) है। `1` और `1.0` अलग मानों के रूप में पढ़े जाते हैं और `1` और
`1.0` के रूप में ही वापस लिखे जाते हैं।

**ऑब्जेक्ट**: सदस्य उसी क्रम में रखे जाते हैं जिसमें पढ़े गए, और उसी क्रम में लिखे जाते हैं। दो बार आने वाली कुंजी
दो बार रखी जाती है।

## 1. टाइप

| टाइप | अर्थ |
|---|---|
| `Json` | एक JSON मान। इसके वेरिएंट `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) और `Object` (`Vector<#{string Json}>`: क्रम से कुंजी और मान के जोड़े) हैं |
| `JsonError` | वह `Err` जब पढ़ा गया पाठ JSON न हो, या जब कोई मान उस आकार का न हो जो `from-json` माँगता है। `Error` लागू करता है |
| `ToJson` | उन टाइपों का ट्रेट जो `Json` में बदलते हैं। इसका मेथड `(to-json x)` है |
| `FromJson` | उन टाइपों का ट्रेट जो `Json` से बदलते हैं। इसका मेथड स्टैटिक मेथड `(T::from-json j)` है |

`Json` मान `print-object` के ज़रिए अपने JSON पाठ के रूप में छपता है (`~a` और `~s` दोनों के साथ)।

## 2. पढ़ना

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | `s` पढ़ता है। मान के पहले और बाद में केवल रिक्त स्थान हो सकता है |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | स्ट्रीम `s` से एक मान पढ़ता है, उसके बाद वाला बिना पढ़े छोड़ देता है। फिर से बुलाने पर अगला मान पढ़ता है |

त्रुटि के संदेश में वह पंक्ति और स्तंभ होता है जहाँ पाठ JSON नहीं रह जाता
(`` expected a value but found `]` at line 2, column 3 ``)। दोनों 1 से गिने जाते हैं। `read-json` में ये वहाँ से
गिने जाते हैं जहाँ से उस कॉल ने पढ़ना शुरू किया।

नेस्टिंग की गहराई की कोई सीमा नहीं है। गहरी नेस्टिंग पढ़ने में स्टैक का उपयोग नहीं होता।

## 3. लिखना

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | मान को बिना रिक्त स्थान के लिखता है |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | मान को लिखता है, ऐरे या ऑब्जेक्ट का हर तत्व अपनी पंक्ति में, हर स्तर पर दो स्पेस इंडेंट के साथ |

स्ट्रिंग के भीतर केवल `"`, `\` और नियंत्रण वर्ण (32 से कम कोड) एस्केप होते हैं। बाकी हर वर्ण जैसा है वैसा लिखा जाता है।
NaN या अनंत वाले `Float` के लिए कोई JSON संख्या नहीं है, इसलिए उसे लिखने पर panic होता है।

स्ट्रीम में लिखने के लिए `(write-string out (to-string j))` लिखें।

## 4. मान की जाँच

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | ऑब्जेक्ट के सदस्य `key` का मान; कुंजी एक से अधिक बार हो तो पहला। ऐसी कुंजी न हो, और मान ऑब्जेक्ट न हो, तो `None` |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | ऐरे का तत्व `i` (0 से)। सीमा के बाहर, और मान ऐरे न हो, तो `None` |
| `is-null` | `(is-null j)` | `(Json)→bool` | क्या यह `null` है |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | `Bool` का मान |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | `Int` का मान |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | `Float` का मान; या `f64` में बदला गया `Int` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | `Str` का मान |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | `Array` के तत्व |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | `Object` के सदस्य |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | ऑब्जेक्ट का सदस्य `key`, `T` में बदला हुआ। अनुपस्थित सदस्य वही देता है जो `null` को बदलने से मिलता है (`Option<T>` के लिए `None`), और जो `T` `null` से नहीं बदलता उसके लिए `Err` |

`Json` एक enum है, इसलिए इसके वेरिएंट `match` से भी अलग किए जा सकते हैं।

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` और `FromJson`

| टाइप | `to-json` का परिणाम | `from-json` क्या स्वीकार करता है |
|---|---|---|
| `Json` | स्वयं | कुछ भी |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (हर तत्व `T` में बदला जाता है) |
| `Option<T>` | `None` के लिए `Null`; `Some` के लिए उसकी सामग्री बदली हुई | `Null` के लिए `None`; बाकी सब `T` में बदलकर `Some` में |

अपने टाइप के लिए `impl` लिखें। `from-json` के भीतर `field` एक बार में एक सदस्य बदलता है।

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

जब रूपांतरण विफल होता है, तो उसके संदेश के आगे मान में विफलता का स्थान जुड़ता है: ऐरे के तत्व के लिए `[1]`, ऑब्जेक्ट
के सदस्य के लिए `"y"` (`[1]: "y": expected an integer, found a string`)।
