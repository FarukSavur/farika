//! Uygulamaları kurma, kaldırma ve kurulu sürümü öğrenme.

use crate::hata::{Hata, Sonuc};
use crate::katalog::{Bilgi, Uygulama};
use crate::surum::Surum;
use crate::{ag, yollar};
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durum {
    Yok,
    /// Sürüm bilinmiyorsa Farika'dan önce elle kurulmuştur.
    Kurulu(Option<Surum>),
}

impl Durum {
    pub fn guncelleme_var(self, yayin: Surum) -> bool {
        match self {
            Durum::Yok => false,
            Durum::Kurulu(s) => s.is_none_or(|s| s < yayin),
        }
    }
}

pub fn masaustu_dosyasi(b: &Bilgi) -> PathBuf {
    yollar::veri_koku()
        .join("applications")
        .join(format!("{}.desktop", b.uygulama_kimligi))
}

pub fn durum(b: &Bilgi) -> Durum {
    match fs::read_to_string(masaustu_dosyasi(b)) {
        Ok(m) => Durum::Kurulu(masaustu_surumu(&m)),
        Err(_) => Durum::Yok,
    }
}

fn masaustu_surumu(metin: &str) -> Option<Surum> {
    metin
        .lines()
        .find_map(|s| s.strip_prefix("X-Farika-Version="))
        .and_then(Surum::coz)
}

/// Program bu kullanıcıda açık mı?
pub fn calisiyor(program: &str) -> bool {
    let Ok(surecler) = fs::read_dir("/proc") else {
        return false;
    };
    // Başka kullanıcının sürecinde bağ okunamaz, kendiliğinden elenir.
    surecler.flatten().any(|s| {
        fs::read_link(s.path().join("exe")).is_ok_and(|y| {
            y.file_name()
                .and_then(|a| a.to_str())
                .is_some_and(|a| a.trim_end_matches(" (deleted)") == program)
        })
    })
}

/// Aynı anda tek işlem yapılmasını sağlar; bırakılınca açılır.
struct Kilit(#[allow(dead_code)] File);

impl Kilit {
    fn al() -> Sonuc<Self> {
        fs::create_dir_all(yollar::veri())?;
        let d = File::create(yollar::veri().join("kilit"))?;
        match d.try_lock() {
            Ok(()) => Ok(Self(d)),
            Err(TryLockError::WouldBlock) => Err(Hata::Mesgul),
            Err(TryLockError::Error(h)) => Err(h.into()),
        }
    }
}

fn paket_klasoru(b: &Bilgi) -> PathBuf {
    yollar::veri().join("uygulamalar").join(&b.kimlik)
}

/// Paketi doğrulayıp yeni bir klasöre açar.
fn paketi_al(u: &Uygulama, ilerleme: impl FnMut(f64)) -> Sonuc<PathBuf> {
    let klasor = yollar::veri()
        .join("uygulamalar")
        .join(format!(".{}-yeni", u.kimlik));
    let _ = fs::remove_dir_all(&klasor);
    fs::create_dir_all(&klasor)?;
    let arsiv = klasor.join(".paket.tar.gz");
    let adres = ag::yayin(&u.depo, u.surum, &u.paket.dosya);
    let sonuc = ag::indir(&adres, &arsiv, &u.paket.sha256, u.paket.boyut, ilerleme)
        .and_then(|()| paketi_ac(&arsiv, &klasor));
    if let Err(h) = sonuc {
        let _ = fs::remove_dir_all(&klasor);
        return Err(h);
    }
    let _ = fs::remove_file(&arsiv);
    Ok(klasor)
}

fn paketi_ac(arsiv: &Path, klasor: &Path) -> Sonuc<()> {
    let c = Command::new("tar")
        .args(["--no-same-owner", "-xzf"])
        .arg(arsiv)
        .arg("-C")
        .arg(klasor)
        .output()?;
    if c.status.success() {
        Ok(())
    } else {
        Err(Hata::Betik(son_satirlar(&c.stderr)))
    }
}

fn betik_calistir(klasor: &Path, betik: &str) -> Sonuc<()> {
    let c = Command::new("bash")
        .arg(klasor.join(betik))
        .current_dir(klasor)
        .stdin(Stdio::null())
        .output()?;
    if c.status.success() {
        return Ok(());
    }
    // Betikler açıklamayı kimi zaman standart çıktıya yazar.
    let mut ileti = son_satirlar(&c.stderr);
    if ileti.is_empty() {
        ileti = son_satirlar(&c.stdout);
    }
    Err(Hata::Betik(ileti))
}

pub(crate) fn son_satirlar(ham: &[u8]) -> String {
    let m = String::from_utf8_lossy(ham);
    let s: Vec<_> = m.lines().filter(|s| !s.trim().is_empty()).collect();
    s[s.len().saturating_sub(4)..].join("\n")
}

/// Uygulamayı kurar veya günceller. `asama`, indirme oranını; indirme bitip
/// kurulum başlayınca None alır.
pub fn kur(u: &Uygulama, mut asama: impl FnMut(Option<f64>)) -> Sonuc<()> {
    let _kilit = Kilit::al()?;
    let yeni = paketi_al(u, |o| asama(Some(o)))?;
    asama(None);
    if let Err(h) = betik_calistir(&yeni, "kur.sh") {
        let _ = fs::remove_dir_all(&yeni);
        return Err(h);
    }
    // Kaldırma betiği saklanır; kurulmuş program ikinci kez yer tutmasın.
    let _ = fs::remove_dir_all(yeni.join("hazir"));
    let hedef = paket_klasoru(u);
    let _ = fs::remove_dir_all(&hedef);
    fs::rename(&yeni, &hedef)?;
    Ok(())
}

/// Uygulamayı kaldırır, kullanıcının verilerine dokunmaz.
pub fn kaldir(u: &Uygulama) -> Sonuc<()> {
    let _kilit = Kilit::al()?;
    let mut klasor = paket_klasoru(u);
    if !klasor.join("kaldir.sh").is_file() {
        // Elle kurulmuş uygulamanın kaldırma betiği paketten alınır.
        klasor = paketi_al(u, |_| {})?;
    }
    let sonuc = betik_calistir(&klasor, "kaldir.sh");
    if sonuc.is_ok() || klasor != paket_klasoru(u) {
        let _ = fs::remove_dir_all(&klasor);
    }
    sonuc
}

/// Farika sistem paketiyle mi kuruldu?
pub fn sistem_kurulumu() -> bool {
    std::env::current_exe().is_ok_and(|y| y.starts_with("/usr"))
}

/// Farika'nın yeni sürümünü kurar. Yeniden başlatınca geçerli olur.
pub fn farikayi_guncelle(u: &Uygulama, mut asama: impl FnMut(Option<f64>)) -> Sonuc<()> {
    let Some(deb) = u.deb.as_ref().filter(|_| sistem_kurulumu()) else {
        return kur(u, asama);
    };
    let _kilit = Kilit::al()?;
    let yol = yollar::veri().join(&deb.dosya);
    let adres = ag::yayin(&u.depo, u.surum, &deb.dosya);
    ag::indir(&adres, &yol, &deb.sha256, deb.boyut, |o| asama(Some(o)))?;
    asama(None);
    // Dosya, yalnızca yöneticinin yazabildiği yere alınıp orada yeniden doğrulanır.
    let sonuc = crate::gerek::yetkiyle(
        r#"set -e
k=$(mktemp -d); trap 'rm -rf "$k"' EXIT
chmod 755 "$k"
cp "$1" "$k/farika.deb"
echo "$2  $k/farika.deb" | sha256sum -c --status -
DEBIAN_FRONTEND=noninteractive apt-get install -y "$k/farika.deb""#,
        [yol.to_string_lossy().as_ref(), deb.sha256.as_str()],
    );
    let _ = fs::remove_file(&yol);
    sonuc
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn surum_masaustu_dosyasindan_okunur() {
        assert_eq!(
            masaustu_surumu("[Desktop Entry]\nName=X\nX-Farika-Version=0.3.1\n"),
            Surum::coz("0.3.1")
        );
        assert_eq!(masaustu_surumu("[Desktop Entry]\nName=X\n"), None);
    }

    #[test]
    fn guncelleme_karari() {
        let s = |m| Surum::coz(m).unwrap();
        assert!(!Durum::Yok.guncelleme_var(s("1.0.0")));
        assert!(Durum::Kurulu(None).guncelleme_var(s("0.1.0")));
        assert!(Durum::Kurulu(Some(s("0.9.0"))).guncelleme_var(s("0.10.0")));
        assert!(!Durum::Kurulu(Some(s("0.2.0"))).guncelleme_var(s("0.2.0")));
        assert!(!Durum::Kurulu(Some(s("0.3.0"))).guncelleme_var(s("0.2.0")));
    }

    #[test]
    fn betik_iletisi_hataya_girer() {
        let k = tempfile::tempdir().unwrap();
        let klasor = k.path().join("boşluklu klasör");
        fs::create_dir(&klasor).unwrap();
        fs::write(klasor.join("kur.sh"), "echo 'ffmpeg gerekli'; exit 1").unwrap();
        let h = betik_calistir(&klasor, "kur.sh").unwrap_err();
        assert!(matches!(h, Hata::Betik(m) if m == "ffmpeg gerekli"));
    }

    #[test]
    fn bozuk_arsiv_hata_verir() {
        let k = tempfile::tempdir().unwrap();
        let a = k.path().join("a.tar.gz");
        fs::write(&a, "bozuk").unwrap();
        assert!(paketi_ac(&a, k.path()).is_err());
    }

    #[test]
    fn calisan_program_bulunur() {
        let ben = std::env::current_exe().unwrap();
        assert!(calisiyor(ben.file_name().unwrap().to_str().unwrap()));
        assert!(!calisiyor("boyle-bir-program-yok"));
    }
}
