#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! SockBoi DJB Unlocker - decrypt, edit and re-bake Cookie Run .djb files.
mod djb;
mod workspace;

use djb::{Build, Mode, Table, Verify};
use eframe::egui;
use egui::{Color32, FontId, Margin, Rounding, Stroke, TextStyle, Vec2};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

const BG: Color32 = Color32::from_rgb(17, 18, 23);
const SURFACE: Color32 = Color32::from_rgb(25, 26, 33);
const SURFACE2: Color32 = Color32::from_rgb(38, 40, 49);
const BORDER: Color32 = Color32::from_rgb(49, 51, 62);
const BORDER2: Color32 = Color32::from_rgb(75, 77, 92);
const TEXT: Color32 = Color32::from_rgb(248, 248, 251);
const MUTED: Color32 = Color32::from_rgb(173, 176, 192);
const ACCENT: Color32 = Color32::from_rgb(255, 95, 96);
const RED: Color32 = Color32::from_rgb(215, 43, 62);
const ACCENT_DIM: Color32 = Color32::from_rgb(94, 40, 51);
const OK: Color32 = Color32::from_rgb(0x34, 0xd3, 0x99); // emerald-400
const WARN: Color32 = Color32::from_rgb(0xf5, 0x9e, 0x0b); // amber-500
const ERR: Color32 = Color32::from_rgb(0xf4, 0x3f, 0x5e); // rose-500

const LOGO_PNG: &[u8] = include_bytes!("../assets/logo256.png");

fn logo_rgba() -> (Vec<u8>, u32, u32) {
    match image::load_from_memory(LOGO_PNG) {
        Ok(img) => {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            (rgba.into_raw(), w, h)
        }
        Err(_) => (vec![0, 0, 0, 0], 1, 1),
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 4 && args[1] == "--selftest" {
        run_selftest(&args[2], &args[3..]);
        std::process::exit(0);
    }
    if args.len() >= 3 && args[1] == "--rtcheck" {
        run_rtcheck(&args[2..]);
        std::process::exit(0);
    }
    if args.len() >= 4 && args[1] == "--baketest" {
        run_baketest(&args[2], &args[3]);
        std::process::exit(0);
    }
    let (rgba, w, h) = logo_rgba();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1060.0, 700.0])
            .with_min_inner_size([820.0, 520.0])
            .with_title("SockBoi DJB Unlocker")
            .with_icon(egui::IconData { rgba, width: w, height: h }),
        ..Default::default()
    };
    eframe::run_native(
        "SockBoi DJB Unlocker",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for path in [
        "C:/Windows/Fonts/leelawui.ttf",
        "C:/Windows/Fonts/tahoma.ttf",
        "C:/Windows/Fonts/segoeui.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("ui".to_owned(), egui::FontData::from_owned(bytes));
            if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                f.insert(0, "ui".to_owned());
            }
            if let Some(f) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                f.push("ui".to_owned());
            }
            break;
        }
    }
    let mut headings = fonts.families[&egui::FontFamily::Proportional].clone();
    for path in ["C:/Windows/Fonts/LeelaUIb.ttf", "C:/Windows/Fonts/tahomabd.ttf"] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("bold".into(), egui::FontData::from_owned(bytes));
            headings.insert(0, "bold".into());
            break;
        }
    }
    fonts.families.insert(egui::FontFamily::Name("heading".into()), headings);
    ctx.set_fonts(fonts);
}

fn apply_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let v = &mut style.visuals;
    v.dark_mode = true;
    v.override_text_color = Some(TEXT);
    v.panel_fill = BG;
    v.window_fill = SURFACE;
    let line = |color| Stroke::new(1_f32, color);
    v.window_stroke = line(BORDER);
    v.extreme_bg_color = Color32::from_rgb(0x0e, 0x0e, 0x12);
    v.faint_bg_color = SURFACE;
    let r = Rounding::same(7.0);
    v.widgets.noninteractive.bg_fill = SURFACE;
    v.widgets.noninteractive.fg_stroke = line(TEXT);
    v.widgets.noninteractive.bg_stroke = line(BORDER);
    v.widgets.noninteractive.rounding = r;
    v.widgets.inactive.weak_bg_fill = SURFACE2;
    v.widgets.inactive.bg_fill = SURFACE2;
    v.widgets.inactive.fg_stroke = line(TEXT);
    v.widgets.inactive.bg_stroke = line(BORDER);
    v.widgets.inactive.rounding = r;
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x30, 0x30, 0x37);
    v.widgets.hovered.bg_fill = Color32::from_rgb(0x30, 0x30, 0x37);
    v.widgets.hovered.fg_stroke = line(TEXT);
    v.widgets.hovered.bg_stroke = line(BORDER2);
    v.widgets.hovered.rounding = r;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.bg_fill = ACCENT_DIM;
    v.widgets.active.fg_stroke = line(TEXT);
    v.widgets.active.bg_stroke = line(ACCENT);
    v.widgets.active.rounding = r;
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = line(ACCENT);
    v.hyperlink_color = ACCENT;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.interact_size.y = 32.0;
    style.spacing.menu_margin = Margin::same(8.0);
    style.text_styles = [
        (TextStyle::Heading, FontId::new(21.0, egui::FontFamily::Name("heading".into()))),
        (TextStyle::Body, FontId::new(16.0, egui::FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, egui::FontFamily::Monospace)),
        (TextStyle::Button, FontId::new(16.0, egui::FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(12.0, egui::FontFamily::Proportional)),
    ]
    .into();
    ctx.set_style(style);
}

// ------------------------------------------------------------------- i18n
#[derive(Clone, Copy, PartialEq)]
enum Lang {
    Th,
    En,
}
fn tr(l: Lang, th: &'static str, en: &'static str) -> &'static str {
    match l {
        Lang::Th => th,
        Lang::En => en,
    }
}

// ------------------------------------------------------------------- model
#[derive(Clone, Copy, PartialEq)]
enum EntryState {
    Pending,
    Working,
    Done,
    Failed,
}

struct Outcome {
    ok: bool,
    generation: u8,
    version: u16,
    mode: Mode,
    build: Build,
    verify: Verify,
    plaintext_size: usize,
    table: Option<Table>,
    header_line: String,
    detail: String,
    outputs: Vec<String>,
}

struct Entry {
    path: PathBuf,
    name: String,
    state: EntryState,
    outcome: Option<Outcome>,
    edited: bool,
    bake_status: Option<(bool, String)>,
}

enum Msg {
    Working(usize),
    Done(usize, Box<Outcome>),
    Finished { ok: usize, fail: usize },
}

struct App {
    files: Vec<Entry>,
    build: Build,
    lang: Lang,
    out_dir: Option<PathBuf>,
    export_bin: bool,
    export_json: bool,
    selected: Option<usize>,
    search: String,
    rx: Option<Receiver<Msg>>,
    running: bool,
    status: Option<(usize, usize)>,
    logo: Option<egui::TextureHandle>,
}

impl Default for App {
    fn default() -> Self {
        App {
            files: Vec::new(),
            build: Build::Kakao,
            lang: Lang::Th,
            out_dir: None,
            export_bin: true,
            export_json: true,
            selected: None,
            search: String::new(),
            rx: None,
            running: false,
            status: None,
            logo: None,
        }
    }
}

impl App {
    fn add_path(&mut self, p: PathBuf) {
        if p.is_dir() {
            if let Ok(rd) = std::fs::read_dir(&p) {
                let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
                entries.sort();
                for ep in entries {
                    if ep.extension().map(|x| x.eq_ignore_ascii_case("djb")).unwrap_or(false) {
                        self.push_file(ep);
                    }
                }
            }
        } else if p.is_file() {
            self.push_file(p);
        }
    }
    fn push_file(&mut self, p: PathBuf) {
        if self.files.iter().any(|f| f.path == p) {
            return;
        }
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.files.push(Entry {
            path: p,
            name,
            state: EntryState::Pending,
            outcome: None,
            edited: false,
            bake_status: None,
        });
        self.status = None;
    }

    fn start_decrypt(&mut self) {
        if self.running || self.out_dir.is_none() || self.files.is_empty() {
            return;
        }
        let out_dir = self.out_dir.clone().unwrap();
        for f in &mut self.files {
            f.state = EntryState::Pending;
            f.outcome = None;
            f.edited = false;
            f.bake_status = None;
        }
        let jobs: Vec<(usize, PathBuf)> =
            self.files.iter().enumerate().map(|(i, f)| (i, f.path.clone())).collect();
        let (build, eb, ej) = (self.build, self.export_bin, self.export_json);
        let (tx, rx): (Sender<Msg>, Receiver<Msg>) = std::sync::mpsc::channel();
        self.rx = Some(rx);
        self.running = true;
        std::thread::spawn(move || {
            let (mut ok, mut fail) = (0, 0);
            for (idx, path) in jobs {
                let _ = tx.send(Msg::Working(idx));
                let o = process_one(&path, build, &out_dir, eb, ej);
                if o.ok {
                    ok += 1;
                } else {
                    fail += 1;
                }
                let _ = tx.send(Msg::Done(idx, Box::new(o)));
            }
            let _ = tx.send(Msg::Finished { ok, fail });
        });
    }

    fn drain(&mut self, ctx: &egui::Context) {
        let mut done: Option<(usize, usize)> = None;
        if let Some(rx) = &self.rx {
            while let Ok(m) = rx.try_recv() {
                match m {
                    Msg::Working(i) => {
                        if let Some(f) = self.files.get_mut(i) {
                            f.state = EntryState::Working;
                        }
                    }
                    Msg::Done(i, o) => {
                        if let Some(f) = self.files.get_mut(i) {
                            f.state = if o.ok { EntryState::Done } else { EntryState::Failed };
                            f.outcome = Some(*o);
                        }
                    }
                    Msg::Finished { ok, fail } => done = Some((ok, fail)),
                }
            }
            ctx.request_repaint();
        }
        if let Some((ok, fail)) = done {
            self.running = false;
            self.rx = None;
            self.status = Some((ok, fail));
        }
    }

    fn bake(&mut self, idx: usize) {
        let out_dir = match &self.out_dir {
            Some(d) => d.clone(),
            None => return,
        };
        let entry = match self.files.get_mut(idx) {
            Some(e) => e,
            None => return,
        };
        let o = match &entry.outcome {
            Some(o) if o.table.is_some() => o,
            _ => return,
        };
        let table = o.table.as_ref().unwrap();
        let plaintext = djb::serialize_table(table);
        match djb::forge_djb(&plaintext, o.generation, o.build, o.mode, o.version) {
            Ok(bytes) => {
                let stem = entry
                    .path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "output".into());
                let p = out_dir.join(format!("{stem}_modded.djb"));
                match std::fs::write(&p, &bytes) {
                    Ok(_) => {
                        entry.edited = false;
                        entry.bake_status = Some((true, p.to_string_lossy().into_owned()));
                    }
                    Err(e) => entry.bake_status = Some((false, format!("write error: {e}"))),
                }
            }
            Err(e) => entry.bake_status = Some((false, e)),
        }
    }
}

fn process_one(path: &PathBuf, build: Build, out_dir: &PathBuf, eb: bool, ej: bool) -> Outcome {
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => return fail_outcome(format!("read error: {e}")),
    };
    let header = match djb::parse_header(&data) {
        Ok(h) => h,
        Err(e) => return fail_outcome(format!("bad header: {e}")),
    };
    let header_line = format!(
        "v0x{:04x} · gen{} · {} · {}{} · {} bytes",
        header.version,
        header.generation,
        header.mode_str(),
        if header.uses_fastlz() { "FastLZ · " } else { "" },
        if header.blake3.is_some() { "BLAKE3" } else { "CRC32" },
        header.size
    );
    let (gen, version, mode) = (header.generation, header.version, Mode::from_header(&header));
    let plaintext = match djb::decrypt_djb(&data, build) {
        Ok(p) => p,
        Err(e) => {
            let mut o = fail_outcome(format!("decrypt failed: {e}"));
            o.header_line = header_line;
            return o;
        }
    };
    let verify = djb::verify(&data, &plaintext).unwrap_or(Verify::NotChecked);
    let table = djb::parse_table(&plaintext, Some(version)).ok();

    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "output".into());
    let mut outputs = Vec::new();
    let mut detail = String::new();
    if std::fs::create_dir_all(out_dir).is_err() {
        return fail_outcome("cannot create output folder".into());
    }
    if eb {
        let p = out_dir.join(format!("{stem}.bin"));
        match std::fs::write(&p, &plaintext) {
            Ok(_) => outputs.push(p.to_string_lossy().into_owned()),
            Err(e) => detail.push_str(&format!(".bin write error: {e}; ")),
        }
    }
    if ej {
        match &table {
            Some(t) => {
                let recs = djb::table_to_records(t);
                match serde_json::to_string_pretty(&recs) {
                    Ok(js) => {
                        let p = out_dir.join(format!("{stem}.json"));
                        match std::fs::write(&p, js) {
                            Ok(_) => outputs.push(p.to_string_lossy().into_owned()),
                            Err(e) => detail.push_str(&format!(".json write error: {e}; ")),
                        }
                    }
                    Err(e) => detail.push_str(&format!("json encode error: {e}; ")),
                }
            }
            None => detail.push_str("not a record table (skipped json); "),
        }
    }
    Outcome {
        ok: true,
        generation: gen,
        version,
        mode,
        build,
        verify,
        plaintext_size: plaintext.len(),
        table,
        header_line,
        detail,
        outputs,
    }
}

fn fail_outcome(detail: String) -> Outcome {
    Outcome {
        ok: false,
        generation: 0,
        version: 0,
        mode: Mode::Cbc,
        build: Build::Kakao,
        verify: Verify::NotChecked,
        plaintext_size: 0,
        table: None,
        header_line: String::new(),
        detail,
        outputs: Vec::new(),
    }
}

// ------------------------------------------------------------------- headless
fn run_selftest(out_dir: &str, files: &[String]) {
    let out = PathBuf::from(out_dir);
    let _ = std::fs::create_dir_all(&out);
    for f in files {
        let p = PathBuf::from(f);
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let o = process_one(&p, Build::Kakao, &out, true, true);
        let nrec = o.table.as_ref().map(|t| t.rows.len()).unwrap_or(0);
        println!(
            "{name}\tok={}\tsize={}\tverify={}\tnrecords={}\t{}",
            o.ok, o.plaintext_size, o.verify.label(), nrec, if o.ok { "" } else { &o.detail }
        );
    }
}

fn run_rtcheck(files: &[String]) {
    let (mut pass, mut fail) = (0, 0);
    for f in files {
        let p = PathBuf::from(f);
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let data = match std::fs::read(&p) {
            Ok(d) => d,
            Err(e) => {
                println!("{name}\tREAD_FAIL\t{e}");
                fail += 1;
                continue;
            }
        };
        let h = match djb::parse_header(&data) {
            Ok(h) => h,
            Err(e) => {
                println!("{name}\tHDR_FAIL\t{e}");
                fail += 1;
                continue;
            }
        };
        let pt = match djb::decrypt_djb(&data, Build::Kakao) {
            Ok(p) => p,
            Err(e) => {
                println!("{name}\tDEC_FAIL\t{e}");
                fail += 1;
                continue;
            }
        };
        let table = match djb::parse_table(&pt, Some(h.version)) {
            Ok(t) => t,
            Err(e) => {
                println!("{name}\tPARSE_FAIL\t{e}");
                fail += 1;
                continue;
            }
        };
        let re = djb::serialize_table(&table);
        let reser_ok = re == pt;
        let forge = djb::forge_djb(&pt, h.generation, Build::Kakao, Mode::from_header(&h), h.version);
        let forge_ok = forge.map(|b| djb::decrypt_djb(&b, Build::Kakao).map(|r| r == pt).unwrap_or(false)).unwrap_or(false);
        if reser_ok && forge_ok {
            pass += 1;
        } else {
            fail += 1;
            println!("{name}\tFAIL\treserialize={reser_ok}\tforge={forge_ok}");
        }
    }
    println!("rtcheck: PASS={pass} FAIL={fail}");
}

fn run_baketest(file: &str, out_dir: &str) {
    let p = PathBuf::from(file);
    let data = std::fs::read(&p).expect("read");
    let h = djb::parse_header(&data).expect("header");
    let pt = djb::decrypt_djb(&data, Build::Kakao).expect("decrypt");
    let mut table = djb::parse_table(&pt, Some(h.version)).expect("parse");
    // edit: set first cell of first row to a marker
    let marker = "7777777".to_string();
    let (rk, ck) = {
        let row = &mut table.rows[0];
        let (ck, cv) = &mut row.cells[0];
        *cv = marker.clone();
        (row.key.clone(), ck.clone())
    };
    let newpt = djb::serialize_table(&table);
    let bytes = djb::forge_djb(&newpt, h.generation, Build::Kakao, Mode::from_header(&h), h.version).expect("forge");
    let out = PathBuf::from(out_dir);
    let _ = std::fs::create_dir_all(&out);
    let dst = out.join("baketest_modded.djb");
    std::fs::write(&dst, &bytes).expect("write");
    // reload the baked file fresh
    let rdata = std::fs::read(&dst).expect("reread");
    let rpt = djb::decrypt_djb(&rdata, Build::Kakao).expect("redecrypt");
    let v = djb::verify(&rdata, &rpt).expect("verify");
    let rtable = djb::parse_table(&rpt, Some(djb::parse_header(&rdata).unwrap().version)).expect("reparse");
    let got = rtable
        .rows
        .iter()
        .find(|r| r.key == rk || r.cells.iter().any(|(k, val)| k == &ck && val == &marker))
        .and_then(|r| r.cells.iter().find(|(k, _)| k == &ck))
        .map(|(_, val)| val.clone())
        .unwrap_or_default();
    println!("baketest file={}", p.file_name().unwrap().to_string_lossy());
    println!("  edited {rk}.{ck} -> {marker}");
    println!("  reload verify = {}", v.label());
    println!("  reload value  = {got}  ({})", if got == marker { "MATCH" } else { "MISMATCH" });
    println!("  baked .djb size = {} bytes (orig {} bytes)", bytes.len(), data.len());
}

// ------------------------------------------------------------------- ui helpers
fn section_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(SURFACE)
        .stroke(Stroke::new(1_f32, BORDER))
        .rounding(Rounding::same(9.0))
        .inner_margin(Margin::same(10.0))
}

fn dot(ui: &mut egui::Ui, color: Color32) {
    ui.label(egui::RichText::new("\u{25cf}").color(color).size(11.0));
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dropped: Vec<PathBuf> =
            ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if !self.running {
            for p in dropped {
                self.add_path(p);
            }
        }
        self.drain(ctx);

        self.workspace(ctx);
    }
}

impl App {
    fn detail_view(&mut self, ui: &mut egui::Ui, lang: Lang, idx: usize) {
        // header block (immutable reads)
        let (name, path_str) = {
            let e = &self.files[idx];
            (e.name.clone(), e.path.to_string_lossy().into_owned())
        };
        ui.add(egui::Label::new(egui::RichText::new(&name).color(TEXT).heading()).truncate()).on_hover_text(&name);
        ui.add(egui::Label::new(egui::RichText::new(&path_str).color(MUTED).small()).truncate()).on_hover_text(path_str);
        ui.add_space(8.0);

        let has_outcome = self.files[idx].outcome.is_some();
        if !has_outcome {
            ui.label(egui::RichText::new(tr(lang, "ยังไม่ได้ถอดรหัส — กด ‘ถอดรหัสทั้งหมด’", "Not decrypted yet — press ‘Decrypt all’")).color(MUTED));
            return;
        }

        // info card
        let (header_line, verify, psize, detail, outputs, is_ok, has_table) = {
            let o = self.files[idx].outcome.as_ref().unwrap();
            (
                o.header_line.clone(),
                o.verify,
                o.plaintext_size,
                o.detail.clone(),
                o.outputs.clone(),
                o.ok,
                o.table.is_some(),
            )
        };

        section_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !header_line.is_empty() {
                ui.label(egui::RichText::new(header_line).color(TEXT).monospace());
            }
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(tr(lang, "ผลตรวจสอบ", "verify")).color(MUTED));
                let (txt, col) = match verify {
                    Verify::Full => ("FULL", OK),
                    Verify::Partial => ("PARTIAL", WARN),
                    Verify::Failed => ("FAILED", ERR),
                    Verify::NotChecked => ("-", MUTED),
                };
                dot(ui, col);
                ui.label(egui::RichText::new(txt).color(col).strong());
                ui.separator();
                ui.label(egui::RichText::new(format!("{} {} bytes", tr(lang, "ขนาด", "size"), psize)).color(MUTED));
            });
            if !is_ok || !detail.is_empty() {
                ui.label(egui::RichText::new(detail).color(if is_ok { MUTED } else { ERR }));
            }
            if !outputs.is_empty() {
                ui.collapsing(tr(lang, "ไฟล์ที่เขียนออก", "written files"), |ui| {
                    for p in &outputs {
                        ui.label(egui::RichText::new(p).color(MUTED).monospace().small());
                    }
                });
            }
        });

        if !has_table {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(tr(lang, "ไฟล์นี้ไม่ใช่ตารางเรคคอร์ด (แก้ไขไม่ได้)", "Not a record table (not editable)")).color(MUTED));
            return;
        }

        ui.add_space(10.0);

        // editor toolbar
        let edited = self.files[idx].edited;
        let bake_status = self.files[idx].bake_status.clone();
        let mut do_bake = false;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr(lang, "แก้ไขตาราง", "Edit table")).size(17.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let bbtn = egui::Button::new(egui::RichText::new(tr(lang, "แพ็กกลับเป็น .djb", "Bake to .djb")).color(TEXT).strong()).fill(RED);
                if ui.add_enabled(self.out_dir.is_some(), bbtn).clicked() {
                    do_bake = true;
                }
                if edited {
                    ui.label(egui::RichText::new(tr(lang, "แก้ไขแล้ว", "edited")).color(WARN).small());
                    dot(ui, WARN);
                }
            });
        });
        if let Some((ok, msg)) = &bake_status {
            ui.horizontal(|ui| {
                dot(ui, if *ok { OK } else { ERR });
                ui.label(
                    egui::RichText::new(if *ok {
                        format!("{} {}", tr(lang, "แพ็กสำเร็จ →", "baked →"), msg)
                    } else {
                        format!("{} {}", tr(lang, "แพ็กล้มเหลว:", "bake failed:"), msg)
                    })
                    .color(if *ok { OK } else { ERR })
                    .small()
                    .monospace(),
                );
            });
        }
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(tr(lang, "ค้นหา", "search")).color(MUTED).small());
            ui.add(egui::TextEdit::singleline(&mut self.search).desired_width((ui.available_width()-135.).clamp(100.,300.)).hint_text(tr(lang, "ชื่อหรือค่า…", "name or value…")));
            let n = self.files[idx].outcome.as_ref().and_then(|o| o.table.as_ref()).map(|t| t.rows.len()).unwrap_or(0);
            ui.label(egui::RichText::new(format!("{} {}", tr(lang, "เรคคอร์ด", "records"), n)).color(MUTED).small());
        });
        ui.add_space(4.0);

        // editable grid
        let q = self.search.to_lowercase();
        let mut changed = false;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let table = match self.files[idx].outcome.as_mut().and_then(|o| o.table.as_mut()) {
                Some(t) => t,
                None => return,
            };
            let mut shown = 0usize;
            for row in table.rows.iter_mut() {
                let hay = {
                    let mut s = row.key.to_lowercase();
                    for (k, v) in &row.cells {
                        s.push(' ');
                        s.push_str(&k.to_lowercase());
                        s.push(' ');
                        s.push_str(&v.to_lowercase());
                    }
                    s
                };
                if !q.is_empty() && !hay.contains(&q) {
                    continue;
                }
                shown += 1;
                if shown > 300 {
                    ui.label(egui::RichText::new(tr(lang, "… แสดง 300 รายการแรก (ใช้ช่องค้นหากรอง)", "… showing first 300 (use search)")).color(MUTED).small());
                    break;
                }
                egui::CollapsingHeader::new(egui::RichText::new(&row.key).color(TEXT).strong())
                    .id_salt(format!("r{idx}_{shown}"))
                    .show(ui, |ui| {
                        egui::Grid::new(format!("g{idx}_{shown}")).num_columns(2).striped(true).spacing(Vec2::new(10.0, 4.0)).show(ui, |ui| {
                            for (k, v) in row.cells.iter_mut() {
                                ui.label(egui::RichText::new(k.as_str()).color(MUTED));
                                let resp = ui.add(egui::TextEdit::singleline(v).desired_width(f32::INFINITY));
                                if resp.changed() {
                                    changed = true;
                                }
                                ui.end_row();
                            }
                        });
                    });
            }
        });
        if changed {
            self.files[idx].edited = true;
            self.files[idx].bake_status = None;
        }
        if do_bake {
            self.bake(idx);
        }
    }
}
