use crate::{config::{Config, new_token, transfer_dir}, server::{self, ServerHandle, Stats}, startup};
use eframe::egui::{self, Align, Color32, Frame, Layout, RichText, Stroke, Vec2};
use std::sync::{Arc, Mutex, atomic::Ordering};

const BG: Color32 = Color32::from_rgb(10, 16, 27);
const SURFACE: Color32 = Color32::from_rgb(19, 30, 46);
const BORDER: Color32 = Color32::from_rgb(41, 58, 77);
const MUTED: Color32 = Color32::from_rgb(155, 173, 194);
const ACCENT: Color32 = Color32::from_rgb(90, 188, 224);
const GREEN: Color32 = Color32::from_rgb(85, 211, 162);

#[derive(PartialEq, Clone, Copy)]
enum Page { Connect, Wake, Settings }

pub struct HostApp {
    config: Arc<Mutex<Config>>,
    stats: Arc<Stats>,
    server: Option<ServerHandle>,
    page: Page,
    relay: bool,
    welcome: usize,
    error: String,
    wake_message: String,
    mac: String,
    broadcast: String,
}

impl HostApp {
    pub fn new(config: Config, relay: bool, auto_start: bool) -> Self {
        let welcome = if config.onboarding_complete || auto_start { 3 } else { 0 };
        let mac = config.wake_mac.clone();
        let broadcast = config.wake_broadcast.clone();
        let mut app = Self { config: Arc::new(Mutex::new(config)), stats: Arc::new(Stats::default()),
            server: None, page: Page::Connect, relay, welcome, error: String::new(), wake_message: String::new(), mac, broadcast };
        if auto_start { app.start(); }
        app
    }

    fn english(&self) -> bool { self.config.lock().unwrap().language == "en" }
    fn text<'a>(&self, tr: &'a str, en: &'a str) -> &'a str { if self.english() { en } else { tr } }
    fn save(&self) { let _ = self.config.lock().unwrap().save(); }
    fn start(&mut self) {
        self.error.clear();
        match server::start(self.config.clone(), self.stats.clone(), self.relay) {
            Ok(handle) => self.server = Some(handle),
            Err(error) => self.error = error,
        }
    }
    fn stop(&mut self) { self.server.take(); }

    fn brand(ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(36.0, 36.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 10.0, ACCENT);
        let center = rect.center();
        let monitor = egui::Rect::from_center_size(center + Vec2::new(0.0, -2.0), Vec2::new(20.0, 14.0));
        ui.painter().rect_stroke(monitor, 2.0, Stroke::new(2.0, BG), egui::StrokeKind::Inside);
        ui.painter().line_segment([center + Vec2::new(-5.0, -2.0), center + Vec2::new(5.0, -2.0)], Stroke::new(2.0, BG));
        ui.painter().line_segment([center + Vec2::new(2.0, -5.0), center + Vec2::new(5.0, -2.0)], Stroke::new(2.0, BG));
        ui.painter().line_segment([center + Vec2::new(2.0, 1.0), center + Vec2::new(5.0, -2.0)], Stroke::new(2.0, BG));
        ui.painter().line_segment([center + Vec2::new(0.0, 5.0), center + Vec2::new(0.0, 10.0)], Stroke::new(2.0, BG));
        ui.painter().line_segment([center + Vec2::new(-5.0, 10.0), center + Vec2::new(5.0, 10.0)], Stroke::new(2.0, BG));
    }

    fn panel(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
        let content_width = (ui.available_width() - 50.0).max(0.0);
        Frame::new().fill(SURFACE).stroke(Stroke::new(1.0, BORDER)).corner_radius(14)
            .inner_margin(egui::Margin::same(24)).show(ui, |ui| { ui.set_min_width(content_width); contents(ui); });
    }

    fn welcome(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
        ui.add_space(56.0);
        ui.horizontal(|ui| { ui.add_space(245.0); Self::brand(ui); ui.add_space(8.0); ui.label(RichText::new("yViewer").size(23.0).strong()); });
        ui.add_space(75.0);
        let (title, body) = match self.welcome {
            0 => (self.text("Masaüstün, yanında.", "Your desktop, within reach."), self.text("Windows bilgisayarına özel ağından tarayıcıyla bağlan. Kurulum birkaç adım sürer.", "Open your Windows desktop from a browser on your private network. Setup takes only a few steps.")),
            1 => (self.text("Bağlantı anahtarını koru.", "Keep your access key private."), self.text("Bağlantı adresi bir erişim anahtarı taşır. Yalnızca güvendiğin kişilerle paylaş. Farklı ağlar için Tailscale kullan.", "The link carries an access key. Share it only with trusted people. Use Tailscale across networks.")),
            _ => (self.text("Kontrol sende.", "Stay in control."), self.text("Paylaşımı istediğin zaman başlatıp durdurabilirsin. Ses aktarımı görüntüleyicide ayrıca açılır.", "Start or stop sharing anytime. Audio is enabled separately in the viewer.")),
        };
        ui.label(RichText::new(title).size(34.0).strong());
        ui.add_space(19.0);
        ui.add_sized([560.0, 70.0], egui::Label::new(RichText::new(body).size(16.0).color(MUTED)).wrap());
        ui.add_space(27.0);
        ui.horizontal(|ui| {
            ui.add_space(250.0);
            if self.welcome > 0 && ui.add_sized([90.0, 42.0], egui::Button::new(self.text("Geri", "Back"))).clicked() { self.welcome -= 1; }
            if self.welcome < 2 {
                if ui.add_sized([150.0, 42.0], egui::Button::new(RichText::new(self.text("Devam et →", "Continue →")).color(BG)).fill(ACCENT)).clicked() { self.welcome += 1; }
            } else if ui.add_sized([150.0, 42.0], egui::Button::new(RichText::new(self.text("Başla →", "Get started →")).color(BG)).fill(ACCENT)).clicked() {
                self.welcome = 3; self.config.lock().unwrap().onboarding_complete = true; self.save();
            }
        });
        ui.add_space(33.0);
        ui.label(RichText::new(format!("0{}  /  03", self.welcome + 1)).size(12.0).color(MUTED));
        });
    }

    fn sidebar(&mut self, root: &mut egui::Ui) {
        egui::Panel::left("sidebar").exact_size(208.0).frame(Frame::new().fill(Color32::from_rgb(14, 23, 37)).inner_margin(egui::Margin::same(18)))
            .show(root, |ui| {
                ui.add_space(24.0);
                ui.horizontal(|ui| { Self::brand(ui); ui.add_space(7.0); ui.label(RichText::new("yViewer").size(19.0).strong()); });
                ui.add_space(28.0);
                ui.label(RichText::new(self.text("ÇALIŞMA ALANI", "WORKSPACE")).size(10.0).strong().color(MUTED));
                ui.add_space(12.0);
                if ui.add_sized([172.0, 40.0], egui::Button::new(self.text("Bağlantı", "Connection")).fill(if self.page == Page::Connect { Color32::from_rgb(30, 62, 78) } else { Color32::TRANSPARENT })).clicked() { self.page = Page::Connect; }
                ui.add_space(7.0);
                if ui.add_sized([172.0, 40.0], egui::Button::new(self.text("Uyandırma", "Wake on LAN")).fill(if self.page == Page::Wake { Color32::from_rgb(30, 62, 78) } else { Color32::TRANSPARENT })).clicked() { self.page = Page::Wake; }
                ui.add_space(7.0);
                if ui.add_sized([172.0, 40.0], egui::Button::new(self.text("Ayarlar", "Settings")).fill(if self.page == Page::Settings { Color32::from_rgb(30, 62, 78) } else { Color32::TRANSPARENT })).clicked() { self.page = Page::Settings; }
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.add_space(24.0);
                    ui.label(RichText::new("WINDOWS 10 / 11").size(10.0).color(MUTED));
                    ui.add_space(12.0);
                    let english = self.english();
                    egui::ComboBox::from_id_salt("language").selected_text(if english { "English" } else { "Türkçe" })
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(!english, "Türkçe").clicked() { self.config.lock().unwrap().language = "tr".into(); self.save(); }
                            if ui.selectable_label(english, "English").clicked() { self.config.lock().unwrap().language = "en".into(); self.save(); }
                        });
                });
            });
    }

    fn connect(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(if self.relay { self.text("Uyandırma aracısı", "Wake relay") } else { self.text("Bu bilgisayara bağlan", "Connect to this computer") }).size(27.0).strong());
        ui.label(RichText::new(if self.relay { self.text("Bu cihaz hedef PC'yi uyandırır; kendi ekranını paylaşmaz.", "This device wakes a target PC without sharing its own screen.") } else { self.text("Güvenilir ağdaki cihazlarından masaüstüne eriş.", "Access your desktop from devices on a trusted network.") }).color(MUTED));
        ui.add_space(27.0);
        Self::panel(ui, |ui| {
            ui.label(RichText::new(self.text("BAĞLANTI DURUMU", "CONNECTION STATUS")).size(11.0).strong().color(ACCENT));
            ui.add_space(12.0);
            ui.label(RichText::new(if self.server.is_some() { self.text("Bağlantı bekleniyor", "Ready for connection") } else { self.text("Paylaşım kapalı", "Sharing is off") }).size(20.0).strong().color(if self.server.is_some() { GREEN } else { Color32::WHITE }));
            ui.add_space(5.0);
            ui.label(RichText::new(format!("{} · {}", self.text("Cihaz", "Device"), std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows".into()))).color(MUTED));
            ui.add_space(22.0);
            ui.label(RichText::new(self.text("PAYLAŞIM BAĞLANTISI", "SHARE LINK")).size(11.0).strong().color(MUTED));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let link = self.server.as_ref().map(|handle| handle.link.as_str()).unwrap_or("—");
                ui.add_sized([400.0, 34.0], egui::TextEdit::singleline(&mut link.to_string()).interactive(false));
                if ui.add_enabled(self.server.is_some(), egui::Button::new(self.text("Kopyala", "Copy"))).clicked() { ui.ctx().copy_text(link.to_string()); }
            });
            ui.add_space(22.0);
            ui.horizontal(|ui| {
                if self.server.is_some() {
                    if ui.add_sized([170.0, 42.0], egui::Button::new(if self.relay { self.text("Aracıyı durdur", "Stop relay") } else { self.text("Paylaşımı durdur", "Stop sharing") }).fill(Color32::from_rgb(126, 59, 72))).clicked() { self.stop(); }
                } else if ui.add_sized([170.0, 42.0], egui::Button::new(RichText::new(if self.relay { self.text("Aracıyı başlat", "Start relay") } else { self.text("Paylaşımı başlat", "Start sharing") }).color(BG)).fill(ACCENT)).clicked() { self.start(); }
                ui.add_space(12.0);
            ui.label(RichText::new(format!("{}: {} · {}: {} ms", self.text("Görüntüleyici", "Viewers"), self.stats.viewers.load(Ordering::Relaxed), self.text("Kare süresi", "Frame time"), self.stats.frame_ms.load(Ordering::Relaxed))).color(MUTED));
            });
            if !self.error.is_empty() { ui.add_space(10.0); ui.colored_label(Color32::LIGHT_RED, &self.error); }
        });
        ui.add_space(16.0);
        Self::panel(ui, |ui| {
            ui.label(RichText::new(self.text("Özel ağ bağlantısı", "Private network connection")).strong());
            ui.add_space(7.0);
            ui.label(RichText::new(self.text("Bağlantı anahtarını yalnızca güvendiğin kişilerle paylaş. Farklı ağlardan erişim için Tailscale kullan.", "Share the access key only with people you trust. Use Tailscale to connect across networks.")).color(MUTED));
        });
    }

    fn wake(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(self.text("Bilgisayarı uyandır", "Wake a computer")).size(27.0).strong());
        ui.label(RichText::new(self.text("Aynı ağdaki hedef PC'ye Wake-on-LAN paketi gönder.", "Send a Wake-on-LAN packet to a target PC on the same network.")).color(MUTED));
        ui.add_space(27.0);
        Self::panel(ui, |ui| {
            ui.label(RichText::new("WAKE-ON-LAN").size(11.0).strong().color(ACCENT));
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| { ui.label(self.text("Hedef MAC adresi", "Target MAC address")); ui.add_sized([245.0, 34.0], egui::TextEdit::singleline(&mut self.mac)); });
                ui.add_space(16.0);
                ui.vertical(|ui| { ui.label(self.text("Yayın adresi", "Broadcast address")); ui.add_sized([245.0, 34.0], egui::TextEdit::singleline(&mut self.broadcast)); });
            });
            ui.add_space(20.0);
            if ui.button(self.text("Kaydet ve paketi gönder", "Save and send packet")).clicked() {
                { let mut config = self.config.lock().unwrap(); config.wake_mac = self.mac.trim().into(); config.wake_broadcast = self.broadcast.trim().into(); let _ = config.save(); }
                self.wake_message = match server::send_wake(&self.mac, &self.broadcast) { Ok(()) => self.text("Paket gönderildi. PC'nin açıldığını kontrol et.", "Packet sent. Check whether the PC starts.").into(), Err(error) => error };
            }
            if !self.wake_message.is_empty() { ui.add_space(12.0); ui.label(&self.wake_message); }
        });
        ui.add_space(16.0);
        Self::panel(ui, |ui| {
            ui.label(RichText::new(self.text("Nasıl çalışır?", "How it works")).strong()); ui.add_space(7.0);
            ui.label(RichText::new(self.text("Hedef PC'de Wake-on-LAN açık olmalı. Bu aracı, aynı ağda sürekli açık başka bir Windows cihazında çalıştır.", "Wake-on-LAN must be enabled on the target PC. Run this relay on another Windows device that stays on in the same network.")).color(MUTED));
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(self.text("Ayarlar", "Settings")).size(27.0).strong());
        ui.label(RichText::new(self.text("Erişimi ve başlangıç davranışını yönet.", "Manage access and startup behavior.")).color(MUTED));
        ui.add_space(27.0);
        Self::panel(ui, |ui| {
            ui.label(RichText::new(self.text("Erişim anahtarı", "Access key")).strong()); ui.add_space(8.0);
            ui.label(RichText::new(self.text("Bağlantı adresi yanlış kişiyle paylaşıldıysa anahtarı yenile.", "Rotate the key if the link was shared with the wrong person.")).color(MUTED));
            ui.add_space(12.0);
            if ui.button(self.text("Yeni anahtar oluştur", "Generate new key")).clicked() {
                self.stop(); { let mut config = self.config.lock().unwrap(); config.token = new_token(); let _ = config.save(); }
            }
        });
        ui.add_space(16.0);
        Self::panel(ui, |ui| {
            ui.label(RichText::new(self.text("Genel", "General")).strong()); ui.add_space(12.0);
            let mut autostart = self.config.lock().unwrap().autostart;
            if ui.checkbox(&mut autostart, if self.relay { self.text("Windows oturumu açılınca aracıyı başlat", "Start relay after Windows sign-in") } else { self.text("Windows oturumu açılınca paylaşımı başlat", "Start sharing after Windows sign-in") }).changed() {
                match startup::set(autostart, self.relay) {
                    Ok(()) => { self.config.lock().unwrap().autostart = autostart; self.save(); self.error.clear(); }
                    Err(error) => self.error = error,
                }
            }
            ui.add_space(12.0);
            if ui.button(self.text("Aktarım klasörünü aç", "Open transfers folder")).clicked() { let path = transfer_dir(); let _ = std::fs::create_dir_all(&path); let _ = open::that(path); }
            if !self.error.is_empty() { ui.add_space(10.0); ui.colored_label(Color32::LIGHT_RED, &self.error); }
        });
    }
}

impl eframe::App for HostApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG;
        visuals.window_fill = SURFACE;
        visuals.widgets.active.bg_fill = ACCENT;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(36, 73, 94);
        ctx.set_visuals(visuals);
        if self.welcome < 3 {
            egui::CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(egui::Margin::same(30))).show(ui, |ui| self.welcome(ui));
        } else {
            self.sidebar(ui);
            egui::CentralPanel::default().frame(Frame::new().fill(BG).inner_margin(egui::Margin::same(30))).show(ui, |ui| {
                match self.page { Page::Connect => self.connect(ui), Page::Wake => self.wake(ui), Page::Settings => self.settings(ui) }
            });
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }
}

pub fn launch(config: Config, relay: bool, auto_start: bool) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([860.0, 610.0]).with_min_inner_size([860.0, 610.0])
            .with_max_inner_size([860.0, 610.0]), ..Default::default()
    };
    eframe::run_native("yViewer", options, Box::new(move |_| Ok(Box::new(HostApp::new(config, relay, auto_start)))))
}
