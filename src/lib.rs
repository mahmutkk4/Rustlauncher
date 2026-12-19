mod sys {
    use android_activity::AndroidApp;
    use jni::objects::{JByteBuffer, JObject, JString, JValue};
    use jni::{JNIEnv, JavaVM};

    pub const ICON_PX: i32 = 128;

    #[derive(Clone)]
    pub struct AppEntry {
        pub label: String,
        pub package: String,
    }

    fn jstr(env: &mut JNIEnv, o: JObject) -> jni::errors::Result<String> {
        Ok(env.get_string(&JString::from(o))?.into())
    }

    pub fn list_apps(app: &AndroidApp) -> jni::errors::Result<Vec<AppEntry>> {
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut _)? };
        let mut env = vm.attach_current_thread()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as *mut _) };

        let pm = env
            .call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?
            .l()?;
        let action = env.new_string("android.intent.action.MAIN")?;
        let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
        let cat = env.new_string("android.intent.category.LAUNCHER")?;
        env.call_method(&intent, "addCategory", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&cat)])?;
        let list = env
            .call_method(&pm, "queryIntentActivities", "(Landroid/content/Intent;I)Ljava/util/List;",
                &[JValue::Object(&intent), JValue::Int(0)])?
            .l()?;
        let n = env.call_method(&list, "size", "()I", &[])?.i()?;

        let mut out = Vec::with_capacity(n as usize);
        for i in 0..n {
            let entry = env.with_local_frame(16, |env| -> jni::errors::Result<AppEntry> {
                let ri = env.call_method(&list, "get", "(I)Ljava/lang/Object;", &[JValue::Int(i)])?.l()?;
                let ai = env.get_field(&ri, "activityInfo", "Landroid/content/pm/ActivityInfo;")?.l()?;
                let pkg = env.get_field(&ai, "packageName", "Ljava/lang/String;")?.l()?;
                let package = jstr(env, pkg)?;
                let cs = env
                    .call_method(&ri, "loadLabel", "(Landroid/content/pm/PackageManager;)Ljava/lang/CharSequence;",
                        &[JValue::Object(&pm)])?
                    .l()?;
                let s = env.call_method(&cs, "toString", "()Ljava/lang/String;", &[])?.l()?;
                Ok(AppEntry { label: jstr(env, s)?, package })
            })?;
            out.push(entry);
        }
        out.sort_by_key(|a| a.label.to_lowercase());
        Ok(out)
    }

    pub fn load_icon(app: &AndroidApp, package: &str) -> jni::errors::Result<Vec<u8>> {
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut _)? };
        let mut env = vm.attach_current_thread()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as *mut _) };
        let r = env.with_local_frame(32, |env| -> jni::errors::Result<Vec<u8>> {
            let pm = env
                .call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?
                .l()?;
            let pkg = env.new_string(package)?;
            let drawable = env
                .call_method(&pm, "getApplicationIcon", "(Ljava/lang/String;)Landroid/graphics/drawable/Drawable;",
                    &[JValue::Object(&pkg)])?
                .l()?;
            let cfg = env
                .get_static_field("android/graphics/Bitmap$Config", "ARGB_8888", "Landroid/graphics/Bitmap$Config;")?
                .l()?;
            let bitmap = env
                .call_static_method("android/graphics/Bitmap", "createBitmap",
                    "(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;",
                    &[JValue::Int(ICON_PX), JValue::Int(ICON_PX), JValue::Object(&cfg)])?
                .l()?;
            let canvas = env.new_object("android/graphics/Canvas", "(Landroid/graphics/Bitmap;)V", &[JValue::Object(&bitmap)])?;
            env.call_method(&drawable, "setBounds", "(IIII)V",
                &[JValue::Int(0), JValue::Int(0), JValue::Int(ICON_PX), JValue::Int(ICON_PX)])?;
            env.call_method(&drawable, "draw", "(Landroid/graphics/Canvas;)V", &[JValue::Object(&canvas)])?;
            let len = (ICON_PX * ICON_PX * 4) as usize;
            let buf = env
                .call_static_method("java/nio/ByteBuffer", "allocateDirect", "(I)Ljava/nio/ByteBuffer;",
                    &[JValue::Int(len as i32)])?
                .l()?;
            env.call_method(&bitmap, "copyPixelsToBuffer", "(Ljava/nio/Buffer;)V", &[JValue::Object(&buf)])?;
            let jbb = JByteBuffer::from(buf);
            let ptr = env.get_direct_buffer_address(&jbb)?;
            let v = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec();
            Ok(v)
        });
        if r.is_err() {
            let _ = env.exception_clear();
        }
        r
    }

    pub fn launch(app: &AndroidApp, package: &str) -> jni::errors::Result<()> {
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut _)? };
        let mut env = vm.attach_current_thread()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as *mut _) };
        let pm = env
            .call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?
            .l()?;
        let pkg = env.new_string(package)?;
        let intent = env
            .call_method(&pm, "getLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;",
                &[JValue::Object(&pkg)])?
            .l()?;
        if !intent.is_null() {
            env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
        }
        Ok(())
    }
}

use android_activity::AndroidApp;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Vec2};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;
use sys::{launch, list_apps, load_icon, AppEntry, ICON_PX};

enum Msg {
    Apps(Vec<AppEntry>),
    Icon(String, Vec<u8>),
}

#[derive(Clone, Copy)]
enum Tap {
    None,
    Click,
    Long,
}

fn spawn_loader(app: AndroidApp, tx: Sender<Msg>, ctx: egui::Context, known: HashSet<String>) {
    std::thread::spawn(move || {
        let apps = list_apps(&app).unwrap_or_default();
        let _ = tx.send(Msg::Apps(apps.clone()));
        ctx.request_repaint();
        for a in apps.iter().filter(|a| !known.contains(&a.package)) {
            if let Ok(px) = load_icon(&app, &a.package) {
                let _ = tx.send(Msg::Icon(a.package.clone(), px));
                ctx.request_repaint();
            }
        }
    });
}

fn clock() -> (String, String) {
    const G: [&str; 7] = ["Pazar", "Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi"];
    const A: [&str; 12] = [
        "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık",
    ];
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        (
            format!("{:02}:{:02}", tm.tm_hour, tm.tm_min),
            format!("{}, {} {}", G[(tm.tm_wday as usize) % 7], tm.tm_mday, A[(tm.tm_mon as usize) % 12]),
        )
    }
}

fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        let mut t: String = s.chars().take(n - 1).collect();
        t.push('…');
        t
    } else {
        s.to_string()
    }
}

fn gradient(p: &egui::Painter, r: Rect, top: Color32, bot: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.right_bottom(), bot);
    m.colored_vertex(r.left_bottom(), bot);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(m));
}

fn setup_fonts(ctx: &egui::Context) {
    for path in [
        "/system/fonts/Roboto-Regular.ttf",
        "/system/fonts/NotoSans-Regular.ttf",
        "/system/fonts/MiSans-Regular.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert("sys".to_owned(), egui::FontData::from_owned(bytes));
            if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                list.insert(0, "sys".to_owned());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

fn app_cell(ui: &mut egui::Ui, rect: Rect, a: &AppEntry, tex: Option<&egui::TextureHandle>, tag: &str) -> Tap {
    let id = egui::Id::new((tag, &a.package));
    let r = ui.interact(rect, id, Sense::click());
    let down = r.is_pointer_button_down_on();
    let lp_id = id.with("lp");
    let fired: bool = ui.ctx().data_mut(|d| d.get_temp::<bool>(lp_id)).unwrap_or(false);
    let mut tap = Tap::None;
    if down {
        let (held, still) = ui.input(|i| {
            let held = i.pointer.press_start_time().map(|t| i.time - t).unwrap_or(0.0);
            let still = match (i.pointer.press_origin(), i.pointer.latest_pos()) {
                (Some(p0), Some(p1)) => p0.distance(p1) < 12.0,
                _ => true,
            };
            (held, still)
        });
        if !fired && held > 0.5 && still {
            tap = Tap::Long;
            ui.ctx().data_mut(|d| d.insert_temp(lp_id, true));
        }
        ui.ctx().request_repaint();
    } else {
        if r.clicked() && !fired {
            tap = Tap::Click;
        }
        if fired {
            ui.ctx().data_mut(|d| d.insert_temp(lp_id, false));
        }
    }

    let p = ui.painter_at(rect);
    let isz = 56.0;
    let cx = rect.center().x;
    let scale = if down { 0.92 } else { 1.0 };
    let icon_rect = Rect::from_center_size(Pos2::new(cx, rect.top() + 10.0 + isz / 2.0), Vec2::splat(isz * scale));
    match tex {
        Some(t) => {
            p.image(t.id(), icon_rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            p.rect_filled(icon_rect, 14.0, Color32::from_white_alpha(30));
        }
    }
    p.text(
        Pos2::new(cx, rect.top() + 10.0 + isz + 6.0),
        Align2::CENTER_TOP,
        short(&a.label, 10),
        FontId::proportional(12.5),
        Color32::from_gray(235),
    );
    tap
}

struct Launcher {
    app: AndroidApp,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    apps: Vec<AppEntry>,
    icons: HashMap<String, egui::TextureHandle>,
    favs: Vec<String>,
    favs_path: Option<std::path::PathBuf>,
    query: String,
    drawer: bool,
    swipe: f32,
    toast: Option<(String, f64)>,
}

impl Launcher {
    fn new(app: AndroidApp, ctx: egui::Context) -> Self {
        let (tx, rx) = channel();
        let favs_path = app.internal_data_path().map(|p| p.join("favs.txt"));
        let favs: Vec<String> = favs_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| s.lines().map(|l| l.to_string()).filter(|l| !l.is_empty()).collect())
            .unwrap_or_default();
        spawn_loader(app.clone(), tx.clone(), ctx, HashSet::new());
        Launcher {
            app,
            tx,
            rx,
            apps: Vec::new(),
            icons: HashMap::new(),
            favs,
            favs_path,
            query: String::new(),
            drawer: false,
            swipe: 0.0,
            toast: None,
        }
    }

    fn save_favs(&self) {
        if let Some(p) = &self.favs_path {
            let _ = std::fs::write(p, self.favs.join("\n"));
        }
    }

    fn toggle_fav(&mut self, pkg: &str, now: f64) {
        let label = self.apps.iter().find(|a| a.package == pkg).map(|a| a.label.clone()).unwrap_or_default();
        if let Some(pos) = self.favs.iter().position(|f| f == pkg) {
            self.favs.remove(pos);
            self.toast = Some((format!("{} favorilerden çıkarıldı", label), now + 2.0));
        } else if self.favs.len() >= 5 {
            self.toast = Some(("Dock dolu (en fazla 5 uygulama)".to_string(), now + 2.0));
        } else {
            self.favs.push(pkg.to_string());
            self.toast = Some((format!("{} favorilere eklendi", label), now + 2.0));
        }
        self.save_favs();
    }

    fn home_ui(&mut self, ui: &mut egui::Ui) -> (Option<String>, Option<String>) {
        let mut launch_pkg = None;
        let mut toggle = None;
        let full = ui.max_rect();
        let bg = ui.interact(full, egui::Id::new("home_bg"), Sense::click_and_drag());
        if bg.dragged() {
            self.swipe += bg.drag_delta().y;
        }
        if bg.drag_stopped() {
            if self.swipe < -50.0 {
                self.drawer = true;
            }
            self.swipe = 0.0;
        }

        let (hm, date) = clock();
        ui.painter().text(
            Pos2::new(full.center().x, full.top() + 150.0),
            Align2::CENTER_CENTER,
            hm,
            FontId::proportional(84.0),
            Color32::WHITE,
        );
        ui.painter().text(
            Pos2::new(full.center().x, full.top() + 215.0),
            Align2::CENTER_CENTER,
            date,
            FontId::proportional(18.0),
            Color32::from_gray(200),
        );

        let cw = 78.0;
        let ch = 92.0;
        let dock_idx: Vec<usize> = self
            .favs
            .iter()
            .filter_map(|f| self.apps.iter().position(|a| &a.package == f))
            .take(5)
            .collect();
        let dock_h = ch + 16.0;
        let dock_bottom = full.bottom() - 56.0;
        if dock_idx.is_empty() {
            let msg = if self.apps.is_empty() {
                "Yükleniyor…"
            } else {
                "Tüm uygulamalar için yukarı kaydır\nDock'a eklemek için uygulamaya uzun bas"
            };
            ui.painter().text(
                Pos2::new(full.center().x, dock_bottom - 50.0),
                Align2::CENTER_CENTER,
                msg,
                FontId::proportional(14.0),
                Color32::from_gray(170),
            );
        } else {
            let w = cw * dock_idx.len() as f32 + 24.0;
            let dock = Rect::from_center_size(Pos2::new(full.center().x, dock_bottom - dock_h / 2.0), Vec2::new(w, dock_h));
            ui.painter().rect_filled(dock, 28.0, Color32::from_white_alpha(28));
            for (k, &i) in dock_idx.iter().enumerate() {
                let r = Rect::from_min_size(
                    Pos2::new(dock.left() + 12.0 + k as f32 * cw, dock.top() + 8.0),
                    Vec2::new(cw, ch),
                );
                let a = &self.apps[i];
                match app_cell(ui, r, a, self.icons.get(&a.package), "dock") {
                    Tap::Click => launch_pkg = Some(a.package.clone()),
                    Tap::Long => toggle = Some(a.package.clone()),
                    Tap::None => {}
                }
            }
        }
        ui.painter().rect_filled(
            Rect::from_center_size(Pos2::new(full.center().x, full.bottom() - 24.0), Vec2::new(40.0, 5.0)),
            3.0,
            Color32::from_white_alpha(120),
        );
        (launch_pkg, toggle)
    }

    fn drawer_ui(&mut self, ui: &mut egui::Ui) -> (Option<String>, Option<String>) {
        let mut launch_pkg = None;
        let mut toggle = None;
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, Color32::from_black_alpha(110));

        let head = Rect::from_min_size(full.min, Vec2::new(full.width(), 88.0));
        let hr = ui.interact(head, egui::Id::new("drawer_head"), Sense::click_and_drag());
        if hr.dragged() {
            self.swipe += hr.drag_delta().y;
        }
        if hr.drag_stopped() {
            if self.swipe > 50.0 {
                self.drawer = false;
                self.query.clear();
            }
            self.swipe = 0.0;
        }
        ui.painter().rect_filled(
            Rect::from_center_size(Pos2::new(full.center().x, full.top() + 30.0), Vec2::new(44.0, 5.0)),
            3.0,
            Color32::from_white_alpha(130),
        );
        let rr = Rect::from_center_size(Pos2::new(full.right() - 44.0, full.top() + 30.0), Vec2::new(64.0, 36.0));
        let rf = ui.interact(rr, egui::Id::new("refresh"), Sense::click());
        ui.painter().text(rr.center(), Align2::CENTER_CENTER, "Yenile", FontId::proportional(12.0), Color32::from_gray(190));
        if rf.clicked() {
            let known: HashSet<String> = self.icons.keys().cloned().collect();
            spawn_loader(self.app.clone(), self.tx.clone(), ui.ctx().clone(), known);
        }

        ui.add_space(52.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.add_sized(
                [full.width() - 40.0, 44.0],
                egui::TextEdit::singleline(&mut self.query).hint_text("Uygulama ara"),
            );
        });
        ui.add_space(8.0);

        let q = self.query.to_lowercase();
        let idx: Vec<usize> = self
            .apps
            .iter()
            .enumerate()
            .filter(|(_, a)| q.is_empty() || a.label.to_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect();
        let cols = 4usize;
        let cw = (full.width() - 16.0) / cols as f32;
        let ch = 96.0;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if idx.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(if self.apps.is_empty() { "Yükleniyor…" } else { "Sonuç yok" });
                });
            }
            for chunk in idx.chunks(cols) {
                let (row, _) = ui.allocate_exact_size(Vec2::new(full.width(), ch), Sense::hover());
                if !ui.is_rect_visible(row) {
                    continue;
                }
                for (j, &i) in chunk.iter().enumerate() {
                    let r = Rect::from_min_size(Pos2::new(row.left() + 8.0 + j as f32 * cw, row.top()), Vec2::new(cw, ch));
                    let a = &self.apps[i];
                    match app_cell(ui, r, a, self.icons.get(&a.package), "drawer") {
                        Tap::Click => launch_pkg = Some(a.package.clone()),
                        Tap::Long => toggle = Some(a.package.clone()),
                        Tap::None => {}
                    }
                }
            }
            ui.add_space(60.0);
        });
        (launch_pkg, toggle)
    }
}

impl eframe::App for Launcher {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Apps(v) => self.apps = v,
                Msg::Icon(pkg, px) => {
                    let s = ICON_PX as usize;
                    let img = egui::ColorImage::from_rgba_premultiplied([s, s], &px);
                    let tex = ctx.load_texture(pkg.clone(), img, egui::TextureOptions::LINEAR);
                    self.icons.insert(pkg, tex);
                }
            }
        }
        ctx.request_repaint_after(Duration::from_secs(15));
        let now = ctx.input(|i| i.time);
        if self.drawer && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.drawer = false;
            self.query.clear();
        }

        let mut result: (Option<String>, Option<String>) = (None, None);
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            let full = ui.max_rect();
            gradient(ui.painter(), full, Color32::from_rgb(34, 24, 66), Color32::from_rgb(8, 10, 22));
            result = if self.drawer { self.drawer_ui(ui) } else { self.home_ui(ui) };
        });

        if let Some(pkg) = result.0 {
            let _ = launch(&self.app, &pkg);
            self.drawer = false;
            self.query.clear();
        }
        if let Some(pkg) = result.1 {
               self.toggle_fav(&pkg, now);
        }

        let msg = self.toast.as_ref().filter(|(_, u)| now < *u).map(|(m, _)| m.clone());
        match msg {
            Some(m) => {
                let full = ctx.screen_rect();
                let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("toast")));
                let c = Pos2::new(full.center().x, full.bottom() - 130.0);
                let r = Rect::from_center_size(c, Vec2::new((m.chars().count() as f32 * 9.0 + 40.0).min(full.width() - 20.0), 40.0));
                p.rect_filled(r, 20.0, Color32::from_black_alpha(210));
                p.text(c, Align2::CENTER_CENTER, m, FontId::proportional(14.0), Color32::WHITE);
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            None => self.toast = None,
        }
    }
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    let mut opts = eframe::NativeOptions::default();
    let a = app.clone();
    opts.event_loop_builder = Some(Box::new(move |b| {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        b.with_android_app(a);
    }));
    let _ = eframe::run_native(
        "Launcher",
        opts,
        Box::new(move |cc| {
            setup_fonts(&cc.egui_ctx);
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(Launcher::new(app, cc.egui_ctx.clone())))
        }),
    );
}
