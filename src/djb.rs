//! Defensive DJBF parsing, FastLZ decompression, AES decryption, verification and
//! record parsing. Port of cookierun_djb/core.py (kept 1:1 with its semantics).
use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes256;
use indexmap::IndexMap;
use std::sync::OnceLock;

pub const MAGIC: &[u8; 4] = b"DJBF";
pub const FLAG_ECB: u8 = 0x01;
pub const FLAG_CBC: u8 = 0x02;
pub const FLAG_FASTLZ: u8 = 0x80;
pub const MAX_PLAINTEXT_SIZE: usize = 512 * 1024 * 1024;
pub const MAX_RECORDS: usize = 2_000_000;
pub const MAX_FIELDS_PER_RECORD: usize = 100_000;
pub const MAX_STRING_SIZE: usize = 64 * 1024 * 1024;
const FAR_BASE: usize = 8192;

pub type DjbResult<T> = Result<T, String>;
pub type Records = IndexMap<String, IndexMap<String, String>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Build {
    Kakao,
    Qq,
}
impl Build {
    pub fn as_str(&self) -> &'static str {
        match self {
            Build::Kakao => "kakao",
            Build::Qq => "qq",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verify {
    Full,
    Partial,
    Failed,
    NotChecked,
}
impl Verify {
    pub fn label(&self) -> &'static str {
        match self {
            Verify::Full => "FULL",
            Verify::Partial => "PARTIAL",
            Verify::Failed => "FAILED",
            Verify::NotChecked => "NOT CHECKED",
        }
    }
}

struct KeyInfo {
    key: [u8; 32],
    iv_base: [u8; 16],
    iv_op: IvOp,
}
#[derive(Clone, Copy)]
enum IvOp {
    Add,
    Mul,
}

fn hex32(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    out
}
fn hex16(s: &str) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    out
}

fn keychain(build: Build, generation: u8) -> Option<KeyInfo> {
    match (build, generation) {
        (Build::Kakao, 1) => Some(KeyInfo {
            key: hex32("c001c1e1261110da90903581feba9a7fa1451c4f978871fac3f1f8293ddee2b3"),
            iv_base: hex16("58a8b9dd136162aa99887a1ff23f7c91"),
            iv_op: IvOp::Add,
        }),
        (Build::Kakao, 2) => Some(KeyInfo {
            key: hex32("e8911c7a40bc1f6059a1d910538543bc5df44840cc684d5f1493a3f6daf0fe1e"),
            iv_base: hex16("2a790622e6fef51e5cca503eca4d5c40"),
            iv_op: IvOp::Mul,
        }),
        (Build::Qq, 1) => Some(KeyInfo {
            key: hex32("c029c1e1268871faa1451c4f97ded2b390943581febaa97fc3f1f8293d1110fa"),
            iv_base: hex16("136162aa38a8b9dd996ff23f7c91887a"),
            iv_op: IvOp::Add,
        }),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub struct Profile {
    pub header_size: usize,
    pub suffix_off: usize,
    pub crc_init: u32,
    pub has_blake3: bool,
}
const PROFILE_V1: Profile = Profile {
    header_size: 0x25,
    suffix_off: 0x15,
    crc_init: 0x0000_0000,
    has_blake3: false,
};
const PROFILE_V2: Profile = Profile {
    header_size: 0x45,
    suffix_off: 0x35,
    crc_init: 0x2024_0424,
    has_blake3: true,
};

pub struct DjbHeader {
    pub version: u16,
    pub generation: u8,
    pub profile: Profile,
    pub crc: u32,
    pub size: usize,
    pub flags: u8,
    pub iv_salt: u8,
    pub suffix_size: usize,
    pub blake3: Option<[u8; 32]>,
}
impl DjbHeader {
    pub fn uses_ecb(&self) -> bool {
        self.flags & FLAG_ECB != 0
    }
    pub fn uses_cbc(&self) -> bool {
        self.flags & FLAG_CBC != 0
    }
    pub fn uses_fastlz(&self) -> bool {
        self.flags & FLAG_FASTLZ != 0
    }
    pub fn mode_str(&self) -> &'static str {
        if self.uses_ecb() {
            "AES-ECB"
        } else if self.uses_cbc() {
            "AES-CBC"
        } else {
            "plain"
        }
    }
}

fn crc_table() -> &'static [u32; 256] {
    static T: OnceLock<[u32; 256]> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = [0u32; 256];
        let mut n = 0usize;
        while n < 256 {
            let mut c = n as u32;
            let mut k = 0;
            while k < 8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
                k += 1;
            }
            t[n] = c;
            n += 1;
        }
        t
    })
}

pub fn crc32(data: &[u8], init: u32) -> u32 {
    let table = crc_table();
    let mut c = !init;
    for &b in data {
        c = table[((b as u32 ^ c) & 0xFF) as usize] ^ (c >> 8);
    }
    !c
}

pub fn parse_header(data: &[u8]) -> DjbResult<DjbHeader> {
    if data.len() < 6 {
        return Err("file is too short to contain a DJBF version".into());
    }
    if &data[..4] != MAGIC {
        return Err("not a DJBF file (bad magic)".into());
    }
    let version = u16::from_be_bytes([data[4], data[5]]);
    let (generation, profile) = if (0x0100..=0x01FF).contains(&version) {
        (1u8, PROFILE_V1)
    } else if (0x0200..=0x02FF).contains(&version) {
        (2u8, PROFILE_V2)
    } else {
        return Err(format!("unsupported DJBF version 0x{version:04x}"));
    };
    if data.len() < profile.header_size {
        return Err(format!(
            "truncated generation-{generation} header: {} < {} bytes",
            data.len(),
            profile.header_size
        ));
    }
    let crc = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
    let size = u64::from_le_bytes([
        data[12], data[13], data[14], data[15], data[16], data[17], data[18], data[19],
    ]) as usize;
    if size > MAX_PLAINTEXT_SIZE {
        return Err(format!(
            "declared plaintext size {size} exceeds safety limit {MAX_PLAINTEXT_SIZE}"
        ));
    }
    let mut flags = data[0x14];
    if version < 0x0101 {
        flags &= !FLAG_FASTLZ;
    }
    if version < 0x0102 {
        flags &= !FLAG_CBC;
    }
    if flags & FLAG_ECB != 0 && flags & FLAG_CBC != 0 {
        return Err("invalid header: AES-ECB and AES-CBC flags are mutually exclusive".into());
    }
    let suffix_size = data[profile.suffix_off + 15] as usize;
    if suffix_size > 15 {
        return Err(format!(
            "invalid displaced-tail length {suffix_size}; expected 0..15"
        ));
    }
    let blake3 = if profile.has_blake3 {
        let mut d = [0u8; 32];
        d.copy_from_slice(&data[0x15..0x35]);
        Some(d)
    } else {
        None
    };
    Ok(DjbHeader {
        version,
        generation,
        profile,
        crc,
        size,
        flags,
        iv_salt: data[8],
        suffix_size,
        blake3,
    })
}

fn derive_iv(salt: u8, base: &[u8; 16], op: IvOp) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = match op {
            IvOp::Mul => (salt as u16 * base[i] as u16) as u8,
            IvOp::Add => (base[i] as u16 + salt as u16) as u8,
        };
    }
    out
}

fn aes_ecb_decrypt(key: &[u8; 32], ct: &[u8]) -> Vec<u8> {
    let cipher = Aes256::new(GenericArray::from_slice(key));
    let mut out = ct.to_vec();
    for chunk in out.chunks_mut(16) {
        let mut block = GenericArray::clone_from_slice(chunk);
        cipher.decrypt_block(&mut block);
        chunk.copy_from_slice(&block);
    }
    out
}

fn aes_cbc_decrypt(key: &[u8; 32], iv: &[u8; 16], ct: &[u8]) -> Vec<u8> {
    let cipher = Aes256::new(GenericArray::from_slice(key));
    let mut out = ct.to_vec();
    let mut prev: [u8; 16] = *iv;
    for chunk in out.chunks_mut(16) {
        let mut cipherblock = [0u8; 16];
        cipherblock.copy_from_slice(chunk);
        let mut block = GenericArray::clone_from_slice(chunk);
        cipher.decrypt_block(&mut block);
        for i in 0..16 {
            chunk[i] = block[i] ^ prev[i];
        }
        prev = cipherblock;
    }
    out
}

fn copy_match(out: &mut Vec<u8>, mut rf: isize, count: usize, limit: usize) -> DjbResult<()> {
    if rf < 0 {
        return Err("FastLZ back-reference points before output buffer".into());
    }
    if out.len() + count > limit {
        return Err("FastLZ output exceeds declared plaintext size".into());
    }
    for _ in 0..count {
        if rf < 0 || rf as usize >= out.len() {
            return Err("invalid FastLZ back-reference".into());
        }
        let b = out[rf as usize];
        out.push(b);
        rf += 1;
    }
    Ok(())
}

pub fn fastlz_decompress(data: &[u8], maxout: usize) -> DjbResult<Vec<u8>> {
    if data.is_empty() {
        return Err("empty FastLZ stream".into());
    }
    if maxout > MAX_PLAINTEXT_SIZE {
        return Err("invalid FastLZ output limit".into());
    }
    let level = (data[0] >> 5) + 1;
    if level != 1 && level != 2 {
        return Err(format!("unsupported FastLZ level {level}"));
    }
    let n = data.len();
    let mut ip = 1usize;
    let mut out: Vec<u8> = Vec::new();
    let mut ctrl = (data[0] & 31) as usize;
    loop {
        if ctrl >= 32 {
            let mut length = (ctrl >> 5) - 1;
            let ofs = (ctrl & 31) << 8;
            let mut rf = out.len() as isize - ofs as isize - 1;
            if length == 6 {
                if level == 1 {
                    if ip >= n {
                        return Err("truncated FastLZ L1 length extension".into());
                    }
                    length += data[ip] as usize;
                    ip += 1;
                } else {
                    loop {
                        if ip >= n {
                            return Err("truncated FastLZ L2 length extension".into());
                        }
                        let code = data[ip] as usize;
                        ip += 1;
                        length += code;
                        if code != 255 {
                            break;
                        }
                    }
                }
            }
            if ip >= n {
                return Err("truncated FastLZ match offset".into());
            }
            let code = data[ip] as usize;
            ip += 1;
            rf -= code as isize;
            if level == 2 && code == 255 && ofs == (31 << 8) {
                if ip + 2 > n {
                    return Err("truncated FastLZ far-distance offset".into());
                }
                let far = ((data[ip] as usize) << 8) | data[ip + 1] as usize;
                ip += 2;
                rf = out.len() as isize - far as isize - FAR_BASE as isize;
            }
            copy_match(&mut out, rf, length + 3, maxout)?;
        } else {
            let count = ctrl + 1;
            if ip + count > n {
                return Err("truncated FastLZ literal run".into());
            }
            if out.len() + count > maxout {
                return Err("FastLZ output exceeds declared plaintext size".into());
            }
            out.extend_from_slice(&data[ip..ip + count]);
            ip += count;
        }
        if out.len() == maxout {
            return Ok(out);
        }
        if ip >= n {
            break;
        }
        ctrl = data[ip] as usize;
        ip += 1;
    }
    if out.len() != maxout {
        return Err(format!(
            "FastLZ output size mismatch: got {}, expected {maxout}",
            out.len()
        ));
    }
    Ok(out)
}

pub fn decrypt_djb(data: &[u8], build: Build) -> DjbResult<Vec<u8>> {
    let h = parse_header(data)?;
    let ki = keychain(build, h.generation).ok_or_else(|| {
        format!(
            "no key for build={:?}, generation={}",
            build.as_str(),
            h.generation
        )
    })?;
    let body = &data[h.profile.header_size..];
    let tail = &data[h.profile.suffix_off..h.profile.suffix_off + h.suffix_size];
    let mut ciphertext = Vec::with_capacity(body.len() + tail.len());
    ciphertext.extend_from_slice(body);
    ciphertext.extend_from_slice(tail);
    if (h.uses_ecb() || h.uses_cbc()) && ciphertext.len() % 16 != 0 {
        return Err(format!(
            "ciphertext is not AES block-aligned ({} bytes)",
            ciphertext.len()
        ));
    }
    if h.size != 0 && ciphertext.is_empty() {
        return Err("missing ciphertext for non-empty plaintext".into());
    }
    let plaintext = if h.uses_ecb() {
        aes_ecb_decrypt(&ki.key, &ciphertext)
    } else if h.uses_cbc() {
        let iv = derive_iv(h.iv_salt, &ki.iv_base, ki.iv_op);
        aes_cbc_decrypt(&ki.key, &iv, &ciphertext)
    } else {
        ciphertext
    };
    if h.uses_fastlz() {
        return fastlz_decompress(&plaintext, h.size);
    }
    if plaintext.len() < h.size {
        return Err(format!(
            "decrypted data too short: {} < {}",
            plaintext.len(),
            h.size
        ));
    }
    Ok(plaintext[..h.size].to_vec())
}

pub fn verify(data: &[u8], plaintext: &[u8]) -> DjbResult<Verify> {
    let h = parse_header(data)?;
    if plaintext.len() != h.size {
        return Ok(Verify::Failed);
    }
    if crc32(plaintext, h.profile.crc_init) != h.crc {
        return Ok(Verify::Failed);
    }
    match h.blake3 {
        None => Ok(Verify::Full),
        Some(expected) => {
            let got = blake3::hash(plaintext);
            Ok(if got.as_bytes() == &expected {
                Verify::Full
            } else {
                Verify::Failed
            })
        }
    }
}

// ----------------------------------------------------------------- records
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Reader { data, pos: 0 }
    }
    fn u32(&mut self) -> DjbResult<u32> {
        if self.pos + 4 > self.data.len() {
            return Err(format!("truncated record stream at offset 0x{:x} (u32)", self.pos));
        }
        let v = u32::from_le_bytes([
            self.data[self.pos],
            self.data[self.pos + 1],
            self.data[self.pos + 2],
            self.data[self.pos + 3],
        ]);
        self.pos += 4;
        Ok(v)
    }
    fn string(&mut self) -> DjbResult<String> {
        let size = self.u32()? as usize;
        if size > MAX_STRING_SIZE {
            return Err(format!("string length {size} exceeds safety limit"));
        }
        if self.pos + size > self.data.len() {
            return Err(format!(
                "truncated string at offset 0x{:x}: need {size} bytes",
                self.pos
            ));
        }
        let raw = &self.data[self.pos..self.pos + size];
        let start = self.pos;
        self.pos += size;
        std::str::from_utf8(raw)
            .map(|s| s.to_string())
            .map_err(|_| format!("invalid UTF-8 at offset 0x{start:x}"))
    }
}

pub fn parse_records(plaintext: &[u8], version: Option<u16>) -> DjbResult<Records> {
    if let Some(v) = version {
        if v >= 0x0201 {
            return parse_records_columnar(plaintext);
        }
    }
    match parse_records_rowbased(plaintext) {
        Ok(r) => Ok(r),
        Err(e) => {
            if version.is_none() {
                parse_records_columnar(plaintext)
            } else {
                Err(e)
            }
        }
    }
}

fn parse_records_rowbased(plaintext: &[u8]) -> DjbResult<Records> {
    let mut r = Reader::new(plaintext);
    let count = r.u32()? as usize;
    if count > MAX_RECORDS {
        return Err(format!("record count {count} exceeds safety limit"));
    }
    let mut records: Records = IndexMap::new();
    for _ in 0..count {
        let field_count = r.u32()? as usize;
        if field_count > MAX_FIELDS_PER_RECORD {
            return Err("field count exceeds safety limit".into());
        }
        let mut fields: IndexMap<String, String> = IndexMap::new();
        for _ in 0..field_count {
            let key = r.string()?;
            let value = r.string()?;
            if fields.contains_key(&key) {
                return Err(format!("duplicate field name {key:?}"));
            }
            fields.insert(key, value);
        }
        let name = r.string()?;
        if records.contains_key(&name) {
            return Err(format!("duplicate record name {name:?}"));
        }
        records.insert(name, fields);
    }
    if r.pos != r.data.len() {
        return Err(format!("trailing data after parse ({} != {})", r.pos, r.data.len()));
    }
    Ok(records)
}

fn parse_records_columnar(plaintext: &[u8]) -> DjbResult<Records> {
    let mut r = Reader::new(plaintext);
    let ncols = r.u32()? as usize;
    if ncols > MAX_FIELDS_PER_RECORD {
        return Err(format!("column count {ncols} exceeds safety limit"));
    }
    let mut cols = Vec::with_capacity(ncols);
    for _ in 0..ncols {
        cols.push(r.string()?);
    }
    let nrows = r.u32()? as usize;
    if nrows > MAX_RECORDS {
        return Err(format!("row count {nrows} exceeds safety limit"));
    }
    let mut flat: Vec<String> = Vec::new();
    while r.pos < r.data.len() {
        flat.push(r.string()?);
    }
    let size = flat.len();
    let mut records: Records = IndexMap::new();
    if nrows == 0 {
        if size != 0 {
            return Err(format!("columnar table declares 0 rows but has {size} trailing strings"));
        }
        return Ok(records);
    }
    let (rows, mut keys): (Vec<Vec<String>>, Vec<String>) = if size == nrows * (ncols + 1) {
        let rows = (0..nrows)
            .map(|i| flat[i * (ncols + 1)..i * (ncols + 1) + ncols].to_vec())
            .collect();
        let keys = (0..nrows).map(|i| flat[i * (ncols + 1) + ncols].clone()).collect();
        (rows, keys)
    } else if ncols != 0 && size == nrows * ncols {
        let rows: Vec<Vec<String>> = (0..nrows)
            .map(|i| flat[i * ncols..(i + 1) * ncols].to_vec())
            .collect();
        let keys = rows.iter().map(|row| row[0].clone()).collect();
        (rows, keys)
    } else {
        return Err(format!(
            "columnar shape mismatch: {size} strings for ncols={ncols} nrows={nrows}"
        ));
    };
    let unique: std::collections::HashSet<&String> = keys.iter().collect();
    if unique.len() != keys.len() {
        keys = (0..nrows).map(|i| (i + 1).to_string()).collect();
    }
    for i in 0..nrows {
        let mut fields: IndexMap<String, String> = IndexMap::new();
        for c in 0..ncols {
            fields.insert(cols[c].clone(), rows[i][c].clone());
        }
        records.insert(keys[i].clone(), fields);
    }
    Ok(records)
}

// ----------------------------------------------------------------- editable table
// A faithful, reversible view of a record table used for in-app editing + baking.
#[derive(Clone)]
pub struct Row {
    pub key: String,                  // record name (row-based) / row key (columnar)
    pub cells: Vec<(String, String)>, // (column, value) in column order
}
#[derive(Clone)]
pub enum Layout {
    RowBased,
    ColumnarCol0 { cols: Vec<String> },     // key = cells[0] value
    ColumnarTrailing { cols: Vec<String> },  // key stored after each row
}
#[derive(Clone)]
pub struct Table {
    pub layout: Layout,
    pub rows: Vec<Row>,
}

impl Table {
    pub fn is_columnar(&self) -> bool {
        !matches!(self.layout, Layout::RowBased)
    }
    pub fn columns(&self) -> Vec<String> {
        match &self.layout {
            Layout::ColumnarCol0 { cols } | Layout::ColumnarTrailing { cols } => cols.clone(),
            Layout::RowBased => Vec::new(),
        }
    }
}

pub fn parse_table(plaintext: &[u8], version: Option<u16>) -> DjbResult<Table> {
    if let Some(v) = version {
        if v >= 0x0201 {
            return parse_table_columnar(plaintext);
        }
    }
    match parse_table_rowbased(plaintext) {
        Ok(t) => Ok(t),
        Err(e) => {
            if version.is_none() {
                parse_table_columnar(plaintext)
            } else {
                Err(e)
            }
        }
    }
}

fn parse_table_rowbased(plaintext: &[u8]) -> DjbResult<Table> {
    let mut r = Reader::new(plaintext);
    let count = r.u32()? as usize;
    if count > MAX_RECORDS {
        return Err(format!("record count {count} exceeds safety limit"));
    }
    let mut rows = Vec::with_capacity(count);
    let mut names = std::collections::HashSet::new();
    for _ in 0..count {
        let field_count = r.u32()? as usize;
        if field_count > MAX_FIELDS_PER_RECORD {
            return Err("field count exceeds safety limit".into());
        }
        let mut cells = Vec::with_capacity(field_count);
        let mut fkeys = std::collections::HashSet::new();
        for _ in 0..field_count {
            let key = r.string()?;
            let value = r.string()?;
            if !fkeys.insert(key.clone()) {
                return Err(format!("duplicate field name {key:?}"));
            }
            cells.push((key, value));
        }
        let name = r.string()?;
        if !names.insert(name.clone()) {
            return Err(format!("duplicate record name {name:?}"));
        }
        rows.push(Row { key: name, cells });
    }
    if r.pos != r.data.len() {
        return Err(format!("trailing data after parse ({} != {})", r.pos, r.data.len()));
    }
    Ok(Table { layout: Layout::RowBased, rows })
}

fn parse_table_columnar(plaintext: &[u8]) -> DjbResult<Table> {
    let mut r = Reader::new(plaintext);
    let ncols = r.u32()? as usize;
    if ncols > MAX_FIELDS_PER_RECORD {
        return Err(format!("column count {ncols} exceeds safety limit"));
    }
    let mut cols = Vec::with_capacity(ncols);
    for _ in 0..ncols {
        cols.push(r.string()?);
    }
    let nrows = r.u32()? as usize;
    if nrows > MAX_RECORDS {
        return Err(format!("row count {nrows} exceeds safety limit"));
    }
    let mut flat: Vec<String> = Vec::new();
    while r.pos < r.data.len() {
        flat.push(r.string()?);
    }
    let size = flat.len();
    if nrows == 0 {
        if size != 0 {
            return Err(format!("columnar table declares 0 rows but has {size} trailing strings"));
        }
        return Ok(Table { layout: Layout::ColumnarCol0 { cols }, rows: Vec::new() });
    }
    let mk_cells = |vals: &[String]| -> Vec<(String, String)> {
        cols.iter().cloned().zip(vals.iter().cloned()).collect()
    };
    if size == nrows * (ncols + 1) {
        let mut rows = Vec::with_capacity(nrows);
        for i in 0..nrows {
            let base = i * (ncols + 1);
            let cells = mk_cells(&flat[base..base + ncols]);
            let key = flat[base + ncols].clone();
            rows.push(Row { key, cells });
        }
        Ok(Table { layout: Layout::ColumnarTrailing { cols }, rows })
    } else if ncols != 0 && size == nrows * ncols {
        let mut rows = Vec::with_capacity(nrows);
        for i in 0..nrows {
            let base = i * ncols;
            let cells = mk_cells(&flat[base..base + ncols]);
            let key = cells[0].1.clone();
            rows.push(Row { key, cells });
        }
        Ok(Table { layout: Layout::ColumnarCol0 { cols }, rows })
    } else {
        Err(format!(
            "columnar shape mismatch: {size} strings for ncols={ncols} nrows={nrows}"
        ))
    }
}

pub fn table_to_records(t: &Table) -> Records {
    let mut keys: Vec<String> = t.rows.iter().map(|r| r.key.clone()).collect();
    if t.is_columnar() {
        let uniq: std::collections::HashSet<&String> = keys.iter().collect();
        if uniq.len() != keys.len() {
            keys = (0..t.rows.len()).map(|i| (i + 1).to_string()).collect();
        }
    }
    let mut out: Records = IndexMap::new();
    for (i, row) in t.rows.iter().enumerate() {
        let mut fields: IndexMap<String, String> = IndexMap::new();
        for (k, v) in &row.cells {
            fields.insert(k.clone(), v.clone());
        }
        out.insert(keys[i].clone(), fields);
    }
    out
}

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_str(out: &mut Vec<u8>, s: &str) {
    put_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

pub fn serialize_table(t: &Table) -> Vec<u8> {
    let mut out = Vec::new();
    match &t.layout {
        Layout::RowBased => {
            put_u32(&mut out, t.rows.len() as u32);
            for row in &t.rows {
                put_u32(&mut out, row.cells.len() as u32);
                for (k, v) in &row.cells {
                    put_str(&mut out, k);
                    put_str(&mut out, v);
                }
                put_str(&mut out, &row.key);
            }
        }
        Layout::ColumnarCol0 { cols } => {
            put_u32(&mut out, cols.len() as u32);
            for c in cols {
                put_str(&mut out, c);
            }
            put_u32(&mut out, t.rows.len() as u32);
            for row in &t.rows {
                for (_, v) in &row.cells {
                    put_str(&mut out, v);
                }
            }
        }
        Layout::ColumnarTrailing { cols } => {
            put_u32(&mut out, cols.len() as u32);
            for c in cols {
                put_str(&mut out, c);
            }
            put_u32(&mut out, t.rows.len() as u32);
            for row in &t.rows {
                for (_, v) in &row.cells {
                    put_str(&mut out, v);
                }
                put_str(&mut out, &row.key);
            }
        }
    }
    out
}

// ----------------------------------------------------------------- forge (bake back)
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Cbc,
    Ecb,
}
impl Mode {
    pub fn from_header(h: &DjbHeader) -> Mode {
        if h.uses_ecb() {
            Mode::Ecb
        } else {
            Mode::Cbc
        }
    }
}

fn aes_ecb_encrypt(key: &[u8; 32], pt: &[u8]) -> Vec<u8> {
    let cipher = Aes256::new(GenericArray::from_slice(key));
    let mut out = pt.to_vec();
    for chunk in out.chunks_mut(16) {
        let mut block = GenericArray::clone_from_slice(chunk);
        cipher.encrypt_block(&mut block);
        chunk.copy_from_slice(&block);
    }
    out
}

fn aes_cbc_encrypt(key: &[u8; 32], iv: &[u8; 16], pt: &[u8]) -> Vec<u8> {
    let cipher = Aes256::new(GenericArray::from_slice(key));
    let mut out = pt.to_vec();
    let mut prev: [u8; 16] = *iv;
    for chunk in out.chunks_mut(16) {
        let mut block = [0u8; 16];
        for i in 0..16 {
            block[i] = chunk[i] ^ prev[i];
        }
        let mut ga = GenericArray::clone_from_slice(&block);
        cipher.encrypt_block(&mut ga);
        chunk.copy_from_slice(&ga);
        prev.copy_from_slice(chunk);
    }
    out
}

/// Build a valid DJBF container (raw/uncompressed) and self-verify by decrypting.
pub fn forge_djb(
    plaintext: &[u8],
    generation: u8,
    build: Build,
    mode: Mode,
    version: u16,
) -> DjbResult<Vec<u8>> {
    if generation != 1 && generation != 2 {
        return Err("generation must be 1 or 2".into());
    }
    let ki = keychain(build, generation)
        .ok_or_else(|| format!("no key for build={}, generation={generation}", build.as_str()))?;
    if plaintext.len() > MAX_PLAINTEXT_SIZE {
        return Err("plaintext exceeds safety limit".into());
    }
    let profile = if generation == 2 { PROFILE_V2 } else { PROFILE_V1 };
    if generation == 1 && !(0x0100..=0x01FF).contains(&version) {
        return Err("Gen1 version must be 0x0100..0x01ff".into());
    }
    if generation == 2 && !(0x0200..=0x02FF).contains(&version) {
        return Err("Gen2 version must be 0x0200..0x02ff".into());
    }
    let crc = crc32(plaintext, profile.crc_init);
    let salt = (crc & 0xFF) as u8;
    // pad to AES block
    let pad = (16 - (plaintext.len() % 16)) % 16;
    let mut padded = plaintext.to_vec();
    padded.extend(std::iter::repeat(0u8).take(pad));
    let flags = match mode {
        Mode::Cbc => FLAG_CBC,
        Mode::Ecb => FLAG_ECB,
    };
    let ciphertext = match mode {
        Mode::Cbc => {
            let iv = derive_iv(salt, &ki.iv_base, ki.iv_op);
            aes_cbc_encrypt(&ki.key, &iv, &padded)
        }
        Mode::Ecb => aes_ecb_encrypt(&ki.key, &padded),
    };
    let mut header = Vec::with_capacity(profile.header_size);
    header.extend_from_slice(MAGIC);
    header.extend_from_slice(&version.to_be_bytes());
    header.extend_from_slice(&[0u8, 0u8]);
    header.extend_from_slice(&crc.to_le_bytes());
    header.extend_from_slice(&(plaintext.len() as u64).to_le_bytes());
    header.push(flags);
    if generation == 2 {
        let digest = blake3::hash(plaintext);
        header.extend_from_slice(digest.as_bytes());
    }
    header.extend_from_slice(&[0u8; 16]);
    if header.len() != profile.header_size {
        return Err("internal header size error".into());
    }
    let mut result = header;
    result.extend_from_slice(&ciphertext);
    // self-check: decrypt back and verify FULL
    let recovered = decrypt_djb(&result, build)?;
    if recovered != plaintext {
        return Err("forge round-trip mismatch".into());
    }
    match verify(&result, &recovered)? {
        Verify::Full => Ok(result),
        v => Err(format!("forge integrity check not FULL: {}", v.label())),
    }
}
