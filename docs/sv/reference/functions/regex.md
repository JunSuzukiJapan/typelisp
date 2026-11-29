<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Reguljära uttryck

Typerna och metoderna i `std::regex`. Syntax och betydelse är de från Rust-craten `regex`, och
matchningen tar tid i proportion till längden på strängen som söks igenom. Därför finns inga
bakåtreferenser (`\1`) och ingen look-ahead eller look-behind (`(?=...)` och liknande).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Inuti en strängliteral skrivs `\` som `\\` (`"\\d"` är det reguljära uttrycket `\d`).

Varje position är en **teckenposition**, räknad på samma sätt som för `length`, `ref` och
`substring`. När `(find re "あい 42")` träffar siffrorna är `start` 3, inte antalet byte 7.

## 1. Typer

| Typ | Betydelse |
|---|---|
| `Regex` | Ett kompilerat reguljärt uttryck. Skapas med `Regex::new` |
| `RegexMatch` | En träff: var den börjar och slutar, och vad den träffade |
| `Captures` | En träff, och vad varje grupp träffade |
| `RegexError` | `Err` från `Regex::new` när mönstret inte är ett reguljärt uttryck. Implementerar `Error` |

Anropas `Regex::new` två gånger med samma mönster återanvänds uttrycket som kompilerades första gången.
Att skapa det i en loop kompilerar det inte igen.

## 2. `Regex`

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Kompilerar `pattern`. Är det inte ett reguljärt uttryck blir det `Err`, vars meddelande visar vad som är fel var i mönstret |
| `as-str` | `(as-str re)` | `(Regex)→string` | Mönstret som kompilerades |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Om det träffar någonstans i `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | Träffen längst till vänster |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Alla träffar, från vänster till höger. Överlappande träffar räknas inte |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | Träffen längst till vänster, och vad varje grupp träffade |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `Captures` för varje träff som `find-all` hittar |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | Strängen där träffen längst till vänster ersatts med `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | Strängen där varje träff ersatts |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Delarna mellan träffarna. Mellan intilliggande träffar blir det en tom sträng (som `split` för `string`) |

I `rep` är `$1` det grupp 1 träffade, `${name}` det en namngiven grupp träffade, och `$$` ett `$`
självt. `$1x` läses som gruppen med namnet `1x` och blir en tom sträng, så för att låta fler tecken
följa en grupp skriver man `${1}x`.

## 3. `RegexMatch`

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | Positionen där träffen börjar |
| `end` | `(end m)` | `(RegexMatch)→int` | Positionen där träffen slutar (direkt efter dess sista tecken) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Texten som träffades |

## 4. `Captures`

Grupp 0 är hela träffen; från 1 och uppåt numreras grupperna efter sin `(` räknat från vänster.

| Namn | Användning | Typ | Betydelse |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Antalet grupper, grupp 0 inräknad |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Det grupp `i` träffade. `None` för en grupp som inte deltog i träffen och för ett nummer som ingen grupp har |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Det `(?<group>...)` träffade |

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

## 5. Där de inte finns

Reguljära uttryck finns på de mål som har standardbiblioteket (native, `wasm32-wasip1`,
`wasm32-unknown-unknown`). Vid kompilering för ett mikrokontrollerkort avvisas ett program som
använder reguljära uttryck redan vid kompileringen.
