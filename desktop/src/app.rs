//! The Pasukaba window: pick a document, open a photo, place two dots,
//! save a digital photo or a print sheet.

use crate::i18n::{spec_name, t, Lang, S};
use crate::storage::{self, Settings, ThemeChoice};
use eframe::egui::{
    self, Color32, CornerRadius, Margin, Pos2, Rect, RichText, Stroke, TextureHandle,
    TextureOptions, Ui, Vec2,
};
use image::RgbImage;
use pasukaba_core::checks::{self, Check, CheckId, Level};
use pasukaba_core::export::{self, SheetFormat};
use pasukaba_core::sheet::{self, Paper};
use pasukaba_core::{detect, geom, load, Marks, Pt, Spec, SPECS};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

/// Pasukaba's own accent: passport blue (Masukaba is amber, each app its own color).
const BLUE: Color32 = Color32::from_rgb(0x2f, 0x6f, 0xd6);
const CROWN_C: Color32 = Color32::from_rgb(0x2f, 0x6f, 0xd6);
const CHIN_C: Color32 = Color32::from_rgb(0x1f, 0x9d, 0x6b);

static DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn dark() -> bool {
    DARK.load(std::sync::atomic::Ordering::Relaxed)
}
fn pick(light: [u8; 3], dark_c: [u8; 3]) -> Color32 {
    let c = if dark() { dark_c } else { light };
    Color32::from_rgb(c[0], c[1], c[2])
}
fn ink() -> Color32 {
    pick([0x1d, 0x2a, 0x4a], [0xe8, 0xee, 0xff])
}
fn paper() -> Color32 {
    pick([0xf3, 0xf7, 0xff], [0x16, 0x1b, 0x2b])
}
fn card_fill() -> Color32 {
    pick([0xff, 0xff, 0xff], [0x22, 0x29, 0x3e])
}
fn line_c() -> Color32 {
    pick([0xd9, 0xe4, 0xf7], [0x36, 0x40, 0x5c])
}
fn muted() -> Color32 {
    pick([0x5b, 0x67, 0x85], [0xa9, 0xb4, 0xcf])
}
fn ok_green() -> Color32 {
    pick([0x1f, 0x8a, 0x4c], [0x5c, 0xd0, 0x8f])
}
fn warn_c() -> Color32 {
    pick([0xb4, 0x53, 0x09], [0xf5, 0xa6, 0x5b])
}
fn fail_c() -> Color32 {
    pick([0xc0, 0x26, 0x3a], [0xff, 0x7a, 0x8a])
}

/// Longest side of the on-screen copy of the photo.
const VIEW_MAX: u32 = 1600;
/// Preview resolution while a dot is being dragged (fast), and when it's let go.
const DRAG_DPI: f32 = 110.0;
const FULL_DPI: f32 = 300.0;

struct Photo {
    image: Arc<RgbImage>,
    taken: Option<String>,
    faces: usize,
    marks: Marks,
    auto: Marks,
    tex: TextureHandle,
    /// Texture pixels per source pixel.
    view_k: f32,
    name: String,
}

struct Loaded {
    image: RgbImage,
    view: RgbImage,
    taken: Option<String>,
    faces: usize,
    marks: Marks,
    name: String,
}

struct Result_ {
    key: String,
    tex: TextureHandle,
    checks: Vec<Check>,
    full: bool,
    size: (u32, u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Handle {
    Crown,
    Chin,
}

pub struct App {
    lang: Lang,
    settings: Settings,
    dir: PathBuf,
    spec: &'static Spec,
    paper: Paper,
    copies: usize,
    photo: Option<Photo>,
    loading: Option<Receiver<Result<Loaded, String>>>,
    result: Option<Result_>,
    dragging: Option<Handle>,
    guides: bool,
    toast: Option<(String, f64, bool)>,
    started: f64,
    icon_tex: Option<TextureHandle>,
    show_tips: bool,
    show_about: bool,
    show_licenses: bool,
    applied_dark: Option<bool>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dir = storage::data_dir();
        let settings = Settings::load(&dir);
        let lang = settings.lang.unwrap_or_else(Lang::detect);
        style(&cc.egui_ctx);
        let icon_tex = image::load_from_memory(crate::ICON_256).ok().map(|i| {
            let i = i.to_rgba8();
            let ci = egui::ColorImage::from_rgba_unmultiplied(
                [i.width() as usize, i.height() as usize],
                i.as_raw(),
            );
            cc.egui_ctx.load_texture("icon", ci, TextureOptions::LINEAR)
        });
        let spec = settings
            .spec
            .as_deref()
            .and_then(Spec::by_id)
            .unwrap_or(&SPECS[0]);
        let mut app = App {
            lang,
            dir,
            spec,
            paper: Paper::default_for(spec),
            copies: 99,
            photo: None,
            loading: None,
            result: None,
            dragging: None,
            guides: true,
            toast: None,
            started: -1.0,
            icon_tex,
            show_tips: false,
            show_about: false,
            show_licenses: false,
            applied_dark: None,
            settings,
        };
        // "Open with Pasukaba" / a photo dropped on the .exe arrives as an argument.
        if let Some(p) = std::env::args_os()
            .skip(1)
            .map(PathBuf::from)
            .find(|p| p.is_file())
        {
            app.start_load(&cc.egui_ctx, p);
        }
        app
    }

    fn s(&self, k: S) -> &'static str {
        t(self.lang, k)
    }

    fn say(&mut self, msg: impl Into<String>, ok: bool, now: f64) {
        self.toast = Some((msg.into(), now + if ok { 3.0 } else { 7.0 }, ok));
    }

    fn save_settings(&mut self) {
        self.settings.lang = Some(self.lang);
        self.settings.spec = Some(self.spec.id.to_string());
        if let Err(e) = self.settings.save(&self.dir) {
            log::warn!("saving settings: {e}");
        }
    }

    fn set_spec(&mut self, spec: &'static Spec) {
        if spec.id != self.spec.id {
            self.spec = spec;
            self.paper = Paper::default_for(spec);
            self.copies = 99;
            self.result = None;
            self.save_settings();
        }
    }

    // ------------------------------------------------------------- loading
    fn open_dialog(&mut self, ctx: &egui::Context) {
        let mut d = rfd::FileDialog::new().add_filter(
            "Photos",
            &[
                "jpg", "jpeg", "png", "heic", "webp", "bmp", "tif", "tiff", "gif",
            ],
        );
        if let Some(dir) = &self.settings.last_dir {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.settings.last_dir = p.parent().map(|p| p.to_path_buf());
            self.save_settings();
            self.start_load(ctx, p);
        }
    }

    fn start_load(&mut self, ctx: &egui::Context, path: PathBuf) {
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        log::info!("opening a photo");
        let (tx, rx) = channel();
        let ctx2 = ctx.clone();
        let lang = self.lang;
        std::thread::spawn(move || {
            let r = (|| {
                let meta = std::fs::metadata(&path).map_err(|e| e.to_string())?;
                if meta.len() > 80 * 1024 * 1024 {
                    return Err(t(lang, S::E_open).to_string());
                }
                let bytes = std::fs::read(&path).map_err(|e| {
                    log::warn!("read failed: {e}");
                    t(lang, S::E_open).to_string()
                })?;
                let l = load::load_bytes(&bytes).map_err(|e| {
                    log::warn!("load failed: {e}");
                    match e {
                        load::LoadError::TooSmall(..) => t(lang, S::E_small).to_string(),
                        _ => t(lang, S::E_open).to_string(),
                    }
                })?;
                let (marks, faces) = detect::auto_marks(&l.image);
                log::info!(
                    "photo {}x{}, faces found: {faces}",
                    l.image.width(),
                    l.image.height()
                );
                let (w, h) = l.image.dimensions();
                let k = (VIEW_MAX as f32 / w.max(h) as f32).min(1.0);
                let view = if k < 1.0 {
                    image::imageops::resize(
                        &l.image,
                        ((w as f32 * k) as u32).max(1),
                        ((h as f32 * k) as u32).max(1),
                        image::imageops::FilterType::Triangle,
                    )
                } else {
                    l.image.clone()
                };
                Ok(Loaded {
                    image: l.image,
                    view,
                    taken: l.taken,
                    faces,
                    marks,
                    name,
                })
            })();
            let _ = tx.send(r);
            ctx2.request_repaint();
        });
        self.loading = Some(rx);
    }

    fn poll_loading(&mut self, ctx: &egui::Context, now: f64) {
        let Some(rx) = &self.loading else { return };
        let Ok(r) = rx.try_recv() else { return };
        self.loading = None;
        match r {
            Ok(l) => {
                let ci = egui::ColorImage::from_rgb(
                    [l.view.width() as usize, l.view.height() as usize],
                    l.view.as_raw(),
                );
                let tex = ctx.load_texture("photo", ci, TextureOptions::LINEAR);
                self.photo = Some(Photo {
                    view_k: l.view.width() as f32 / l.image.width() as f32,
                    image: Arc::new(l.image),
                    taken: l.taken,
                    faces: l.faces,
                    marks: l.marks,
                    auto: l.marks,
                    tex,
                    name: l.name,
                });
                self.result = None;
            }
            Err(msg) => self.say(msg, false, now),
        }
    }

    // ------------------------------------------------------------- result
    fn refresh_result(&mut self, ctx: &egui::Context) {
        let Some(p) = &self.photo else {
            self.result = None;
            return;
        };
        let full = self.dragging.is_none();
        let key = format!(
            "{}|{:.1},{:.1},{:.1},{:.1}",
            self.spec.id, p.marks.crown.x, p.marks.crown.y, p.marks.chin.x, p.marks.chin.y
        );
        if let Some(r) = &self.result {
            if r.key == key && (r.full || !full) {
                return;
            }
        }
        let dpi = if full { FULL_DPI } else { DRAG_DPI };
        let c = geom::compose(&p.image, self.spec, &p.marks, dpi);
        let today = storage::today();
        let checks = if full {
            checks::run(&checks::Input {
                spec: self.spec,
                composed: &c,
                faces: Some(p.faces),
                tilt_deg: p.marks.tilt_deg(),
                taken: p.taken.as_deref(),
                today: Some(&today),
                dpi,
            })
        } else {
            self.result
                .as_ref()
                .map(|r| r.checks.clone())
                .unwrap_or_default()
        };
        let ci = egui::ColorImage::from_rgb(
            [c.image.width() as usize, c.image.height() as usize],
            c.image.as_raw(),
        );
        let size = c.image.dimensions();
        let tex = match self.result.take() {
            Some(mut r) => {
                r.tex.set(ci, TextureOptions::LINEAR);
                r.tex
            }
            None => ctx.load_texture("result", ci, TextureOptions::LINEAR),
        };
        self.result = Some(Result_ {
            key,
            tex,
            checks,
            full,
            size,
        });
    }

    // ------------------------------------------------------------- saving
    fn save_dialog(&mut self, name: &str, ext: &str, label: &str) -> Option<PathBuf> {
        let mut d = rfd::FileDialog::new()
            .set_file_name(format!("{name}.{ext}"))
            .add_filter(label, &[ext]);
        if let Some(dir) = &self.settings.last_dir {
            d = d.set_directory(dir);
        }
        let p = d.save_file()?;
        self.settings.last_dir = p.parent().map(|p| p.to_path_buf());
        self.save_settings();
        Some(p)
    }

    fn write_file(&mut self, path: PathBuf, bytes: &[u8], now: f64) {
        match std::fs::write(&path, bytes) {
            Ok(()) => {
                log::info!("saved a file ({} bytes)", bytes.len());
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let m = format!("{}: {name}", self.s(S::Saved));
                self.say(m, true, now);
            }
            Err(e) => {
                log::error!("save failed: {e}");
                let m = self.s(S::E_save);
                self.say(m, false, now);
            }
        }
    }

    fn file_stem(&self) -> String {
        let base = self
            .photo
            .as_ref()
            .map(|p| p.name.clone())
            .unwrap_or_default();
        let clean: String = base
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .take(40)
            .collect();
        if clean.is_empty() {
            self.spec.id.to_string()
        } else {
            format!("{clean}-{}", self.spec.id)
        }
    }

    fn save_digital(&mut self, now: f64) {
        let Some(p) = &self.photo else { return };
        let (img, marks) = (p.image.clone(), p.marks);
        let name = self.file_stem();
        if let Some(path) = self.save_dialog(&name, "jpg", "JPEG") {
            let (_, bytes) = export::digital(&img, self.spec, &marks);
            self.write_file(path, &bytes, now);
        }
    }

    fn save_sheet(&mut self, format: SheetFormat, now: f64) {
        let Some(p) = &self.photo else { return };
        let (img, marks) = (p.image.clone(), p.marks);
        let (ext, label) = match format {
            SheetFormat::Pdf => ("pdf", "PDF"),
            SheetFormat::Jpeg => ("jpg", "JPEG"),
            SheetFormat::Png => ("png", "PNG"),
        };
        let paper_slug = self.paper.label().replace(" × ", "x").replace(' ', "");
        let name = format!("{}-print-{paper_slug}", self.file_stem());
        if let Some(path) = self.save_dialog(&name, ext, label) {
            let note = self.s(S::Ruler_note);
            let bytes = export::sheet(
                &img,
                self.spec,
                &marks,
                self.paper,
                self.copies,
                format,
                note,
            );
            self.write_file(path, &bytes, now);
        }
    }

    fn open_feedback(&self, like: bool) {
        let subject = format!(
            "Pasukaba {} feedback: {}",
            env!("CARGO_PKG_VERSION"),
            if like {
                "I like it"
            } else {
                "Something's wrong"
            }
        );
        let url = format!(
            "mailto:koolhippollc@gmail.com?subject={}",
            subject
                .replace(' ', "%20")
                .replace(':', "%3A")
                .replace('\'', "%27")
        );
        open_url(&url);
    }

    // ------------------------------------------------------------- input
    fn sync_theme(&mut self, ctx: &egui::Context) {
        let want = match self.settings.theme {
            ThemeChoice::System => ctx.system_theme() == Some(egui::Theme::Dark),
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
        };
        if self.applied_dark != Some(want) {
            apply_theme(ctx, want);
            self.applied_dark = Some(want);
        }
    }

    fn handle_drops(&mut self, ctx: &egui::Context, now: f64) {
        let files = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(f) = files.into_iter().next() {
            let path = f.path().to_path_buf();
            if !path.as_os_str().is_empty() {
                self.start_load(ctx, path);
            } else {
                let m = self.s(S::E_open);
                self.say(m, false, now);
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, now: f64) {
        use egui::{Key, Modifiers};
        let cmd = Modifiers::COMMAND;
        let pressed = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
        if pressed(cmd, Key::O) {
            self.open_dialog(ctx);
        }
        if self.photo.is_some() {
            if pressed(cmd, Key::S) {
                self.save_digital(now);
            }
            if pressed(cmd, Key::P) {
                self.save_sheet(SheetFormat::Pdf, now);
            }
        }
    }

    // ------------------------------------------------------------- drawing
    fn top_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if let Some(t) = &self.icon_tex {
                ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::splat(40.0)));
            }
            ui.vertical(|ui| {
                ui.label(RichText::new("Pasukaba").font(brand(26.0)).color(BLUE));
                ui.label(RichText::new(self.s(S::Tagline)).size(12.5).color(muted()));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button(RichText::new(self.s(S::Settings)).color(ink()), |ui| {
                    ui.label(RichText::new(self.s(S::Language)).strong());
                    for l in Lang::ALL {
                        if ui.radio(self.lang == l, l.name()).clicked() {
                            self.lang = l;
                            self.save_settings();
                        }
                    }
                    ui.separator();
                    ui.label(RichText::new(self.s(S::Look)).strong());
                    for (c, k) in [
                        (ThemeChoice::System, S::Look_system),
                        (ThemeChoice::Light, S::Look_light),
                        (ThemeChoice::Dark, S::Look_dark),
                    ] {
                        if ui.radio(self.settings.theme == c, self.s(k)).clicked() {
                            self.settings.theme = c;
                            self.save_settings();
                        }
                    }
                    ui.separator();
                    ui.label(RichText::new(self.s(S::Feedback)).strong());
                    if ui.button(self.s(S::Feedback_like)).clicked() {
                        self.open_feedback(true);
                        ui.close();
                    }
                    if ui.button(self.s(S::Feedback_dislike)).clicked() {
                        self.open_feedback(false);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(self.s(S::Tips_menu)).clicked() {
                        self.show_tips = true;
                        ui.close();
                    }
                    if ui.button(self.s(S::About)).clicked() {
                        self.show_about = true;
                        ui.close();
                    }
                    if ui.button(self.s(S::Licenses)).clicked() {
                        self.show_licenses = true;
                        ui.close();
                    }
                });
                ui.add_space(8.0);
                self.spec_picker(ui);
            });
        });
    }

    fn spec_picker(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let current = spec_name(lang, self.spec.id, self.spec.name);
        let mut chosen = None;
        egui::ComboBox::from_id_salt("spec")
            .selected_text(RichText::new(current).strong())
            .width(280.0)
            .show_ui(ui, |ui| {
                for s in SPECS {
                    if ui
                        .selectable_label(s.id == self.spec.id, spec_name(lang, s.id, s.name))
                        .clicked()
                    {
                        chosen = Some(s);
                    }
                }
            });
        ui.label(RichText::new(self.s(S::Doc_type)).color(muted()));
        if let Some(s) = chosen {
            self.set_spec(s);
        }
    }

    fn welcome(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(12.0);
            let w = ui.available_width().min(760.0);
            ui.vertical_centered(|ui| {
                ui.set_max_width(w);
                card(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some(t) = &self.icon_tex {
                            ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::splat(96.0)));
                        }
                        ui.add_space(6.0);
                        if self.loading.is_some() {
                            ui.add(egui::Spinner::new().size(26.0).color(BLUE));
                            ui.label(RichText::new(self.s(S::Finding_face)).size(17.0));
                        } else {
                            if ui
                                .add(
                                    primary(self.s(S::Open_photo)).min_size(Vec2::new(240.0, 46.0)),
                                )
                                .clicked()
                            {
                                self.open_dialog(ctx);
                            }
                            ui.label(RichText::new(self.s(S::Drop_hint)).color(muted()));
                        }
                        ui.add_space(6.0);
                        ui.label(RichText::new(self.s(S::Privacy_note)).color(ok_green()));
                    });
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    self.tips_list(ui);
                });
            });
        });
    }

    fn tips_list(&self, ui: &mut Ui) {
        ui.label(
            RichText::new(self.s(S::Tips_title))
                .font(brand(20.0))
                .color(BLUE),
        );
        ui.add_space(4.0);
        for k in [
            S::Tip_wall,
            S::Tip_light,
            S::Tip_camera,
            S::Tip_face,
            S::Tip_glasses,
            S::Tip_filters,
            S::Tip_shoulders,
            S::Tip_recent,
            S::Tip_baby,
        ] {
            ui.horizontal_wrapped(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, BLUE);
                ui.label(self.s(k));
            });
        }
    }

    fn editor(&mut self, ui: &mut Ui, now: f64) {
        let avail = ui.available_size();
        let right_w = (avail.x * 0.42).clamp(360.0, 520.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(avail.x - right_w - 16.0);
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(self.s(S::Your_photo))
                                .font(brand(19.0))
                                .color(BLUE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(self.s(S::Start_over)).clicked() {
                                self.photo = None;
                                self.result = None;
                            }
                            if ui.button(self.s(S::Find_again)).clicked() {
                                if let Some(p) = &mut self.photo {
                                    p.marks = p.auto;
                                }
                            }
                        });
                    });
                    ui.label(RichText::new(self.s(S::Drag_help)).color(muted()));
                    ui.add_space(4.0);
                    self.photo_view(ui);
                });
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.set_width(right_w);
                egui::ScrollArea::vertical().id_salt("side").show(ui, |ui| {
                    self.side_panel(ui, now);
                });
            });
        });
    }

    /// The source photo with the two draggable dots and the crop outline.
    fn photo_view(&mut self, ui: &mut Ui) {
        let Some(p) = &mut self.photo else { return };
        let tex_size = p.tex.resolution_vec2();
        let room = Vec2::new(
            ui.available_width(),
            (ui.available_height() - 8.0).max(240.0),
        );
        let scale = (room.x / tex_size.x).min(room.y / tex_size.y).min(2.0);
        let size = tex_size * scale;
        let (resp, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
        let rect = resp.rect;
        painter.image(
            p.tex.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        // Source pixels -> screen points and back.
        let k = p.view_k * scale;
        let to_screen = |pt: Pt| rect.min + Vec2::new(pt.x * k, pt.y * k);
        let to_src = |pos: Pos2| Pt::new((pos.x - rect.min.x) / k, (pos.y - rect.min.y) / k);

        // Crop outline of the finished photo.
        let layout = geom::Layout::new(self.spec, &p.marks, FULL_DPI);
        let corners = layout.corners().map(to_screen);
        for i in 0..4 {
            painter.line_segment(
                [corners[i], corners[(i + 1) % 4]],
                Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 220)),
            );
            painter.line_segment(
                [corners[i], corners[(i + 1) % 4]],
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(20, 30, 60, 200)),
            );
        }

        let crown = to_screen(p.marks.crown);
        let chin = to_screen(p.marks.chin);
        let axis = (chin - crown).normalized();
        let across = Vec2::new(-axis.y, axis.x) * ((chin - crown).length() * 0.42).max(30.0);
        let lang = self.lang;
        for (pt, c, label) in [
            (crown, CROWN_C, t(lang, S::Top_of_head)),
            (chin, CHIN_C, t(lang, S::Chin)),
        ] {
            painter.line_segment([pt - across, pt + across], Stroke::new(3.0, Color32::WHITE));
            painter.line_segment([pt - across, pt + across], Stroke::new(1.8, c));
            painter.circle(pt, 9.0, c, Stroke::new(2.5, Color32::WHITE));
            // Label in a white pill at the right-hand end of the line.
            let end = if (pt + across).x >= (pt - across).x {
                pt + across
            } else {
                pt - across
            };
            let galley =
                painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(13.5), c);
            let pill = Rect::from_min_size(
                end + Vec2::new(6.0, -galley.size().y / 2.0 - 3.0),
                galley.size() + Vec2::new(12.0, 6.0),
            );
            painter.rect_filled(
                pill,
                CornerRadius::same(8),
                Color32::from_rgba_unmultiplied(255, 255, 255, 235),
            );
            painter.galley(pill.min + Vec2::new(6.0, 3.0), galley, c);
        }

        // Dragging: grab the nearest dot.
        if resp.drag_started() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let dc = pos.distance(crown);
                let dn = pos.distance(chin);
                self.dragging = if dc.min(dn) < 40.0 {
                    Some(if dc <= dn {
                        Handle::Crown
                    } else {
                        Handle::Chin
                    })
                } else {
                    None
                };
            }
        }
        if let (Some(h), Some(pos)) = (self.dragging, resp.interact_pointer_pos()) {
            if resp.dragged() {
                let s = to_src(pos.clamp(rect.min, rect.max));
                match h {
                    Handle::Crown => p.marks.crown = s,
                    Handle::Chin => p.marks.chin = s,
                }
                let (w, hh) = p.image.dimensions();
                p.marks = p.marks.clamped(w, hh);
            }
        }
        if resp.drag_stopped() {
            self.dragging = None;
        }
        if resp.hovered() {
            let near = ui
                .input(|i| i.pointer.hover_pos())
                .is_some_and(|pos| pos.distance(crown).min(pos.distance(chin)) < 40.0);
            if near || self.dragging.is_some() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
        }
    }

    fn side_panel(&mut self, ui: &mut Ui, now: f64) {
        let lang = self.lang;
        // Finished photo with guides.
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(self.s(S::Result))
                        .font(brand(19.0))
                        .color(BLUE),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = t(lang, S::Show_guides);
                    ui.checkbox(&mut self.guides, label);
                });
            });
            if let Some(r) = &self.result {
                let max = Vec2::new(ui.available_width(), 360.0);
                let (w, h) = (r.size.0 as f32, r.size.1 as f32);
                let k = (max.x / w).min(max.y / h);
                ui.vertical_centered(|ui| {
                    let resp = ui.add(
                        egui::Image::new(&r.tex)
                            .fit_to_exact_size(Vec2::new(w * k, h * k))
                            .corner_radius(CornerRadius::same(2)),
                    );
                    if self.guides {
                        let g = geom::guides(self.spec, FULL_DPI);
                        let rect = resp.rect;
                        let y = |px: f32| rect.min.y + px / (r.size.1 as f32) * rect.height();
                        let band = Rect::from_x_y_ranges(
                            rect.x_range(),
                            y(g.head_max_top)..=y(g.head_min_top),
                        );
                        let p = ui.painter();
                        p.rect_filled(
                            band,
                            CornerRadius::ZERO,
                            Color32::from_rgba_unmultiplied(47, 111, 214, 40),
                        );
                        p.hline(rect.x_range(), y(g.crown), Stroke::new(1.5, CROWN_C));
                        p.hline(rect.x_range(), y(g.chin), Stroke::new(1.5, CHIN_C));
                        if let Some((a, b)) = g.eyes {
                            let eye = Rect::from_x_y_ranges(rect.x_range(), y(a)..=y(b));
                            p.rect_stroke(
                                eye,
                                CornerRadius::ZERO,
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(200, 120, 20, 160),
                                ),
                                egui::StrokeKind::Inside,
                            );
                        }
                        p.vline(
                            rect.center().x,
                            rect.y_range(),
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                        );
                    }
                });
            }
        });
        ui.add_space(8.0);
        // Checks.
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.s(S::Checks_title))
                    .font(brand(19.0))
                    .color(BLUE),
            );
            if let Some(r) = &self.result {
                let mut items: Vec<Check> = r.checks.clone();
                items.sort_by_key(|c| std::cmp::Reverse(c.level));
                if checks::worst(&items) == Level::Good {
                    badge(ui, Level::Good, t(lang, S::All_good));
                }
                for c in items {
                    if c.id == CheckId::FaceFound && checks::worst(&r.checks) != Level::Good {
                        continue;
                    }
                    badge(ui, c.level, check_text(lang, c.id));
                }
            }
        });
        ui.add_space(8.0);
        // Save.
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            if ui
                .add(
                    primary(self.s(S::Save_digital))
                        .min_size(Vec2::new(ui.available_width(), 40.0)),
                )
                .clicked()
            {
                self.save_digital(now);
            }
            ui.label(
                RichText::new(self.s(S::Save_digital_help))
                    .size(12.5)
                    .color(muted()),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(self.s(S::Print_title))
                    .font(brand(19.0))
                    .color(BLUE),
            );
            let max_fit = sheet::plan(self.spec, self.paper, 999).slots.len().max(1);
            ui.horizontal(|ui| {
                ui.label(self.s(S::Paper));
                egui::ComboBox::from_id_salt("paper")
                    .selected_text(self.paper.label())
                    .show_ui(ui, |ui| {
                        for p in Paper::ALL {
                            if ui.selectable_label(self.paper == p, p.label()).clicked() {
                                self.paper = p;
                                self.copies = 99;
                            }
                        }
                    });
                ui.label(self.s(S::Copies));
                let mut c = self.copies.min(max_fit);
                if ui
                    .add(egui::DragValue::new(&mut c).range(1..=max_fit))
                    .changed()
                {
                    self.copies = c;
                }
            });
            ui.horizontal(|ui| {
                if ui.add(primary(self.s(S::Save_pdf))).clicked() {
                    self.save_sheet(SheetFormat::Pdf, now);
                }
                if ui.button(self.s(S::Save_jpg)).clicked() {
                    self.save_sheet(SheetFormat::Jpeg, now);
                }
            });
            ui.label(
                RichText::new(self.s(S::Print_help))
                    .size(12.5)
                    .color(muted()),
            );
        });
        ui.add_space(8.0);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(self.s(S::No_edit_note))
                    .size(12.5)
                    .color(muted()),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(self.s(S::Disclaimer))
                    .size(12.5)
                    .color(muted()),
            );
            if !self.spec.rules_url.is_empty() && ui.link(self.s(S::Official_rules)).clicked() {
                open_url(self.spec.rules_url);
            }
        });
    }

    fn windows(&mut self, ctx: &egui::Context) {
        let lang = self.lang;
        if self.show_tips {
            let mut open = true;
            egui::Window::new(t(lang, S::Tips_menu))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(520.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| self.tips_list(ui));
            self.show_tips = open;
        }
        if self.show_about {
            let mut open = true;
            egui::Window::new(t(lang, S::About))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(460.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some(tx) = &self.icon_tex {
                            ui.add(egui::Image::new(tx).fit_to_exact_size(Vec2::splat(72.0)));
                        }
                        ui.label(RichText::new("Pasukaba").font(brand(26.0)).color(BLUE));
                        ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
                    });
                    ui.label(t(lang, S::About_text));
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("© 2026 KoolHippo LLC · koolhippollc@gmail.com")
                            .size(12.5)
                            .color(muted()),
                    );
                });
            self.show_about = open;
        }
        if self.show_licenses {
            let mut open = true;
            egui::Window::new(t(lang, S::Licenses))
                .open(&mut open)
                .collapsible(false)
                .default_size([620.0, 480.0])
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.label(RichText::new(LICENSES).monospace().size(12.0));
                    });
                });
            self.show_licenses = open;
        }
    }

    fn drop_overlay(&self, ctx: &egui::Context) {
        if !ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            return;
        }
        let rect = ctx.content_rect();
        #[allow(deprecated)]
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("drop"),
        ));
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(140));
        painter.rect_stroke(
            rect.shrink(16.0),
            CornerRadius::same(24),
            Stroke::new(3.0, BLUE),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            self.s(S::Drop_here),
            brand(24.0),
            Color32::WHITE,
        );
    }

    fn draw_toast(&mut self, ctx: &egui::Context, now: f64) {
        let Some((msg, until, ok)) = self.toast.clone() else {
            return;
        };
        if now > until {
            self.toast = None;
            return;
        }
        #[allow(deprecated)]
        egui::Area::new(egui::Id::new("toast"))
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -40.0])
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(if ok { ink() } else { warn_c() })
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(18, 10))
                    .show(ui, |ui| {
                        ui.label(RichText::new(&msg).color(if dark() && ok {
                            Color32::BLACK
                        } else {
                            Color32::WHITE
                        }));
                    });
            });
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        if self.started < 0.0 {
            self.started = now;
        }
        self.sync_theme(&ctx);
        // Branded splash for a moment while fonts and textures warm up.
        if now - self.started < 0.6 {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(paper()))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(ui.available_height() * 0.28);
                        if let Some(t) = &self.icon_tex {
                            ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::splat(128.0)));
                        }
                        ui.add_space(12.0);
                        ui.label(RichText::new("Pasukaba").font(brand(40.0)).color(BLUE));
                        ui.label(
                            RichText::new(self.s(S::Getting_ready))
                                .size(16.0)
                                .color(ink()),
                        );
                        ui.add_space(8.0);
                        ui.add(egui::Spinner::new().size(22.0).color(BLUE));
                    });
                });
            ctx.request_repaint();
            return;
        }
        self.poll_loading(&ctx, now);
        self.handle_drops(&ctx, now);
        self.handle_shortcuts(&ctx, now);
        self.refresh_result(&ctx);

        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(card_fill())
                    .inner_margin(Margin::symmetric(18, 10)),
            )
            .show(ui, |ui| self.top_bar(ui));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(14)),
            )
            .show(ui, |ui| {
                if self.photo.is_some() && self.loading.is_none() {
                    self.editor(ui, now);
                } else {
                    self.welcome(ui, &ctx);
                }
            });
        self.windows(&ctx);
        self.drop_overlay(&ctx);
        self.draw_toast(&ctx, now);
        if self.loading.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}

const LICENSES: &str = concat!(
    include_str!("../../LICENSE"),
    "\n\n",
    include_str!("../../THIRD_PARTY_NOTICES.md")
);

fn check_text(lang: Lang, id: CheckId) -> &'static str {
    let k = match id {
        CheckId::FaceFound => S::C_face_found,
        CheckId::NoFaceFound => S::C_no_face,
        CheckId::MoreThanOnePerson => S::C_more_people,
        CheckId::HeadCutOff => S::C_cut_off,
        CheckId::LowResolution => S::C_low_res,
        CheckId::VeryLowResolution => S::C_very_low_res,
        CheckId::HeadTilted => S::C_tilted,
        CheckId::BackgroundNotWhite => S::C_bg_color,
        CheckId::BackgroundBusy => S::C_bg_busy,
        CheckId::FaceTooDark => S::C_dark,
        CheckId::FaceTooBright => S::C_bright,
        CheckId::UnevenLight => S::C_uneven,
        CheckId::Blurry => S::C_blurry,
        CheckId::OlderThanSixMonths => S::C_old,
    };
    t(lang, k)
}

/// Opens a link/mailto with the system handler, without flashing a console window.
pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

static FREDOKA: &[u8] = include_bytes!("../../core/assets/fonts/Fredoka-SemiBold.ttf");

fn brand(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("brand".into()))
}

fn style(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert(
        "fredoka".into(),
        std::sync::Arc::new(egui::FontData::from_static(FREDOKA)),
    );
    let mut fam = vec!["fredoka".to_string()];
    fam.extend(
        f.families
            .get(&egui::FontFamily::Proportional)
            .cloned()
            .unwrap_or_default(),
    );
    f.families
        .insert(egui::FontFamily::Name("brand".into()), fam);
    ctx.set_fonts(f);
    apply_theme(ctx, false);
}

fn apply_theme(ctx: &egui::Context, is_dark: bool) {
    DARK.store(is_dark, std::sync::atomic::Ordering::Relaxed);
    let base = if is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    ctx.set_theme(if is_dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    ctx.set_visuals_of(egui::Theme::Dark, base.clone());
    ctx.set_visuals_of(egui::Theme::Light, base);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(10.0, 8.0);
        s.spacing.button_padding = Vec2::new(14.0, 7.0);
        s.spacing.interact_size.y = 30.0;
        s.visuals.panel_fill = paper();
        s.visuals.window_fill = card_fill();
        s.visuals.override_text_color = Some(ink());
        s.visuals.selection.bg_fill = pick([0xcf, 0xe0, 0xfb], [0x1f, 0x3f, 0x7a]);
        s.visuals.hyperlink_color = BLUE;
        s.visuals.extreme_bg_color = pick([0xf7, 0xfa, 0xff], [0x1a, 0x20, 0x33]);
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, line_c());
        s.visuals.widgets.inactive.weak_bg_fill = pick([0xec, 0xf2, 0xfc], [0x2c, 0x35, 0x50]);
        s.visuals.widgets.inactive.bg_fill = pick([0xec, 0xf2, 0xfc], [0x2c, 0x35, 0x50]);
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.5, BLUE);
        s.visuals.selection.stroke = Stroke::new(1.5, ink());
        for w in [
            &mut s.visuals.widgets.inactive,
            &mut s.visuals.widgets.hovered,
            &mut s.visuals.widgets.active,
            &mut s.visuals.widgets.noninteractive,
        ] {
            w.corner_radius = CornerRadius::same(10);
        }
        for (ts, size) in [
            (egui::TextStyle::Body, 15.0),
            (egui::TextStyle::Button, 15.0),
            (egui::TextStyle::Heading, 22.0),
            (egui::TextStyle::Small, 12.5),
        ] {
            if let Some(f) = s.text_styles.get_mut(&ts) {
                f.size = size;
            }
        }
    });
}

fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(card_fill())
        .corner_radius(CornerRadius::same(16))
        .stroke(Stroke::new(1.0, line_c()))
        .inner_margin(Margin::same(16))
        .show(ui, add)
        .inner
}

fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .color(Color32::WHITE)
            .strong(),
    )
    .fill(BLUE)
}

/// Check, "!" or "×" in a circle, then the message (drawn, so no emoji font needed).
fn badge(ui: &mut Ui, level: Level, msg: &str) {
    let color = match level {
        Level::Good => ok_green(),
        Level::Warn => warn_c(),
        Level::Fail => fail_c(),
    };
    ui.horizontal_top(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
        let c = r.center();
        let p = ui.painter();
        p.circle_filled(c, 10.0, color);
        let st = Stroke::new(2.2, Color32::WHITE);
        match level {
            Level::Good => {
                p.line_segment([c + Vec2::new(-4.5, 0.5), c + Vec2::new(-1.2, 3.8)], st);
                p.line_segment([c + Vec2::new(-1.2, 3.8), c + Vec2::new(4.8, -3.6)], st);
            }
            Level::Warn => {
                p.line_segment([c + Vec2::new(0.0, -5.0), c + Vec2::new(0.0, 1.5)], st);
                p.circle_filled(c + Vec2::new(0.0, 5.0), 1.4, Color32::WHITE);
            }
            Level::Fail => {
                p.line_segment([c + Vec2::new(-4.0, -4.0), c + Vec2::new(4.0, 4.0)], st);
                p.line_segment([c + Vec2::new(4.0, -4.0), c + Vec2::new(-4.0, 4.0)], st);
            }
        }
        ui.add(egui::Label::new(RichText::new(msg).color(color)).wrap());
    });
}
