use crate::platform::{AppEntry, Plat};
use crate::store::{self, Store};
use crate::{drawer, home, settings, sheet, theme, Data, Screen, UiState, Act};
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

pub const ICON_PX: usize = 128;
pub const SELF_PKG: &str = "dev.rust.launcher";

pub(crate) enum Msg {
    Apps(Vec<AppEntry>),
    Icon(String, i64, Vec<u8>),
}

pub struct App {
    pub(crate) plat: Option<Arc<Plat>>,
    pub(crate) tx: Sender<Msg>,
    pub(crate) rx: Receiver<Msg>,
    pub(crate) scanning: Arc<AtomicBool>,
    pub(crate) stamps: HashMap<String, i64>,
    pub(crate) d: Data,
    pub(crate) s: UiState,
    pub(crate) was_focused: bool,
    pub(crate) last_insets: f64,
    pub(crate) toast: Option<(String, f64)>,
    pub(crate) crash: Option<String>,
    pub(crate) crash_path: PathBuf,
}

impl App {
    pub fn new(plat: Option<Arc<Plat>>, ctx: &egui::Context, dir: PathBuf) -> App {
        let (tx, rx) = channel();
        let crash_path = dir.join("crash.txt");
        let crash = std::fs::read_to_string(&crash_path).ok().filter(|s| !s.trim().is_empty());
        let store = Store::load(dir);
        let mut app = App {
            plat,
            tx,
            rx,
            scanning: Arc::new(AtomicBool::new(false)),
            stamps: HashMap::new(),
            d: Data { apps: vec![], icons: HashMap::new(), store, insets: (28.0, 12.0) },
            s: UiState::default(),
            was_focused: true,
            last_insets: -10.0,
            toast: None,
            crash,
            crash_path,
        };
        if app.plat.is_none() {
            app.crash = Some("JNI baslatilamadi (Plat::new basarisiz).".to_string());
        }
        app.spawn_scan(ctx, false);
        app
    }

    pub(crate) fn spawn_scan(&self, ctx: &egui::Context, force: bool) {
        let Some(plat) = self.plat.clone() else { return };
        if self.scanning.swap(true, Ordering::SeqCst) {
            return;
        }
        let (tx, ctx, flag) = (self.tx.clone(), ctx.clone(), self.scanning.clone());
        let dir = self.d.store.dir.clone();
        let have = if force { HashMap::new() } else { self.stamps.clone() };
        let mut prio: Vec<String> = self.d.store.favs.clone();
        prio.extend(self.d.store.pinned.iter().cloned());
        prio.extend(self.d.store.top_used(8));
        std::thread::spawn(move || {
            let apps = plat.list_apps(SELF_PKG);
            let _ = tx.send(Msg::Apps(apps.clone()));
            ctx.request_repaint();
            let mut order: Vec<&AppEntry> = apps.iter().collect();
            order.sort_by_key(|a| !prio.contains(&a.pkg));
            for a in order {
                if have.get(&a.pkg) == Some(&a.stamp) {
                    continue;
                }
                let data = store::icon_get(&dir, &a.pkg, a.stamp, ICON_PX).or_else(|| {
                    let d = plat.icon(&a.pkg, ICON_PX as i32)?;
                    store::icon_put(&dir, &a.pkg, a.stamp, &d);
                    Some(d)
                });
                if let Some(d) = data {
                    let _ = tx.send(Msg::Icon(a.pkg.clone(), a.stamp, d));
                    ctx.request_repaint();
                }
            }
            flag.store(false, Ordering::SeqCst);
        });
    }

    fn drain(&mut self, ctx: &egui::Context) {
        let mut n = 0;
        while n < 10 {
            match self.rx.try_recv() {
                Ok(Msg::Apps(v)) => {
                    self.d.icons.retain(|k, _| v.iter().any(|a| &a.pkg == k));
                    self.stamps.retain(|k, _| v.iter().any(|a| &a.pkg == k));
                    self.d.apps = v;
                }
                Ok(Msg::Icon(pkg, stamp, px)) => {
                    let img = egui::ColorImage::from_rgba_unmultiplied([ICON_PX, ICON_PX], &px);
                    let tex = ctx.load_texture(pkg.clone(), img, egui::TextureOptions::LINEAR);
                    self.d.icons.insert(pkg.clone(), tex);
                    self.stamps.insert(pkg, stamp);
                }
                Err(_) => return,
            }
            n += 1;
        }
        ctx.request_repaint();
    }

    pub(crate) fn say(&mut self, msg: &str, now: f64) {
        self.toast = Some((msg.to_string(), now + 2.2));
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.drain(ctx);
        let now = ctx.input(|i| i.time);
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if focused && !self.was_focused {
            self.spawn_scan(ctx, false);
            if self.s.screen() == Screen::Home {
                self.s.close_drawer();
                self.s.menu = None;
            }
        }
        self.was_focused = focused;

        if now - self.last_insets > 1.5 {
            if let Some(p) = &self.plat {
                let (t, b) = p.insets();
                let k = ctx.pixels_per_point();
                self.d.insets = (t / k, (b / k).max(10.0));
            }
            self.last_insets = now;
        }

        let back = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if back {
            if self.s.menu.is_some() {
                self.s.menu = None;
            } else if self.s.kb {
                self.s.kb = false;
            } else if self.s.drawer {
                self.s.close_drawer();
            } else if self.s.screen() == Screen::Hidden {
                self.s.screen = Some(Screen::Settings);
            } else {
                self.s.screen = Some(Screen::Home);
            }
        }

        let mut acts: Vec<Act> = Vec::new();
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            let full = ui.max_rect();
            let pal = self.d.pal();
            theme::gradient(ui.painter(), full, pal.top, pal.bot);
            match self.s.screen() {
                Screen::Home => {
                    home::draw(ui, &self.d, &mut self.s, &mut acts);
                    let t = ctx.animate_bool_with_time(egui::Id::new("drawer_anim"), self.s.drawer, 0.2);
                    if t > 0.001 {
                        drawer::draw(ui, &self.d, &mut self.s, &mut acts, t);
                    }
                }
                Screen::Settings => settings::draw(ui, &self.d, &mut acts),
                Screen::Hidden => settings::hidden(ui, &self.d, &mut acts),
            }
            if let Some(pkg) = self.s.menu.clone() {
                sheet::draw(ui, &self.d, &mut self.s, &mut acts, &pkg);
            }
            if let Some(msg) = self.crash.clone() {
                sheet::crash_dialog(ui, &msg, &mut acts);
            }
        });
        self.apply(acts, ctx, now);

        if let Some((m, until)) = self.toast.clone() {
            if now < until {
                let full = ctx.screen_rect();
                let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("toast")));
                let c = Pos2::new(full.center().x, full.bottom() - self.d.insets.1 - 150.0);
                let w = (m.chars().count() as f32 * 8.5 + 40.0).min(full.width() - 24.0);
                p.rect_filled(Rect::from_center_size(c, Vec2::new(w, 40.0)), 20.0, Color32::from_black_alpha(215));
                p.text(c, egui::Align2::CENTER_CENTER, &m, egui::FontId::proportional(14.0), Color32::WHITE);
                ctx.request_repaint_after(Duration::from_millis(400));
            } else {
                self.toast = None;
            }
        }
        let n = theme::now();
        ctx.request_repaint_after(Duration::from_secs((61 - n.s).max(1) as u64));
    }
}
