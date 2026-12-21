//! Ayarlar ve gizli uygulamalar ekranlari.
use crate::store::Cfg;
use crate::theme::PALETTES;
use crate::widgets::{pill, row_button};
use crate::{Act, Data, Screen};
use eframe::egui::{Align2, Color32, FontId, Id, Pos2, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder, Vec2};

fn header(ui: &mut Ui, d: &Data, title: &str, back: Screen, acts: &mut Vec<Act>) -> f32 {
    let full = ui.max_rect();
    let it = d.insets.0;
    let br = Rect::from_min_size(Pos2::new(14.0, it + 12.0), Vec2::new(92.0, 40.0));
    if pill(ui, br, "‹ Geri", Color32::from_white_alpha(30), Color32::WHITE, "set_back") {
        acts.push(Act::Go(back));
    }
    ui.painter().text(Pos2::new(full.center().x, it + 32.0), Align2::CENTER_CENTER, title, FontId::proportional(20.0), Color32::WHITE);
    it + 70.0
}

/// Etiket + secenek dugmeleri. Secilen indeks degisirse Some(yeni).
fn chips(ui: &mut Ui, x: f32, y: f32, w: f32, label: &str, opts: &[&str], sel: usize, accent: Color32, id: &str) -> Option<usize> {
    ui.painter().text(Pos2::new(x + 4.0, y + 8.0), Align2::LEFT_CENTER, label, FontId::proportional(13.5), Color32::from_gray(170));
    let cw = w / opts.len() as f32;
    let mut out = None;
    for (i, o) in opts.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(x + i as f32 * cw, y + 20.0), Vec2::new(cw, 42.0)).shrink2(Vec2::new(3.0, 0.0));
        let on = i == sel;
        let fill = if on { accent.gamma_multiply(0.55) } else { Color32::from_white_alpha(18) };
        if pill(ui, r, o, fill, Color32::WHITE, &format!("{id}_{i}")) {
            out = Some(i);
        }
    }
    out
}

pub fn draw(ui: &mut Ui, d: &Data, acts: &mut Vec<Act>) {
    let full = ui.max_rect();
    let top = header(ui, d, "Ayarlar", Screen::Home, acts);
    let pal = d.pal();
    let mut cfg: Cfg = d.store.cfg.clone();
    let before = (cfg.cols, cfg.icon, cfg.labels, cfg.theme, cfg.h24);
    let area = Rect::from_min_max(Pos2::new(full.left(), top), Pos2::new(full.right(), full.bottom() - d.insets.1));
    ui.allocate_new_ui(UiBuilder::new().max_rect(area), |ui| {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let w = area.width() - 32.0;
            let x = area.left() + 16.0;
            let (r, _) = ui.allocate_exact_size(Vec2::new(area.width(), 900.0), Sense::hover());
            let mut y = r.top() + 4.0;

            ui.painter().text(Pos2::new(x + 4.0, y + 8.0), Align2::LEFT_CENTER, "Tema", FontId::proportional(13.5), Color32::from_gray(170));
            let sz = w / PALETTES.len() as f32;
            for (i, pl) in PALETTES.iter().enumerate() {
                let c = Pos2::new(x + sz * (i as f32 + 0.5), y + 50.0);
                let rr = Rect::from_center_size(c, Vec2::splat(44.0));
                if ui.interact(rr, Id::new(("theme", i)), Sense::click()).clicked() {
                    cfg.theme = i;
                }
                ui.painter().circle_filled(c, 19.0, pl.accent);
                if i == cfg.theme {
                    ui.painter().circle_stroke(c, 24.0, Stroke::new(2.5_f32, Color32::WHITE));
                }
            }
            y += 92.0;
            if let Some(v) = chips(ui, x, y, w, "Sütun sayısı", &["4", "5"], cfg.cols - 4, pal.accent, "cols") {
                cfg.cols = v + 4;
            }
            y += 78.0;
            if let Some(v) = chips(ui, x, y, w, "Simge boyutu", &["Küçük", "Orta", "Büyük"], cfg.icon, pal.accent, "isz") {
                cfg.icon = v;
            }
            y += 78.0;
            if let Some(v) = chips(ui, x, y, w, "Uygulama adları", &["Göster", "Gizle"], if cfg.labels { 0 } else { 1 }, pal.accent, "lbl") {
                cfg.labels = v == 0;
            }
            y += 78.0;
            if let Some(v) = chips(ui, x, y, w, "Saat biçimi", &["24 saat", "12 saat"], if cfg.h24 { 0 } else { 1 }, pal.accent, "h24") {
                cfg.h24 = v == 0;
            }
            y += 88.0;
            let hidden = d.store.hidden.len();
            let row = |y: f32| Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, 50.0));
            if row_button(ui, row(y), "Gizli uygulamalar", &format!("{hidden}  ›"), "set_hidden") {
                acts.push(Act::Go(Screen::Hidden));
            }
            y += 58.0;
            if row_button(ui, row(y), "Varsayılan ana ekran yap", "›", "set_home") {
                acts.push(Act::HomeSettings);
            }
            y += 58.0;
            if row_button(ui, row(y), "Simgeleri yenile", "›", "set_rescan") {
                acts.push(Act::Rescan);
            }
            y += 70.0;
            ui.painter().text(Pos2::new(r.center().x, y), Align2::CENTER_CENTER, "Rust Launcher 1.0  •  Rust + egui", FontId::proportional(12.5), Color32::from_gray(130));
        });
    });
    if before != (cfg.cols, cfg.icon, cfg.labels, cfg.theme, cfg.h24) {
        acts.push(Act::SetCfg(cfg));
    }
}

pub fn hidden(ui: &mut Ui, d: &Data, acts: &mut Vec<Act>) {
    let full = ui.max_rect();
    let top = header(ui, d, "Gizli uygulamalar", Screen::Settings, acts);
    let list: Vec<_> = d.apps.iter().filter(|a| d.store.hidden.contains(&a.pkg)).collect();
    if list.is_empty() {
        ui.painter().text(Pos2::new(full.center().x, top + 80.0), Align2::CENTER_CENTER, "Gizli uygulama yok", FontId::proportional(15.0), Color32::from_gray(160));
        return;
    }
    let area = Rect::from_min_max(Pos2::new(full.left(), top), Pos2::new(full.right(), full.bottom() - d.insets.1));
    ui.allocate_new_ui(UiBuilder::new().max_rect(area), |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, 60.0, list.len(), |ui, range| {
            for i in range {
                let (r, _) = ui.allocate_exact_size(Vec2::new(area.width(), 60.0), Sense::hover());
                let a = list[i];
                ui.painter().text(Pos2::new(r.left() + 24.0, r.center().y), Align2::LEFT_CENTER, &a.label, FontId::proportional(16.0), Color32::WHITE);
                let b = Rect::from_center_size(Pos2::new(r.right() - 70.0, r.center().y), Vec2::new(100.0, 38.0));
                if pill(ui, b, "Göster", Color32::from_white_alpha(36), Color32::WHITE, &format!("unhide_{}", a.pkg)) {
                    acts.push(Act::Hide(a.pkg.clone(), false));
                }
            }
        });
    });
}
