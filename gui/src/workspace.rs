//! Desktop shell. The queue and inspector share one workspace.
use super::*;
use egui::{pos2, vec2, Align2, Painter, Pos2, Rect, Sense, Shape, Ui};

const PANEL: Color32 = Color32::from_rgb(29, 30, 38);

fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("heading".into()))
}

#[derive(Clone, Copy)]
enum Icon {
    Folder,
    Add,
    Files,
    Settings,
    Unlock,
    World,
    Arrow,
    Table,
    Binary,
}

fn icon(p: &Painter, center: Pos2, kind: Icon, color: Color32) {
    let s = Stroke::new(1.65_f32, color);
    let at = |x: f32, y: f32| center + vec2(x, y);
    let line = |points: &[(i8, i8)]| {
        p.add(Shape::line(
            points
                .iter()
                .map(|&(x, y)| at(x as f32, y as f32))
                .collect(),
            s,
        ));
    };
    let rect = |x, y, w, h| p.rect_stroke(Rect::from_min_size(at(x, y), vec2(w, h)), 2.0, s);
    match kind {
        Icon::Folder => {
            line(&[(-9, 6), (-9, -7), (-3, -7), (0, -4), (8, -4), (8, -1)]);
            line(&[(-9, 6), (-6, -1), (10, -1), (7, 7), (-9, 7), (-9, 6)]);
        }
        Icon::Add => {
            line(&[(-8, -8), (0, -8), (5, -3), (5, 0)]);
            line(&[(-8, -8), (-8, 8), (0, 8)]);
            line(&[(0, -8), (0, -3), (5, -3)]);
            line(&[(2, 5), (10, 5)]);
            line(&[(6, 1), (6, 9)]);
        }
        Icon::Files => {
            rect(-5., -9., 12., 14.);
            line(&[(-9, -5), (-9, 9), (3, 9)]);
            line(&[(-2, -4), (4, -4)]);
            line(&[(-2, 0), (2, 0)]);
        }
        Icon::Settings => {
            for (x, y) in [(-3, -6), (4, 0), (-2, 6)] {
                line(&[(-9, y), (x - 2, y)]);
                line(&[(x + 2, y), (9, y)]);
                p.circle_stroke(at(x as f32, y as f32), 2.0, s);
            }
        }
        Icon::Unlock => {
            rect(-7., -1., 14., 10.);
            line(&[(-4, -1), (-4, -6), (-2, -9), (2, -9), (4, -6)]);
            line(&[(0, 3), (0, 5)]);
        }
        Icon::World => {
            p.circle_stroke(center, 8.5, s);
            p.add(Shape::ellipse_stroke(center, vec2(3.5, 8.5), s));
            line(&[(-8, 0), (8, 0)]);
        }
        Icon::Arrow => line(&[(-2, -5), (3, 0), (-2, 5)]),
        Icon::Table => {
            rect(-8., -7., 16., 14.);
            line(&[(-8, -2), (8, -2)]);
            line(&[(-2, -2), (-2, 7)]);
        }
        Icon::Binary => {
            line(&[(-4, -5), (-9, 0), (-4, 5)]);
            line(&[(4, -5), (9, 0), (4, 5)]);
            line(&[(-1, 7), (1, -7)]);
        }
    }
}

fn hit(ui: &mut Ui, rect: Rect, key: &str, label: &str, active: bool) -> egui::Response {
    let mut r = ui.interact(
        rect,
        ui.id().with(key),
        if active {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, active, label));
    if active {
        r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
        if r.has_focus() {
            ui.painter()
                .rect_stroke(rect.expand(2.), 9., Stroke::new(1.5_f32, ACCENT));
        }
    }
    r
}

fn action(ui: &mut Ui, area: Rect, label: &str, glyph: Icon, primary: bool, enabled: bool) -> bool {
    let r = hit(ui, area, label, label, enabled);
    let bg = match (enabled, primary, r.hovered()) {
        (false, _, _) => SURFACE2,
        (_, true, true) => Color32::from_rgb(237, 56, 71),
        (_, true, false) => RED,
        (_, false, true) => BORDER,
        _ => SURFACE2,
    };
    let fg = if enabled { TEXT } else { MUTED };
    let p = ui.painter();
    p.rect_filled(area, 9., bg);
    if !primary {
        p.rect_stroke(area, 9., Stroke::new(1_f32, BORDER2));
    }
    let text = p.layout_no_wrap(label.to_owned(), bold(16.), fg);
    let x = area.center().x - (text.size().x + 29.) / 2.;
    let y = area.center().y
        + if r.is_pointer_button_down_on() {
            1.
        } else {
            0.
        };
    icon(p, pos2(x + 10., y), glyph, fg);
    p.galley(pos2(x + 29., y - text.size().y / 2.), text, fg);
    enabled && r.clicked()
}

fn segments(ui: &mut Ui, area: Rect, labels: [&str; 2], mut selected: usize) -> usize {
    ui.painter().rect(area, 9., BG, Stroke::new(1_f32, BORDER));
    let inside = area.shrink(4.);
    let width = inside.width() / 2.;
    for (i, label) in labels.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            inside.min + vec2(width * i as f32, 0.),
            vec2(width, inside.height()),
        );
        let r = hit(ui, rect, label, label, true);
        if r.clicked() {
            selected = i;
        }
        if selected == i || r.hovered() {
            ui.painter()
                .rect_filled(rect, 6., if selected == i { BORDER } else { PANEL });
        }
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            bold(15.),
            if selected == i { TEXT } else { MUTED },
        );
    }
    selected
}

fn switch(ui: &mut Ui, area: Rect, label: &str, glyph: Icon, state: &mut bool) {
    let r = hit(ui, area, label, label, true);
    if r.clicked() {
        *state = !*state;
    }
    let p = ui.painter();
    let y = area.center().y;
    if r.hovered() {
        p.rect_filled(area, 7., SURFACE2);
    }
    icon(p, pos2(area.left() + 12., y), glyph, MUTED);
    p.text(
        pos2(area.left() + 33., y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(16.),
        TEXT,
    );
    let center = pos2(area.right() - 22., y);
    p.rect_filled(
        Rect::from_center_size(center, vec2(38., 22.)),
        11.,
        if *state { RED } else { BORDER2 },
    );
    p.circle_filled(center + vec2(if *state { 8. } else { -8. }, 0.), 8., TEXT);
}

// Echo the angled speed marks along the lower edge of the supplied wordmark.
fn masthead(ui: &mut Ui, area: Rect, logo: &egui::TextureHandle, lang: &mut Lang) {
    let p = ui.painter_at(area);
    p.rect_filled(area, 0., Color32::from_rgb(21, 21, 28));
    let h = area.height();
    let origin = area.left_top();
    let start = 3. * h + 65.;
    let end = area.width() - 205.;
    for y in 1..(h / 8.) as i32 {
        for x in (start as i32..end as i32).step_by(8) {
            let t = ((x as f32 - start) / (end - start)).clamp(0., 1.);
            p.circle_filled(
                origin + vec2(x as f32 - y as f32 * 2., y as f32 * 8.),
                1.,
                Color32::from_white_alpha((9. + 18. * (1. - t)) as u8),
            );
        }
    }
    for (x, w, a) in [
        (0., 11., 85),
        (19., 12., 55),
        (39., 40., 32),
        (88., 100., 15),
    ] {
        let b = origin + vec2(start - 12. + x, h);
        let d = vec2(h * 0.62, -h);
        let v = vec2(w, 0.);
        p.add(Shape::convex_polygon(
            vec![b, b + d, b + d + v, b + v],
            Color32::from_rgba_unmultiplied(242, 39, 60, a),
            Stroke::NONE,
        ));
    }
    let size = h - 10.;
    p.image(
        logo.id(),
        Rect::from_min_size(origin + vec2(20., 5.), vec2(size * 3., size)),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
    let right = area.right_center();
    icon(&p, right - vec2(166., 0.), Icon::World, MUTED);
    let toggle = Rect::from_center_size(right - vec2(84., 0.), vec2(116., 38.));
    *lang = if segments(ui, toggle, ["ไทย", "EN"], (*lang == Lang::En) as usize) == 0 {
        Lang::Th
    } else {
        Lang::En
    };
}

// A folded sheet behind an open folder, drawn in points so it scales with DPI.
fn folder_art(p: &Painter, center: Pos2, scale: f32) {
    let xy = |x: f32, y: f32| center + vec2(x, y) * scale;
    let poly = |points: &[(i16, i16)], color| {
        p.add(Shape::convex_polygon(
            points
                .iter()
                .map(|&(x, y)| xy(x as f32, y as f32))
                .collect(),
            color,
            Stroke::NONE,
        ));
    };
    for (r, a) in [(76., 5), (62., 7), (52., 9)] {
        p.circle_filled(
            center,
            r * scale,
            Color32::from_rgba_unmultiplied(255, 73, 89, a),
        );
    }
    p.add(Shape::ellipse_filled(
        xy(0., 41.),
        vec2(65., 6.) * scale,
        Color32::from_black_alpha(70),
    ));
    let dark = Color32::from_rgb(164, 36, 53);
    p.rect_filled(
        Rect::from_min_max(xy(-52., -27.), xy(45., 39.)),
        7. * scale,
        dark,
    );
    p.rect_filled(
        Rect::from_min_max(xy(-52., -37.), xy(-14., 0.)),
        7. * scale,
        dark,
    );
    poly(&[(-21, -37), (-16, -37), (-4, -26), (-21, -26)], dark);
    poly(
        &[(-31, -42), (15, -49), (32, -36), (40, 15), (-22, 20)],
        Color32::from_rgb(236, 230, 225),
    );
    poly(
        &[(15, -49), (32, -36), (17, -34)],
        Color32::from_rgb(185, 169, 174),
    );
    for (y, x) in [(-26., 9.), (-17., 22.)] {
        p.line_segment(
            [xy(-18., y), xy(x, y - 4.)],
            Stroke::new(3. * scale, Color32::from_rgb(151, 141, 150)),
        );
    }
    poly(
        &[
            (-50, 36),
            (-41, -3),
            (-36, -7),
            (56, -7),
            (60, -3),
            (49, 35),
            (44, 40),
            (-46, 40),
        ],
        RED,
    );
    poly(
        &[
            (-50, 36),
            (-41, -3),
            (-36, -7),
            (56, -7),
            (60, -3),
            (58, 3),
            (-48, 37),
        ],
        Color32::from_rgb(243, 62, 77),
    );
    p.line_segment(
        [xy(-36., -6.), xy(55., -6.)],
        Stroke::new(2. * scale, ACCENT),
    );
    p.text(
        xy(5., 16.),
        Align2::CENTER_CENTER,
        ".djb",
        bold(19. * scale),
        TEXT,
    );
    for (x, y, sz) in [(61., -30., 7.), (-66., 9., 5.), (-47., -53., 3.5)] {
        for a in [vec2(0., 1.), vec2(1., 0.)] {
            p.line_segment(
                [xy(x, y) - a * sz * scale, xy(x, y) + a * sz * scale],
                Stroke::new(2. * scale, ACCENT),
            );
        }
    }
}

impl App {
    pub(super) fn workspace(&mut self, ctx: &egui::Context) {
        let compact = ctx.screen_rect().height() < 625.;
        let head = if compact { 70. } else { 98. };
        // Downsample at the actual display scale; bilinear sampling alone aliases the wordmark.
        let pixels = ((head - 10.) * ctx.pixels_per_point())
            .round()
            .clamp(1., 440.) as u32;
        if self.logo.as_ref().map(|t| t.size()[1]) != Some(pixels as usize) {
            let rgba = image::load_from_memory(include_bytes!("../assets/banner.png"))
                .expect("embedded banner")
                .to_rgba8();
            let rgba = image::imageops::resize(
                &rgba,
                pixels * 3,
                pixels,
                image::imageops::FilterType::Lanczos3,
            );
            let img = egui::ColorImage::from_rgba_unmultiplied(
                [rgba.width() as usize, rgba.height() as usize],
                &rgba,
            );
            self.logo = Some(ctx.load_texture("logo", img, egui::TextureOptions::LINEAR));
        }
        egui::TopBottomPanel::top("masthead")
            .exact_height(head)
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let area = ui.max_rect();
                masthead(ui, area, self.logo.as_ref().unwrap(), &mut self.lang);
            });
        let lang = self.lang;
        egui::TopBottomPanel::bottom("status")
            .exact_height(36.)
            .frame(egui::Frame::none().fill(SURFACE))
            .show(ctx, |ui| {
                let r = ui.max_rect();
                let p = ui.painter();
                let (text, color) = if self.running {
                    let count = self
                        .files
                        .iter()
                        .filter(|f| matches!(f.state, EntryState::Done | EntryState::Failed))
                        .count();
                    let bar = vec2(
                        r.width() * count as f32 / self.files.len().max(1) as f32,
                        0.,
                    );
                    p.line_segment([r.min, r.min + bar], Stroke::new(3_f32, ACCENT));
                    (
                        format!(
                            "{}  {count}/{}",
                            tr(lang, "กำลังถอดรหัส", "Decrypting"),
                            self.files.len()
                        ),
                        WARN,
                    )
                } else if let Some((ok, fail)) = self.status {
                    (
                        format!(
                            "{} {ok}    {} {fail}",
                            tr(lang, "สำเร็จ", "Completed"),
                            tr(lang, "ล้มเหลว", "Failed")
                        ),
                        if fail == 0 { OK } else { ERR },
                    )
                } else {
                    (tr(lang, "พร้อมใช้งาน", "Ready").into(), OK)
                };
                p.circle_filled(r.left_center() + vec2(28., 0.), 4., color);
                p.text(
                    r.left_center() + vec2(41., 0.),
                    Align2::LEFT_CENTER,
                    text,
                    FontId::proportional(14.),
                    MUTED,
                );
                p.text(
                    r.right_center() - vec2(26., 0.),
                    Align2::RIGHT_CENTER,
                    format!(
                        "{}  {}",
                        tr(lang, "ไฟล์ในรายการ", "Files in queue"),
                        self.files.len()
                    ),
                    FontId::proportional(14.),
                    MUTED,
                );
            });
        let width = (ctx.screen_rect().width() * 0.32).clamp(298., 388.);
        egui::SidePanel::right("options")
            .resizable(false)
            .exact_width(width)
            .frame(egui::Frame::none().fill(SURFACE))
            .show(ctx, |ui| {
                ui.add_enabled_ui(!self.running, |ui| self.options(ui, compact));
            });
        let pad = if compact { 18. } else { 28. };
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG).inner_margin(Margin::same(pad)))
            .show(ctx, |ui| {
                if let Some(index) = self.selected.filter(|i| *i < self.files.len()) {
                    if ui
                        .button(tr(lang, "กลับไปที่รายการไฟล์", "Back to files"))
                        .clicked()
                    {
                        self.selected = None;
                        self.search.clear();
                        return;
                    }
                    self.detail_view(ui, lang, index);
                } else {
                    self.queue(ui);
                }
            });
    }

    fn options(&mut self, ui: &mut Ui, compact: bool) {
        let l = self.lang;
        let bounds = ui.max_rect().shrink2(if compact {
            vec2(20., 14.)
        } else {
            vec2(25., 28.)
        });
        let w = bounds.width();
        let strip = |y: f32, h: f32| Rect::from_min_size(bounds.min + vec2(0., y), vec2(w, h));
        let h = if compact { 36. } else { 44. };
        let gap = ((bounds.height() - 6. * h - 101.) / 4.).clamp(7., 32.);
        let title = strip(0., 30.).left_center();
        icon(ui.painter(), title + vec2(10., 0.), Icon::Settings, ACCENT);
        ui.painter().text(
            title + vec2(32., 0.),
            Align2::LEFT_CENTER,
            tr(l, "ตั้งค่าการส่งออก", "Export settings"),
            bold(21.),
            TEXT,
        );
        let mut y = 30. + gap;
        let caption = |y, text| {
            ui.painter().text(
                strip(y, 22.).left_center(),
                Align2::LEFT_CENTER,
                text,
                bold(15.),
                MUTED,
            );
        };
        caption(y, tr(l, "เวอร์ชันเกม", "Game build"));
        y += 28.;
        let version = segments(
            ui,
            strip(y, h),
            ["Kakao/Classic", "QQ"],
            (self.build == Build::Qq) as usize,
        );
        self.build = if version == 0 {
            Build::Kakao
        } else {
            Build::Qq
        };
        y += h + gap;
        ui.painter().text(
            strip(y, 22.).left_center(),
            Align2::LEFT_CENTER,
            tr(l, "รูปแบบไฟล์", "File formats"),
            bold(15.),
            MUTED,
        );
        y += 24.;
        switch(
            ui,
            strip(y, h),
            tr(l, "ข้อมูลดิบ (.bin)", "Raw data (.bin)"),
            Icon::Binary,
            &mut self.export_bin,
        );
        y += h;
        switch(
            ui,
            strip(y, h),
            tr(l, "ตาราง (.json)", "Table (.json)"),
            Icon::Table,
            &mut self.export_json,
        );
        y += h + gap;
        ui.painter().text(
            strip(y, 22.).left_center(),
            Align2::LEFT_CENTER,
            tr(l, "โฟลเดอร์ปลายทาง", "Output folder"),
            bold(15.),
            MUTED,
        );
        y += 28.;
        let dest = strip(y, h);
        let label = self
            .out_dir
            .as_ref()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_else(|| tr(l, "เลือกโฟลเดอร์", "Choose folder").into());
        let r = hit(ui, dest, "destination", &label, true).on_hover_text(&label);
        let p = ui.painter();
        p.rect(
            dest,
            8.,
            BG,
            Stroke::new(1_f32, if r.hovered() { ACCENT } else { BORDER2 }),
        );
        icon(p, dest.left_center() + vec2(22., 0.), Icon::Folder, MUTED);
        icon(p, dest.right_center() - vec2(17., 0.), Icon::Arrow, MUTED);
        let mut job =
            egui::text::LayoutJob::simple_singleline(label, FontId::proportional(16.), TEXT);
        job.wrap = egui::text::TextWrapping::truncate_at_width(w - 74.);
        let g = p.layout_job(job);
        p.galley(dest.left_center() + vec2(41., -g.size().y / 2.), g, TEXT);
        if r.clicked() {
            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                self.out_dir = Some(path);
            }
        }
        let ready = !self.running && !self.files.is_empty() && self.out_dir.is_some();
        let run = strip(bounds.height() - h - 4., h + 4.);
        if run.top() - dest.bottom() > 36. {
            let y = run.top() - 18.;
            p.line_segment(
                [pos2(run.left(), y), pos2(run.right(), y)],
                Stroke::new(1_f32, BORDER),
            );
        }
        if action(
            ui,
            run,
            tr(l, "ถอดรหัสทั้งหมด", "Decrypt all"),
            Icon::Unlock,
            true,
            ready,
        ) {
            self.start_decrypt();
        }
    }

    fn pick_inputs(&mut self, folder: bool) {
        if folder {
            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                self.add_path(path);
            }
        } else if let Some(paths) = rfd::FileDialog::new()
            .add_filter("DJB", &["djb"])
            .pick_files()
        {
            for path in paths {
                self.add_path(path);
            }
        }
    }

    fn queue(&mut self, ui: &mut Ui) {
        let l = self.lang;
        let area = ui.max_rect();
        let heading = area.left_top() + vec2(0., 15.);
        let p = ui.painter().clone();
        icon(&p, heading + vec2(10., 0.), Icon::Files, ACCENT);
        p.text(
            heading + vec2(32., 0.),
            Align2::LEFT_CENTER,
            tr(l, "รายการไฟล์", "File queue"),
            bold(21.),
            TEXT,
        );
        let hovering = ui.input(|i| !i.raw.hovered_files.is_empty()) && !self.running;
        if self.files.is_empty() {
            let mut zone = area;
            zone.min.y += 52.;
            p.rect_filled(zone, 16., if hovering { ACCENT_DIM } else { SURFACE });
            let outline = if hovering { ACCENT } else { BORDER2 };
            let inset = zone.shrink(1.);
            let mut edge = Vec::new();
            for (i, center) in [
                inset.right_top() + vec2(-15., 15.),
                inset.right_bottom() + vec2(-15., -15.),
                inset.left_bottom() + vec2(15., -15.),
                inset.left_top() + vec2(15., 15.),
            ]
            .into_iter()
            .enumerate()
            {
                for n in 0..=12 {
                    let angle = (i as f32 - 1. + n as f32 / 12.) * std::f32::consts::FRAC_PI_2;
                    edge.push(center + Vec2::angled(angle) * 15.);
                }
            }
            edge.push(edge[0]);
            p.extend(Shape::dashed_line(
                &edge,
                Stroke::new(1.3_f32, outline),
                7.,
                6.,
            ));
            let scale = ((zone.height() - 158.) / 170.).clamp(0.68, 1.18);
            let center = zone.center() - vec2(0., 73.);
            folder_art(&p, center, scale);
            let title = center + vec2(0., scale * 80. + 22.);
            let headline = if hovering {
                tr(l, "ปล่อยไฟล์ที่นี่", "Drop files here")
            } else {
                tr(l, "ลากไฟล์ .djb มาวางที่นี่", "Drop .djb files here")
            };
            p.text(title, Align2::CENTER_CENTER, headline, bold(25.), TEXT);
            p.text(
                title + vec2(0., 32.),
                Align2::CENTER_CENTER,
                tr(
                    l,
                    "เพิ่มได้หลายไฟล์หรือเลือกทั้งโฟลเดอร์",
                    "Add multiple files or choose a whole folder",
                ),
                FontId::proportional(16.),
                MUTED,
            );
            let buttons = title + vec2(0., 94.);
            let files = Rect::from_center_size(buttons - vec2(82., 0.), vec2(150., 46.));
            let folder = Rect::from_center_size(buttons + vec2(82., 0.), vec2(154., 46.));
            if action(
                ui,
                files,
                tr(l, "เลือกไฟล์", "Choose files"),
                Icon::Add,
                true,
                true,
            ) {
                self.pick_inputs(false);
            }
            if action(
                ui,
                folder,
                tr(l, "เลือกโฟลเดอร์", "Add folder"),
                Icon::Folder,
                false,
                true,
            ) {
                self.pick_inputs(true);
            }
            return;
        }
        if area.width() < 510. {
            ui.add_space(39.);
        }
        ui.add_enabled_ui(!self.running, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr(l, "ล้างรายการ", "Clear")).clicked() {
                        self.files.clear();
                        self.selected = None;
                        self.status = None;
                    }
                    if ui.button(tr(l, "เพิ่มโฟลเดอร์", "Add folder")).clicked()
                    {
                        self.pick_inputs(true);
                    }
                    if ui.button(tr(l, "เพิ่มไฟล์", "Add files")).clicked() {
                        self.pick_inputs(false);
                    }
                });
            });
        });
        ui.add_space(10.);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.;
                for (i, f) in self.files.iter().enumerate() {
                    let (row, r) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::click());
                    let r = r
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(f.path.display().to_string());
                    let p = ui.painter();
                    p.rect_filled(
                        row,
                        8.,
                        if r.hovered() || r.has_focus() {
                            SURFACE2
                        } else {
                            SURFACE
                        },
                    );
                    let (state, color) = match f.state {
                        EntryState::Pending => (tr(l, "รอประมวลผล", "Pending"), MUTED),
                        EntryState::Working => (tr(l, "กำลังทำงาน", "Working"), WARN),
                        EntryState::Done if f.edited => (tr(l, "แก้ไขแล้ว", "Edited"), WARN),
                        EntryState::Done => (tr(l, "เสร็จแล้ว", "Done"), OK),
                        EntryState::Failed => (tr(l, "ล้มเหลว", "Failed"), ERR),
                    };
                    icon(p, row.left_center() + vec2(23., 0.), Icon::Files, MUTED);
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        f.name.clone(),
                        FontId::proportional(17.),
                        TEXT,
                    );
                    job.wrap = egui::text::TextWrapping::truncate_at_width(row.width() - 185.);
                    let g = p.layout_job(job);
                    p.galley(row.left_center() + vec2(46., -g.size().y / 2.), g, TEXT);
                    p.text(
                        row.right_center() - vec2(37., 0.),
                        Align2::RIGHT_CENTER,
                        state,
                        FontId::proportional(15.),
                        color,
                    );
                    icon(p, row.right_center() - vec2(17., 0.), Icon::Arrow, MUTED);
                    if r.clicked() {
                        self.selected = Some(i);
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_and_format_controls_work_in_both_layouts() {
        for (width, height) in [(820., 520.), (1060., 700.)] {
            let ctx = egui::Context::default();
            install_fonts(&ctx);
            apply_theme(&ctx);
            let mut app = App::default();
            let mut click = |pos: Pos2| {
                for down in [None, Some(true), Some(false), None] {
                    let mut raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, height))),
                        ..Default::default()
                    };
                    raw.events.push(egui::Event::PointerMoved(pos));
                    if let Some(pressed) = down {
                        raw.events.push(egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                    let frame = ctx.run(raw, |ctx| app.workspace(ctx));
                    let label = frame.shapes.iter().find_map(|item| match &item.shape {
                        Shape::Text(text) if text.galley.text() == "Kakao/Classic" => Some(text),
                        _ => None,
                    }).expect("shared build label");
                    // The narrowest setting panel is 298 points, including padding.
                    assert!(label.galley.size().x <= 112.);
                }
            };
            click(pos2(width - 55., if height < 625. { 35. } else { 49. }));
            click(pos2(width - 47., if height < 625. { 255. } else { 338. }));
            assert!(app.lang == Lang::En);
            assert!(!app.export_bin);
            assert!(app.export_json);
        }
    }
}
