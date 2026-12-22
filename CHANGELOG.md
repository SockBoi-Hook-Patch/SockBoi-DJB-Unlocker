# Changelog

## 0.3.0 — Columnar record layout (0x0201)

- Support the schema-first **columnar** record layout introduced by container
  version `0x0201` (December 2026 game build): column names stored once as a
  header, rows as a flat value run, with an optional trailing per-row key.
- `parse_records(plaintext, version=...)` now dispatches on the container version
  and falls back to columnar when the version is omitted; added
  `parse_records_columnar`. The CLI passes the header version automatically.
- Row keys fall back to 1-based indices when column-0 keys are not unique, so no
  row is dropped.
- Documented both record layouts in `docs/FORMAT.md`; added columnar unit tests.

## 0.2.0 — Working Copy Full Upgrade

- Introduced installable src package and cookierun-djb CLI.
- Added defensive Gen1/Gen2 header parsing with full u64 size handling.
- Added explicit verification states; missing Gen2 BLAKE3 no longer reports full success.
- Added bounds-checked FastLZ and record parsing.
- Added experimental raw-payload Forge with round-trip checks.
- Added atomic output, relative-path-preserving batch mode, CI, security notes and roadmap.
- Added synthetic Gen1/Gen2 tests; genuine samples are not included in the repository.
