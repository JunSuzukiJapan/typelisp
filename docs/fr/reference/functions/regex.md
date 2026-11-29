<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Expressions régulières

Les types et méthodes de `std::regex`. La syntaxe et le sens sont ceux du crate `regex` de Rust,
et la recherche prend un temps proportionnel à la longueur de la chaîne parcourue. C'est pourquoi il
n'y a ni références arrière (`\1`) ni assertions avant ou arrière (`(?=...)` et autres).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Dans un littéral de chaîne, `\` s'écrit `\\` (`"\\d"` est l'expression régulière `\d`).

Toute position est une **position de caractère**, comptée comme pour `length`, `ref` et
`substring`. Quand `(find re "あい 42")` trouve les chiffres, `start` vaut 3, et non le nombre d'octets 7.

## 1. Types

| Type | Signification |
|---|---|
| `Regex` | Une expression régulière compilée. Se crée avec `Regex::new` |
| `RegexMatch` | Une correspondance : où elle commence et finit, et ce qu'elle a trouvé |
| `Captures` | Une correspondance, et ce que chaque groupe a trouvé |
| `RegexError` | Le `Err` de `Regex::new` quand le motif n'est pas une expression régulière. Implémente `Error` |

Appeler deux fois `Regex::new` avec le même motif réutilise l'expression compilée la première fois.
La créer dans une boucle ne la recompile pas.

## 2. `Regex`

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Compile `pattern`. Si ce n'est pas une expression régulière, `Err`, dont le message indique ce qui ne va pas et où dans le motif |
| `as-str` | `(as-str re)` | `(Regex)→string` | Le motif qui a été compilé |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Si elle correspond quelque part dans `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | La correspondance la plus à gauche |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Toutes les correspondances, de gauche à droite. Celles qui se chevauchent ne comptent pas |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | La correspondance la plus à gauche, et ce que chaque groupe a trouvé |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | Les `Captures` de chaque correspondance que trouve `find-all` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | La chaîne dont la correspondance la plus à gauche est remplacée par `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | La chaîne dont toutes les correspondances sont remplacées |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Les morceaux entre les correspondances. Deux correspondances voisines laissent une chaîne vide entre elles (comme le `split` de `string`) |

Dans `rep`, `$1` est ce qu'a trouvé le groupe 1, `${name}` ce qu'a trouvé un groupe nommé, et `$$`
un `$` lui-même. `$1x` se lit comme le groupe nommé `1x` et devient une chaîne vide ; pour faire
suivre un groupe d'autres caractères, on écrit `${1}x`.

## 3. `RegexMatch`

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | La position où commence la correspondance |
| `end` | `(end m)` | `(RegexMatch)→int` | La position où finit la correspondance (juste après son dernier caractère) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | Le texte trouvé |

## 4. `Captures`

Le groupe 0 est la correspondance entière ; à partir de 1, les groupes sont numérotés selon leur `(` en comptant depuis la gauche.

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | Le nombre de groupes, groupe 0 compris |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Ce qu'a trouvé le groupe `i`. `None` pour un groupe qui n'a pas pris part à la correspondance, et pour un numéro qu'aucun groupe ne porte |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Ce qu'a trouvé `(?<group>...)` |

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

## 5. Là où elles ne sont pas disponibles

Les expressions régulières sont disponibles sur les cibles qui ont la bibliothèque standard (natif,
`wasm32-wasip1`, `wasm32-unknown-unknown`). À la compilation pour une carte à microcontrôleur, un
programme qui utilise des expressions régulières est refusé dès la compilation.
