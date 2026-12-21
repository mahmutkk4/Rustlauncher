//! Rust Launcher: ana ekran, uygulama cekmecesi, ayarlar.
mod actions;
mod app;
mod drawer;
mod home;
mod platform;
mod settings;
mod sheet;
mod store;
mod theme;
mod widgets;

use eframe::egui;
use platform::AppEntry;
use std::collections::HashMap;
use store::{Cfg, Store};
use theme::PALETTES;

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Home,
    Settings,
    Hidden,
}

pub enum Act {
    Launch(String),
    Menu(String),
    Web(String),
    Shade,
    Go(Screen),
    TogglePin(String),
    ToggleFav(String),
    Hide(String, bool),
    Info(String),
    Uninstall(String),
    SetCfg(Cfg),
    HomeSettings,
    Rescan,
    ClearCrash,
}

pub struct Data {
    pub apps: Vec<AppEntry>,
    pub icons: HashMap<String, egui::TextureHandle>,
    pub store: Store,
    pub insets: (f32, f32),
}

impl Data {
    pub fn find(&self, pkg: &str) -> Option<&AppEntry> {
        self.apps.iter().find(|a| a.pkg == pkg)
    }
    pub fn pal(&self) -> &'static theme::Palette {
        &PALETTES[self.store.cfg.theme.min(PALETTES.len() - 1)]
    }
    pub fn style(&self) -> widgets::CellStyle {
        widgets::CellStyle { icon: self.store.cfg.icon_pt(), labels: self.store.cfg.labels }
    }
    pub fn cell_h(&self) -> f32 {
        self.store.cfg.icon_pt() + if self.store.cfg.labels { 40.0 } else { 26.0 }
    }
}

#[derive(Default)]
pub struct UiState {
    pub drawer: bool,
    pub query: String,
    pub kb: bool,
    pub menu: Option<String>,
    pub scroll_to: Option<f32>,
    pub swipe: f32,
    pub screen: Option<Screen>,
}

impl UiState {
    pub fn screen(&self) -> Screen {
        self.screen.unwrap_or(Screen::Home)
    }
    pub fn close_drawer(&mut self) {
        self.drawer = false;
        self.kb = false;
        self.query.clear();
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    let dir = app.internal_data_path().unwrap_or_else(|| std::path::PathBuf::from("/data/local/tmp"));
    let crash_path = dir.join("crash.txt");
    let cp = crash_path.clone();
    std::panic::set_hook(Box::new(move |info| {
        let _ = std::fs::write(&cp, format!("{info}"));
    }));
    let plat = platform::Plat::new(&app).map(std::sync::Arc::new);
    let mut opts = eframe::NativeOptions::default();
    let a = app.clone();
    opts.event_loop_builder = Some(Box::new(move |b| {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        b.with_android_app(a);
    }));
    let r = eframe::run_native(
        "Rust Launcher",
        opts,
        Box::new(move |cc| {
            theme::setup_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(app::App::new(plat, &cc.egui_ctx, dir)))
        }),
    );
    if let Err(e) = r {
        let _ = std::fs::write(&crash_path, format!("run_native: {e}"));
    }
}
