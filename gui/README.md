# SockBoi DJB Unlocker

GUI ถอดรหัส **แก้ไข และแพ็กกลับ** ไฟล์ Cookie Run `.djb` แบบคลิกใช้งานได้เลย — ไม่ต้องจำคำสั่ง CLI
เขียนด้วย **Rust** (egui) · เป็น `.exe` เดี่ยว ไม่ต้องติดตั้ง Python · รองรับ **ไทย/อังกฤษ**

> Decrypt, **edit and re-bake** Cookie Run `.djb` files from a clean desktop GUI. Single Rust
> binary, no Python needed, Thai/English UI.

## ใช้งาน (ถอดรหัส)
1. ลากไฟล์ `.djb` มาวาง หรือกด **เลือกไฟล์** / **เลือกโฟลเดอร์** เพื่อเพิ่มหลายไฟล์
2. ที่ **เวอร์ชันเกม** เลือก **Kakao/Classic** สำหรับทั้ง Kakao และ Classic หรือ **QQ** สำหรับเวอร์ชันจีน
3. ติ๊ก **.bin** (ดิบ) และ/หรือ **.json** (ตาราง) · เลือก **โฟลเดอร์ปลายทาง**
4. กด **ถอดรหัสทั้งหมด** — เห็นสถานะ ●/● ต่อไฟล์ + ผลตรวจสอบ FULL/FAILED
5. คลิกไฟล์เพื่อดู header + ตารางเรคคอร์ด

## ใช้งาน (แก้ไข + แพ็กกลับเป็น .djb)
1. เลือกไฟล์ที่ถอดรหัสแล้ว → เลื่อนลงที่ **แก้ไขตาราง**
2. ค้นหาเรคคอร์ด (ช่อง “ค้นหา”) → กางเรคคอร์ด → **พิมพ์แก้ค่า** ในช่อง (ไฟล์ที่แก้จะมี `*`)
3. กด **แพ็กกลับเป็น .djb** → ได้ `ชื่อ_modded.djb` ในโฟลเดอร์ปลายทาง
   - โปรแกรม re-encrypt + คำนวณ CRC/BLAKE3 ใหม่ แล้ว **self-verify (ถอดกลับ = ต้อง FULL)** ก่อนเขียน

สลับภาษา **ไทย / EN** ที่มุมขวาบน

## Build เอง
ต้องมี Rust (rustup) + ผู้ provide `dlltool`/`gcc` บน PATH สำหรับ gnu toolchain
(ในเครื่องนี้คือ `Tool\mingw\mingw64\bin`). แล้วรัน:
```powershell
.\build.ps1          # cargo build --release + คัดลอก exe มาไว้โฟลเดอร์นี้
```
ไฟล์ที่ได้: `SockBoiDJBUnlocker.exe` (~4 MB, standalone)

### โหมดตรวจสอบ (headless, สำหรับ dev)
```powershell
SockBoiDJBUnlocker.exe --selftest <outdir> <file.djb>...   # decrypt + เขียน bin/json + พิมพ์ verify
SockBoiDJBUnlocker.exe --rtcheck  <file.djb>...            # serialize กลับ byte-exact + forge round-trip
SockBoiDJBUnlocker.exe --baketest <file.djb> <outdir>      # แก้ค่า→bake→reload ยืนยันค่าติด+FULL
```

## สถาปัตยกรรม
- `src/djb.rs` — port ของ `cookierun-djb-decryptor/core.py` + forge: DJBF header, FastLZ, AES-ECB/CBC,
  keychain kakao/qq, CRC32, BLAKE3, record parser/serializer (row-based + columnar), `forge_djb`
- `src/main.rs` — ฟอนต์ไทย การประมวลผลเบื้องหลัง และหน้าแก้ไขตาราง
- `src/workspace.rs` — แบนเนอร์ รายการไฟล์ แผงตั้งค่า และปุ่มสลับภาษา

## หน้าต่างโปรแกรม
พื้นที่ด้านซ้ายแสดงรายการไฟล์หรือรายละเอียดไฟล์ที่เลือก ด้านขวาเป็นแผงตั้งค่าการส่งออก
กด **กลับไปที่รายการไฟล์** เพื่อเลือกไฟล์อื่น สลับภาษาไทยและอังกฤษได้ที่มุมขวาบน

![หน้าต่าง SockBoi DJB Unlocker ภาษาไทย พร้อมตัวเลือก Kakao/Classic และ QQ](preview-th.png)

## ⚠️ ข้อควรทราบเรื่องไฟล์ที่ bake
ไฟล์ `_modded.djb` ที่แพ็กออก **ไม่ได้บีบอัด FastLZ** (ใหญ่กว่าเดิม แต่เป็น container ที่ถูกต้องและ
ถอดกลับได้ FULL ผ่าน loader เดียวกับที่ reverse มาจากเกม). ก่อนใช้จริงในเกม **ควรเทสบนเครื่อง**
ตามกฎโปรเจกต์ (ยังไม่ได้ device-verify ว่าเกมโหลด container แบบ uncompressed — logic ตรงกับ decrypt
ของเกม จึงมั่นใจสูง แต่ยังไม่ยืนยันบนอุปกรณ์)

## รองรับ
- DJBF generation 1 (v0x01xx, CRC32) และ generation 2 (v0x02xx, BLAKE3)
- plain / AES-ECB / AES-CBC + FastLZ (ถอด); bake ออกเป็น ECB/CBC (ตาม header เดิม) แบบ raw
- record layout: row-based (≤ v0x0200) และ columnar col0-key / trailing-key (≥ v0x0201)
- verified: decrypt ตรง Python ทุก byte (sampled) · rtcheck 55/55 PASS · baketest reload FULL
