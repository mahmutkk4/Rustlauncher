//! Android ile konusan katman (JNI): uygulama listesi, ikonlar, baslatma, ayarlar.
use android_activity::AndroidApp;
use jni::errors::Result as JResult;
use jni::objects::{GlobalRef, JObject, JValue};
use jni::{JNIEnv, JavaVM};

#[derive(Clone)]
pub struct AppEntry {
    pub label: String,
    pub key: String,
    pub pkg: String,
    pub cls: String,
    pub stamp: i64,
}

pub struct Plat {
    vm: JavaVM,
    act: GlobalRef,
}

const NEW_TASK: i32 = 0x1000_0000;

impl Plat {
    pub fn new(app: &AndroidApp) -> Option<Plat> {
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut _) }.ok()?;
        let act = {
            let env = vm.attach_current_thread().ok()?;
            let raw = unsafe { JObject::from_raw(app.activity_as_ptr() as *mut _) };
            env.new_global_ref(&raw).ok()?
        };
        Some(Plat { vm, act })
    }

    fn run<T>(&self, f: impl FnOnce(&mut JNIEnv, &JObject) -> JResult<T>) -> Option<T> {
        let mut env = self.vm.attach_current_thread().ok()?;
        let act = self.act.as_obj();
        let r = env.with_local_frame(64, |env| f(env, act));
        if r.is_err() {
            let _ = env.exception_clear();
        }
        r.ok()
    }

    pub fn list_apps(&self, skip_pkg: &str) -> Vec<AppEntry> {
        self.run(|env, act| {
            let pm = pm(env, act)?;
            let action = env.new_string("android.intent.action.MAIN")?;
            let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
            let cat = env.new_string("android.intent.category.LAUNCHER")?;
            env.call_method(&intent, "addCategory", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&cat)])?;
            let list = env
                .call_method(&pm, "queryIntentActivities", "(Landroid/content/Intent;I)Ljava/util/List;", &[JValue::Object(&intent), JValue::Int(0)])?
                .l()?;
            let n = env.call_method(&list, "size", "()I", &[])?.i()?;
            let mut out: Vec<AppEntry> = Vec::new();
            for i in 0..n {
                let e = env.with_local_frame(24, |env| -> JResult<AppEntry> {
                    let ri = env.call_method(&list, "get", "(I)Ljava/lang/Object;", &[JValue::Int(i)])?.l()?;
                    let ai = env.get_field(&ri, "activityInfo", "Landroid/content/pm/ActivityInfo;")?.l()?;
                    let pkg = jstring_field(env, &ai, "packageName")?;
                    let cls = jstring_field(env, &ai, "name")?;
                    let cs = env
                        .call_method(&ri, "loadLabel", "(Landroid/content/pm/PackageManager;)Ljava/lang/CharSequence;", &[JValue::Object(&pm)])?
                        .l()?;
                    let ls = env.call_method(&cs, "toString", "()Ljava/lang/String;", &[])?.l()?;
                    let label: String = env.get_string(&ls.into())?.into();
                    let pk = env.new_string(&pkg)?;
                    let stamp = match env.call_method(&pm, "getPackageInfo", "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;", &[JValue::Object(&pk), JValue::Int(0)]) {
                        Ok(v) => {
                            let pi = v.l()?;
                            env.get_field(&pi, "lastUpdateTime", "J")?.j()?
                        }
                        Err(_) => {
                            let _ = env.exception_clear();
                            0
                        }
                    };
                    Ok(AppEntry { key: crate::theme::fold(&label), label, pkg, cls, stamp })
                });
                match e {
                    Ok(e) => {
                        if e.pkg != skip_pkg {
                            out.push(e)
                        }
                    }
                    Err(_) => {
                        let _ = env.exception_clear();
                    }
                }
            }
            out.sort_by(|a, b| a.key.cmp(&b.key));
            Ok(out)
        })
        .unwrap_or_default()
    }

    /// Uygulama ikonunu px x px RGBA (duz) olarak verir.
    pub fn icon(&self, pkg: &str, px: i32) -> Option<Vec<u8>> {
        self.run(|env, act| {
            let pm = pm(env, act)?;
            let pk = env.new_string(pkg)?;
            let d = env
                .call_method(&pm, "getApplicationIcon", "(Ljava/lang/String;)Landroid/graphics/drawable/Drawable;", &[JValue::Object(&pk)])?
                .l()?;
            let cfg = env.get_static_field("android/graphics/Bitmap$Config", "ARGB_8888", "Landroid/graphics/Bitmap$Config;")?.l()?;
            let bmp = env
                .call_static_method("android/graphics/Bitmap", "createBitmap", "(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;", &[JValue::Int(px), JValue::Int(px), JValue::Object(&cfg)])?
                .l()?;
            let canvas = env.new_object("android/graphics/Canvas", "(Landroid/graphics/Bitmap;)V", &[JValue::Object(&bmp)])?;
            env.call_method(&d, "setBounds", "(IIII)V", &[JValue::Int(0), JValue::Int(0), JValue::Int(px), JValue::Int(px)])?;
            env.call_method(&d, "draw", "(Landroid/graphics/Canvas;)V", &[JValue::Object(&canvas)])?;
            let arr = env.new_int_array(px * px)?;
            let arr_obj: &JObject = &arr;
            env.call_method(&bmp, "getPixels", "([IIIIIII)V", &[JValue::Object(arr_obj), JValue::Int(0), JValue::Int(px), JValue::Int(0), JValue::Int(0), JValue::Int(px), JValue::Int(px)])?;
            let mut buf = vec![0i32; (px * px) as usize];
            env.get_int_array_region(&arr, 0, &mut buf)?;
            let _ = env.call_method(&bmp, "recycle", "()V", &[]);
            let mut out = Vec::with_capacity(buf.len() * 4);
            for p in buf {
                let p = p as u32;
                out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]);
            }
            Ok(out)
        })
    }

    pub fn launch(&self, pkg: &str, cls: &str) {
        self.run(|env, act| {
            let action = env.new_string("android.intent.action.MAIN")?;
            let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
            let cat = env.new_string("android.intent.category.LAUNCHER")?;
            env.call_method(&intent, "addCategory", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&cat)])?;
            let (p, c) = (env.new_string(pkg)?, env.new_string(cls)?);
            env.call_method(&intent, "setClassName", "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&p), JValue::Object(&c)])?;
            env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(NEW_TASK | 0x0020_0000)])?;
            env.call_method(act, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
            Ok(())
        });
    }

    fn start(&self, action: &str, uri: Option<&str>) {
        self.run(|env, act| {
            let a = env.new_string(action)?;
            let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&a)])?;
            if let Some(u) = uri {
                let us = env.new_string(u)?;
                let uo = env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&us)])?.l()?;
                env.call_method(&intent, "setData", "(Landroid/net/Uri;)Landroid/content/Intent;", &[JValue::Object(&uo)])?;
            }
            env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(NEW_TASK)])?;
            env.call_method(act, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
            Ok(())
        });
    }

    pub fn app_info(&self, pkg: &str) {
        self.start("android.settings.APPLICATION_DETAILS_SETTINGS", Some(&format!("package:{pkg}")));
    }
    pub fn uninstall(&self, pkg: &str) {
        self.start("android.intent.action.DELETE", Some(&format!("package:{pkg}")));
    }
    pub fn open_url(&self, url: &str) {
        self.start("android.intent.action.VIEW", Some(url));
    }
    pub fn home_settings(&self) {
        self.start("android.settings.HOME_SETTINGS", None);
    }

    /// Bildirim panelini acar.
    pub fn expand_shade(&self) {
        self.run(|env, act| {
            let name = env.new_string("statusbar")?;
            let sb = env.call_method(act, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])?.l()?;
            env.call_method(&sb, "expandNotificationsPanel", "()V", &[])?;
            Ok(())
        });
    }

    pub fn haptic(&self) {
        self.run(|env, act| {
            let w = env.call_method(act, "getWindow", "()Landroid/view/Window;", &[])?.l()?;
            let d = env.call_method(&w, "getDecorView", "()Landroid/view/View;", &[])?.l()?;
            env.call_method(&d, "performHapticFeedback", "(I)Z", &[JValue::Int(0)])?;
            Ok(())
        });
    }

    /// (ust, alt) sistem cubugu yuksekligi, piksel.
    pub fn insets(&self) -> (f32, f32) {
        self.run(|env, act| {
            let w = env.call_method(act, "getWindow", "()Landroid/view/Window;", &[])?.l()?;
            let d = env.call_method(&w, "getDecorView", "()Landroid/view/View;", &[])?.l()?;
            let wi = env.call_method(&d, "getRootWindowInsets", "()Landroid/view/WindowInsets;", &[])?.l()?;
            if !wi.is_null() {
                let t = env.call_method(&wi, "getSystemWindowInsetTop", "()I", &[])?.i()?;
                let b = env.call_method(&wi, "getSystemWindowInsetBottom", "()I", &[])?.i()?;
                return Ok((t as f32, b as f32));
            }
            let res = env.call_method(act, "getResources", "()Landroid/content/res/Resources;", &[])?.l()?;
            let (n, t, p) = (env.new_string("status_bar_height")?, env.new_string("dimen")?, env.new_string("android")?);
            let id = env.call_method(&res, "getIdentifier", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I", &[JValue::Object(&n), JValue::Object(&t), JValue::Object(&p)])?.i()?;
            let h = if id > 0 { env.call_method(&res, "getDimensionPixelSize", "(I)I", &[JValue::Int(id)])?.i()? } else { 0 };
            Ok((h as f32, 0.0))
        })
        .unwrap_or((0.0, 0.0))
    }
}

fn pm<'a>(env: &mut JNIEnv<'a>, act: &JObject) -> JResult<JObject<'a>> {
    env.call_method(act, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?.l()
}

fn jstring_field(env: &mut JNIEnv, obj: &JObject, name: &str) -> JResult<String> {
    let o = env.get_field(obj, name, "Ljava/lang/String;")?.l()?;
    Ok(env.get_string(&o.into())?.into())
}
