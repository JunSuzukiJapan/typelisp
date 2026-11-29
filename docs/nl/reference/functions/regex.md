<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Reguliere expressies

De typen en methoden van `std::regex`. Syntaxis en betekenis zijn die van de Rust-crate `regex`,
en matchen kost tijd evenredig met de lengte van de doorzochte string. Daarom zijn er geen
terugverwijzingen (`\1`) en geen look-ahead of look-behind (`(?=...)` en dergelijke).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Binnen een stringliteral schrijf je `\` als `\\` (`"\\d"` is de reguliere expressie `\d`).

Elke positie is een **tekenpositie**, geteld zoals bij `length`, `ref` en `substring`.
Als `(find re "あい 42")` de cijfers vindt, is `start` 3, niet het aantal bytes 7.

## 1. Types

| Type | Betekenis |
|---|---|
| `Regex` | Een gecompileerde reguliere expressie. Gemaakt met `Regex::new` |
| `RegexMatch` | Eén match: waar hij begint en eindigt, en wat hij vond |
| `Captures` | Eén match, en wat elke groep vond |
| `RegexError` | De `Err` van `Regex::new` als het patroon geen reguliere expressie is. Implementeert `Error` |

Twee keer `Regex::new` met hetzelfde patroon hergebruikt de expressie die de eerste keer is gecompileerd.
Hem in een lus maken compileert hem niet opnieuw.

## 2. `Regex`

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Compileert `pattern`. Is het geen reguliere expressie, dan `Err`, met een melding die laat zien wat waar in het patroon fout is |
| `as-str` | `(as-str re)` | `(Regex)→string` | Het patroon dat gecompileerd is |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Of hij ergens in `s` matcht |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | De meest linkse match |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Alle matches, van links naar rechts. Overlappende matches tellen niet mee |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | De meest linkse match, en wat elke groep vond |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | De `Captures` van elke match die `find-all` vindt |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | De string met de meest linkse match vervangen door `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | De string met elke match vervangen |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | De stukken tussen de matches. Tussen aangrenzende matches blijft een lege string over (zoals bij `split` van `string`) |

In `rep` is `$1` wat groep 1 vond, `${name}` wat een benoemde groep vond, en `$$` een `$` zelf.
`$1x` wordt gelezen als de groep met de naam `1x` en wordt een lege string; om na een groep nog
tekens te zetten schrijf je `${1}x`.

## 3. `RegexMatch`

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | De positie waar de match begint |
| `end` | `(end m)` | `(RegexMatch)→int` | De positie waar de match eindigt (direct na zijn laatste teken) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | De gevonden tekst |

## 4. `Captures`

Groep 0 is de hele match; vanaf 1 worden groepen genummerd naar hun `(`, van links geteld.

| Naam | Gebruik | Type | Betekenis |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Het aantal groepen, groep 0 meegerekend |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Wat groep `i` vond. `None` voor een groep die niet aan de match deelnam, en voor een nummer dat geen groep heeft |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Wat `(?<group>...)` vond |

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

## 5. Waar ze niet beschikbaar zijn

Reguliere expressies zijn beschikbaar op de doelen die de standaardbibliotheek hebben (native,
`wasm32-wasip1`, `wasm32-unknown-unknown`). Bij compileren voor een microcontrollerbord wordt een
programma dat reguliere expressies gebruikt al bij het compileren geweigerd.
