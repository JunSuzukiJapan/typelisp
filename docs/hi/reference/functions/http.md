<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

`std::http` के टाइप और फ़ंक्शन: एक HTTP/1.1 क्लाइंट और सर्वर। `https` TLS के ऊपर चलता है ([नेटवर्क](network.md) का
`tls-connect`)।

```lisp
(use std::http::http-get)

(match (http-get "https://example.com/")
  ((Ok r) (println "~a ~a" r::status (text r)))
  ((Err e) (println "~a" (message e))))
```

```lisp
(use std::http::Request std::http::Response std::http::http-serve)

(defun route ((r Request)) Response
  (if (equal r::target "/")
      (Response::new 200 "hello\n")
      (Response::new 404 "not found\n")))

(http-serve "127.0.0.1" 8080 route)   ; सिर्फ़ तब लौटता है जब सुनना विफल हो
```

**हर कनेक्शन पर एक आदान-प्रदान।** क्लाइंट और सर्वर दोनों `Connection: close` भेजते हैं और जवाब के बाद कनेक्शन बंद
करते हैं। keep-alive, HTTP/2 और संपीड़न (`Content-Encoding`) संभाले नहीं जाते।

**प्रतीक्षा टास्क करता है, थ्रेड नहीं।** कनेक्ट, भेजने या पाने की प्रतीक्षा सिर्फ़ उसी टास्क को रोकती है ([नेटवर्क](network.md)
की तरह)। सर्वर हर कनेक्शन के लिए एक टास्क शुरू करता है।

## 1. टाइप

| टाइप | अर्थ |
|---|---|
| `Request` | एक अनुरोध। इसके फ़ील्ड `method`, `target` (पथ और क्वेरी), `headers` (`Vector<#{string string}>`, लिखे गए क्रम में) और `body` (`Vector<int>`) हैं |
| `Response` | एक जवाब। इसके फ़ील्ड `status` (`int`), `reason`, `headers` और `body` (`Vector<int>`) हैं |
| `HttpError` | विफल हुए आदान-प्रदान का `Err` (कनेक्शन नहीं, दूसरी ओर ने HTTP के अलावा कुछ भेजा, बहुत अधिक रीडायरेक्ट, ऐसा अनुरोध जो भेजा नहीं जा सकता)। `Error` लागू करता है |

बॉडी बाइट है, और `Content-Length` उनकी गिनती है। स्ट्रिंग के रूप में पढ़ने के लिए `text`, JSON के रूप में `body-json`
का उपयोग करें।

## 2. क्लाइंट

| नाम | फ़ॉर्म | टाइप | विवरण |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | अनुरोध भेजता है और जवाब लौटाता है |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | `text` को UTF-8 में `POST` करता है। डिफ़ॉल्ट `Content-Type` `text/plain; charset=utf-8` है |

`url` `http://` या `https://` से शुरू होता है। `http-request` के कीवर्ड:

| कीवर्ड | डिफ़ॉल्ट | अर्थ |
|---|---|---|
| `:headers` | कोई नहीं | जोड़े जाने वाले हेडर। `Host`, `User-Agent`, `Connection` और `Content-Length` अपने आप जुड़ते हैं |
| `:body` | खाली | भेजी जाने वाली बॉडी (बाइट) |
| `:timeout` | `30.0` | कनेक्ट करना छोड़ने से पहले के सेकंड |
| `:redirects` | `10` | अधिकतम कितने रीडायरेक्ट माने जाएँ। उससे ज़्यादा पर `Err` |
| `:ca-file` | कोई नहीं | वे CA प्रमाणपत्र (PEM) जिनसे `https` की दूसरी ओर का प्रमाणपत्र जाँचा जाता है। न देने पर सिस्टम के |

रीडायरेक्ट (301, 302, 303, 307, 308) को उसके `Location` तक माना जाता है। 303 के बाद, और `POST` पर 301 या 302 के बाद,
अगला अनुरोध बिना बॉडी का `GET` होता है (ब्राउज़रों की तरह)। 307 और 308 उसी मेथड और बॉडी के साथ जारी रहते हैं। `Location`
एक URL, उसी सर्वर का पथ (`/new`), या मौजूदा पथ के सापेक्ष पथ (`b`) हो सकता है।

जब रीडायरेक्ट के गंतव्य का ओरिजिन (स्कीम, होस्ट, पोर्ट) मूल से अलग हो, तो आगे बढ़ने से पहले हेडर
`Authorization`, `Cookie` और `Proxy-Authorization` हटा दिए जाते हैं। `https` से `http` पर रीडायरेक्ट का
पालन नहीं किया जाता: वह `Err` है।

यदि मेथड टोकन न हो, हेडर का नाम टोकन न हो, या हेडर के मान में या `url` के पथ में कोई नियंत्रण वर्ण (जैसे
नई पंक्ति) हो, तो कुछ भेजे बिना `Err` लौटता है। किसी मान में नई पंक्ति डालकर हेडर या अनुरोध नहीं जोड़े जा
सकते।

बॉडी उसके `Content-Length` से या `Transfer-Encoding: chunked` रूप में पढ़ी जाती है। जिस जवाब में दोनों में से कोई न हो,
उसमें कनेक्शन बंद होने तक सब कुछ बॉडी है। `HEAD` के जवाब, और 204 तथा 304 की कोई बॉडी नहीं होती।

## 3. सर्वर

| नाम | फ़ॉर्म | टाइप | विवरण |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | `host` और `port` पर सुनता है और `http-serve-on` करता है |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | लिसनर `l` के हर कनेक्शन के लिए टास्क शुरू करता है, एक अनुरोध पढ़ता है और `handler` का जवाब लौटाता है |

कीवर्ड:

| कीवर्ड | डिफ़ॉल्ट | अर्थ |
|---|---|---|
| `:timeout` | `30.0` | अनुरोध के पूरा पहुँचने तक के सेकंड, और उत्तर के पूरा भेजे जाने तक के सेकंड |
| `:max-header-bytes` | `65536` | अनुरोध पंक्ति और हेडर मिलाकर अधिकतम बाइट |
| `:max-body-bytes` | `10485760` | बॉडी के अधिकतम बाइट |

दोनों सिर्फ़ तब, कारण के साथ, लौटते हैं जब `accept` विफल हो (जैसे लिसनर को `close` करने के बाद)। `https` सर्वर के लिए
`http-serve-on` को `tls-listen` का लिसनर दें। जो अनुरोध HTTP नहीं है उसका जवाब 400 है। जवाब में `Content-Length` और
`Connection: close` जुड़ते हैं।

सीमा से बाहर के अनुरोध का उत्तर `handler` को दिए बिना दिया जाता है: `timeout` सेकंड में पूरा न पहुँचे तो 408,
अनुरोध पंक्ति और हेडर `max-header-bytes` से अधिक हों तो 431, बॉडी `max-body-bytes` से अधिक हो तो 413। सीमा
से अधिक `Content-Length` तुरंत अस्वीकार होता है; `chunked` बॉडी पढ़ते समय गिनी जाती है। यदि उत्तर `timeout`
सेकंड में पूरा न भेजा जा सके, तो कनेक्शन बंद कर दिया जाता है।

`handler` द्वारा लौटाया गया उत्तर जो लिखा न जा सके (कारण वाक्यांश या हेडर के मान में नियंत्रण वर्ण, टोकन न
होने वाला हेडर नाम, तीन अंकों का न होने वाला स्टेटस) भेजा नहीं जाता; क्लाइंट को 500 से उत्तर दिया जाता है।
बॉडी कारण नहीं बताती। अन्य कनेक्शन चलते रहते हैं।

## 4. `Request` और `Response` के मेथड

| नाम | फ़ॉर्म | टाइप | विवरण |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | हेडर `name` का मान। नाम अक्षरों के बड़े-छोटे होने की परवाह किए बिना मिलाए जाते हैं। कई हों तो पहला |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | UTF-8 के रूप में पढ़ी गई बॉडी। UTF-8 न हो तो `None` |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | JSON के रूप में पढ़ी गई बॉडी ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | `status`, उसके सामान्य कारण वाक्यांश, और `text/plain; charset=utf-8` बॉडी `text` वाला जवाब |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | `application/json` बॉडी `value` वाला जवाब |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | एक हेडर जोड़ता है और जवाब लौटाता है |

हेडर की पंक्ति एक बाइट को एक वर्ण मानकर पढ़ी जाती है (Latin-1, जिसकी HTTP का व्याकरण अनुमति देता है)। मान में ASCII के
बाहर के वर्ण रखने हों तो भेजने और पाने वाले को एन्कोडिंग तय कर लेनी चाहिए।
