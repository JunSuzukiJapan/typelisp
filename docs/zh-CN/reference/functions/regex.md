<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# 正则表达式

`std::regex` 的类型和方法。语法和含义与 Rust 的 `regex` crate 相同，匹配所需的时间与被搜索字符串的
长度成正比。因此没有反向引用（`\1`），也没有先行断言和后行断言（`(?=...)` 等）。

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

在字符串字面量中，`\` 写作 `\\`（`"\\d"` 是正则表达式 `\d`）。

所有位置都是**字符位置**，计数方式与 `length`、`ref`、`substring` 相同。
`(find re "あい 42")` 匹配到数字时，`start` 是 3，而不是字节数 7。

## 1. 类型

| 类型 | 含义 |
|---|---|
| `Regex` | 编译好的正则表达式。用 `Regex::new` 创建 |
| `RegexMatch` | 一个匹配：从哪里到哪里，匹配到了什么 |
| `Captures` | 一个匹配，以及每个分组匹配到的内容 |
| `RegexError` | 模式不是正则表达式时 `Regex::new` 返回的 `Err`。实现了 `Error` |

用同一个模式调用两次 `Regex::new`，会复用第一次编译的结果。在循环里创建也不会重新编译。

## 2. `Regex`

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | 编译 `pattern`。不是正则表达式时返回 `Err`，其消息指出模式中哪里有什么问题 |
| `as-str` | `(as-str re)` | `(Regex)→string` | 编译时用的模式 |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | 是否在 `s` 的某处匹配 |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | 最左边的匹配 |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | 从左到右的所有匹配。重叠的匹配不计入 |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | 最左边的匹配，以及每个分组匹配到的内容 |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `find-all` 找到的每个匹配的 `Captures` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | 把最左边的匹配替换为 `rep` 后的字符串 |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | 把所有匹配都替换后的字符串 |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | 匹配之间的部分。相邻的两个匹配之间会留下空字符串（与 `string` 的 `split` 相同） |

`rep` 中的 `$1` 是分组 1 匹配到的内容，`${name}` 是命名分组匹配到的内容，`$$` 是 `$` 本身。
`$1x` 会被读作名为 `1x` 的分组而变成空字符串，所以要在分组后接着写字符时，写成 `${1}x`。

## 3. `RegexMatch`

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | 匹配开始的位置 |
| `end` | `(end m)` | `(RegexMatch)→int` | 匹配结束的位置（最后一个字符的下一个位置） |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | 匹配到的字符串 |

## 4. `Captures`

分组 0 是整个匹配，从 1 开始按从左数的 `(` 的顺序编号。

| 名称 | 用法 | 类型 | 含义 |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | 分组的数量，包括分组 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | 分组 `i` 匹配到的内容。没有参与匹配的分组和不存在的编号为 `None` |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | `(?<group>...)` 匹配到的内容 |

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

正则表达式可以在有标准库的目标上使用（本机、`wasm32-wasip1`、`wasm32-unknown-unknown`）。为微控制器
开发板编译时，使用正则表达式的程序会在编译时被拒绝。
