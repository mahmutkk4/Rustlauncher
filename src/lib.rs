mod apps;

use android_activity::AndroidApp;
use apps::{launch, list_apps, AppEntry};
use eframe::egui;

struct Launcher {
    app: AndroidApp,
    all: Vec<AppEntry>,
    query: String,
}

impl eframe::App for Launcher {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(24.0);
            ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("Ara…").desired_width(f32::INFINITY));
            ui.add_space(8.0);
            let q = self.query.to_lowercase();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for a in self.all.iter().filter(|a| q.is_empty() || a.label.to_lowercase().contains(&q)) {
                    if ui.add_sized([ui.available_width(), 56.0], egui::Button::new(&a.label)).clicked() {
                        let _ = launch(&self.app, &a.package);
                    }
                }
            });
        });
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
    let all = list_apps(&app).unwrap_or_default();
    let _ = eframe::run_native("Launcher", opts, Box::new(move |_| Ok(Box::new(Launcher { app, all, query: String::new() }))));
}
