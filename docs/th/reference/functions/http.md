<!-- translated-from: docs/ja/reference/functions/http.md @ 2b2d15055f96a8eef5802b41efd2183c0a212cef -->
# HTTP

ชนิดและฟังก์ชันของ `std::http` เป็นไคลเอนต์และเซิร์ฟเวอร์ HTTP/1.1 ส่วน `https` สื่อสารผ่าน TLS (`tls-connect` ใน
[เครือข่าย](network.md))

```lisp
(use std::http::http-get)

(match (http-get "https://example.com/")
  ((Ok r) (println "~a ~a" r::status (text r)))
  ((Err e) (println "~a" (message e))))
```

```lisp
(use std::http::Request std::http::Response std::http::http-serve)

(defun route ((r Request)) Response
  (if (equal r::target "/")
      (Response::new 200 "hello\n")
      (Response::new 404 "not found\n")))

(http-serve "127.0.0.1" 8080 route)   ; คืนกลับเฉพาะเมื่อรอรับไม่สำเร็จ
```

**หนึ่งการแลกเปลี่ยนต่อหนึ่งการเชื่อมต่อ** ทั้งไคลเอนต์และเซิร์ฟเวอร์ส่ง `Connection: close` และปิดการเชื่อมต่อหลังการตอบ
ไม่รองรับ keep-alive, HTTP/2 และการบีบอัด (`Content-Encoding`)

**สิ่งที่รอคืองาน ไม่ใช่เธรด** การรอเชื่อมต่อ ส่ง หรือรับ จะหยุดเฉพาะงานนั้น (เหมือนใน [เครือข่าย](network.md)) เซิร์ฟเวอร์
เริ่มงานหนึ่งงานต่อหนึ่งการเชื่อมต่อ

## 1. ชนิด

| ชนิด | ความหมาย |
|---|---|
| `Request` | คำขอ ฟิลด์คือ `method`, `target` (พาธและคิวรี), `headers` (`Vector<#{string string}>` ตามลำดับที่เขียน) และ `body` (`Vector<int>`) |
| `Response` | การตอบ ฟิลด์คือ `status` (`int`), `reason`, `headers` และ `body` (`Vector<int>`) |
| `HttpError` | `Err` ของการแลกเปลี่ยนที่ล้มเหลว (เชื่อมต่อไม่ได้, อีกฝั่งส่งสิ่งที่ไม่ใช่ HTTP มา, เปลี่ยนเส้นทางมากเกินไป, คำขอที่ส่งไม่ได้) อิมพลีเมนต์ `Error` |

เนื้อความเป็นไบต์ และ `Content-Length` คือจำนวนไบต์นั้น หากจะอ่านเป็นสตริงให้ใช้ `text` หากจะอ่านเป็น JSON ให้ใช้
`body-json`

## 2. ไคลเอนต์

| ชื่อ | รูปแบบ | ชนิด | คำอธิบาย |
|---|---|---|---|
| `http-request` | `(http-request method url &key headers body timeout redirects ca-file)` | `(string,string,&key Vector<#{string string}> Vector<int> f64 int string)→Result<Response,HttpError>` | ส่งคำขอแล้วคืนการตอบ |
| `http-get` | `(http-get url)` | `(string)→Result<Response,HttpError>` | `GET` |
| `http-post` | `(http-post url text &key content-type)` | `(string,string,&key string)→Result<Response,HttpError>` | `POST` `text` เป็น UTF-8 ค่าปริยายของ `Content-Type` คือ `text/plain; charset=utf-8` |

`url` ขึ้นต้นด้วย `http://` หรือ `https://` คีย์เวิร์ดของ `http-request`

| คีย์เวิร์ด | ค่าปริยาย | ความหมาย |
|---|---|---|
| `:headers` | ไม่มี | เฮดเดอร์ที่จะเพิ่ม ส่วน `Host`, `User-Agent`, `Connection` และ `Content-Length` จะเติมให้เอง |
| `:body` | ว่าง | เนื้อความที่จะส่ง (ไบต์) |
| `:timeout` | `30.0` | จำนวนวินาทีก่อนเลิกพยายามเชื่อมต่อ |
| `:redirects` | `10` | จำนวนครั้งสูงสุดที่จะตามการเปลี่ยนเส้นทาง เกินกว่านั้นเป็น `Err` |
| `:ca-file` | ไม่มี | ใบรับรอง CA (PEM) ที่ใช้ตรวจใบรับรองของอีกฝั่งใน `https` ถ้าไม่ระบุใช้ของระบบ |

การเปลี่ยนเส้นทาง (301, 302, 303, 307, 308) จะตามไปยัง `Location` หลัง 303 และหลัง 301 หรือ 302 ต่อ `POST` คำขอถัดไป
เป็น `GET` ที่ไม่มีเนื้อความ (เหมือนเบราว์เซอร์) ส่วน 307 และ 308 ไปต่อด้วยเมธอดและเนื้อความเดิม `Location` เป็น URL
พาธบนเซิร์ฟเวอร์เดียวกัน (`/new`) หรือพาธสัมพัทธ์กับพาธปัจจุบัน (`b`) ก็ได้

เมื่อต้นทาง (สคีม, โฮสต์, พอร์ต) ของปลายทางการเปลี่ยนเส้นทางต่างจากต้นทางเดิม จะเอาเฮดเดอร์ `Authorization`,
`Cookie` และ `Proxy-Authorization` ออกก่อนดำเนินต่อ การเปลี่ยนเส้นทางจาก `https` ไป `http` จะไม่ถูกติดตาม
แต่เป็น `Err`

หากเมธอดไม่ใช่โทเค็น ชื่อเฮดเดอร์ไม่ใช่โทเค็น หรือมีอักขระควบคุม (เช่น การขึ้นบรรทัดใหม่) ในค่าเฮดเดอร์หรือในพาธ
ของ `url` จะคืน `Err` โดยไม่ส่งสิ่งใดเลย การใส่การขึ้นบรรทัดใหม่ในค่าไม่สามารถเพิ่มเฮดเดอร์หรือคำขอได้

เนื้อความอ่านตาม `Content-Length` หรือในรูป `Transfer-Encoding: chunked` การตอบที่ไม่มีทั้งสองอย่างจะถือทุกอย่างจนปิด
การเชื่อมต่อเป็นเนื้อความ การตอบต่อ `HEAD` และ 204, 304 ไม่มีเนื้อความ

## 3. เซิร์ฟเวอร์

| ชื่อ | รูปแบบ | ชนิด | คำอธิบาย |
|---|---|---|---|
| `http-serve` | `(http-serve host port handler &key timeout max-header-bytes max-body-bytes)` | `(string,int,(fn (Request) Response),&key f64 int int)→HttpError` | รอรับที่ `host` และ `port` แล้ว `http-serve-on` |
| `http-serve-on` | `(http-serve-on l handler &key timeout max-header-bytes max-body-bytes)` | `(socket-listener,(fn (Request) Response),&key f64 int int)→HttpError` | เริ่มงานสำหรับแต่ละการเชื่อมต่อบนตัวรอรับ `l` อ่านคำขอหนึ่งคำขอ และส่งการตอบของ `handler` กลับ |

คีย์เวิร์ด:

| คีย์เวิร์ด | ค่าปริยาย | ความหมาย |
|---|---|---|
| `:timeout` | `30.0` | จำนวนวินาทีจนกว่าคำขอจะมาถึงครบ และจำนวนวินาทีจนกว่าจะส่งคำตอบครบ |
| `:max-header-bytes` | `65536` | จำนวนไบต์สูงสุดของบรรทัดคำขอและเฮดเดอร์รวมกัน |
| `:max-body-bytes` | `10485760` | จำนวนไบต์สูงสุดของเนื้อหา |

ทั้งสองคืนกลับพร้อมเหตุผลเฉพาะเมื่อ `accept` ล้มเหลว (เช่นหลัง `close` ตัวรอรับ) สำหรับเซิร์ฟเวอร์ `https` ให้ส่งตัวรอรับ
จาก `tls-listen` ให้ `http-serve-on` คำขอที่ไม่ใช่ HTTP จะได้คำตอบ 400 การตอบจะมี `Content-Length` และ
`Connection: close`

คำขอที่เกินขีดจำกัดจะถูกตอบโดยไม่ส่งให้ `handler`: 408 หากมาไม่ครบภายใน `timeout` วินาที, 431 หากบรรทัดคำขอ
และเฮดเดอร์เกิน `max-header-bytes`, 413 หากเนื้อหาเกิน `max-body-bytes` `Content-Length` ที่เกินขีดจำกัดจะถูก
ปฏิเสธทันที ส่วนเนื้อหาแบบ `chunked` จะนับขณะอ่าน หากส่งคำตอบไม่ครบภายใน `timeout` วินาที จะปิดการเชื่อมต่อ

คำตอบที่ `handler` คืนมาแต่เขียนไม่ได้ (มีอักขระควบคุมในวลีเหตุผลหรือในค่าเฮดเดอร์, ชื่อเฮดเดอร์ไม่ใช่โทเค็น,
รหัสสถานะไม่ใช่เลขสามหลัก) จะไม่ถูกส่ง แต่จะตอบไคลเอนต์ด้วย 500 เนื้อหาไม่ระบุเหตุผล การเชื่อมต่ออื่นยังคงดำเนินต่อไป

## 4. เมธอดของ `Request` และ `Response`

| ชื่อ | รูปแบบ | ชนิด | คำอธิบาย |
|---|---|---|---|
| `header` | `(header r name)` | `(Request,string)→Option<string>` / `(Response,string)→Option<string>` | ค่าของเฮดเดอร์ `name` เทียบชื่อโดยไม่สนตัวพิมพ์ใหญ่เล็ก ถ้ามีหลายตัวใช้ตัวแรก |
| `text` | `(text r)` | `(Request)→Option<string>` / `(Response)→Option<string>` | เนื้อความที่อ่านเป็น UTF-8 ถ้าไม่ใช่ UTF-8 ได้ `None` |
| `body-json` | `(body-json r)` | `(Request)→Result<Json,JsonError>` / `(Response)→Result<Json,JsonError>` | เนื้อความที่อ่านเป็น JSON ([JSON](json.md)) |
| `new` | `(Response::new status text)` | `(int,string)→Response` | การตอบที่มี `status` วลีเหตุผลมาตรฐานของมัน และเนื้อความ `text` แบบ `text/plain; charset=utf-8` |
| `json` | `(Response::json status value)` | `(int,Json)→Response` | การตอบที่มีเนื้อความ `value` แบบ `application/json` |
| `add-header` | `(add-header r name value)` | `(Response,string,string)→Response` | เพิ่มเฮดเดอร์แล้วคืนการตอบนั้น |

บรรทัดเฮดเดอร์อ่านทีละหนึ่งไบต์ต่อหนึ่งอักขระ (Latin-1 ซึ่งไวยากรณ์ของ HTTP อนุญาต) หากจะใส่อักขระนอก ASCII ในค่า
ผู้ส่งและผู้รับต้องตกลงการเข้ารหัสกันไว้
