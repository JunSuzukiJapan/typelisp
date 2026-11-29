<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

Les types et fonctions de `std::json`. Ils lisent du texte JSON (RFC 8259) et écrivent des valeurs en texte JSON.

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**Nombres** : un nombre sans point décimal ni exposant est un `Int` (`int`, sans limite de chiffres ni
arrondi) ; tout autre est un `Float` (`f64`). `1` et `1.0` sont lus comme des valeurs différentes et réécrits
en `1` et `1.0`.

**Objets** : les membres sont conservés dans l'ordre de lecture et écrits dans le même ordre. Une clé qui
apparaît deux fois est conservée deux fois.

## 1. Types

| Type | Signification |
|---|---|
| `Json` | Une valeur JSON. Ses variantes sont `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) et `Object` (`Vector<#{string Json}>` : les paires clé-valeur, dans l'ordre) |
| `JsonError` | L'`Err` quand le texte lu n'est pas du JSON, ou quand une valeur n'a pas la forme demandée par un `from-json`. Implémente `Error` |
| `ToJson` | Le trait des types convertibles en `Json`. Sa méthode est `(to-json x)` |
| `FromJson` | Le trait des types convertibles depuis `Json`. Sa méthode est la méthode statique `(T::from-json j)` |

Une valeur `Json` s'affiche comme son texte JSON via `print-object` (avec `~a` comme avec `~s`).

## 2. Lire

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | Lit `s`. Seuls des blancs peuvent précéder et suivre la valeur |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | Lit une valeur depuis le flux `s` en laissant non lu ce qui la suit. Un nouvel appel lit la valeur suivante |

Le message d'une erreur indique la ligne et la colonne où le texte cesse d'être du JSON
(`` expected a value but found `]` at line 2, column 3 ``). Les deux comptent à partir de 1. Pour `read-json`,
elles comptent depuis l'endroit où cet appel a commencé à lire.

La profondeur d'imbrication n'est pas limitée. Lire une imbrication profonde n'utilise pas de pile.

## 3. Écrire

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | Écrit la valeur sans blanc |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | Écrit la valeur avec chaque élément d'un tableau ou d'un objet sur sa propre ligne, indenté de deux espaces par niveau |

Dans une chaîne, seuls `"`, `\` et les caractères de contrôle (codes inférieurs à 32) sont échappés. Tout
autre caractère est écrit tel quel. Un `Float` NaN ou infini n'a pas de nombre JSON ; l'écrire provoque une panique.

Pour écrire dans un flux, écrivez `(write-string out (to-string j))`.

## 4. Examiner une valeur

| Nom | Usage | Type | Signification |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | La valeur du membre `key` d'un objet ; la première si la clé apparaît plusieurs fois. `None` si la clé n'existe pas, et si la valeur n'est pas un objet |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | L'élément `i` d'un tableau (à partir de 0). `None` hors de ses bornes, et si la valeur n'est pas un tableau |
| `is-null` | `(is-null j)` | `(Json)→bool` | Si c'est `null` |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | La valeur d'un `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | La valeur d'un `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | La valeur d'un `Float` ; un `Int` converti en `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | La valeur d'un `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | Les éléments d'un `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | Les membres d'un `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | Le membre `key` d'un objet, converti en `T`. Un membre absent donne ce que donne la conversion de `null` (`None` pour un `Option<T>`), et un `Err` pour un `T` qui ne se convertit pas depuis `null` |

`Json` est une énumération, ses variantes peuvent donc aussi être distinguées avec `match`.

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` et `FromJson`

| Type | Résultat de `to-json` | Ce qu'accepte `from-json` |
|---|---|---|
| `Json` | Elle-même | N'importe quoi |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (chaque élément converti en `T`) |
| `Option<T>` | `Null` pour `None` ; pour `Some`, son contenu converti | `None` pour `Null` ; tout le reste converti en `T`, dans `Some` |

Pour un type à vous, écrivez un `impl`. Dans `from-json`, `field` convertit un membre à la fois.

```lisp
(use std::json::Json std::json::JsonError std::json::ToJson std::json::FromJson)

(defstruct Point (x int) (y int))

(impl ToJson Point
  (defmethod to-json (self) Json
    (let ((ms (the Vector<#{string Json}> (Vector::new))))
      (push ms (tuple "x" (to-json self::x)))
      (push ms (tuple "y" (to-json self::y)))
      (Json::Object ms))))

(impl FromJson Point
  (defmethod from-json ((j Json)) Result<Point, JsonError>
    (match (field j "x")
      ((Err e) (Result::Err e))
      ((Ok x) (match (field j "y")
                ((Err e) (Result::Err e))
                ((Ok y) (Result::Ok (make-instance 'Point :x x :y y))))))))

(match (Json::parse "[{\"x\": 1, \"y\": 2}, {\"x\": 3, \"y\": 4}]")
  ((Ok j)
   (match (the Result<Vector<Point>, JsonError> (Vector::from-json j))
     ((Ok ps) (println "~a" (to-json ps)))   ; [{"x":1,"y":2},{"x":3,"y":4}]
     ((Err e) (println "~a" (message e)))))
  ((Err e) (println "~a" (message e))))
```

Quand une conversion échoue, son message est précédé de l'endroit de la valeur où elle a échoué : `[1]` pour
un élément de tableau, `"y"` pour un membre d'objet (`[1]: "y": expected an integer, found a string`).
