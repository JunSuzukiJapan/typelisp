<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Regular Expressions

The types and methods of `std::regex`. The syntax and meaning are those of Rust's `regex` crate,
and matching takes time proportional to the length of the string searched. For that reason there are
no backreferences (`\1`) and no look-ahead or look-behind (`(?=...)` and the like).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Inside a string literal, write `\` as `\\` (`"\\d"` is the regular expression `\d`).

Every position is a **character position**, counted the same way as `length`, `ref` and
`substring`. When `(find re "あい 42")` matches the digits, `start` is 3, not the byte count 7.

## 1. Types

| Type | Meaning |
|---|---|
| `Regex` | A compiled regular expression. Made with `Regex::new` |
| `RegexMatch` | One match: where it starts and ends, and what it matched |
| `Captures` | One match, and what each group matched |
| `RegexError` | `Regex::new`'s `Err` when the pattern is not a regular expression. Implements `Error` |

Calling `Regex::new` twice with the same pattern reuses the expression compiled the first time.
Making one inside a loop does not compile it again.

## 2. `Regex`

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Compile `pattern`. If it is not a regular expression, `Err`, whose message shows what is wrong where in the pattern |
| `as-str` | `(as-str re)` | `(Regex)→string` | The pattern that was compiled |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Whether it matches anywhere in `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | The leftmost match |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Every match, left to right. Overlapping matches are not counted |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | The leftmost match, and what each group matched |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | The `Captures` of each match `find-all` finds |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | The string with its leftmost match replaced by `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | The string with every match replaced |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | The parts between matches. Adjacent matches leave an empty string between them (as `string`'s `split` does) |

In `rep`, `$1` is what group 1 matched, `${name}` what a named group matched, and `$$` a `$`
itself. `$1x` is read as the group named `1x` and becomes an empty string, so to follow a group
with more characters, write `${1}x`.

## 3. `RegexMatch`

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | The position where the match starts |
| `end` | `(end m)` | `(RegexMatch)→int` | The position where the match ends (just after its last character) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | The text matched |

## 4. `Captures`

Group 0 is the whole match; from 1 on, groups are numbered by their `(` counted from the left.

| Name | Usage | Type | Meaning |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | The number of groups, group 0 included |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | What group `i` matched. `None` for a group that took no part in the match, and for a number no group has |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | What `(?<group>...)` matched |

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

## 5. Where They Are Not Available

Regular expressions are available on the targets that have the standard library (native,
`wasm32-wasip1`, `wasm32-unknown-unknown`). When compiling for a microcontroller board, a program
that uses regular expressions is refused at compile time.
