//! Ana ekran: saat, sabitlenen uygulamalar, arama cubugu, dock.
use crate::theme::{clock_text, date_text, now};
use crate::widgets::{app_cell, dots, pill, tap, Tap};
use crate::{Act, Data, Screen, UiState};
use eframe::egui::{Align2, Color32, FontId, Id, Pos2, Rect, Sense, Ui, Vec2};

pub fn draw(ui: &mut Ui, d: &Data, s: &mut UiState, acts: &mut Vec<Act>) {
    let full = ui.max_rect();
    let (it, ib) = d.insets;
    let pal = d.pal();
    let cfg = &d.store.cfg;

    // Bos alana uzun basinca ayarlar; yukari kaydirinca cekmece, asagi kaydirinca bildirimler.
    if tap(ui, full, Id::new("home_bg")).0 == Tap::Long {
        acts.push(Act::Go(Screen::Settings));
    }
    let drag = ui.interact(full, Id::new("home_drag"), Sense::drag());
    if drag.dragged() {
        s.swipe += drag.drag_delta().y;
    }
    if drag.drag_stopped() {
        if s.swipe < -45.0 {
            s.drawer = true;
            s.kb = false;
        } else if s.swipe > 45.0 {
            acts.push(Act::Shade);
        }
        s.swipe = 0.0;
    }

    let n = now();
    let p = ui.painter();
    p.text(Pos2::new(full.center().x, it + 78.0), Align2::CENTER_CENTER, clock_text(&n, cfg.h24), FontId::proportional(78.0), Color32::WHITE);
    p.text(Pos2::new(full.center().x, it + 138.0), Align2::CENTER_CENTER, date_text(&n), FontId::proportional(17.0), Color32::from_gray(205));
    if dots(ui, Pos2::new(full.right() - 30.0, it + 28.0), "home_dots") {
        acts.push(Act::Go(Screen::Settings));
    }

    // Sabitlenen uygulamalar
    let st = d.style();
    let cols = cfg.cols;
    let ch = d.cell_h();
    let cw = (full.width() - 32.0) / cols as f32;
    let y0 = it + 180.0;
    let pins: Vec<_> = d.store.pinned.iter().filter_map(|p| d.find(p)).collect();
    if pins.is_empty() {
        let c = Pos2::new(full.center().x, y0 + 70.0);
        ui.painter().text(c, Align2::CENTER_CENTER, "Tüm uygulamalar için yukarı kaydır\nSeçenekler için uygulamaya uzun bas", FontId::proportional(14.0), Color32::from_gray(160));
    }
    for (k, a) in pins.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(16.0 + (k % cols) as f32 * cw, y0 + (k / cols) as f32 * ch), Vec2::new(cw, ch));
        match app_cell(ui, r, a, d.icons.get(&a.pkg), &st, "pin", true) {
            Tap::Click => acts.push(Act::Launch(a.pkg.clone())),
            Tap::Long => acts.push(Act::Menu(a.pkg.clone())),
            Tap::None => {}
        }
    }

    // Dock
    let dock_st = crate::widgets::CellStyle { icon: 50.0, labels: false };
    let favs: Vec<_> = d.store.favs.iter().filter_map(|p| d.find(p)).collect();
    let slot = 68.0;
    let dock_w = (favs.len().max(1) as f32 * slot + 20.0).max(150.0).min(full.width() - 24.0);
    let dock = Rect::from_center_size(Pos2::new(full.center().x, full.bottom() - ib - 14.0 - 39.0), Vec2::new(dock_w, 78.0));
    ui.painter().rect_filled(dock, 28.0, Color32::from_white_alpha(30));
    if favs.is_empty() {
        ui.painter().text(dock.center(), Align2::CENTER_CENTER, "Dock", FontId::proportional(13.0), Color32::from_gray(150));
    }
    let x0 = dock.center().x - favs.len() as f32 * slot / 2.0;
    for (k, a) in favs.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(x0 + k as f32 * slot, dock.top()), Vec2::new(slot, dock.height()));
        match app_cell(ui, r, a, d.icons.get(&a.pkg), &dock_st, "dock", true) {
            Tap::Click => acts.push(Act::Launch(a.pkg.clone())),
            Tap::Long => acts.push(Act::Menu(a.pkg.clone())),
            Tap::None => {}
        }
    }

    // Arama cubugu
    let sr = Rect::from_center_size(Pos2::new(full.center().x, dock.top() - 14.0 - 23.0), Vec2::new(full.width() - 40.0, 46.0));
    if pill(ui, sr, "Uygulama ara", Color32::from_white_alpha(30), pal.accent.gamma_multiply(1.1), "home_search") {
        s.drawer = true;
        s.kb = true;
    }
}
