use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use eframe::egui::{
    self, Align, Color32, ColorImage, CornerRadius, Layout, RichText, Stroke, TextureHandle,
    TextureOptions, Vec2,
};

use crate::apps::{self, AppDef, LocalVersions, ReleaseInfo};

// Calm, matte obsidian / Craft-Linear palette
const BG_WINDOW: Color32 = Color32::from_rgb(17, 18, 20);
const BG_SURFACE: Color32 = Color32::from_rgb(23, 24, 28);
const BG_HOVER: Color32 = Color32::from_rgb(31, 33, 39);
const BORDER: Color32 = Color32::from_rgb(38, 40, 46);
const BORDER_STRONG: Color32 = Color32::from_rgb(56, 59, 68);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 238, 242);
const TEXT_MUTED: Color32 = Color32::from_rgb(138, 143, 152);
const TEXT_FAINT: Color32 = Color32::from_rgb(98, 103, 112);
const BTN_PRIMARY_BG: Color32 = Color32::from_rgb(236, 238, 242);
const BTN_PRIMARY_FG: Color32 = Color32::from_rgb(17, 18, 20);
const ACCENT_DOT: Color32 = Color32::from_rgb(249, 115, 22);
const OK_DOT: Color32 = Color32::from_rgb(74, 222, 128);
const ERR_TEXT: Color32 = Color32::from_rgb(248, 113, 113);

enum WorkerMsg {
    Checked(String, Result<ReleaseInfo, String>),
    Installed(String, Result<String, String>),
}

pub struct RustydexHubApp {
    local_versions: LocalVersions,
    remote: HashMap<String, Result<ReleaseInfo, String>>,
    checking: bool,
    busy_app: Option<String>,
    toast: Option<(String, bool)>,
    hub_icon: Option<TextureHandle>,
    app_icons: HashMap<&'static str, TextureHandle>,
    tx: Sender<WorkerMsg>,
    rx: Receiver<WorkerMsg>,
    ctx: egui::Context,
}

impl RustydexHubApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_theme(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();

        let hub_icon = load_tex(&cc.egui_ctx, "hub_logo", include_bytes!("../assets/icon.png"));
        let mut app_icons = HashMap::new();
        if let Some(t) = load_tex(&cc.egui_ctx, "ico_photos", include_bytes!("../assets/icons/photos.png")) {
            app_icons.insert("rusty-photos", t);
        }
        if let Some(t) = load_tex(&cc.egui_ctx, "ico_convert", include_bytes!("../assets/icons/convert.png")) {
            app_icons.insert("rusty-convert", t);
        }
        if let Some(t) = load_tex(&cc.egui_ctx, "ico_downloader", include_bytes!("../assets/icons/downloader.png")) {
            app_icons.insert("rusty-downloader", t);
        }
        if let Some(t) = load_tex(&cc.egui_ctx, "ico_drop", include_bytes!("../assets/icons/drop.png")) {
            app_icons.insert("rusty-drop", t);
        }

        let mut hub = Self {
            local_versions: LocalVersions::load(),
            remote: HashMap::new(),
            checking: false,
            busy_app: None,
            toast: None,
            hub_icon,
            app_icons,
            tx,
            rx,
            ctx: cc.egui_ctx.clone(),
        };
        hub.check_updates();
        hub
    }

    fn check_updates(&mut self) {
        if self.checking {
            return;
        }
        self.checking = true;
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        thread::spawn(move || {
            for app in apps::APPS {
                let res = apps::fetch_latest_release(app.repo, app.exe_name);
                let _ = tx.send(WorkerMsg::Checked(app.id.to_string(), res));
                ctx.request_repaint();
            }
        });
    }

    fn install_or_update(&mut self, app: &'static AppDef, release: ReleaseInfo) {
        if self.busy_app.is_some() {
            return;
        }
        self.busy_app = Some(app.id.to_string());
        self.toast = Some((format!("{} {} indiriliyor...", app.name, release.tag), false));
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        thread::spawn(move || {
            let res = apps::download_and_install(app, &release)
                .map(|_| format!("{} {} kuruldu", app.name, release.tag));
            let _ = tx.send(WorkerMsg::Installed(app.id.to_string(), res));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMsg::Checked(id, res) => {
                    self.remote.insert(id, res);
                    if self.remote.len() >= apps::APPS.len() {
                        self.checking = false;
                    }
                }
                WorkerMsg::Installed(_id, res) => {
                    self.busy_app = None;
                    self.local_versions = LocalVersions::load();
                    match res {
                        Ok(msg) => self.toast = Some((msg, false)),
                        Err(err) => self.toast = Some((err, true)),
                    }
                }
            }
        }
    }

    fn render_header(&mut self, ctx: &egui::Context) {
        let frame = egui::Frame::NONE
            .fill(BG_WINDOW)
            .inner_margin(egui::Margin {
                left: 24,
                right: 24,
                top: 20,
                bottom: 14,
            })
            .stroke(Stroke::new(1.0_f32, BORDER));

        egui::TopBottomPanel::top("header")
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.hub_icon {
                        ui.image((tex.id(), Vec2::splat(30.0)));
                        ui.add_space(6.0);
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Rustydex")
                                .color(TEXT_PRIMARY)
                                .size(17.0)
                                .strong(),
                        );
                        ui.label(
                            RichText::new("Masaüstü araç seti")
                                .color(TEXT_MUTED)
                                .size(11.5),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ghost_button(ui, "Klasör").clicked() {
                            apps::open_folder(&apps::install_dir());
                        }
                        ui.add_space(4.0);
                        let check_lbl = if self.checking {
                            "Kontrol ediliyor"
                        } else {
                            "Güncelleme Kontrol"
                        };
                        if ui
                            .add_enabled(!self.checking, make_ghost_button(check_lbl))
                            .clicked()
                        {
                            self.remote.clear();
                            self.check_updates();
                        }
                    });
                });
            });
    }

    fn render_row(&mut self, ui: &mut egui::Ui, app: &'static AppDef) {
        let installed_path = apps::installed_exe(app);
        let is_installed = installed_path.is_some();
        let current_ver = self
            .local_versions
            .versions
            .get(app.id)
            .cloned()
            .unwrap_or_else(|| {
                if is_installed {
                    app.default_version.to_string()
                } else {
                    "Kurulu değil".to_string()
                }
            });

        let remote_info = self.remote.get(app.id).cloned();
        let is_busy = self.busy_app.as_deref() == Some(app.id);

        let update_available = matches!(&remote_info, Some(Ok(rel)) if !is_installed || rel.tag != current_ver);

        egui::Frame::NONE
            .fill(BG_SURFACE)
            .inner_margin(egui::Margin::symmetric(16, 13))
            .corner_radius(CornerRadius::same(10))
            .stroke(Stroke::new(1.0_f32, BORDER))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Real minimalist geometric PNG icon
                    if let Some(tex) = self.app_icons.get(app.id) {
                        ui.image((tex.id(), Vec2::splat(38.0)));
                    }
                    ui.add_space(10.0);

                    // Name + subtle status line
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(app.name)
                                    .color(TEXT_PRIMARY)
                                    .size(14.5)
                                    .strong(),
                            );
                            ui.add_space(6.0);
                            let (dot_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(6.0), egui::Sense::hover());
                            let dot_color = if update_available {
                                ACCENT_DOT
                            } else if is_installed {
                                OK_DOT
                            } else {
                                TEXT_FAINT
                            };
                            ui.painter().circle_filled(dot_rect.center(), 2.8_f32, dot_color);
                            let meta = match &remote_info {
                                Some(Ok(rel)) if !is_installed => format!("Son sürüm {}", rel.tag),
                                Some(Ok(rel)) if rel.tag != current_ver => {
                                    format!("{current_ver}  →  {}", rel.tag)
                                }
                                Some(Ok(_)) => format!("{current_ver}  ·  Güncel"),
                                _ => current_ver.clone(),
                            };
                            ui.label(RichText::new(meta).color(TEXT_FAINT).size(11.5));
                        });
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(app.description)
                                .color(TEXT_MUTED)
                                .size(12.0),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ghost_button(ui, "GitHub").clicked() {
                            apps::open_url(&format!("https://github.com/{}", app.repo));
                        }
                        ui.add_space(4.0);

                        if let Some(Ok(rel)) = remote_info {
                            if !is_installed || rel.tag != current_ver {
                                let lbl = if is_busy {
                                    "İndiriliyor"
                                } else if is_installed {
                                    "Güncelle"
                                } else {
                                    "İndir"
                                };
                                if ui
                                    .add_enabled(!is_busy && self.busy_app.is_none(), make_primary_button(lbl))
                                    .clicked()
                                {
                                    self.install_or_update(app, rel);
                                }
                                ui.add_space(4.0);
                            }
                        }

                        if is_installed && primary_button(ui, "Aç").clicked() {
                            if let Err(e) = apps::launch_app(app) {
                                self.toast = Some((e, true));
                            }
                        }
                    });
                });
            });
    }
}

impl eframe::App for RustydexHubApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        self.render_header(ctx);

        let bottom = egui::Frame::NONE
            .fill(BG_WINDOW)
            .inner_margin(egui::Margin::symmetric(24, 10))
            .stroke(Stroke::new(1.0_f32, BORDER));
        egui::TopBottomPanel::bottom("footer")
            .frame(bottom)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some((msg, is_err)) = &self.toast {
                        ui.label(
                            RichText::new(msg)
                                .color(if *is_err { ERR_TEXT } else { TEXT_MUTED })
                                .size(11.5),
                        );
                    } else {
                        ui.label(
                            RichText::new(apps::install_dir().display().to_string())
                                .color(TEXT_FAINT)
                                .size(11.0),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("v0.1.2  ·  BeyazOrdek")
                                .color(TEXT_FAINT)
                                .size(11.0),
                        );
                    });
                });
            });

        let body = egui::Frame::NONE
            .fill(BG_WINDOW)
            .inner_margin(egui::Margin::symmetric(24, 18));
        egui::CentralPanel::default()
            .frame(body)
            .show(ctx, |ui| {
                for app in apps::APPS {
                    self.render_row(ui, app);
                    ui.add_space(10.0);
                }
            });
    }
}

fn load_tex(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let (w, h) = img.dimensions();
    let color = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
    Some(ctx.load_texture(name, color, TextureOptions::LINEAR))
}

fn configure_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_WINDOW;
    visuals.panel_fill = BG_WINDOW;
    visuals.widgets.inactive.bg_fill = BG_SURFACE;
    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.active.bg_fill = Color32::from_rgb(38, 41, 49);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(7);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(7);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(236, 238, 242, 40);
    visuals.selection.stroke = Stroke::new(1.0_f32, BORDER_STRONG);
    ctx.set_visuals(visuals);
}

fn make_primary_button(label: &str) -> egui::Button<'_> {
    egui::Button::new(
        RichText::new(label)
            .color(BTN_PRIMARY_FG)
            .size(12.0)
            .strong(),
    )
    .fill(BTN_PRIMARY_BG)
    .corner_radius(CornerRadius::same(7))
    .min_size(Vec2::new(64.0, 29.0))
}

fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(make_primary_button(label))
}

fn make_ghost_button(label: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(label).color(TEXT_MUTED).size(12.0))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(7))
        .min_size(Vec2::new(0.0, 29.0))
}

fn ghost_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(make_ghost_button(label))
}
