<!-- translated-from: docs/ja/reference/functions/digest.md @ d14ef14ea9ea348b705e9107e36374b0c2c8fc56 -->
# ไดเจสต์

ฟังก์ชันของ `std::hash` ใช้คำนวณไดเจสต์ของไบต์ (`Vector<int>` แต่ละสมาชิก 0 ถึง 255) ผลลัพธ์ก็เป็นไบต์ หากต้องการเป็น
สตริงฐานสิบหกให้ใช้ `hex-encode` ([Base64](encoding.md))

```lisp
(use std::hash::sha256 std::encoding::hex-encode std::string::string->utf8)

(println "~a" (hex-encode (sha256 (string->utf8 "abc"))))
;; ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

| ชื่อ | รูปแบบ | ชนิด | คำอธิบาย |
|---|---|---|---|
| `sha256` | `(sha256 bytes)` | `(Vector<int>)→Vector<int>` | SHA-256 (FIPS 180-4) 32 ไบต์ |
| `sha1` | `(sha1 bytes)` | `(Vector<int>)→Vector<int>` | SHA-1 20 ไบต์ |
| `md5` | `(md5 bytes)` | `(Vector<int>)→Vector<int>` | MD5 (RFC 1321) 16 ไบต์ |

สมาชิกที่อยู่นอก 0 ถึง 255 จะ panic

**SHA-1 และ MD5 ไม่ปลอดภัย** ทั้งสองมีวิธีที่รู้กันแล้วในการสร้างข้อมูลเข้าอื่นที่ได้ไดเจสต์เดียวกัน อย่าใช้เพื่อตรวจการ
ปลอมแปลง ลายเซ็น หรือเก็บรหัสผ่าน ใช้เฉพาะเมื่อรูปแบบที่มีอยู่แล้วต้องการ (ชื่ออ็อบเจกต์ของ Git โพรโทคอลเก่า) ในที่ที่
คุณตัดสินใจใหม่ให้ใช้ `sha256`

`sha256` ก็ไม่เหมาะกับการเก็บรหัสผ่านเช่นกัน (คำนวณได้เร็ว จึงอ่อนต่อการลองทุกค่า)
