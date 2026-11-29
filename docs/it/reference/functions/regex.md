<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Espressioni regolari

I tipi e i metodi di `std::regex`. Sintassi e significato sono quelli del crate `regex` di Rust,
e la ricerca richiede un tempo proporzionale alla lunghezza della stringa esaminata. Per questo non
ci sono riferimenti all'indietro (`\1`) né asserzioni di lookahead o lookbehind (`(?=...)` e simili).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Dentro un letterale stringa, `\` si scrive `\\` (`"\\d"` è l'espressione regolare `\d`).

Ogni posizione è una **posizione di carattere**, contata come in `length`, `ref` e
`substring`. Quando `(find re "あい 42")` trova le cifre, `start` è 3, non il numero di byte 7.

## 1. Tipi

| Tipo | Significato |
|---|---|
| `Regex` | Un'espressione regolare compilata. Si crea con `Regex::new` |
| `RegexMatch` | Una corrispondenza: dove inizia e finisce, e che cosa ha trovato |
| `Captures` | Una corrispondenza, e che cosa ha trovato ciascun gruppo |
| `RegexError` | L'`Err` di `Regex::new` quando il pattern non è un'espressione regolare. Implementa `Error` |

Chiamare `Regex::new` due volte con lo stesso pattern riusa l'espressione compilata la prima volta.
Crearla dentro un ciclo non la ricompila.

## 2. `Regex`

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Compila `pattern`. Se non è un'espressione regolare, `Err`, il cui messaggio indica che cosa non va e dove nel pattern |
| `as-str` | `(as-str re)` | `(Regex)→string` | Il pattern che è stato compilato |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Se trova una corrispondenza in qualche punto di `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | La corrispondenza più a sinistra |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Tutte le corrispondenze, da sinistra a destra. Quelle sovrapposte non contano |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | La corrispondenza più a sinistra, e che cosa ha trovato ciascun gruppo |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | I `Captures` di ogni corrispondenza trovata da `find-all` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | La stringa con la corrispondenza più a sinistra sostituita da `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | La stringa con tutte le corrispondenze sostituite |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Le parti tra le corrispondenze. Due corrispondenze adiacenti lasciano una stringa vuota tra loro (come lo `split` di `string`) |

In `rep`, `$1` è ciò che ha trovato il gruppo 1, `${name}` ciò che ha trovato un gruppo con nome e
`$$` un `$` letterale. `$1x` si legge come il gruppo di nome `1x` e diventa una stringa vuota; per far
seguire altri caratteri a un gruppo si scrive `${1}x`.

## 3. `RegexMatch`

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | La posizione in cui inizia la corrispondenza |
| `end` | `(end m)` | `(RegexMatch)→int` | La posizione in cui finisce la corrispondenza (subito dopo il suo ultimo carattere) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Il testo trovato |

## 4. `Captures`

Il gruppo 0 è l'intera corrispondenza; da 1 in poi i gruppi sono numerati secondo la loro `(` contando da sinistra.

| Nome | Uso | Tipo | Significato |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Il numero di gruppi, gruppo 0 compreso |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Ciò che ha trovato il gruppo `i`. `None` per un gruppo che non ha preso parte alla corrispondenza e per un numero che nessun gruppo ha |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Ciò che ha trovato `(?<group>...)` |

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

## 5. Dove non sono disponibili

Le espressioni regolari sono disponibili sui target che hanno la libreria standard (nativo,
`wasm32-wasip1`, `wasm32-unknown-unknown`). Compilando per una scheda a microcontrollore, un
programma che usa espressioni regolari viene rifiutato già in compilazione.
