<!-- translated-from: docs/ja/reference/functions/json.md @ 34896ea27fe85f3573fa81d323f32b8202c835c2 -->
# JSON

ชนิดและฟังก์ชันของ `std::json` ใช้อ่านข้อความ JSON (RFC 8259) และเขียนค่าออกเป็นข้อความ JSON

```lisp
(use std::json::Json)

(match (Json::parse "{\"name\": \"typelisp\", \"tags\": [\"lisp\", \"typed\"]}")
  ((Ok j)
   (println "~a" (get j "name"))   ; (Some "typelisp")
   (println "~a" j))               ; {"name":"typelisp","tags":["lisp","typed"]}
  ((Err e) (println "~a" (message e))))
```

**ตัวเลข**: ตัวเลขที่ไม่มีทั้งจุดทศนิยมและเลขชี้กำลังเป็น `Int` (`int` ไม่จำกัดจำนวนหลักและไม่ปัดเศษ) ตัวเลขอื่น
เป็น `Float` (`f64`) `1` กับ `1.0` อ่านเป็นค่าต่างกัน และเขียนกลับเป็น `1` กับ `1.0` ตามเดิม

**อ็อบเจกต์**: เก็บสมาชิกตามลำดับที่อ่าน และเขียนออกตามลำดับเดียวกัน คีย์ที่ปรากฏสองครั้งจะเก็บไว้ทั้งสอง

## 1. ชนิด

| ชนิด | ความหมาย |
|---|---|
| `Json` | ค่า JSON มีตัวแปรคือ `Null`, `Bool` (`bool`), `Int` (`int`), `Float` (`f64`), `Str` (`string`), `Array` (`Vector<Json>`) และ `Object` (`Vector<#{string Json}>` คู่ของคีย์กับค่าเรียงตามลำดับ) |
| `JsonError` | `Err` เมื่อข้อความที่อ่านไม่ใช่ JSON หรือเมื่อค่าไม่อยู่ในรูปที่ `from-json` ต้องการ อิมพลีเมนต์ `Error` |
| `ToJson` | trait ของชนิดที่แปลงเป็น `Json` ได้ เมธอดคือ `(to-json x)` |
| `FromJson` | trait ของชนิดที่แปลงจาก `Json` ได้ เมธอดคือเมธอดสแตติก `(T::from-json j)` |

ค่า `Json` พิมพ์ออกเป็นข้อความ JSON ผ่าน `print-object` (ทั้ง `~a` และ `~s`)

## 2. การอ่าน

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `parse` | `(Json::parse s)` | `(string)→Result<Json,JsonError>` | อ่าน `s` ก่อนและหลังค่ามีได้แค่ช่องว่าง |
| `read-json` | `(read-json s)` | `(S)→Result<Json,JsonError>` where `PeekInput S` | อ่านค่าหนึ่งค่าจากสตรีม `s` โดยไม่อ่านส่วนที่ตามมา เรียกอีกครั้งจะอ่านค่าถัดไป |

ข้อความของข้อผิดพลาดมีบรรทัดและคอลัมน์ที่ข้อความเลิกเป็น JSON
(`` expected a value but found `]` at line 2, column 3 ``) ทั้งสองนับจาก 1 สำหรับ `read-json` นับจากจุดที่การเรียก
ครั้งนั้นเริ่มอ่าน

ความลึกของการซ้อนไม่มีขีดจำกัด การอ่านการซ้อนลึกไม่ใช้สแตก

## 3. การเขียน

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `to-string` | `(to-string j)` | `(Json)→string` | เขียนค่าโดยไม่มีช่องว่าง |
| `to-string-pretty` | `(to-string-pretty j)` | `(Json)→string` | เขียนค่าโดยให้แต่ละสมาชิกของอาร์เรย์หรืออ็อบเจกต์อยู่คนละบรรทัด ย่อหน้าสองช่องต่อหนึ่งระดับ |

ภายในสตริงจะ escape เฉพาะ `"`, `\` และอักขระควบคุม (รหัสต่ำกว่า 32) อักขระอื่นเขียนตามเดิม `Float` ที่เป็น NaN
หรืออนันต์ไม่มีตัวเลข JSON ที่ตรงกัน จึง panic

หากต้องการเขียนลงสตรีม ให้เขียน `(write-string out (to-string j))`

## 4. การตรวจดูค่า

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `get` | `(get j key)` | `(Json,string)→Option<Json>` | ค่าของสมาชิก `key` ในอ็อบเจกต์ ถ้าคีย์ซ้ำจะได้ตัวแรก ได้ `None` เมื่อไม่มีคีย์นั้นและเมื่อค่าไม่ใช่อ็อบเจกต์ |
| `at` | `(at j i)` | `(Json,int)→Option<Json>` | สมาชิกตัวที่ `i` ของอาร์เรย์ (เริ่มที่ 0) ได้ `None` เมื่ออยู่นอกช่วงและเมื่อค่าไม่ใช่อาร์เรย์ |
| `is-null` | `(is-null j)` | `(Json)→bool` | เป็น `null` หรือไม่ |
| `as-bool` | `(as-bool j)` | `(Json)→Option<bool>` | ค่าของ `Bool` |
| `as-int` | `(as-int j)` | `(Json)→Option<int>` | ค่าของ `Int` |
| `as-f64` | `(as-f64 j)` | `(Json)→Option<f64>` | ค่าของ `Float` หรือ `Int` ที่แปลงเป็น `f64` |
| `as-str` | `(as-str j)` | `(Json)→Option<string>` | ค่าของ `Str` |
| `as-array` | `(as-array j)` | `(Json)→Option<Vector<Json>>` | สมาชิกของ `Array` |
| `as-object` | `(as-object j)` | `(Json)→Option<Vector<#{string Json}>>` | สมาชิกของ `Object` |
| `field` | `(field j key)` | `(Json,string)→Result<T,JsonError>` where `FromJson T` | สมาชิก `key` ของอ็อบเจกต์ที่แปลงเป็น `T` ถ้าไม่มีสมาชิกนั้นจะได้ผลของการแปลง `null` (`None` สำหรับ `Option<T>`) และได้ `Err` สำหรับ `T` ที่แปลงจาก `null` ไม่ได้ |

`Json` เป็น enum จึงแยกตามตัวแปรด้วย `match` ได้ด้วย

```lisp
(match j
  ((Int n) (format false "integer ~a" n))
  ((Str s) (format false "string ~a" s))
  (_ "other"))
```

## 5. `ToJson` และ `FromJson`

| ชนิด | ผลของ `to-json` | สิ่งที่ `from-json` รับ |
|---|---|---|
| `Json` | ตัวมันเอง | อะไรก็ได้ |
| `bool` | `Bool` | `Bool` |
| `int` | `Int` | `Int` |
| `f64` | `Float` | `Float`, `Int` |
| `string` | `Str` | `Str` |
| `Vector<T>` | `Array` | `Array` (แปลงสมาชิกแต่ละตัวเป็น `T`) |
| `Option<T>` | `None` เป็น `Null` ส่วน `Some` เป็นเนื้อหาที่แปลงแล้ว | `Null` เป็น `None` อย่างอื่นแปลงเป็น `T` แล้วใส่ใน `Some` |

สำหรับชนิดของคุณเอง ให้เขียน `impl` ภายใน `from-json` ใช้ `field` เพื่อแปลงทีละสมาชิก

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

เมื่อแปลงไม่สำเร็จ ข้อความจะนำหน้าด้วยตำแหน่งในค่าที่แปลงไม่สำเร็จ สมาชิกของอาร์เรย์เขียน `[1]` สมาชิกของ
อ็อบเจกต์เขียน `"y"` (`[1]: "y": expected an integer, found a string`)
