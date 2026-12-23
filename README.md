# SockBoi DJB Unlocker

GUI ถอดรหัส **แก้ไข และแพ็กกลับ** ไฟล์ Cookie Run `.djb` แบบคลิกใช้งานได้เลย — ไม่ต้องจำคำสั่ง CLI
เขียนด้วย **Rust** (egui) · เป็น `.exe` เดี่ยว ไม่ต้องติดตั้ง Python · รองรับ **ไทย/อังกฤษ**

> A clean desktop GUI to decrypt, **edit and re-bake** Cookie Run `.djb` files. Single Rust
> binary, no Python required, bilingual Thai/English UI.

![หน้าต่าง SockBoi DJB Unlocker — SockBoi DJB Unlocker window](preview-th.png)

---

## 🇹🇭 วิธีใช้งาน (ภาษาไทย)

### ถอดรหัส (Decrypt)
1. ลากไฟล์ `.djb` มาวาง หรือกด **เลือกไฟล์** / **เลือกโฟลเดอร์** เพื่อเพิ่มหลายไฟล์
2. ที่ **เวอร์ชันเกม** เลือก **Kakao/Classic** (ใช้ได้ทั้ง Kakao และ Classic) หรือ **QQ** สำหรับเวอร์ชันจีน
3. ติ๊ก **.bin** (ข้อมูลดิบ) และ/หรือ **.json** (ตารางอ่านง่าย) · เลือก **โฟลเดอร์ปลายทาง**
4. กด **ถอดรหัสทั้งหมด** — เห็นสถานะ ●/● ต่อไฟล์ พร้อมผลตรวจสอบ FULL/FAILED
5. คลิกที่ไฟล์เพื่อดู header และตารางเรคคอร์ด

### แก้ไข + แพ็กกลับเป็น .djb
1. เลือกไฟล์ที่ถอดรหัสแล้ว → เลื่อนลงไปที่ **แก้ไขตาราง**
2. ค้นหาเรคคอร์ด (ช่อง “ค้นหา”) → กางเรคคอร์ด → **พิมพ์แก้ค่า** ในช่อง (ไฟล์ที่แก้จะมี `*`)
3. กด **แพ็กกลับเป็น .djb** → ได้ไฟล์ `ชื่อ_modded.djb` ในโฟลเดอร์ปลายทาง
   - โปรแกรมจะ re-encrypt + คำนวณ CRC/BLAKE3 ใหม่ แล้ว **ตรวจสอบตัวเอง (ถอดกลับต้องได้ FULL)** ก่อนเขียนไฟล์

สลับภาษา **ไทย / EN** ได้ที่มุมขวาบน

---

## 🇬🇧 How to use (English)

### Decrypt
1. Drag and drop `.djb` files, or click **Add files** / **Add folder** to queue several at once.
2. Under **Game version**, pick **Kakao/Classic** (works for both the Kakao and Classic builds) or **QQ** for the Chinese build.
3. Tick **.bin** (raw payload) and/or **.json** (readable table) · choose an **output folder**.
4. Click **Decrypt all** — each file shows a ●/● status and a FULL/FAILED verification result.
5. Click a file to inspect its header and record table.

### Edit + bake back to .djb
1. Select a decrypted file → scroll down to **Edit table**.
2. Search for a record (the “Search” box) → expand it → **type new values** into the fields (edited files are marked with `*`).
3. Click **Bake to .djb** → a `name_modded.djb` is written to the output folder.
   - The app re-encrypts, recomputes CRC/BLAKE3, and **self-verifies (a round-trip decrypt must come back FULL)** before writing.

Switch between **TH / EN** from the top-right corner.

---

## ⬇️ ดาวน์โหลด / Download

### 👉 [ดาวน์โหลด SockBoiDJBUnlocker.exe (Release ล่าสุด)](https://github.com/SockBoi-Hook-Patch/SockBoi-DJB-Unlocker/releases/latest/download/SockBoiDJBUnlocker.exe)

[![Download](https://img.shields.io/github/v/release/SockBoi-Hook-Patch/SockBoi-DJB-Unlocker?label=Download%20.exe&style=for-the-badge)](https://github.com/SockBoi-Hook-Patch/SockBoi-DJB-Unlocker/releases/latest)

ไฟล์รันพร้อมใช้ (standalone, ~5 MB) — ดับเบิลคลิกเปิดได้เลยบน Windows ไม่ต้องติดตั้งอะไรเพิ่ม
A ready-to-run standalone binary (~5 MB) — double-click to launch on Windows, no extra install required.

ดูทุกเวอร์ชันได้ที่หน้า **[Releases](https://github.com/SockBoi-Hook-Patch/SockBoi-DJB-Unlocker/releases)** · all versions on the [Releases](https://github.com/SockBoi-Hook-Patch/SockBoi-DJB-Unlocker/releases) page.

## 🔨 Build เอง / Build from source

ต้องมี Rust (rustup) และ `gcc`/`dlltool` บน PATH สำหรับ gnu toolchain แล้วรัน:
Requires Rust (rustup) and `gcc`/`dlltool` on PATH for the gnu toolchain, then run:

```powershell
cargo build --release          # ได้ target\release\SockBoiDJBUnlocker.exe
```

### โหมดตรวจสอบ (headless, สำหรับ dev) / Verification modes (dev)
```powershell
SockBoiDJBUnlocker.exe --selftest <outdir> <file.djb>...   # decrypt + เขียน bin/json + พิมพ์ verify
SockBoiDJBUnlocker.exe --rtcheck  <file.djb>...            # serialize กลับ byte-exact + forge round-trip
SockBoiDJBUnlocker.exe --baketest <file.djb> <outdir>      # แก้ค่า → bake → reload ยืนยันค่าติด + FULL
```

## รองรับ / Supported

- DJBF generation 1 (v0x01xx, CRC32) และ generation 2 (v0x02xx, BLAKE3)
- plain / AES-ECB / AES-CBC + FastLZ (ถอด / decrypt); bake ออกเป็น ECB/CBC ตาม header เดิม แบบ raw
- record layout: row-based (≤ v0x0200) และ columnar col0-key / trailing-key (≥ v0x0201)
- verified: rtcheck 55/55 PASS · baketest reload FULL (ตรวจกับ corpus ภายในเครื่อง)

## 🧩 สถาปัตยกรรม / Architecture

```text
src/djb.rs        DJBF header, FastLZ, AES-ECB/CBC, keychain (kakao/qq), CRC32/BLAKE3, record parse/serialize, forge
src/main.rs       app entry, Thai fonts, background processing, record editor
src/workspace.rs  banner, file list, settings panel, language switch
assets/           banner + icon
```

## ⚠️ ข้อควรทราบเรื่องไฟล์ที่ bake / Note on baked files

ไฟล์ `_modded.djb` ที่แพ็กออก **ไม่ได้บีบอัด FastLZ** (ใหญ่กว่าเดิม แต่เป็น container ที่ถูกต้องและถอดกลับได้ FULL
ผ่าน loader เดียวกับที่ reverse มาจากเกม). ก่อนใช้จริงในเกม **ควรเทสบนเครื่องจริงก่อน** — ยังไม่ได้ device-verify
ว่าเกมโหลด container แบบ uncompressed (logic ตรงกับ decrypt ของเกมจึงมั่นใจสูง แต่ยังไม่ยืนยันบนอุปกรณ์)

> Baked `_modded.djb` files are **not FastLZ-compressed** — larger than the originals, but valid containers
> that round-trip back to FULL through the same loader reversed from the game. Test on a real device before
> relying on them in-game; uncompressed-container loading is not yet device-verified.

## ⚖️ Disclaimer

สำหรับการวิจัย ศึกษา และทำงานร่วมกับข้อมูลเกมที่คุณมีสิทธิ์ตรวจสอบเท่านั้น ไม่มีส่วนเกี่ยวข้องหรือได้รับการรับรองจาก
Devsisters ห้ามเผยแพร่ asset เกมที่เป็นลิขสิทธิ์ และห้ามใช้เพื่อได้เปรียบอย่างไม่เป็นธรรมในการเล่นออนไลน์

> For research, education, and interoperability with game data you are authorized to inspect. Not affiliated
> with or endorsed by Devsisters. Do not redistribute proprietary game assets or use this to gain an unfair
> advantage in online play.
