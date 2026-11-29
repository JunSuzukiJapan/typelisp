<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# बाहरी प्रोसेस

`std::process` के टाइप और मेथड, Rust के `std::process::Command` और Go के `os/exec` की तर्ज़ पर। प्रोग्राम
शेल के ज़रिए नहीं, सीधे शुरू होता है, और उसके आर्ग्युमेंट ठीक वैसे ही पहुँचते हैं जैसे दिए गए (कुछ भी उन्हें
स्पेस पर नहीं बाँटता या `$` को नहीं फैलाता)। शेल की सुविधाएँ चाहिए हों तो `sh -c` शुरू करें।

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**इंतज़ार टास्क करता है, थ्रेड नहीं।** चाइल्ड के ख़त्म होने का इंतज़ार करते समय और उसका आउटपुट पढ़ते समय
सिर्फ़ वही टास्क रुकता है; बाक़ी सारे टास्क चलते रहते हैं (सॉकेट की तरह, देखें [नेटवर्क](network.md))।

## 1. टाइप

| टाइप | अर्थ |
|---|---|
| `Command` | शुरू किया जाने वाला प्रोग्राम, उसके आर्ग्युमेंट, एनवायरनमेंट वेरिएबल, वर्किंग डायरेक्टरी और उसकी स्टैंडर्ड स्ट्रीम कैसे जुड़ें, इन सबके साथ। `Command::new` से बनता है |
| `Child` | शुरू किया गया चाइल्ड प्रोसेस। `spawn` जो लौटाता है |
| `Stdio` | कोई स्टैंडर्ड स्ट्रीम कैसे जुड़ी है: `Inherit` (इसी प्रोसेस की अपनी), `Piped` (पाइप से), `Null` (किसी से नहीं) |
| `ExitStatus` | चाइल्ड कैसे ख़त्म हुआ: एग्ज़िट कोड, या वह सिग्नल जिसने उसे ख़त्म किया |
| `ProcessOutput` | `output` का नतीजा। इसके फ़ील्ड `status` (`ExitStatus`), `stdout` और `stderr` (दोनों `string`) हैं |
| `pipe-stream` | चाइल्ड की किसी स्टैंडर्ड स्ट्रीम तक जाने वाला पाइप (अक्षर)। `CharInput` `PeekInput` `CharOutput` लागू करता है |
| `pipe-byte-stream` | वही पाइप बाइट के रूप में। `ByteInput` `ByteOutput` लागू करता है |
| `ProcessError` | जब चाइल्ड शुरू न हो सका (ऐसा प्रोग्राम नहीं, चलाने की अनुमति नहीं, ऐसी डायरेक्टरी नहीं) तब का `Err`। `Error` लागू करता है |

## 2. `Command`

सेटिंग वाले मेथड `Command` को ही बदलते हैं और उसे ही लौटाते हैं, इसलिए उन्हें एक के बाद एक जोड़कर लिखा जा सकता है।

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | `program` शुरू करने वाला कमांड। उसमें `/` न हो तो प्रोग्राम `PATH` में ढूँढा जाता है |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | एक आर्ग्युमेंट जोड़ता है |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | `as` के हर एलिमेंट को आर्ग्युमेंट के रूप में जोड़ता है |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | चाइल्ड का एनवायरनमेंट वेरिएबल `name` सेट करता है। बाक़ी वेरिएबल इसी प्रोसेस से विरासत में मिलते हैं |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | चाइल्ड को `dir` में शुरू करता है |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | स्टैंडर्ड इनपुट, आउटपुट और एरर कैसे जुड़ें |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | चाइल्ड शुरू करके तुरंत लौट आता है। जिस स्ट्रीम का जुड़ाव तय नहीं किया गया, वह इसी प्रोसेस की अपनी होती है |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | चाइल्ड शुरू करता है, उसके ख़त्म होने तक रुकता है और बताता है कि वह कैसे ख़त्म हुआ। डिफ़ॉल्ट जुड़ाव `spawn` वाले ही हैं |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | चाइल्ड शुरू करता है, उसके ख़त्म होने तक रुकता है और बताता है कि वह कैसे ख़त्म हुआ, साथ में जो उसने स्टैंडर्ड आउटपुट और एरर में लिखा। तय न किया हो तो स्टैंडर्ड इनपुट `Null` और स्टैंडर्ड आउटपुट व एरर `Piped` होते हैं |

`output` स्टैंडर्ड आउटपुट और स्टैंडर्ड एरर दोनों को एक साथ पढ़ता है, इसलिए इनमें से एक को भर देने वाला चाइल्ड
अटकता नहीं। यह अक्षर पढ़ता है; जो आउटपुट UTF-8 नहीं है उसे `spawn` और पाइप के बाइट रूप से पढ़ें।

## 3. `Child`

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | चाइल्ड का स्टैंडर्ड इनपुट, आउटपुट और एरर। सिर्फ़ `Piped` से जुड़े हुओं के लिए `Some` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | उसी पाइप का बाइट रूप |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | चाइल्ड के ख़त्म होने तक रुकता है और बताता है कि वह कैसे ख़त्म हुआ। दोबारा बुलाने पर वही लौटाता है |
| `kill` | `(kill c)` | `(Child)→()` | चाइल्ड को ख़त्म करता है (`SIGKILL`)। वह कैसे ख़त्म हुआ, यह जानने के लिए बाद में `wait` बुलाएँ |
| `id` | `(id c)` | `(Child)→int` | चाइल्ड का प्रोसेस ID |

पाइप `close` से बंद होता है (GC उसे बंद नहीं करता, फ़ाइलों की तरह)। चाइल्ड का स्टैंडर्ड इनपुट बंद करने पर
चाइल्ड वहीं अपने इनपुट का अंत पढ़ता है। `spawn` से शुरू किए गए चाइल्ड के बाद की सफ़ाई यह प्रोसेस `wait`
बुलाए जाने के बाद ही कर पाता है।

```lisp
(use std::process::Command std::process::Stdio)

(match (spawn (stdout (stdin (Command::new "sort") (Stdio::Piped)) (Stdio::Piped)))
  ((Ok c)
   (match (stdin c)
     ((Some i) (write-line i "pear") (write-line i "apple") (close i))
     ((None) ()))
   (match (stdout c)
     ((Some o) (print "~a" (read-all o)) (close o))
     ((None) ()))
   (println "~a" (wait c)))
  ((Err e) (println "~a" (message e))))
;; apple
;; pear
;; exit code 0
```

## 4. `ExitStatus`

| नाम | उपयोग | टाइप | अर्थ |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | क्या यह एग्ज़िट कोड 0 से ख़त्म हुआ |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | एग्ज़िट कोड। किसी सिग्नल ने ख़त्म किया हो तो `None` |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | चाइल्ड को ख़त्म करने वाले सिग्नल का नंबर। एग्ज़िट कोड से ख़त्म हुआ हो तो `None` |

## 5. जहाँ उपलब्ध नहीं

बाहरी प्रोसेस सिर्फ़ नेटिव एक्ज़िक्यूटेबल और `typl` में उपलब्ध हैं। WebAssembly या माइक्रोकंट्रोलर बोर्ड के
लिए कंपाइल करते समय बाहरी प्रोसेस इस्तेमाल करने वाला प्रोग्राम कंपाइल के समय ही अस्वीकार कर दिया जाता है।
