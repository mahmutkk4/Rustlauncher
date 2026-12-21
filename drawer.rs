//! Uygulama cekmecesi: arama, sik kullanilanlar, A-Z dizin, ekran klavyesi.
use crate::platform::AppEntry;
use crate::theme::{fold, gradient, letter_of};
use crate::widgets::{app_cell, dots, keyboard, pill, Kb, Tap};
use crate::{Act, Data, Screen, UiState};
use eframe::egui::{Align2, Color32, FontId, Id, Pos2, Rect, ScrollArea, Sense, Ui, UiBuilder, Vec2};

pub fn draw(ui: &mut Ui, d: &Data, s: &mut UiState, acts: &mut Vec<Act>, t: f32) {
    let full = ui.max_rect();
    let (it, ib) = d.insets;
    let pal = d.pal();
    let cfg = &d.store.cfg;
    ui.painter().rect_filled(full, 0.0, Color32::from_black_alpha((130.0 * t) as u8));
    let panel = full.translate(Vec2::new(0.0, (1.0 - t) * full.height()));
    ui.interact(panel, Id::new("drawer_block"), Sense::click_and_drag());
    let p = ui.painter_at(panel);
    gradient(&p, panel, pal.top, pal.bot);

    // Ust serit: kaydirarak veya tutamaca dokunarak kapat
    let band = Rect::from_min_size(panel.min, Vec2::new(panel.width(), it + 70.0));
    let bd = ui.interact(band, Id::new("drawer_band"), Sense::drag());
    if bd.dragged() {
        s.swipe += bd.drag_delta().y;
    }
    if bd.drag_stopped() {
        if s.swipe > 50.0 {
            s.close_drawer();
        }
        s.swipe = 0.0;
    }
    let hy = panel.top() + it + 8.0;
    let handle = Rect::from_center_size(Pos2::new(panel.center().x, hy + 4.0), Vec2::new(160.0, 30.0));
    if ui.interact(handle, Id::new("drawer_handle"), Sense::click()).clicked() {
        s.close_drawer();
    }
    p.rect_filled(Rect::from_center_size(Pos2::new(panel.center().x, hy + 4.0), Vec2::new(44.0, 5.0)), 3.0, Color32::from_white_alpha(130));

    // Arama cubugu
    let sb = Rect::from_min_size(Pos2::new(16.0, hy + 24.0), Vec2::new(panel.width() - 16.0 - 64.0, 46.0));
    if ui.interact(sb, Id::new("drawer_search"), Sense::click()).clicked() {
        s.kb = true;
    }
    p.rect_filled(sb, 23.0, Color32::from_white_alpha(32));
    if s.kb {
        p.rect_stroke(sb, 23.0, eframe::egui::Stroke::new(1.5_f32, pal.accent));
    }
    let (txt, col) = if s.query.is_empty() {
        ("Uygulama ara".to_string(), Color32::from_gray(150))
    } else {
        (format!("{}{}", s.query, if s.kb { "│" } else { "" }), Color32::WHITE)
    };
    p.text(Pos2::new(sb.left() + 20.0, sb.center().y), Align2::LEFT_CENTER, txt, FontId::proportional(16.5), col);
    if dots(ui, Pos2::new(panel.right() - 34.0, sb.center().y), "drawer_dots") {
        acts.push(Act::Go(Screen::Settings));
    }

    // Liste
    let q = fold(s.query.trim());
    let mut list: Vec<&AppEntry> = d.apps.iter().filter(|a| !d.store.hidden.contains(&a.pkg)).filter(|a| q.is_empty() || a.key.contains(&q)).collect();
    if !q.is_empty() {
        list.sort_by_key(|a| (!a.key.starts_with(&q), a.key.clone()));
    }
    let st = d.style();
    let ch = d.cell_h();
    let cols = cfg.cols;
    let mut y = sb.bottom() + 10.0;

    if q.is_empty() {
        let top: Vec<&AppEntry> = d.store.top_used(cols).iter().filter_map(|p| d.find(p)).collect();
        if !top.is_empty() {
            p.text(Pos2::new(20.0, y + 6.0), Align2::LEFT_CENTER, "Sık kullanılan", FontId::proportional(12.5), Color32::from_gray(160));
            y += 16.0;
            let cw = (panel.width() - 16.0) / cols as f32;
            for (k, a) in top.iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(8.0 + k as f32 * cw, y), Vec2::new(cw, ch));
                match app_cell(ui, r, a, d.icons.get(&a.pkg), &st, "freq", true) {
                    Tap::Click => acts.push(Act::Launch(a.pkg.clone())),
                    Tap::Long => acts.push(Act::Menu(a.pkg.clone())),
                    Tap::None => {}
                }
            }
            y += ch + 6.0;
        }
    } else {
        let wr = Rect::from_min_size(Pos2::new(16.0, y), Vec2::new(panel.width() - 32.0, 42.0));
        if pill(ui, wr, &format!("“{}” için web'de ara", s.query.trim()), pal.accent.gamma_multiply(0.45), Color32::WHITE, "drawer_web") {
            acts.push(Act::Web(s.query.trim().to_string()));
        }
        y += 50.0;
    }

    let kb_h = 4.0 * 46.0;
    let kb_rect = Rect::from_min_size(Pos2::new(panel.left(), panel.bottom() - ib - kb_h - 4.0), Vec2::new(panel.width(), kb_h));
    let grid_top = y;
    let grid_bot = if s.kb { kb_rect.top() - 4.0 } else { panel.bottom() - ib };
    let grid = Rect::from_min_max(Pos2::new(panel.left(), grid_top), Pos2::new(panel.right(), grid_bot.max(grid_top + 60.0)));
    let idx_w = if q.is_empty() { 26.0 } else { 0.0 };
    let cw = (grid.width() - idx_w - 8.0) / cols as f32;
    let rows = (list.len() + cols - 1) / cols;

    if list.is_empty() {
        let msg = if d.apps.is_empty() { "Yükleniyor…" } else { "Sonuç yok" };
        p.text(grid.center_top() + Vec2::new(0.0, 60.0), Align2::CENTER_CENTER, msg, FontId::proportional(15.0), Color32::from_gray(160));
    }
    let mut sa = ScrollArea::vertical().auto_shrink([false, false]).id_salt("grid");
    if let Some(off) = s.scroll_to.take() {
        sa = sa.vertical_scroll_offset(off);
    }
    ui.allocate_new_ui(UiBuilder::new().max_rect(grid), |ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        sa.show_rows(ui, ch, rows, |ui, range| {
            for row in range {
                let (rr, _) = ui.allocate_exact_size(Vec2::new(grid.width() - idx_w, ch), Sense::hover());
                for c in 0..cols {
                    let Some(a) = list.get(row * cols + c) else { break };
                    let r = Rect::from_min_size(Pos2::new(rr.left() + 8.0 + c as f32 * cw, rr.top()), Vec2::new(cw, ch));
                    match app_cell(ui, r, a, d.icons.get(&a.pkg), &st, "grid", true) {
                        Tap::Click => acts.push(Act::Launch(a.pkg.clone())),
                        Tap::Long => acts.push(Act::Menu(a.pkg.clone())),
                        Tap::None => {}
                    }
                }
            }
        });
    });

    // A-Z dizin
    if q.is_empty() && !list.is_empty() {
        let mut letters: Vec<(char, usize)> = Vec::new();
        for (i, a) in list.iter().enumerate() {
            let l = letter_of(&a.key);
            if !letters.iter().any(|x| x.0 == l) {
                letters.push((l, i / cols));
            }
        }
        let ir = Rect::from_min_max(Pos2::new(panel.right() - idx_w, grid.top() + 6.0), Pos2::new(panel.right() - 2.0, grid.bottom() - 6.0));
        let r = ui.interact(ir, Id::new("az_index"), Sense::click_and_drag());
        let n = letters.len() as f32;
        let mut active: Option<usize> = None;
        if r.dragged() || r.is_pointer_button_down_on() {
            if let Some(pos) = r.interact_pointer_pos() {
                let k = (((pos.y - ir.top()) / ir.height()) * n).floor().clamp(0.0, n - 1.0) as usize;
                active = Some(k);
                s.scroll_to = Some(letters[k].1 as f32 * ch);
            }
        }
        for (k, (l, _)) in letters.iter().enumerate() {
            let c = Pos2::new(ir.center().x, ir.top() + (k as f32 + 0.5) * ir.height() / n);
            let col = if active == Some(k) { pal.accent } else { Color32::from_gray(165) };
            ui.painter().text(c, Align2::CENTER_CENTER, l.to_string(), FontId::proportional(10.5), col);
        }
        if let Some(k) = active {
            let c = grid.center();
            ui.painter().circle_filled(c, 38.0, Color32::from_black_alpha(190));
            ui.painter().text(c, Align2::CENTER_CENTER, letters[k].0.to_string(), FontId::proportional(36.0), Color32::WHITE);
        }
    }

    // Ekran klavyesi
    if s.kb {
        let done = if !q.is_empty() && !list.is_empty() { "Git" } else { "Bitti" };
        match keyboard(ui, kb_rect, pal.accent, done) {
            Kb::Char(c) => {
                s.query.push(c);
                s.scroll_to = Some(0.0);
            }
            Kb::Space => s.query.push(' '),
            Kb::Back => {
                s.query.pop();
                s.scroll_to = Some(0.0);
            }
            Kb::Done => match list.first() {
                Some(a) if !q.is_empty() => acts.push(Act::Launch(a.pkg.clone())),
                _ => s.kb = false,
            },
            Kb::None => {}
        }
    }
}
