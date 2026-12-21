use crate::app::App;
use crate::{store, theme, Act};
use eframe::egui;

impl App {
    pub(crate) fn apply(&mut self, acts: Vec<Act>, ctx: &egui::Context, now: f64) {
        for a in acts {
            let plat = self.plat.clone();
            match a {
                Act::Launch(pkg) => {
                    if let (Some(p), Some(app)) = (&plat, self.d.find(&pkg).cloned()) {
                        p.launch(&app.pkg, &app.cls);
                        self.d.store.bump(&pkg);
                    }
                    self.s.close_drawer();
                }
                Act::Menu(pkg) => {
                    if let Some(p) = &plat {
                        p.haptic();
                    }
                    self.s.menu = Some(pkg);
                }
                Act::Web(q) => {
                    if let Some(p) = &plat {
                        p.open_url(&format!("https://www.google.com/search?q={}", theme::url_encode(&q)));
                    }
                    self.s.close_drawer();
                }
                Act::Shade => {
                    if let Some(p) = &plat {
                        p.expand_shade();
                    }
                }
                Act::Go(sc) => {
                    self.s.screen = Some(sc);
                    self.s.close_drawer();
                }
                Act::TogglePin(p) => match self.d.store.toggle_pin(&p) {
                    Ok(true) => self.say("Ana ekrana sabitlendi", now),
                    Ok(false) => self.say("Ana ekrandan kaldırıldı", now),
                    Err(e) => self.say(e, now),
                },
                Act::ToggleFav(p) => match self.d.store.toggle_fav(&p) {
                    Ok(true) => self.say("Dock'a eklendi", now),
                    Ok(false) => self.say("Dock'tan çıkarıldı", now),
                    Err(e) => self.say(e, now),
                },
                Act::Hide(p, h) => {
                    self.d.store.hide(&p, h);
                    self.say(if h { "Gizlendi (Ayarlar'dan geri getirilir)" } else { "Gösterildi" }, now);
                }
                Act::Info(p) => {
                    if let Some(pl) = &plat {
                        pl.app_info(&p);
                    }
                }
                Act::Uninstall(p) => {
                    if let Some(pl) = &plat {
                        pl.uninstall(&p);
                    }
                }
                Act::SetCfg(c) => {
                    self.d.store.cfg = c;
                    self.d.store.save();
                }
                Act::HomeSettings => {
                    if let Some(pl) = &plat {
                        pl.home_settings();
                    }
                }
                Act::Rescan => {
                    store::icon_clear(&self.d.store.dir);
                    self.stamps.clear();
                    self.spawn_scan(ctx, true);
                    self.say("Simgeler yenileniyor…", now);
                }
                Act::ClearCrash => {
                    let _ = std::fs::remove_file(&self.crash_path);
                    self.crash = None;
                }
            }
        }
    }
}

