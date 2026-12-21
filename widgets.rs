//! Ortak arayuz parcalari: dokunma/uzun basma, uygulama hucresi, dugmeler, klavye.
use crate::platform::AppEntry;
use crate::theme::text_center;
use eframe::egui::{Align2, Color32, FontId, Id, Pos2, Rect, Sense, TextureHandle, Ui, Vec2};

#[derive(Clone, Copy, PartialEq)]
pub enum Tap {
    None,
    Click,
    Long,
}

/// Tiklama + uzun basma (0.45 sn). Ikinci deger: parmak su an basili mi.
pub fn tap(ui: &mut Ui, rect: Rect, id: Id) -> (Tap, bool) {
    let r = ui.interact(rect, id, Sense::click());
    let down = r.is_pointer_button_down_on();
    let key = id.with("lp");
    let fired = ui.ctx().data_mut(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    if down {
        let (held, still) = ui.input(|i| {
            let held = i.pointer.press_start_time().map(|t| i.time - t).unwrap_or(0.0);
            let still = match (i.pointer.press_origin(), i.pointer.latest_pos()) {
                (Some(a), Some(b)) => a.distance(b) < 10.0,
                _ => true,
            };
            (held, still)
        });
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
        if !fired && held > 0.45 && still {
            ui.ctx().data_mut(|d| d.insert_temp(key, true));
            return (Tap::Long, true);
        }
        (Tap::None, true)
    } else {
        if fired {
            ui.ctx().data_mut(|d| d.insert_temp(key, false));
        }
        (if r.clicked() && !fired { Tap::Click } else { Tap::None }, false)
    }
}

pub struct CellStyle {
    pub icon: f32,
    pub labels: bool,
}

pub fn app_cell(ui: &mut Ui, rect: Rect, a: &AppEntry, tex: Option<&TextureHandle>, st: &CellStyle, tag: &str, active: bool) -> Tap {
    let (t, down) = if active { tap(ui, rect, Id::new((tag, &a.pkg))) } else { (Tap::None, false) };
    let p = ui.painter_at(rect);
    let cx = rect.center().x;
    let total = st.icon + if st.labels { 22.0 } else { 0.0 };
    let top = rect.center().y - total / 2.0;
    let sz = if down { st.icon * 0.9 } else { st.icon };
    let ir = Rect::from_center_size(Pos2::new(cx, top + st.icon / 2.0), Vec2::splat(sz));
    match tex {
        Some(tx) => {
            p.image(tx.id(), ir, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            p.rect_filled(ir, st.icon * 0.24, Color32::from_white_alpha(28));
        }
    }
    if st.labels {
        text_center(&p, ui.ctx(), cx, top + st.icon + 5.0, &a.label, 12.0, Color32::from_gray(235), rect.width() - 4.0);
    }
    t
}

/// Yuvarlak kose dugme/hap. Tiklaninca true.
pub fn pill(ui: &mut Ui, rect: Rect, text: &str, fill: Color32, fg: Color32, id: &str) -> bool {
    let r = ui.interact(rect, Id::new(id), Sense::click());
    let f = if r.is_pointer_button_down_on() { fill.gamma_multiply(1.5) } else { fill };
    ui.painter().rect_filled(rect, rect.height() / 2.0, f);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(14.5), fg);
    r.clicked()
}

/// Dikdortgen satir dugmesi (ayar listeleri). Tiklaninca true.
pub fn row_button(ui: &mut Ui, rect: Rect, text: &str, right: &str, id: &str) -> bool {
    let r = ui.interact(rect, Id::new(id), Sense::click());
    let f = if r.is_pointer_button_down_on() { Color32::from_white_alpha(34) } else { Color32::from_white_alpha(16) };
    ui.painter().rect_filled(rect, 14.0, f);
    ui.painter().text(Pos2::new(rect.left() + 16.0, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(15.5), Color32::from_gray(240));
    if !right.is_empty() {
        ui.painter().text(Pos2::new(rect.right() - 16.0, rect.center().y), Align2::RIGHT_CENTER, right, FontId::proportional(14.0), Color32::from_gray(170));
    }
    r.clicked()
}

/// Ust sagdaki uc nokta (menu) dugmesi.
pub fn dots(ui: &mut Ui, center: Pos2, id: &str) -> bool {
    let rect = Rect::from_center_size(center, Vec2::splat(44.0));
    let r = ui.interact(rect, Id::new(id), Sense::click());
    let c = if r.is_pointer_button_down_on() { Color32::WHITE } else { Color32::from_gray(200) };
    for dy in [-7.0, 0.0, 7.0] {
        ui.painter().circle_filled(Pos2::new(center.x, center.y + dy), 2.4, c);
    }
    r.clicked()
}

pub enum Kb {
    None,
    Char(char),
    Back,
    Space,
    Done,
}

/// Ekranda cizilen Turkce Q klavye (sistem klavyesine bagimli degil).
pub fn keyboard(ui: &mut Ui, rect: Rect, accent: Color32, done: &str) -> Kb {
    const ROWS: [&str; 3] = ["qwertyuıopğü", "asdfghjklşi", "zxcvbnmöç"];
    let rh = rect.height() / 4.0;
    let kw = rect.width() / 12.0;
    let mut out = Kb::None;
    ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(120));
    for (ri, row) in ROWS.iter().enumerate() {
        let n = row.chars().count() as f32;
        let x0 = rect.center().x - n * kw / 2.0;
        for (ci, ch) in row.chars().enumerate() {
            let k = Rect::from_min_size(Pos2::new(x0 + ci as f32 * kw, rect.top() + ri as f32 * rh), Vec2::new(kw, rh)).shrink(2.5);
            let r = ui.interact(k, Id::new(("kb", ch)), Sense::click());
            let f = if r.is_pointer_button_down_on() { accent.gamma_multiply(0.7) } else { Color32::from_white_alpha(30) };
            ui.painter().rect_filled(k, 8.0, f);
            ui.painter().text(k.center(), Align2::CENTER_CENTER, ch.to_uppercase().to_string(), FontId::proportional(18.0), Color32::WHITE);
            if r.clicked() {
                out = Kb::Char(ch);
            }
        }
    }
    let y = rect.top() + 3.0 * rh;
    let w = rect.width();
    let parts: [(f32, f32, &str, Kb); 3] = [(0.0, 0.22, "Sil", Kb::Back), (0.22, 0.78, "boşluk", Kb::Space), (0.78, 1.0, done, Kb::Done)];
    for (n, (a, b, label, kind)) in parts.into_iter().enumerate() {
        let k = Rect::from_min_max(Pos2::new(rect.left() + w * a, y), Pos2::new(rect.left() + w * b, y + rh)).shrink(2.5);
        let r = ui.interact(k, Id::new(("kbx", n)), Sense::click());
        let f = if r.is_pointer_button_down_on() { accent.gamma_multiply(0.7) } else { Color32::from_white_alpha(22) };
        ui.painter().rect_filled(k, 8.0, f);
        ui.painter().text(k.center(), Align2::CENTER_CENTER, label, FontId::proportional(15.0), Color32::WHITE);
        if r.clicked() {
            out = kind;
        }
    }
    out
}
