use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use eframe::egui::{self, Align, Color32, CornerRadius, Layout, RichText, Stroke, Vec2};

use crate::apps::{self, AppDef, LocalVersions, ReleaseInfo};

const BG_WINDOW: Color32 = Color32::from_rgb(18, 20, 26);
const BG_BAR: Color32 = Color32::from_rgb(24, 27, 34);
const BG_CARD: Color32 = Color32::from_rgb(28, 31, 40);
const BG_CHIP: Color32 = Color32::from_rgb(42, 46, 58);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(52, 57, 72);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(243, 244, 246);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(165, 171, 184);
const ACCENT_RUST: Color32 = Color32::from_rgb(249, 115, 22);
const ACCENT_BLUE: Color32 = Color32::from_rgb(88, 196, 255);
const SUCCESS: Color32 = Color32::from_rgb(86, 211, 100);
const DANGER: Color32 = Color32::from_rgb(248, 113, 113);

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
    tx: Sender<WorkerMsg>,
    rx: Receiver<WorkerMsg>,
    ctx: egui::Context,
}

impl RustydexHubApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_theme(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();
        let mut hub = Self {
            local_versions: LocalVersions::load(),
            remote: HashMap::new(),
            checking: false,
            busy_app: None,
            toast: None,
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
                .map(|_| format!("{} {} kuruldu!", app.name, release.tag));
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

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let frame = egui::Frame::NONE
            .fill(BG_BAR)
            .inner_margin(egui::Margin::symmetric(18, 13))
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE));

        egui::TopBottomPanel::top("top")
            .frame(frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Brand badge
                    egui::Frame::NONE
                        .fill(ACCENT_RUST)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(9, 4))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("R")
                                    .color(Color32::WHITE)
                                    .size(16.0)
                                    .strong(),
                            );
                        });
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Rustydex Hub")
                                .color(TEXT_PRIMARY)
                                .size(18.0)
                                .strong(),
                        );
                        ui.label(
                            RichText::new("Ultra hızlı Rust masaüstü araçların tek merkezde")
                                .color(TEXT_SECONDARY)
                                .size(11.5),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new("📁 Klasör").size(12.0))
                                    .fill(BG_CHIP)
                                    .corner_radius(CornerRadius::same(7)),
                            )
                            .clicked()
                        {
                            apps::open_folder(&apps::install_dir());
                        }

                        let check_label = if self.checking {
                            "Kontrol ediliyor..."
                        } else {
                            "↻ Güncelleme Kontrol"
                        };
                        if ui
                            .add_enabled(
                                !self.checking,
                                egui::Button::new(RichText::new(check_label).size(12.0))
                                    .fill(BG_CHIP)
                                    .corner_radius(CornerRadius::same(7)),
                            )
                            .clicked()
                        {
                            self.remote.clear();
                            self.check_updates();
                        }
                    });
                });
            });
    }

    fn render_card(&mut self, ui: &mut egui::Ui, app: &'static AppDef) {
        let (r, g, b) = app.rgb;
        let color = Color32::from_rgb(r, g, b);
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

        egui::Frame::NONE
            .fill(BG_CARD)
            .inner_margin(egui::Margin::same(16))
            .corner_radius(CornerRadius::same(12))
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // App icon tile
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(48.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(12), color.linear_multiply(0.22));
                    ui.painter().rect_stroke(
                        rect,
                        CornerRadius::same(12),
                        Stroke::new(1.0_f32, color.linear_multiply(0.55)),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        app.glyph,
                        egui::FontId::proportional(24.0),
                        color,
                    );

                    ui.add_space(6.0);

                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(app.name)
                                    .color(TEXT_PRIMARY)
                                    .size(16.0)
                                    .strong(),
                            );
                            badge(
                                ui,
                                &current_ver,
                                if is_installed { SUCCESS } else { TEXT_SECONDARY },
                            );
                            if let Some(Ok(rel)) = &remote_info {
                                if !is_installed || rel.tag != current_ver {
                                    badge(ui, &format!("Yeni: {}", rel.tag), ACCENT_RUST);
                                } else {
                                    badge(ui, "Güncel", ACCENT_BLUE);
                                }
                            }
                        });
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(app.description)
                                .color(TEXT_SECONDARY)
                                .size(12.5),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("GitHub")
                                        .color(TEXT_SECONDARY)
                                        .size(12.0),
                                )
                                .fill(BG_CHIP)
                                .corner_radius(CornerRadius::same(7)),
                            )
                            .clicked()
                        {
                            apps::open_url(&format!("https://github.com/{}", app.repo));
                        }

                        if let Some(Ok(rel)) = remote_info {
                            let needs_action = !is_installed || rel.tag != current_ver;
                            if needs_action {
                                let lbl = if is_busy {
                                    "İndiriliyor..."
                                } else if is_installed {
                                    "Güncelle"
                                } else {
                                    "İndir"
                                };
                                if ui
                                    .add_enabled(
                                        !is_busy && self.busy_app.is_none(),
                                        egui::Button::new(
                                            RichText::new(lbl)
                                                .color(Color32::WHITE)
                                                .size(12.5)
                                                .strong(),
                                        )
                                        .fill(ACCENT_RUST)
                                        .corner_radius(CornerRadius::same(7))
                                        .min_size(Vec2::new(82.0, 32.0)),
                                    )
                                    .clicked()
                                {
                                    self.install_or_update(app, rel);
                                }
                            }
                        }

                        if is_installed {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("▶ Aç")
                                            .color(Color32::from_rgb(12, 16, 20))
                                            .size(12.5)
                                            .strong(),
                                    )
                                    .fill(color)
                                    .corner_radius(CornerRadius::same(7))
                                    .min_size(Vec2::new(72.0, 32.0)),
                                )
                                .clicked()
                            {
                                if let Err(e) = apps::launch_app(app) {
                                    self.toast = Some((e, true));
                                }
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
        self.render_top_bar(ctx);

        let bottom_frame = egui::Frame::NONE
            .fill(BG_BAR)
            .inner_margin(egui::Margin::symmetric(18, 8))
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE));
        egui::TopBottomPanel::bottom("bottom")
            .frame(bottom_frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some((msg, is_err)) = &self.toast {
                        ui.label(
                            RichText::new(msg)
                                .color(if *is_err { DANGER } else { SUCCESS })
                                .size(12.0),
                        );
                    } else {
                        ui.label(
                            RichText::new(format!(
                                "Kurulum konumu: {}",
                                apps::install_dir().display()
                            ))
                            .color(TEXT_SECONDARY)
                            .size(11.5),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("Rustydex v0.1.0 • BeyazOrdek")
                                .color(TEXT_SECONDARY)
                                .size(11.5),
                        );
                    });
                });
            });

        let frame = egui::Frame::NONE
            .fill(BG_WINDOW)
            .inner_margin(egui::Margin::same(18));

        egui::CentralPanel::default()
            .frame(frame)
            .show(ctx, |ui| {
                for app in apps::APPS {
                    self.render_card(ui, app);
                    ui.add_space(12.0);
                }
            });
    }
}

fn configure_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_WINDOW;
    visuals.panel_fill = BG_BAR;
    visuals.widgets.inactive.bg_fill = BG_CHIP;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(56, 62, 78);
    visuals.widgets.active.bg_fill = Color32::from_rgb(68, 76, 96);
    visuals.selection.bg_fill = ACCENT_RUST.linear_multiply(0.35);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_RUST);
    ctx.set_visuals(visuals);
}

fn badge(ui: &mut egui::Ui, label: &str, color: Color32) {
    egui::Frame::NONE
        .fill(color.linear_multiply(0.16))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(label).color(color).size(10.5).strong());
        });
}
