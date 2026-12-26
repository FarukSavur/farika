//! Uygulama listesi ve imzalı yayın bilgileri.

use crate::dil;
use crate::gerek::Gerek;
use crate::hata::{Hata, Sonuc};
use crate::surum::Surum;
use crate::{ag, imza, yollar};
use serde::Deserialize;
use std::path::PathBuf;
use std::{fs, thread};

pub const FARIKA_DEPOSU: &str = "FarukSavur/farika";

#[derive(Debug, Clone, Deserialize)]
pub struct IkiDil<T> {
    pub tr: T,
    pub en: T,
}

impl<T> IkiDil<T> {
    /// Arayüzün dilindeki değer.
    pub fn al(&self) -> &T {
        if dil::ingilizce() { &self.en } else { &self.tr }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Dosya {
    pub dosya: String,
    pub sha256: String,
    pub boyut: u64,
}

/// Bir yayının imzalı bilgisi (`surum.json`).
#[derive(Debug, Clone, Deserialize)]
pub struct Bilgi {
    pub kimlik: String,
    pub ad: String,
    pub surum: Surum,
    pub tarih: String,
    pub program: String,
    /// Menü dosyasının ve simgenin adı, örneğin `io.pano.Pano`.
    pub uygulama_kimligi: String,
    pub ozet: IkiDil<String>,
    pub aciklama: IkiDil<String>,
    pub ozellikler: IkiDil<Vec<String>>,
    pub yenilikler: IkiDil<Vec<String>>,
    pub renk: [String; 2],
    pub simge_svg: String,
    pub ekran: Option<IkiDil<Dosya>>,
    /// X11 oturumu ister.
    #[serde(default)]
    pub x11: bool,
    /// Güncellenirken uygulama açıksa gösterilecek uyarı.
    pub acikken: Option<IkiDil<String>>,
    #[serde(default)]
    pub gerekler: Vec<Gerek>,
    pub paket: Dosya,
    pub deb: Option<Dosya>,
}

impl Bilgi {
    /// Dosya yoluna, komuta veya biçim diline giren alanları denetler.
    fn gecerli(&self) -> bool {
        let ad = |s: &str| {
            !s.is_empty()
                && !s.starts_with(['.', '-'])
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        };
        let renk = |s: &String| {
            s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
        };
        let dosya =
            |d: &Dosya| ad(&d.dosya) && d.sha256.len() == 64 && ad(&d.sha256) && d.boyut > 0;
        ad(&self.kimlik)
            && ad(&self.program)
            && ad(&self.uygulama_kimligi)
            && self.renk.iter().all(renk)
            && dosya(&self.paket)
            && self.deb.iter().all(dosya)
            && self.ekran.iter().all(|e| dosya(&e.tr) && dosya(&e.en))
            && self.gerekler.iter().all(Gerek::gecerli)
    }
}

#[derive(Debug, Clone)]
pub struct Uygulama {
    pub depo: String,
    pub bilgi: Bilgi,
}

impl std::ops::Deref for Uygulama {
    type Target = Bilgi;
    fn deref(&self) -> &Bilgi {
        &self.bilgi
    }
}

impl Uygulama {
    fn coz(depo: &str, veri: &[u8], imza_verisi: &[u8]) -> Sonuc<Self> {
        if !imza::dogrula(veri, imza_verisi) {
            return Err(Hata::Dogrulama);
        }
        let bilgi: Bilgi = serde_json::from_slice(veri).map_err(|h| {
            eprintln!("farika: {depo}: {h}");
            Hata::Dogrulama
        })?;
        // Bir uygulamanın imzalı bilgisi başka deponun yerine geçemez.
        // Pano'nun deposu panoclip olduğu için ad değil, ön ek karşılaştırılır.
        let depo_adi = depo.rsplit('/').next().unwrap_or("");
        if !bilgi.gecerli() || !depo_adi.starts_with(bilgi.kimlik.as_str()) {
            return Err(Hata::Dogrulama);
        }
        Ok(Self {
            depo: depo.to_owned(),
            bilgi,
        })
    }

    pub fn depo_adresi(&self) -> String {
        format!("https://github.com/{}", self.depo)
    }

    /// Ekran görüntüsünü önbelleğe indirir.
    pub fn ekran_dosyasi(&self) -> Sonuc<Option<PathBuf>> {
        let Some(e) = &self.ekran else {
            return Ok(None);
        };
        let d = e.al();
        let yol = yollar::onbellek().join("ekran").join(&d.sha256);
        if !yol.is_file() {
            fs::create_dir_all(yollar::onbellek().join("ekran"))?;
            let gecici = yol.with_extension("yeni");
            let adres = ag::yayin(&self.depo, self.surum, &d.dosya);
            ag::indir(&adres, &gecici, &d.sha256, d.boyut, |_| {})?;
            fs::rename(gecici, &yol)?;
        }
        Ok(Some(yol))
    }
}

#[derive(Deserialize)]
struct Liste {
    uygulamalar: Vec<String>,
}

fn listeyi_coz(veri: &[u8]) -> Option<Vec<String>> {
    let l: Liste = serde_json::from_slice(veri).ok()?;
    let gecerli = |d: &String| {
        d.split('/').count() == 2
            && d.split('/').all(|p| {
                !p.is_empty()
                    && !p.starts_with('.')
                    && p.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            })
    };
    Some(l.uygulamalar.into_iter().filter(gecerli).collect())
}

#[derive(Debug, Default)]
pub struct Katalog {
    pub uygulamalar: Vec<Uygulama>,
    pub farika: Option<Uygulama>,
    /// En az bir bilgi yenilenemedi, gösterilen önbellekten.
    pub eski: bool,
}

fn bilgi_yolu(depo: &str) -> PathBuf {
    yollar::onbellek()
        .join("bilgi")
        .join(depo.replace('/', "_"))
}

fn onbellekten(depo: &str) -> Option<Uygulama> {
    let yol = bilgi_yolu(depo);
    let veri = fs::read(yol.with_extension("json")).ok()?;
    let imza = fs::read(yol.with_extension("imza")).ok()?;
    Uygulama::coz(depo, &veri, &imza).ok()
}

fn agdan(depo: &str) -> Sonuc<Uygulama> {
    let veri = ag::getir(&ag::son_yayin(depo, "surum.json"))?;
    let imza = ag::getir(&ag::son_yayin(depo, "surum.json.imza"))?;
    let u = Uygulama::coz(depo, &veri, &imza)?;
    let yol = bilgi_yolu(depo);
    let _ = yollar::yaz(&yol.with_extension("json"), &veri);
    let _ = yollar::yaz(&yol.with_extension("imza"), &imza);
    Ok(u)
}

/// Son bilinen liste. Ağa çıkmaz.
pub fn onbellek() -> Katalog {
    let depolar = fs::read(yollar::onbellek().join("liste.json"))
        .ok()
        .and_then(|v| listeyi_coz(&v))
        .unwrap_or_default();
    Katalog {
        uygulamalar: depolar.iter().filter_map(|d| onbellekten(d)).collect(),
        farika: onbellekten(FARIKA_DEPOSU),
        eski: true,
    }
}

/// Listeyi ve bütün yayın bilgilerini indirir. Ulaşılamayan parçalar
/// önbellekten tamamlanır; hiçbir şey yoksa hata döner.
pub fn getir() -> Sonuc<Katalog> {
    let mut eski = false;
    let mut son_hata = Hata::Ag("liste okunamadı".into());
    let liste_yolu = yollar::onbellek().join("liste.json");
    let depolar = match ag::getir(&ag::liste_adresi()) {
        Ok(v) if listeyi_coz(&v).is_some() => {
            let _ = yollar::yaz(&liste_yolu, &v);
            listeyi_coz(&v)
        }
        sonuc => {
            eski = true;
            if let Err(h) = sonuc {
                son_hata = h;
            }
            fs::read(&liste_yolu).ok().and_then(|v| listeyi_coz(&v))
        }
    }
    .unwrap_or_default();

    let isler: Vec<_> = depolar
        .into_iter()
        .chain([FARIKA_DEPOSU.to_owned()])
        .map(|d| {
            thread::spawn(move || {
                let s = agdan(&d);
                (d, s)
            })
        })
        .collect();
    let mut k = Katalog::default();
    for is in isler {
        let Ok((depo, sonuc)) = is.join() else {
            continue;
        };
        let u = sonuc
            .map_err(|h| {
                eprintln!("farika: {depo}: {h}");
                if depo != FARIKA_DEPOSU {
                    eski = true;
                    son_hata = h;
                }
            })
            .ok()
            .or_else(|| onbellekten(&depo));
        match u {
            Some(u) if depo == FARIKA_DEPOSU => k.farika = Some(u),
            Some(u) => k.uygulamalar.push(u),
            None => {}
        }
    }
    if k.uygulamalar.is_empty() {
        return Err(son_hata);
    }
    k.eski = eski;
    Ok(k)
}

#[cfg(test)]
pub(crate) mod testler {
    use super::*;

    pub fn ornek() -> serde_json::Value {
        let dosya =
            |ad: &str| serde_json::json!({"dosya": ad, "sha256": "a".repeat(64), "boyut": 9});
        serde_json::json!({
            "kimlik": "pano", "ad": "Pano", "surum": "0.2.0", "tarih": "2026-12-26",
            "program": "pano", "uygulama_kimligi": "io.pano.Pano",
            "ozet": {"tr": "a", "en": "b"}, "aciklama": {"tr": "a", "en": "b"},
            "ozellikler": {"tr": [], "en": []}, "yenilikler": {"tr": [], "en": []},
            "renk": ["#112233", "#445566"], "simge_svg": "<svg/>",
            "ekran": null, "acikken": null, "deb": null,
            "paket": dosya("pano-0.2.0-x86_64.tar.gz"),
        })
    }

    fn bilgi(degistir: impl Fn(&mut serde_json::Value)) -> Bilgi {
        let mut v = ornek();
        degistir(&mut v);
        serde_json::from_value(v).unwrap()
    }

    #[test]
    fn tehlikeli_alanlar_reddedilir() {
        assert!(bilgi(|_| ()).gecerli());
        assert!(!bilgi(|v| v["kimlik"] = "../x".into()).gecerli());
        assert!(!bilgi(|v| v["program"] = "a b".into()).gecerli());
        assert!(!bilgi(|v| v["renk"][0] = "red;} *{".into()).gecerli());
        assert!(!bilgi(|v| v["paket"]["dosya"] = "/etc/x".into()).gecerli());
        assert!(
            !bilgi(|v| v["gerekler"] = serde_json::json!([{"komut": "x", "apt": "-o x"}]))
                .gecerli()
        );
    }

    #[test]
    fn imzasiz_bilgi_reddedilir() {
        let v = serde_json::to_vec(&ornek()).unwrap();
        assert!(matches!(
            Uygulama::coz("FarukSavur/panoclip", &v, b""),
            Err(Hata::Dogrulama)
        ));
    }

    #[test]
    fn listede_yalnizca_duzgun_depolar_kalir() {
        let l = listeyi_coz(br#"{"uygulamalar":["a/b","../x","a/b/c","a","a/?q"]}"#);
        assert_eq!(l, Some(vec!["a/b".to_owned()]));
        assert_eq!(listeyi_coz(b"<html>"), None);
    }
}
