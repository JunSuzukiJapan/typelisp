<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Reguläre Ausdrücke

Die Typen und Methoden von `std::regex`. Syntax und Bedeutung sind die des Rust-Crates `regex`,
und das Matchen braucht Zeit proportional zur Länge der durchsuchten Zeichenkette. Deshalb gibt es
keine Rückverweise (`\1`) und kein Look-ahead oder Look-behind (`(?=...)` und dergleichen).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Innerhalb eines Zeichenkettenliterals schreibt man `\` als `\\` (`"\\d"` ist der reguläre Ausdruck `\d`).

Jede Position ist eine **Zeichenposition** und wird so gezählt wie bei `length`, `ref` und
`substring`. Trifft `(find re "あい 42")` die Ziffern, ist `start` 3, nicht die Bytezahl 7.

## 1. Typen

| Typ | Bedeutung |
|---|---|
| `Regex` | Ein kompilierter regulärer Ausdruck. Wird mit `Regex::new` erzeugt |
| `RegexMatch` | Ein Treffer: wo er beginnt und endet und was er getroffen hat |
| `Captures` | Ein Treffer und was jede Gruppe getroffen hat |
| `RegexError` | Das `Err` von `Regex::new`, wenn das Muster kein regulärer Ausdruck ist. Implementiert `Error` |

Wird `Regex::new` zweimal mit demselben Muster aufgerufen, wird der beim ersten Mal kompilierte
Ausdruck wiederverwendet. Ihn in einer Schleife zu erzeugen, kompiliert ihn nicht erneut.

## 2. `Regex`

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Kompiliert `pattern`. Ist es kein regulärer Ausdruck, `Err`, dessen Meldung zeigt, was wo im Muster falsch ist |
| `as-str` | `(as-str re)` | `(Regex)→string` | Das kompilierte Muster |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Ob er irgendwo in `s` trifft |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | Der Treffer ganz links |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Alle Treffer, von links nach rechts. Überlappende Treffer zählen nicht |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | Der Treffer ganz links und was jede Gruppe getroffen hat |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | Die `Captures` jedes Treffers, den `find-all` findet |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | Die Zeichenkette, in der der Treffer ganz links durch `rep` ersetzt ist |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | Die Zeichenkette, in der jeder Treffer ersetzt ist |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Die Teile zwischen den Treffern. Zwischen benachbarten Treffern bleibt eine leere Zeichenkette (wie bei `split` von `string`) |

In `rep` ist `$1` das, was Gruppe 1 getroffen hat, `${name}` das, was eine benannte Gruppe
getroffen hat, und `$$` ein `$` selbst. `$1x` wird als Gruppe namens `1x` gelesen und wird zu einer
leeren Zeichenkette; um einer Gruppe weitere Zeichen folgen zu lassen, schreibt man `${1}x`.

## 3. `RegexMatch`

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | Die Position, an der der Treffer beginnt |
| `end` | `(end m)` | `(RegexMatch)→int` | Die Position, an der der Treffer endet (direkt nach seinem letzten Zeichen) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Der getroffene Text |

## 4. `Captures`

Gruppe 0 ist der ganze Treffer; ab 1 werden die Gruppen nach ihrer `(` von links gezählt.

| Name | Verwendung | Typ | Bedeutung |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Die Anzahl der Gruppen, Gruppe 0 eingeschlossen |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Was Gruppe `i` getroffen hat. `None` für eine Gruppe, die am Treffer nicht beteiligt war, und für eine Nummer, die keine Gruppe hat |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Was `(?<group>...)` getroffen hat |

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

## 5. Wo sie nicht verfügbar sind

Reguläre Ausdrücke sind auf den Zielen mit Standardbibliothek verfügbar (nativ,
`wasm32-wasip1`, `wasm32-unknown-unknown`). Beim Kompilieren für eine Mikrocontroller-Platine wird
ein Programm, das reguläre Ausdrücke verwendet, schon beim Kompilieren abgelehnt.
