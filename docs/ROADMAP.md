# Roadmap

| Version | Scope | Exit criteria |
|---|---|---|
| 0.2.0 | Core stabilization | bounded parsing, strict verification states, packaging, baseline tests |
| 0.3.0 | Parser upgrade | broader record fixtures, malformed-input corpus, JSON schema decisions |
| 0.4.0 | Forge upgrade | Gen1/Gen2 raw writer round-trips; FastLZ encoder only after reference vectors |
| 0.5.0 | CLI upgrade | stable info/decrypt/batch/forge UX, safe paths, structured errors |
| 0.6.0 | Test engineering | genuine Gen1 + Gen2 fixtures, differential tests, fuzzing |
| 0.7.0 | Documentation | format confidence labels, Thai and English guides, provenance review |
| 0.8.0 | CI/CD | multi-Python CI, release workflow, reproducible packages |
| 1.0.0 | Stable | genuine Gen1 and Gen2 validation plus game-loader compatibility evidence |

No version is considered game-loader compatible solely because synthetic tests pass.

## Done: desktop GUI (Rust) — "SockBoi DJB Unlocker" (23 ธ.ค. 2026)

Native, easy-to-use desktop GUI built in **Rust** (egui/eframe) so the toolkit can
be used without the CLI. Project: `SockBoi_DJB_Unlocker/` (top-level). Prebuilt
standalone exe: `SockBoi_DJB_Unlocker/SockBoiDJBUnlocker.exe` (~4 MB, no Python
needed).

- [x] Pick a Rust GUI stack — **egui/eframe** (single-binary, no webview).
- [x] Open a single `.djb` or a whole folder (drag-and-drop) and decrypt.
- [x] Show header info (version, generation, mode, FastLZ, CRC/BLAKE3 verdict).
- [x] View the decrypted record table (row-based and 0x0201 columnar) in a
      searchable grid; export tables to JSON.
- [x] Batch decrypt a directory with progress count + per-file verify status.
- [x] Build/kakao vs qq key selection; clear per-file error reporting.
- [x] Reuse strategy decided: **reimplemented the format in Rust** (`src/djb.rs`,
      1:1 port of `core.py`), verified byte-for-byte vs the Python core (sha256 of
      decrypted output matches on sampled gen-2/CBC/FastLZ fixtures; 55/55 BalanceData
      files = FULL).
- [x] Package as a standalone binary (Windows first) — `SockBoiDJBUnlocker.exe`.

> Correctness evidence: Rust `--selftest` output (size/verify/nrecords) and sha256 of
> written `.bin` match `cookierun_djb.core` on ActivePoint/Artifact/CodeString/
> CookiePassReward/CRCEventMissionReward. Build helper: `SockBoi_DJB_Unlocker/build.ps1`
> (needs mingw `dlltool`/`gcc` on PATH for the gnu toolchain — `Tool\mingw\mingw64\bin`).

### v0.2 (23 ธ.ค. 2026) — redesign + edit/bake + i18n
- [x] UI redesign per anti-slop/hallmark principles (zinc dark theme, single emerald accent,
      weight+colour hierarchy, no emoji, clear empty/error states, focus rings).
- [x] **Thai / English** language toggle (top-right).
- [x] **Edit + bake-back**: edit record values in-grid, then re-serialize → `forge_djb` →
      `<stem>_modded.djb` (re-encrypt + fresh CRC/BLAKE3, self-verify FULL before writing).
      Port of `forge.py` in `src/djb.rs`.
- [x] Reversible `parse_table`/`serialize_table` (row-based + columnar col0-key/trailing-key).
      Verified: `--rtcheck` 55/55 byte-exact re-serialize + forge round-trip; `--baketest`
      edit→bake→reload keeps the edit and re-verifies FULL.
> Caveat: baked files are raw (no FastLZ) — valid + FULL via the game's own decrypt logic,
> but not yet device-verified in-game (test before relying, per project rules).
