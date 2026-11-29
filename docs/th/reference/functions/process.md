<!-- translated-from: docs/ja/reference/functions/process.md @ 4da4e11443525b8f311507bd799279a3ef3711c3 -->
# โปรเซสภายนอก

ชนิดและเมธอดของ `std::process` ตามแบบ `std::process::Command` ของ Rust และ `os/exec` ของ Go โปรแกรมถูกเริ่ม
โดยตรงไม่ผ่านเชลล์ และอาร์กิวเมนต์ไปถึงตามที่ให้ไว้ทุกประการ (ไม่มีอะไรแบ่งตามช่องว่างหรือขยาย `$`) ถ้าต้องการ
ความสามารถของเชลล์ให้เริ่ม `sh -c`

```lisp
(use std::process::Command)

(match (output (arg (arg (Command::new "git") "rev-parse") "HEAD"))
  ((Ok o)
   (if (success o::status)
       (print "~a" o::stdout)
       (print "~a" o::stderr)))
  ((Err e) (println "~a" (message e))))
```

**สิ่งที่รอคืองาน ไม่ใช่เธรด** ระหว่างรอให้โปรเซสลูกจบและระหว่างอ่านเอาต์พุตของมัน จะหยุดเฉพาะงานนั้น งานอื่น
ทั้งหมดยังทำงานต่อ (เหมือนซ็อกเก็ต ดู [เครือข่าย](network.md))

## 1. ชนิด

| ชนิด | ความหมาย |
|---|---|
| `Command` | โปรแกรมที่จะเริ่ม พร้อมอาร์กิวเมนต์ ตัวแปรสภาพแวดล้อม ไดเรกทอรีทำงาน และวิธีเชื่อมสตรีมมาตรฐาน สร้างด้วย `Command::new` |
| `Child` | โปรเซสลูกที่เริ่มแล้ว สิ่งที่ `spawn` คืนให้ |
| `Stdio` | วิธีเชื่อมสตรีมมาตรฐาน: `Inherit` (ใช้ของโปรเซสนี้เอง), `Piped` (ผ่านไปป์), `Null` (ไม่เชื่อมกับอะไร) |
| `ExitStatus` | โปรเซสลูกจบอย่างไร: รหัสออก หรือสัญญาณที่ทำให้จบ |
| `ProcessOutput` | ผลของ `output` ฟิลด์คือ `status` (`ExitStatus`), `stdout` และ `stderr` (ทั้งคู่เป็น `string`) |
| `pipe-stream` | ไปป์ไปยังสตรีมมาตรฐานของโปรเซสลูก (อักขระ) implement `CharInput` `PeekInput` `CharOutput` |
| `pipe-byte-stream` | ไปป์เดียวกันในแบบไบต์ implement `ByteInput` `ByteOutput` |
| `ProcessError` | `Err` เมื่อเริ่มโปรเซสลูกไม่ได้ (ไม่มีโปรแกรมนั้น ไม่มีสิทธิ์รัน ไม่มีไดเรกทอรีนั้น) implement `Error` |

## 2. `Command`

เมธอดตั้งค่าเปลี่ยน `Command` ตัวเองแล้วคืนตัวเอง จึงเขียนต่อกันได้

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `new` | `(Command::new program)` | `(string)→Command` | คำสั่งที่เริ่ม `program` ถ้าไม่มี `/` จะค้นหาโปรแกรมใน `PATH` |
| `arg` | `(arg cmd a)` | `(Command,string)→Command` | เพิ่มอาร์กิวเมนต์หนึ่งตัว |
| `args` | `(args cmd as)` | `(Command,Vector<string>)→Command` | เพิ่มแต่ละสมาชิกของ `as` เป็นอาร์กิวเมนต์ |
| `env` | `(env cmd name value)` | `(Command,string,string)→Command` | ตั้งตัวแปรสภาพแวดล้อม `name` ของโปรเซสลูก ตัวแปรอื่นสืบทอดจากโปรเซสนี้ |
| `current-dir` | `(current-dir cmd dir)` | `(Command,string)→Command` | เริ่มโปรเซสลูกใน `dir` |
| `stdin` / `stdout` / `stderr` | `(stdin cmd s)` | `(Command,Stdio)→Command` | วิธีเชื่อมอินพุต เอาต์พุต และข้อผิดพลาดมาตรฐาน |
| `spawn` | `(spawn cmd)` | `(Command)→Result<Child,ProcessError>` | เริ่มโปรเซสลูกแล้วคืนทันที สตรีมที่ไม่ได้กำหนดการเชื่อมจะใช้ของโปรเซสนี้ |
| `status` | `(status cmd)` | `(Command)→Result<ExitStatus,ProcessError>` | เริ่มโปรเซสลูก รอจนจบ แล้วคืนว่าจบอย่างไร การเชื่อมเริ่มต้นเหมือน `spawn` |
| `output` | `(output cmd)` | `(Command)→Result<ProcessOutput,ProcessError>` | เริ่มโปรเซสลูก รอจนจบ แล้วคืนว่าจบอย่างไรพร้อมสิ่งที่เขียนลงเอาต์พุตและข้อผิดพลาดมาตรฐาน ถ้าไม่ได้กำหนด อินพุตมาตรฐานเป็น `Null` และเอาต์พุตกับข้อผิดพลาดมาตรฐานเป็น `Piped` |

`output` อ่านเอาต์พุตมาตรฐานและข้อผิดพลาดมาตรฐานพร้อมกัน โปรเซสลูกที่เขียนจนเต็มฝั่งหนึ่งจึงไม่ค้าง มันอ่าน
เป็นอักขระ เอาต์พุตที่ไม่ใช่ UTF-8 ให้อ่านด้วย `spawn` และไปป์แบบไบต์

## 3. `Child`

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `stdin` / `stdout` / `stderr` | `(stdout c)` | `(Child)→Option<pipe-stream>` | อินพุต เอาต์พุต และข้อผิดพลาดมาตรฐานของโปรเซสลูก เป็น `Some` เฉพาะที่เชื่อมด้วย `Piped` |
| `stdin-bytes` / `stdout-bytes` / `stderr-bytes` | `(stdout-bytes c)` | `(Child)→Option<pipe-byte-stream>` | ไปป์เดียวกันในแบบไบต์ |
| `wait` | `(wait c)` | `(Child)→ExitStatus` | รอจนโปรเซสลูกจบแล้วคืนว่าจบอย่างไร เรียกซ้ำจะได้ค่าเดิม |
| `kill` | `(kill c)` | `(Child)→()` | จบโปรเซสลูก (`SIGKILL`) ถ้าจะรู้ว่าจบอย่างไรให้เรียก `wait` ตามหลัง |
| `id` | `(id c)` | `(Child)→int` | ID โปรเซสของโปรเซสลูก |

ไปป์ปิดด้วย `close` (GC ไม่ปิดให้ เหมือนไฟล์) การปิดอินพุตมาตรฐานของโปรเซสลูกคือจุดที่โปรเซสลูกอ่านเจอจุดจบของ
อินพุต โปรเซสลูกที่เริ่มด้วย `spawn` โปรเซสนี้จะเก็บกวาดให้เสร็จไม่ได้จนกว่าจะเรียก `wait`

```lisp
(use std::process::Command std::process::Stdio)

(match (spawn (stdout (stdin (Command::new "sort") (Stdio::Piped)) (Stdio::Piped)))
  ((Ok c)
   (match (stdin c)
     ((Some i) (write-line i "pear") (write-line i "apple") (close i))
     ((None) ()))
   (match (stdout c)
     ((Some o) (print "~a" (read-all o)) (close o))
     ((None) ()))
   (println "~a" (wait c)))
  ((Err e) (println "~a" (message e))))
;; apple
;; pear
;; exit code 0
```

## 4. `ExitStatus`

| ชื่อ | การใช้ | ชนิด | ความหมาย |
|---|---|---|---|
| `success` | `(success s)` | `(ExitStatus)→bool` | จบด้วยรหัสออก 0 หรือไม่ |
| `code` | `(code s)` | `(ExitStatus)→Option<int>` | รหัสออก ถ้าสัญญาณทำให้จบจะเป็น `None` |
| `signal` | `(signal s)` | `(ExitStatus)→Option<int>` | หมายเลขของสัญญาณที่ทำให้โปรเซสลูกจบ ถ้าจบด้วยรหัสออกจะเป็น `None` |

## 5. ที่ที่ใช้ไม่ได้

โปรเซสภายนอกใช้ได้เฉพาะในไฟล์ปฏิบัติการเนทีฟและใน `typl` เมื่อคอมไพล์สำหรับ WebAssembly หรือบอร์ด
ไมโครคอนโทรลเลอร์ โปรแกรมที่ใช้โปรเซสภายนอกจะถูกปฏิเสธตั้งแต่ตอนคอมไพล์
