//! Uygulamaya uzun basinca acilan alt menu.
use crate::widgets::row_button;
use crate::{Act, Data, UiState};
use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, Rounding, Sense, Ui, Vec2};

pub fn draw(ui: &mut Ui, d: &Data, s: &mut UiState, acts: &mut Vec<Act>, pkg: &str) {
    let Some(a) = d.find(pkg) else {
        s.menu = None;
        return;
    };
    let full = ui.max_rect();
    let ib = d.insets.1;
    let pinned = d.store.pinned.iter().any(|p| p == pkg);
    let fav = d.store.favs.iter().any(|p| p == pkg);
    let rows: Vec<(&str, Act)> = vec![
        (if pinned { "Ana ekrandan kaldır" } else { "Ana ekrana sabitle" }, Act::TogglePin(pkg.to_string())),
        (if fav { "Dock'tan çıkar" } else { "Dock'a ekle" }, Act::ToggleFav(pkg.to_string())),
        ("Gizle", Act::Hide(pkg.to_string(), true)),
        ("Uygulama bilgisi", Act::Info(pkg.to_string())),
        ("Kaldır", Act::Uninstall(pkg.to_string())),
    ];
    let rh = 52.0;
    let h = 84.0 + rows.len() as f32 * rh + ib + 12.0;
    let sheet = Rect::from_min_max(Pos2::new(full.left(), full.bottom() - h), full.max);

    let scrim = ui.interact(full, Id::new("sheet_scrim"), Sense::click());
    ui.painter().rect_filled(full, 0.0, Color32::from_black_alpha(150));
    ui.interact(sheet, Id::new("sheet_block"), Sense::click_and_drag());
    ui.painter().rect_filled(sheet, Rounding { nw: 26.0, ne: 26.0, sw: 0.0, se: 0.0 }, Color32::from_rgb(30, 30, 38));

    let ic = Rect::from_center_size(Pos2::new(sheet.left() + 44.0, sheet.top() + 44.0), Vec2::splat(46.0));
    match d.icons.get(pkg) {
        Some(t) => {
            ui.painter().image(t.id(), ic, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            ui.painter().rect_filled(ic, 11.0, Color32::from_white_alpha(28));
        }
    }
    ui.painter().text(Pos2::new(sheet.left() + 78.0, sheet.top() + 44.0), Align2::LEFT_CENTER, &a.label, FontId::proportional(19.0), Color32::WHITE);

    for (i, (label, act)) in rows.into_iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(sheet.left() + 14.0, sheet.top() + 84.0 + i as f32 * rh), Vec2::new(sheet.width() - 28.0, rh - 6.0));
        if row_button(ui, r, label, "", &format!("sheet_row_{i}")) {
            acts.push(act);
            s.menu = None;
        }
    }
    if scrim.clicked() {
        s.menu = None;
    }
}

pub fn crash_dialog(ui: &mut egui::Ui, msg: &str, acts: &mut Vec<Act>) {
    let full = ui.max_rect();
    ui.interact(full, egui::Id::new("crash_block"), egui::Sense::click_and_drag());
    ui.painter().rect_filled(full, 0.0, Color32::from_black_alpha(200));
    let box_r = Rect::from_center_size(full.center(), Vec2::new(full.width() - 32.0, 340.0));
    ui.painter().rect_filled(box_r, 20.0, Color32::from_rgb(32, 20, 24));
    ui.painter().text(box_r.left_top() + Vec2::new(18.0, 20.0), egui::Align2::LEFT_TOP, "Önceki çalışmada hata oluştu", egui::FontId::proportional(17.0), Color32::from_rgb(255, 140, 130));
    let short: String = msg.chars().take(700).collect();
    let job = egui::text::LayoutJob::simple(short, egui::FontId::monospace(11.5), Color32::from_gray(220), box_r.width() - 36.0);
    let g = ui.ctx().fonts(|f| f.layout_job(job));
    ui.painter().with_clip_rect(Rect::from_min_max(box_r.min + Vec2::new(0.0, 52.0), box_r.max - Vec2::new(0.0, 64.0))).galley(box_r.left_top() + Vec2::new(18.0, 56.0), g, Color32::WHITE);
    let br = Rect::from_center_size(Pos2::new(box_r.center().x, box_r.bottom() - 32.0), Vec2::new(140.0, 40.0));
    if crate::widgets::pill(ui, br, "Tamam", Color32::from_rgb(90, 60, 70), Color32::WHITE, "crash_ok") {
        acts.push(Act::ClearCrash);
    }
}

