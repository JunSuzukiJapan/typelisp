<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Wyrażenia regularne

Typy i metody `std::regex`. Składnia i znaczenie pochodzą z crate'a `regex` języka Rust, a
dopasowanie zajmuje czas proporcjonalny do długości przeszukiwanego napisu. Dlatego nie ma
odwołań wstecznych (`\1`) ani asercji wyprzedzających i wstecznych (`(?=...)` itp.).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Wewnątrz literału napisowego `\` zapisuje się jako `\\` (`"\\d"` to wyrażenie regularne `\d`).

Każda pozycja jest **pozycją znaku**, liczoną tak samo jak w `length`, `ref` i `substring`.
Gdy `(find re "あい 42")` dopasuje cyfry, `start` wynosi 3, a nie 7 (liczba bajtów).

## 1. Typy

| Typ | Znaczenie |
|---|---|
| `Regex` | Skompilowane wyrażenie regularne. Tworzy się je przez `Regex::new` |
| `RegexMatch` | Jedno dopasowanie: gdzie się zaczyna i kończy oraz co dopasowało |
| `Captures` | Jedno dopasowanie oraz to, co dopasowała każda grupa |
| `RegexError` | `Err` z `Regex::new`, gdy wzorzec nie jest wyrażeniem regularnym. Implementuje `Error` |

Dwukrotne wywołanie `Regex::new` z tym samym wzorcem używa ponownie wyrażenia skompilowanego za pierwszym razem.
Tworzenie go w pętli nie kompiluje go od nowa.

## 2. `Regex`

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Kompiluje `pattern`. Jeśli nie jest wyrażeniem regularnym — `Err`, którego komunikat pokazuje, co i gdzie we wzorcu jest błędne |
| `as-str` | `(as-str re)` | `(Regex)→string` | Skompilowany wzorzec |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Czy dopasowuje się gdziekolwiek w `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | Dopasowanie najbardziej z lewej |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Wszystkie dopasowania, od lewej do prawej. Nakładające się nie są liczone |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | Dopasowanie najbardziej z lewej oraz to, co dopasowała każda grupa |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `Captures` każdego dopasowania, które znajduje `find-all` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | Napis, w którym dopasowanie najbardziej z lewej zastąpiono przez `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | Napis, w którym zastąpiono każde dopasowanie |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Części między dopasowaniami. Między sąsiednimi dopasowaniami zostaje pusty napis (jak w `split` dla `string`) |

W `rep` `$1` to to, co dopasowała grupa 1, `${name}` to, co dopasowała grupa nazwana, a `$$` to
sam znak `$`. `$1x` jest czytane jako grupa o nazwie `1x` i daje pusty napis, więc żeby po grupie
dopisać kolejne znaki, pisze się `${1}x`.

## 3. `RegexMatch`

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | Pozycja, w której zaczyna się dopasowanie |
| `end` | `(end m)` | `(RegexMatch)→int` | Pozycja, w której kończy się dopasowanie (tuż za jego ostatnim znakiem) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Dopasowany tekst |

## 4. `Captures`

Grupa 0 to całe dopasowanie; od 1 grupy są numerowane według ich `(` licząc od lewej.

| Nazwa | Użycie | Typ | Znaczenie |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Liczba grup, łącznie z grupą 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | To, co dopasowała grupa `i`. `None` dla grupy, która nie brała udziału w dopasowaniu, i dla numeru, którego nie ma żadna grupa |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | To, co dopasowało `(?<group>...)` |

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

## 5. Gdzie nie są dostępne

Wyrażenia regularne są dostępne na celach mających bibliotekę standardową (natywnie,
`wasm32-wasip1`, `wasm32-unknown-unknown`). Przy kompilacji na płytkę z mikrokontrolerem program
używający wyrażeń regularnych jest odrzucany już podczas kompilacji.
