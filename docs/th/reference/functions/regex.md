<!-- translated-from: docs/ja/reference/functions/regex.md @ 8e1ad3a0908bf119cfc636ad76d40e34fc8427da -->
# นิพจน์ปกติ

ชนิดและเมธอดของ `std::regex` ไวยากรณ์และความหมายเป็นของ crate `regex` ของ Rust และการจับคู่ใช้เวลา
แปรตามความยาวของสตริงที่ค้นหา ด้วยเหตุนี้จึงไม่มีการอ้างอิงย้อนกลับ (`\1`) และไม่มีการมองไปข้างหน้าหรือ
ข้างหลัง (`(?=...)` เป็นต้น)

```lisp
(use std::regex::Regex)

(match (Regex::new "(?<year>\\d{4})-(\\d{2})")
  ((Ok re)
   (println "~a" (is-match re "on 2026-11"))                     ; true
   (println "~a" (replace-all re "2026-11, 1999-01" "$2/${year}"))) ; 11/2026, 01/1999
  ((Err e) (println "~a" (message e))))
```

ภายในลิเทอรัลสตริง `\` เขียนเป็น `\\` (`"\\d"` คือนิพจน์ปกติ `\d`)

ทุกตำแหน่งเป็น **ตำแหน่งอักขระ** นับแบบเดียวกับ `length`, `ref` และ `substring`
เมื่อ `(find re "あい 42")` จับคู่ตัวเลขได้ `start` จะเป็น 3 ไม่ใช่จำนวนไบต์ 7

## 1. ชนิด

| ชนิด | ความหมาย |
|---|---|
| `Regex` | นิพจน์ปกติที่คอมไพล์แล้ว สร้างด้วย `Regex::new` |
| `RegexMatch` | การจับคู่หนึ่งครั้ง: เริ่มและจบที่ใด และจับคู่กับอะไร |
| `Captures` | การจับคู่หนึ่งครั้ง และสิ่งที่แต่ละกลุ่มจับคู่ได้ |
| `RegexError` | `Err` ของ `Regex::new` เมื่อรูปแบบไม่ใช่นิพจน์ปกติ implement `Error` |

เรียก `Regex::new` สองครั้งด้วยรูปแบบเดียวกันจะใช้นิพจน์ที่คอมไพล์ครั้งแรกซ้ำ
สร้างในลูปก็ไม่คอมไพล์ใหม่

## 2. `Regex`

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `new` | `(Regex::new pattern)` | `(string)→Result<Regex,RegexError>` | คอมไพล์ `pattern` ถ้าไม่ใช่นิพจน์ปกติจะได้ `Err` ซึ่งข้อความบอกว่าส่วนใดของรูปแบบผิดอย่างไร |
| `as-str` | `(as-str re)` | `(Regex)→string` | รูปแบบที่ถูกคอมไพล์ |
| `is-match` | `(is-match re s)` | `(Regex,string)→bool` | จับคู่ได้ที่ใดก็ได้ใน `s` หรือไม่ |
| `find` | `(find re s)` | `(Regex,string)→Option<RegexMatch>` | การจับคู่ที่อยู่ซ้ายสุด |
| `find-all` | `(find-all re s)` | `(Regex,string)→Vector<RegexMatch>` | การจับคู่ทั้งหมดจากซ้ายไปขวา การจับคู่ที่ซ้อนทับไม่นับ |
| `captures` | `(captures re s)` | `(Regex,string)→Option<Captures>` | การจับคู่ที่อยู่ซ้ายสุด และสิ่งที่แต่ละกลุ่มจับคู่ได้ |
| `captures-all` | `(captures-all re s)` | `(Regex,string)→Vector<Captures>` | `Captures` ของการจับคู่แต่ละครั้งที่ `find-all` พบ |
| `replace` | `(replace re s rep)` | `(Regex,string,string)→string` | สตริงที่การจับคู่ซ้ายสุดถูกแทนด้วย `rep` |
| `replace-all` | `(replace-all re s rep)` | `(Regex,string,string)→string` | สตริงที่การจับคู่ทุกครั้งถูกแทน |
| `split` | `(split re s)` | `(Regex,string)→Vector<string>` | ส่วนที่อยู่ระหว่างการจับคู่ ระหว่างการจับคู่ที่ติดกันจะเหลือสตริงว่าง (เหมือน `split` ของ `string`) |

ใน `rep` นั้น `$1` คือสิ่งที่กลุ่ม 1 จับคู่ได้ `${name}` คือสิ่งที่กลุ่มที่มีชื่อจับคู่ได้ และ `$$` คือ `$`
เอง `$1x` ถูกอ่านเป็นกลุ่มชื่อ `1x` และกลายเป็นสตริงว่าง ดังนั้นถ้าจะต่ออักขระหลังกลุ่มให้เขียน `${1}x`

## 3. `RegexMatch`

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `start` | `(start m)` | `(RegexMatch)→int` | ตำแหน่งที่การจับคู่เริ่ม |
| `end` | `(end m)` | `(RegexMatch)→int` | ตำแหน่งที่การจับคู่จบ (ถัดจากอักขระสุดท้าย) |
| `as-str` | `(as-str m)` | `(RegexMatch)→string` | ข้อความที่จับคู่ได้ |

## 4. `Captures`

กลุ่ม 0 คือการจับคู่ทั้งหมด ตั้งแต่ 1 เป็นต้นไปนับตามลำดับ `(` จากซ้าย

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `len` | `(len c)` | `(Captures)→int` | จำนวนกลุ่ม รวมกลุ่ม 0 |
| `get` | `(get c i)` | `(Captures,int)→Option<RegexMatch>` | สิ่งที่กลุ่ม `i` จับคู่ได้ กลุ่มที่ไม่ได้มีส่วนในการจับคู่และหมายเลขที่ไม่มีกลุ่มใดเป็น `None` |
| `name` | `(name c group)` | `(Captures,string)→Option<RegexMatch>` | สิ่งที่ `(?<group>...)` จับคู่ได้ |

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

## 5. ที่ที่ใช้ไม่ได้

นิพจน์ปกติใช้ได้บนเป้าหมายที่มีไลบรารีมาตรฐาน (เนทีฟ, `wasm32-wasip1`, `wasm32-unknown-unknown`)
เมื่อคอมไพล์สำหรับบอร์ดไมโครคอนโทรลเลอร์ โปรแกรมที่ใช้นิพจน์ปกติจะถูกปฏิเสธตั้งแต่ตอนคอมไพล์
