//! Kalici ayarlar ve ikon onbellegi (dahili depolama).
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Cfg {
    pub cols: usize,
    pub icon: usize,
    pub labels: bool,
    pub theme: usize,
    pub h24: bool,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg { cols: 4, icon: 1, labels: true, theme: 0, h24: true }
    }
}

impl Cfg {
    pub fn icon_pt(&self) -> f32 {
        [46.0, 54.0, 62.0][self.icon.min(2)]
    }
}

pub struct Store {
    pub dir: PathBuf,
    pub favs: Vec<String>,
    pub pinned: Vec<String>,
    pub hidden: HashSet<String>,
    pub counts: HashMap<String, u32>,
    pub cfg: Cfg,
}

impl Store {
    pub fn load(dir: PathBuf) -> Store {
        let mut s = Store { dir, favs: vec![], pinned: vec![], hidden: HashSet::new(), counts: HashMap::new(), cfg: Cfg::default() };
        if let Ok(txt) = std::fs::read_to_string(s.dir.join("state.txt")) {
            for line in txt.lines() {
                let Some((k, v)) = line.split_once('\t') else { continue };
                match k {
                    "fav" => s.favs.push(v.to_string()),
                    "pin" => s.pinned.push(v.to_string()),
                    "hide" => {
                        s.hidden.insert(v.to_string());
                    }
                    "cnt" => {
                        if let Some((p, n)) = v.rsplit_once(' ') {
                            s.counts.insert(p.to_string(), n.parse().unwrap_or(0));
                        }
                    }
                    "cols" => s.cfg.cols = v.parse::<usize>().unwrap_or(4).clamp(4, 5),
                    "icon" => s.cfg.icon = v.parse::<usize>().unwrap_or(1).min(2),
                    "labels" => s.cfg.labels = v == "1",
                    "theme" => s.cfg.theme = v.parse::<usize>().unwrap_or(0).min(crate::theme::PALETTES.len() - 1),
                    "h24" => s.cfg.h24 = v == "1",
                    _ => {}
                }
            }
        }
        s
    }

    pub fn save(&self) {
        let mut o = String::new();
        for f in &self.favs {
            o += &format!("fav\t{f}\n");
        }
        for f in &self.pinned {
            o += &format!("pin\t{f}\n");
        }
        for f in &self.hidden {
            o += &format!("hide\t{f}\n");
        }
        for (p, n) in &self.counts {
            o += &format!("cnt\t{p} {n}\n");
        }
        let c = &self.cfg;
        o += &format!("cols\t{}\nicon\t{}\nlabels\t{}\ntheme\t{}\nh24\t{}\n", c.cols, c.icon, c.labels as u8, c.theme, c.h24 as u8);
        let _ = std::fs::write(self.dir.join("state.txt"), o);
    }

    pub fn bump(&mut self, pkg: &str) {
        *self.counts.entry(pkg.to_string()).or_insert(0) += 1;
        self.save();
    }

    pub fn top_used(&self, n: usize) -> Vec<String> {
        let mut v: Vec<(&String, &u32)> = self.counts.iter().filter(|(p, c)| **c > 0 && !self.hidden.contains(*p)).collect();
        v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        v.into_iter().take(n).map(|(p, _)| p.clone()).collect()
    }

    /// Dock'a ekle/cikar. Dolu ise Err doner.
    pub fn toggle_fav(&mut self, pkg: &str) -> Result<bool, &'static str> {
        if let Some(i) = self.favs.iter().position(|f| f == pkg) {
            self.favs.remove(i);
            self.save();
            return Ok(false);
        }
        if self.favs.len() >= 5 {
            return Err("Dock dolu (en fazla 5)");
        }
        self.favs.push(pkg.to_string());
        self.save();
        Ok(true)
    }

    pub fn toggle_pin(&mut self, pkg: &str) -> Result<bool, &'static str> {
        if let Some(i) = self.pinned.iter().position(|f| f == pkg) {
            self.pinned.remove(i);
            self.save();
            return Ok(false);
        }
        if self.pinned.len() >= 15 {
            return Err("Ana ekran dolu (en fazla 15)");
        }
        self.pinned.push(pkg.to_string());
        self.save();
        Ok(true)
    }

    pub fn hide(&mut self, pkg: &str, hide: bool) {
        if hide {
            self.hidden.insert(pkg.to_string());
            self.favs.retain(|f| f != pkg);
            self.pinned.retain(|f| f != pkg);
        } else {
            self.hidden.remove(pkg);
        }
        self.save();
    }
}

pub fn icon_get(dir: &Path, pkg: &str, stamp: i64, px: usize) -> Option<Vec<u8>> {
    let d = std::fs::read(dir.join("icons").join(format!("{pkg}@{stamp}.rgba"))).ok()?;
    (d.len() == px * px * 4).then_some(d)
}

pub fn icon_put(dir: &Path, pkg: &str, stamp: i64, data: &[u8]) {
    let ic = dir.join("icons");
    let _ = std::fs::create_dir_all(&ic);
    let prefix = format!("{pkg}@");
    if let Ok(rd) = std::fs::read_dir(&ic) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with(&prefix) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let _ = std::fs::write(ic.join(format!("{pkg}@{stamp}.rgba")), data);
}

pub fn icon_clear(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir.join("icons"));
}
