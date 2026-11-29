<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# Expresiones regulares

Los tipos y métodos de `std::regex`. La sintaxis y el significado son los del crate `regex` de Rust,
y la búsqueda tarda un tiempo proporcional a la longitud de la cadena examinada. Por eso no hay
retrorreferencias (`\1`) ni aserciones de anticipación o retroceso (`(?=...)` y similares).

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

Dentro de un literal de cadena, `\` se escribe `\\` (`"\\d"` es la expresión regular `\d`).

Toda posición es una **posición de carácter**, contada igual que en `length`, `ref` y
`substring`. Cuando `(find re "あい 42")` coincide con los dígitos, `start` es 3, no el número de bytes 7.

## 1. Tipos

| Tipo | Significado |
|---|---|
| `Regex` | Una expresión regular compilada. Se crea con `Regex::new` |
| `RegexMatch` | Una coincidencia: dónde empieza y termina, y qué abarcó |
| `Captures` | Una coincidencia y lo que abarcó cada grupo |
| `RegexError` | El `Err` de `Regex::new` cuando el patrón no es una expresión regular. Implementa `Error` |

Llamar a `Regex::new` dos veces con el mismo patrón reutiliza la expresión compilada la primera vez.
Crearla dentro de un bucle no la vuelve a compilar.

## 2. `Regex`

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | Compila `pattern`. Si no es una expresión regular, `Err`, cuyo mensaje indica qué está mal y dónde en el patrón |
| `as-str` | `(as-str re)` | `(Regex)→string` | El patrón que se compiló |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | Si coincide en alguna parte de `s` |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | La coincidencia más a la izquierda |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | Todas las coincidencias, de izquierda a derecha. Las que se solapan no cuentan |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | La coincidencia más a la izquierda y lo que abarcó cada grupo |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | Los `Captures` de cada coincidencia que encuentra `find-all` |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | La cadena con su coincidencia más a la izquierda reemplazada por `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | La cadena con todas las coincidencias reemplazadas |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | Las partes entre coincidencias. Entre dos coincidencias contiguas queda una cadena vacía (como en `split` de `string`) |

En `rep`, `$1` es lo que abarcó el grupo 1, `${name}` lo que abarcó un grupo con nombre y `$$` un
`$` literal. `$1x` se lee como el grupo llamado `1x` y queda como cadena vacía, así que para poner
más caracteres tras un grupo se escribe `${1}x`.

## 3. `RegexMatch`

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | La posición donde empieza la coincidencia |
| `end` | `(end m)` | `(RegexMatch)→int` | La posición donde termina la coincidencia (justo después de su último carácter) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | El texto que coincidió |

## 4. `Captures`

El grupo 0 es la coincidencia completa; a partir del 1, los grupos se numeran según su `(` contando desde la izquierda.

| Nombre | Uso | Tipo | Significado |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | El número de grupos, incluido el grupo 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | Lo que abarcó el grupo `i`. `None` para un grupo que no participó en la coincidencia y para un número que ningún grupo tiene |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | Lo que abarcó `(?<group>...)` |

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

## 5. Dónde no están disponibles

Las expresiones regulares están disponibles en los destinos que tienen biblioteca estándar (nativo,
`wasm32-wasip1`, `wasm32-unknown-unknown`). Al compilar para una placa de microcontrolador, un
programa que usa expresiones regulares se rechaza en tiempo de compilación.
