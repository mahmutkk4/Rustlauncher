//! Renkler, metin yardimcilari, saat.
use eframe::egui::{self, Color32, Painter, Pos2, Rect};
use std::sync::Arc;

pub struct Palette {
    pub name: &'static str,
    pub top: Color32,
    pub bot: Color32,
    pub accent: Color32,
}

pub static PALETTES: [Palette; 5] = [
    Palette { name: "Mor", top: Color32::from_rgb(40, 28, 78), bot: Color32::from_rgb(8, 10, 24), accent: Color32::from_rgb(150, 120, 255) },
    Palette { name: "Mavi", top: Color32::from_rgb(18, 48, 92), bot: Color32::from_rgb(6, 12, 28), accent: Color32::from_rgb(90, 170, 255) },
    Palette { name: "Yesil", top: Color32::from_rgb(16, 62, 56), bot: Color32::from_rgb(6, 16, 18), accent: Color32::from_rgb(70, 210, 160) },
    Palette { name: "Gun batimi", top: Color32::from_rgb(88, 38, 62), bot: Color32::from_rgb(20, 10, 22), accent: Color32::from_rgb(255, 130, 110) },
    Palette { name: "Siyah", top: Color32::from_rgb(14, 14, 16), bot: Color32::from_rgb(0, 0, 0), accent: Color32::from_rgb(200, 200, 210) },
];

/// Arama icin Turkce karakterleri sadelestirir (ç->c, ş->s, ı->i ...).
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .filter(|c| *c != '\u{307}')
        .map(|c| match c {
            'ı' | 'î' | 'í' | 'ì' | 'ï' => 'i',
            'ş' => 's',
            'ç' => 'c',
            'ğ' => 'g',
            'ö' | 'ó' | 'ò' | 'ô' => 'o',
            'ü' | 'ú' | 'ù' | 'û' => 'u',
            'â' | 'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            c => c,
        })
        .collect()
}

pub fn letter_of(key: &str) -> char {
    match key.chars().next() {
        Some(c) if c.is_ascii_alphabetic() => c.to_ascii_uppercase(),
        _ => '#',
    }
}

pub fn gradient(p: &Painter, r: Rect, top: Color32, bot: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.right_bottom(), bot);
    m.colored_vertex(r.left_bottom(), bot);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(m));
}

fn galley(ctx: &egui::Context, text: &str, size: f32, color: Color32, max_w: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), egui::FontId::proportional(size), color, max_w);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    ctx.fonts(|f| f.layout_job(job))
}

/// Yatayda ortalanmis, tek satir, sigmazsa "..." ile kesilen metin.
pub fn text_center(p: &Painter, ctx: &egui::Context, cx: f32, y: f32, text: &str, size: f32, color: Color32, max_w: f32) {
    let g = galley(ctx, text, size, color, max_w);
    let pos = Pos2::new(cx - g.size().x / 2.0, y);
    p.galley(pos, g, color);
}

pub struct Now {
    pub h: i32,
    pub m: i32,
    pub s: i32,
    pub wday: usize,
    pub mday: i32,
    pub mon: usize,
}

pub fn now() -> Now {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        Now { h: tm.tm_hour, m: tm.tm_min, s: tm.tm_sec, wday: (tm.tm_wday as usize) % 7, mday: tm.tm_mday, mon: (tm.tm_mon as usize) % 12 }
    }
}

pub fn clock_text(n: &Now, h24: bool) -> String {
    if h24 {
        format!("{:02}:{:02}", n.h, n.m)
    } else {
        let h = if n.h % 12 == 0 { 12 } else { n.h % 12 };
        format!("{}:{:02}", h, n.m)
    }
}

pub fn date_text(n: &Now) -> String {
    const G: [&str; 7] = ["Pazar", "Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi"];
    const A: [&str; 12] = ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];
    format!("{}, {} {}", G[n.wday], n.mday, A[n.mon])
}

pub fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{:02X}", b));
        }
    }
    o
}

pub fn setup_fonts(ctx: &egui::Context) {
    if let Ok(bytes) = std::fs::read("/system/fonts/Roboto-Regular.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("sys".to_owned(), egui::FontData::from_owned(bytes));
        if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            list.insert(0, "sys".to_owned());
        }
        ctx.set_fonts(fonts);
    }
}

