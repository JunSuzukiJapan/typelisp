# JSON

`std::json` の型と関数。JSON（RFC 8259）の文字列を読み、値を JSON の文字列に書き出す。

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**数**: 小数点も指数も無い数は `Int`（`int`。桁数に上限は無く、丸めない）、それ以外は `Float`
（`f64`）になる。`1` と `1.0` は別の値として読み、書き出しても `1` と `1.0` のまま。

**オブジェクト**: メンバーは読んだ順に並べて持ち、書き出しも同じ順になる。同じキーが 2 度
現れれば、両方を持つ。

## 1. 型

| 型 | 意味 |
|---|---|
| `Json` | JSON の値。変種は `Null`、`Bool`（`bool`）、`Int`（`int`）、`Float`（`f64`）、`Str`（`string`）、`Array`（`Vector<Json>`）、`Object`（`Vector<#{string Json}>`。キーと値の組を順に並べたもの） |
| `JsonError` | JSON でない文字列を読んだとき、または `from-json` が求める形でない値を変換したときの `Err`。`Error` を実装する |
| `ToJson` | `Json` に変換できる型のトレイト。メソッドは `(to-json x)` |
| `FromJson` | `Json` から変換できる型のトレイト。メソッドは静的メソッドの `(T::from-json j)` |

`Json` の値は `print-object` で JSON の文字列として印字される（`~a` と `~s` のどちらでも）。

## 2. 読む

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | `s` を読む。値の前後に置けるのは空白だけ |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | ストリーム `s` から値を 1 つ読み、その後ろは読まずに残す。続けて呼ぶと次の値を読む |

エラーのメッセージは、JSON でなくなった位置の行と桁を含む
（`` expected a value but found `]` at line 2, column 3 ``）。行と桁はどちらも 1 から数える。
`read-json` の位置は、その呼び出しが読み始めたところから数える。

入れ子の深さに上限は無い。深い入れ子を読んでもスタックを使わない。

## 3. 書き出す

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | 空白を入れずに書き出す |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | 配列とオブジェクトの要素を 1 行ずつ、深さごとに空白 2 つで字下げして書き出す |

文字列の中で書き換えるのは、`"`、`\`、制御文字（コード 32 未満）だけ。それ以外の文字はそのまま
書く。`Float` が NaN か無限大のときは、JSON に当たる数が無いので panic する。

ストリームに書くときは `(write-string out (to-string j))` と書く。

## 4. 値を調べる

| 名前 | 使い方 | 型 | 意味 |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | オブジェクトのメンバー `key` の値。同じキーが複数あれば最初のもの。キーが無いとき、オブジェクトでないときは `None` |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | 配列の `i` 番目（0 から）。範囲の外、配列でないときは `None` |
| `is-null` | `(is-null j)` | `(Json)→bool` | `null` か |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | `Bool` の値 |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | `Int` の値 |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | `Float` の値。`Int` なら `f64` にしたもの |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | `Str` の値 |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | `Array` の要素 |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | `Object` のメンバー |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | オブジェクトのメンバー `key` を `T` に変換したもの。メンバーが無いときは `null` を変換した結果（`Option<T>` なら `None`）、`null` から変換できない `T` なら `Err` |

`Json` は列挙型なので、`match` で変種ごとに分けても読める。

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` と `FromJson`

| 型 | `to-json` の結果 | `from-json` が受け取るもの |
|---|---|---|
| `Json` | そのまま | 何でも |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`、`Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array`（要素はそれぞれ `T` に変換する） |
| `Option<T>` | `None` は `Null`、`Some` は中身を変換したもの | `Null` は `None`、それ以外は `T` に変換して `Some` |

自分の型には `impl` を書く。`from-json` の中では `field` を使うと、メンバーごとに変換できる。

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

変換に失敗したときのメッセージは、値の中のどこで失敗したかを前に付ける。配列の要素は `[1]`、
オブジェクトのメンバーは `"y"` と書く（`[1]: "y": expected an integer, found a string`）。
