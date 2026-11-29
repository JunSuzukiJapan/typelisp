<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

Fonctions de `std::encoding`. Elles convertissent entre des octets et du texte Base64 (RFC 4648). Les octets sont un
`Vector<int>` (chaque élément de 0 à 255), la même forme que renvoie `string->utf8`.

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| Nom | Forme | Type | Description |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` en texte Base64. Un élément hors de 0 à 255 provoque une panique |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | Les octets que représente le texte Base64 `s` |
| `Base64Error` | — | `defenum` | L'`Err` de `base64-decode`. Implémente `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` en chaîne hexadécimale, chaque octet en deux chiffres minuscules (`#(1 171)` donne `"01ab"`). Un élément hors de 0 à 255 provoque une panique |

Il y a deux arguments mot-clé, de même sens pour `base64-encode` et `base64-decode`.

| Mot-clé | Défaut | Sens |
|---|---|---|
| `:url` | `false` | Si `true`, l'alphabet sûr pour les URL (les deux derniers chiffres sont `-` `_` au lieu de `+` `/`) |
| `:pad` | `true` | Si `false`, aucun `=` n'est ajouté pour rendre la longueur multiple de 4 |

`base64-decode` est strict : une suite d'octets a exactement un texte. Sont un `Err` :

- Un caractère hors de l'alphabet (blancs et sauts de ligne compris), ou un caractère de l'autre alphabet que celui choisi par `:url`
- Trop peu ou trop de `=` avec `:pad true` ; tout `=` avec `:pad false` ; un caractère après les `=`
- Un dernier chiffre dont les bits qu'aucun octet n'utilise ne sont pas 0 (`Zh==`)

Pour un caractère hors de l'alphabet, le message d'une erreur indique sa colonne (comptée à partir de 1).
