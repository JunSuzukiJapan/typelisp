<!-- translated-from: docs/ja/reference/types.md @ f674d78a76a8c2ab38bc5ee57c692cb159f74f19 -->
# Types

Les types de typelisp et les traits standard que chaque type implémente. La façon d'écrire les types se trouve au
[chapitre 2 de la référence de la syntaxe](syntax.md#2-écrire-les-types) ; les fonctions et méthodes de chaque
type se trouvent dans [Fonctions intégrées](functions/README.md).

## 1. Types primitifs

| Type | Contenu | Détails |
|---|---|---|
| `int` | Un entier en précision arbitraire. Conservé comme valeur immédiate tant qu'il tient sur 63 bits, il devient automatiquement un bignum au-delà. Le type par défaut des littéraux entiers sans annotation | [Nombres, chapitre 3](functions/numbers.md#3-entiers-en-précision-arbitraire-int) |
| `i8` `i16` `i32` | Entiers signés de largeur fixe | [Nombres, chapitre 1](functions/numbers.md#1-entiers-de-largeur-fixe) |
| `u8` `u16` `u32` | Entiers non signés de largeur fixe | Idem |
| `f32` `f64` | Nombres à virgule flottante IEEE 754. Les littéraux décimaux sont `f64` par défaut | [Nombres, chapitre 4](functions/numbers.md#4-nombres-à-virgule-flottante-f64--f32) |
| `ratio` | Un nombre rationnel irréductible | [Nombres, chapitre 5](functions/numbers.md#5-rationnels-ratio) |
| `rational` | Un `int` ou un `ratio` (le rational de CL). Le type de `/` sur deux entiers | [Nombres, chapitre 5](functions/numbers.md#5-rationnels-ratio) |
| `bool` | `true` / `false` | [Nombres, chapitre 7](functions/numbers.md#7-booléens) |
| `char` | Une valeur scalaire Unicode | [Caractères](functions/collections.md#2-caractères-char) |
| `string` | Une chaîne immuable | [Chaînes](functions/collections.md#1-chaînes-string) |
| `symbol` | Un symbole. Les mots-clés (`:name`) ont aussi ce type | [Symboles](functions/sequences.md#3-symboles) |
| `()` | Le type Unit. Sa valeur est aussi `()` | |
| `!` | Le type Never. Le type des expressions qui ne reviennent pas, comme `panic`. Peut se placer partout où un type quelconque est attendu | |
| `ptr` `c-long` `c-ulong` | Des mots servant uniquement à passer des valeurs à C et à en recevoir. Ils ne peuvent être des valeurs qu'à l'intérieur de `unsafe`, et les endroits où ils peuvent apparaître sont limités | [Nombres, chapitre 2](functions/numbers.md#2-mots-bruts-à-la-frontière-c-ptr--c-long--c-ulong) |
| `random-state` | L'état d'un générateur de nombres aléatoires | [Nombres, chapitre 12](functions/numbers.md#12-nombres-aléatoires) |

Il n'existe pas de type entier sur 64 bits. Pour les entiers dont la largeur importe peu, utilisez `int`.

## 2. Types génériques intégrés

| Type | Contenu | Détails |
|---|---|---|
| `Option<T>` | Une valeur présente ou non. `Some` / `None` | [Option et Result](functions/option-result.md) |
| `Result<T,E>` | Succès ou échec. `Ok` / `Err` | Idem |
| `Vector<T>` | Un tableau extensible | [Vector](functions/collections.md#3-vectort) |
| `HashTable<K,V>` | Une table de hachage. La comparaison des clés est fixée par `:test` à la création, et dans une table `equal` le type des clés doit implémenter `Hash` | [HashTable](functions/collections.md#4-hashtablekv) |
| `#{T0 T1 ...}` | Tuple (1 à 12 éléments). Les éléments se lisent avec `t::0` | [Syntaxe, chapitre 2](syntax.md#2-écrire-les-types) |
| `Task<T>` | Une poignée de tâche | [Tâches](functions/concurrency.md#1-taskt--poignées-de-tâches) |
| `Thread<T>` | Une poignée de tâche qui s'exécute sur un thread système dédié | [Thread](functions/concurrency.md#7-threadt--threads-système-dédiés) |
| `Chan<T>` | Un canal | [Canaux](functions/concurrency.md#2-chant--canaux) |

Les types fonction s'écrivent `(fn (types-des-arguments...) type-de-retour)`, les objets trait `:dyn Trait`
et les types liste `(T U ...)` (le même type que `cons-cell<T,cons-cell<U,()>>`) ([chapitre 2 de la référence de la syntaxe](syntax.md#2-écrire-les-types)).

## 3. Données S-expression

| Type | Contenu | Détails |
|---|---|---|
| `Sexpr` | Une S-expression non vide. 19 variantes : `Int`, `I8` à `U32`, `F32`, `F64`, `Char`, `Bool`, `Sym`, `Str`, `Cons`, `Ratio`, `Path`, `Vector`, `Array`, `Tuple` | [Données S-expression](functions/sequences.md#2-données-s-expression-sexpr) |
| `Option<Sexpr>` | Les données S-expression en général. La liste vide `()` est `None` | Idem |

## 4. Types de la bibliothèque standard

Les types que la bibliothèque standard (le prélude) définit avec `defstruct` / `defenum`. Ils sont traités comme les
types que vous écrivez vous-même, et tout ce qu'on peut faire avec un `defstruct` peut se faire avec eux.

| Type | Contenu | Détails |
|---|---|---|
| `cons-cell<A,B>` | Une paire. `cons`/`car`/`cdr` | [Paires](functions/sequences.md#1-paires-cons-cellab) |
| `complex` | Un nombre complexe (composantes `f64`) | [Nombres, chapitre 6](functions/numbers.md#6-nombres-complexes-complex) |
| `Array<T>` | Un tableau multidimensionnel | [Array](functions/collections.md#5-arrayt-tableaux-multidimensionnels) |
| `BitVector` | Une suite de bits de longueur fixe | [BitVector](functions/collections.md#6-bitvector-vecteurs-de-bits) |
| `HashSet<T>` | Une collection d'éléments sans doublons | [HashSet](functions/collections.md#7-hashsett) |
| `SortedTable<K,V>` | Une table rangée par clé | [SortedTable](functions/collections.md#8-sortedtablekv) |
| `Deque<T>` | Une séquence où l'on ajoute et retire aux deux bouts | [Deque](functions/collections.md#9-dequet) |
| `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` | Les itérateurs renvoyés par `iter` de chaque collection | [Iter](functions/traits.md#1-le-trait-iter-et-litération) |
| `lazy::map-iter<I,A,U>` etc. | Les itérateurs que renvoient les fonctions du module `lazy` | [Itérateurs paresseux](functions/sequences.md#itérateurs-paresseux-le-module-lazy) |
| `WaitGroup` | Attendre la fin de N choses | [WaitGroup](functions/concurrency.md#4-waitgroup--attendre-n-achèvements) |
| `Mutex<T>` | Exclusion mutuelle pour les données partagées | [Mutex](functions/concurrency.md#6-mutext--exclusion-mutuelle-pour-les-données-partagées) |
| `Context` | Annulation coopérative | [Context](functions/concurrency.md#8-context--annulation-coopérative) |
| `pathname` | Un nom de fichier découpé en parties | [Noms de chemin](functions/streams-files.md#9-noms-de-chemin-pathname) |
| `file-stream` `binary-file-stream` `string-input-stream` `string-output-stream` `standard-stream` | Flux | [Flux](functions/streams-files.md#3-types-de-flux-concrets) |
| `broadcast-stream` `two-way-stream` `echo-stream` `concatenated-stream` `peek-stream` | Flux composites | [Flux composites](functions/streams-files.md#4-flux-composites) |
| `socket-stream` `socket-byte-stream` `socket-listener` `udp-socket` `datagram` | Réseau | [Réseau](functions/network.md#1-types) |
| `Regex` `RegexMatch` `Captures` | Expressions régulières | [Expressions régulières](functions/regex.md#1-types) |
| `Command` `Child` `Stdio` `ExitStatus` `ProcessOutput` `pipe-stream` `pipe-byte-stream` | Processus externes | [Processus externes](functions/process.md#1-types) |
| `Json` | Une valeur JSON | [JSON](functions/json.md#1-types) |
| `Request` `Response` | Une requête et une réponse HTTP | [HTTP](functions/http.md#1-types) |
| `ReadOutcome` | Le résultat de `read-sexpr`. `Datum` / `Eof` | [Flux](functions/streams-files.md#6-fonctions-génériques-et-opérations-sur-les-fichiers) |
| `universal-time` `internal-time` `decoded-time` | Temps | [Temps](functions/system.md#1-temps) |
| `heap-info` | L'état actuel du tas | [Outils de l'implémentation](functions/system.md#51-champs-de-heap-info) |

## 5. Types d'erreur

`Error` n'est pas un type mais un trait, et les types suivants l'implémentent. Pour traiter des erreurs de
n'importe quelle sorte, écrivez `:dyn Error`.

| Type | Produit par |
|---|---|
| `ParseIntError` | `parse-int` |
| `ParseFloatError` | `parse-float` |
| `ReadError` | `read` / `read-from-string` / `read-sexpr` |
| `EvalError` | `eval` / `macroexpand` |
| `FileError` | Opérations sur les fichiers et les flux |
| `NetError` | Opérations réseau |
| `RegexError` | `Regex::new` |
| `ProcessError` | Lancement d'un processus externe |
| `JsonError` | `Json::parse` / `read-json` / `from-json` |
| `TimeParseError` | `parse-rfc3339` |
| `Base64Error` | `base64-decode` |
| `HttpError` | `http-request` / `http-get` / `http-post` / `http-serve` |
| `SimpleError` | `simple-error` |
| `WrappedError` | `wrap-error` |

Les détails se trouvent dans [Types d'erreur et le trait Error](functions/option-result.md#3-types-derreur-et-le-trait-error).

## 6. Implémentations des traits standard

Quels types implémentent quels traits. Les méthodes de chaque trait se trouvent dans
[Traits standard](functions/traits.md) et dans les chapitres de la colonne de droite.

### 6.1 Comparaison, hachage et affichage

| Trait | Types qui l'implémentent | Détails |
|---|---|---|
| `Equal` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `Sexpr` `cons-cell<A,B>` `#{..}` `Option<T>` `Result<T,E>` | [Equal / Ord](functions/traits.md#2-equal--ord-comparaison) |
| `Ord` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `char` `string` `cons-cell<A,B>` `#{..}` | Idem |
| `Hash` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `ratio` `rational` `bool` `char` `string` `symbol` `#{..}` | [HashTable](functions/collections.md#4-hashtablekv) |
| `print-object` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` `complex` `bool` `char` `string` `symbol` `#{..}` `Array<T>` `HashSet<T>` `SortedTable<K,V>` `Deque<T>` `Context` `pathname` `universal-time` `internal-time` et tous les types d'erreur intégrés | [print-object](functions/printing.md#5-print-object-représentation-imprimée-par-type) |

Les traits de `cons-cell<A,B>` et des tuples `#{..}`, ainsi que le `print-object` des collections,
sont utilisables quand les types des éléments implémentent ce trait.

### 6.2 Arithmétique

| Trait | Types qui l'implémentent |
|---|---|
| `Add` `Sub` `Mul` `Div` `Rem` `Number` | `int` `i8` `i16` `i32` `u8` `u16` `u32` `f32` `f64` `ratio` `rational` |
| `Bits` | `int` `i8` `i16` `i32` `u8` `u16` `u32` |

Les détails se trouvent dans [Traits arithmétiques](functions/traits.md#3-traits-arithmétiques-add--sub--mul--div--rem--bits--number).

### 6.3 Itération et ajout et retrait d'éléments

| Trait | Types qui l'implémentent |
|---|---|
| `Iter` | `vector-iter<T>` `hashtable-iter<K,V>` `array-iter<T>` `Chan<T>` les types du module `lazy` (`lazy::map-iter<I,A,U>`, etc.) |
| `Push` | `Vector<T>` `Deque<T>` `Array<T>` `HashSet<T>` |
| `Pop` | `Vector<T>` `Deque<T>` `Array<T>` |

### 6.4 Flux

| Type | Traits implémentés |
|---|---|
| `file-stream` | `CharInput` `PeekInput` `CharOutput` |
| `binary-file-stream` | `ByteInput` `ByteOutput` |
| `string-input-stream` | `CharInput` `PeekInput` |
| `string-output-stream` | `CharOutput` |
| `standard-stream` | `CharInput` `PeekInput` `CharOutput` |
| `socket-stream` | `CharInput` `PeekInput` `CharOutput` |
| `socket-byte-stream` | `ByteInput` `ByteOutput` |
| `broadcast-stream` | `CharOutput` |
| `two-way-stream` | `CharInput` `CharOutput` |
| `echo-stream` | `CharInput` |
| `concatenated-stream` | `CharInput` |
| `peek-stream` | `CharInput` `PeekInput` |

Chaque flux implémente `Stream` ; les flux d'entrée implémentent en plus `InputStream`, et les flux de sortie
`OutputStream`. `socket-listener` et `udp-socket` n'implémentent que `Stream` (`close` / `open-stream-p`). Les
détails se trouvent dans [Flux](functions/streams-files.md#1-la-hiérarchie-des-traits).

### 6.5 Autres

| Trait | Types qui l'implémentent | Détails |
|---|---|---|
| `Error` | Tous les types d'erreur du chapitre 5 | [Types d'erreur](functions/option-result.md#3-types-derreur-et-le-trait-error) |
| `Pathish` | `string` `pathname` | [Noms de chemin](functions/streams-files.md#91-le-trait-de-désignateur-de-chemin-pathish) |
