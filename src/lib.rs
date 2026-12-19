mod apps {
    use android_activity::AndroidApp;
    use jni::objects::{JObject, JString, JValue};
    use jni::{JNIEnv, JavaVM};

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
