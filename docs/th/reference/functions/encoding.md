<!-- translated-from: docs/ja/reference/functions/encoding.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# Base64

ฟังก์ชันของ `std::encoding` ใช้แปลงระหว่างไบต์กับข้อความ Base64 (RFC 4648) ไบต์คือ `Vector<int>` (แต่ละสมาชิก 0 ถึง
255) รูปเดียวกับที่ `string->utf8` คืนให้

```lisp
(use std::encoding::base64-encode std::encoding::base64-decode
     std::string::string->utf8 std::string::utf8->string)

(println "~a" (base64-encode (string->utf8 "typelisp")))   ; dHlwZWxpc3A=

(match (base64-decode "dHlwZWxpc3A=")
  ((Ok bytes) (println "~a" (utf8->string bytes)))          ; (Some typelisp)
  ((Err e) (println "~a" (message e))))
```

| ชื่อ | รูปแบบ | ชนิด | คำอธิบาย |
|---|---|---|---|
| `base64-encode` | `(base64-encode bytes &key url pad)` | `(Vector<int> &key bool bool)→string` | `bytes` ในรูปข้อความ Base64 สมาชิกที่อยู่นอก 0 ถึง 255 จะ panic |
| `base64-decode` | `(base64-decode s &key url pad)` | `(string &key bool bool)→Result<Vector<int>,Base64Error>` | ไบต์ที่ข้อความ Base64 `s` แทน |
| `Base64Error` | — | `defenum` | `Err` ของ `base64-decode` อิมพลีเมนต์ `Error` |
| `hex-encode` | `(hex-encode bytes)` | `(Vector<int>)→string` | `bytes` ในรูปสตริงฐานสิบหก ไบต์ละสองหลักตัวพิมพ์เล็ก (`#(1 171)` คือ `"01ab"`) สมาชิกที่อยู่นอก 0 ถึง 255 จะ panic |

มีอาร์กิวเมนต์คีย์เวิร์ดสองตัว ความหมายเหมือนกันทั้งใน `base64-encode` และ `base64-decode`

| คีย์เวิร์ด | ค่าปริยาย | ความหมาย |
|---|---|---|
| `:url` | `false` | ถ้าเป็น `true` ใช้ชุดอักษรที่ปลอดภัยสำหรับ URL (สองหลักสุดท้ายเป็น `-` `_` แทน `+` `/`) |
| `:pad` | `true` | ถ้าเป็น `false` จะไม่เติม `=` ที่ทำให้ความยาวเป็นพหุคูณของ 4 |

`base64-decode` เข้มงวด ไบต์ชุดหนึ่งมีข้อความได้แบบเดียว สิ่งต่อไปนี้เป็น `Err`

- อักขระนอกชุดอักษร (รวมช่องว่างและการขึ้นบรรทัด) หรืออักขระจากชุดอักษรอื่นที่ไม่ใช่ที่ `:url` เลือก
- `=` ขาดหรือเกินเมื่อ `:pad true` มี `=` ใด ๆ เมื่อ `:pad false` และอักขระที่ตามหลัง `=`
- หลักสุดท้ายที่บิตซึ่งไม่มีไบต์ใดใช้ไม่เป็น 0 (`Zh==`)

สำหรับอักขระนอกชุดอักษร ข้อความของข้อผิดพลาดมีคอลัมน์ของมัน (นับจาก 1)
