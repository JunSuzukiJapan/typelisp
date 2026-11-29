<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# 正規表示式

`std::regex` 的型別與方法。語法與意義和 Rust 的 `regex` crate 相同，比對所需的時間與被搜尋字串的
長度成正比。因此沒有反向參照（`\1`），也沒有前瞻與後顧（`(?=...)` 等）。

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

在字串字面值中，`\` 寫成 `\\`（`"\\d"` 是正規表示式 `\d`）。

所有位置都是**字元位置**，計數方式與 `length`、`ref`、`substring` 相同。
`(find re "あい 42")` 比對到數字時，`start` 是 3，而不是位元組數 7。

## 1. 型別

| 型別 | 意義 |
|---|---|
| `Regex` | 編譯好的正規表示式。用 `Regex::new` 建立 |
| `RegexMatch` | 一個比對結果：從哪裡到哪裡，比對到了什麼 |
| `Captures` | 一個比對結果，以及每個群組比對到的內容 |
| `RegexError` | 模式不是正規表示式時 `Regex::new` 傳回的 `Err`。實作了 `Error` |

用同一個模式呼叫兩次 `Regex::new`，會沿用第一次編譯的結果。在迴圈裡建立也不會重新編譯。

## 2. `Regex`

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | 編譯 `pattern`。不是正規表示式時傳回 `Err`，其訊息指出模式中哪裡有什麼問題 |
| `as-str` | `(as-str re)` | `(Regex)→string` | 編譯時用的模式 |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | 是否在 `s` 的某處比對成功 |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | 最左邊的比對結果 |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | 由左到右的所有比對結果。重疊的比對不計入 |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | 最左邊的比對結果，以及每個群組比對到的內容 |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `find-all` 找到的每個比對結果的 `Captures` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | 把最左邊的比對結果換成 `rep` 後的字串 |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | 把所有比對結果都換掉後的字串 |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | 比對結果之間的部分。相鄰的兩個比對結果之間會留下空字串（與 `string` 的 `split` 相同） |

`rep` 中的 `$1` 是群組 1 比對到的內容，`${name}` 是具名群組比對到的內容，`$$` 是 `$` 本身。
`$1x` 會被讀成名為 `1x` 的群組而變成空字串，所以要在群組後接著寫字元時，寫成 `${1}x`。

## 3. `RegexMatch`

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | 比對開始的位置 |
| `end` | `(end m)` | `(RegexMatch)→int` | 比對結束的位置（最後一個字元的下一個位置） |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | 比對到的字串 |

## 4. `Captures`

群組 0 是整個比對結果，從 1 開始依由左數的 `(` 的順序編號。

| 名稱 | 用法 | 型別 | 意義 |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | 群組的數量，包含群組 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | 群組 `i` 比對到的內容。沒有參與比對的群組與不存在的編號為 `None` |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | `(?<group>...)` 比對到的內容 |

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

## 5. 不能使用的地方

正規表示式可以在有標準函式庫的目標上使用（原生、`wasm32-wasip1`、`wasm32-unknown-unknown`）。為微控制器
開發板編譯時，使用正規表示式的程式會在編譯時被拒絕。
