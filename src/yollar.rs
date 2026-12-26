//! Dosya yerleri ve JSON okuyup yazma.

use serde::{Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn xdg(degisken: &str, yedek: &str) -> PathBuf {
    env::var_os(degisken)
        .map(PathBuf::from)
        .filter(|y| y.is_absolute())
        .unwrap_or_else(|| {
            let ev = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
            ev.join(yedek)
        })
}

/// Uygulamaların simge ve menü dosyalarının kurulduğu yer.
pub fn veri_koku() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share")
}

pub fn veri() -> PathBuf {
    veri_koku().join("farika")
}

pub fn ayar_koku() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config")
}

pub fn ayar() -> PathBuf {
    ayar_koku().join("farika/ayar.json")
}

pub fn onbellek() -> PathBuf {
    xdg("XDG_CACHE_HOME", ".cache").join("farika")
}

pub fn yolda_var(program: &str) -> bool {
    env::var_os("PATH").is_some_and(|p| env::split_paths(&p).any(|k| k.join(program).is_file()))
}

pub fn json_oku<T: DeserializeOwned>(yol: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(yol).ok()?).ok()
}

pub fn json_yaz(yol: &Path, deger: &impl Serialize) -> io::Result<()> {
    yaz(yol, &serde_json::to_vec_pretty(deger)?)
}

/// Yarım dosya kalmasın diye önce yanına yazar, sonra yerine koyar.
pub fn yaz(yol: &Path, veri: &[u8]) -> io::Result<()> {
    if let Some(k) = yol.parent() {
        fs::create_dir_all(k)?;
    }
    let mut gecici = yol.as_os_str().to_owned();
    gecici.push(".yeni");
    fs::write(&gecici, veri)?;
    fs::rename(gecici, yol)
}
