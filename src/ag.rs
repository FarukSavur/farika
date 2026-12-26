//! HTTPS ile dosya indirme.

use crate::hata::{Hata, Sonuc};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;
use std::{env, fs};

/// Bilgi dosyaları için üst sınır.
const EN_COK_BILGI: u64 = 2 * 1024 * 1024;

fn istemci() -> &'static ureq::Agent {
    static ISTEMCI: OnceLock<ureq::Agent> = OnceLock::new();
    ISTEMCI.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(20)))
            .user_agent(concat!("farika/", env!("CARGO_PKG_VERSION")))
            .build()
            .into()
    })
}

/// Uygulama listesinin adresi. Değişken, sınama sunucusu içindir;
/// imza denetimi her adreste geçerlidir.
pub fn liste_adresi() -> String {
    env::var("FARIKA_LISTE").unwrap_or_else(|_| {
        "https://raw.githubusercontent.com/FarukSavur/farika/main/liste.json".into()
    })
}

fn kok() -> String {
    env::var("FARIKA_KOK").unwrap_or_else(|_| "https://github.com".into())
}

/// Son yayındaki dosyanın adresi.
pub fn son_yayin(depo: &str, dosya: &str) -> String {
    format!("{}/{depo}/releases/latest/download/{dosya}", kok())
}

/// Belirli bir sürümdeki dosyanın adresi.
pub fn yayin(depo: &str, surum: impl std::fmt::Display, dosya: &str) -> String {
    format!("{}/{depo}/releases/download/v{surum}/{dosya}", kok())
}

fn ag(h: impl std::fmt::Display) -> Hata {
    Hata::Ag(h.to_string())
}

pub fn getir(adres: &str) -> Sonuc<Vec<u8>> {
    istemci()
        .get(adres)
        .config()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .call()
        .map_err(ag)?
        .body_mut()
        .with_config()
        .limit(EN_COK_BILGI)
        .read_to_vec()
        .map_err(ag)
}

/// Dosyayı indirir. Boyutu veya özeti tutmayan dosya silinir.
pub fn indir(
    adres: &str,
    hedef: &Path,
    sha256: &str,
    boyut: u64,
    mut ilerleme: impl FnMut(f64),
) -> Sonuc<()> {
    let mut yanit = istemci()
        .get(adres)
        .config()
        .timeout_recv_body(Some(Duration::from_secs(1800)))
        .build()
        .call()
        .map_err(ag)?;
    let govde = yanit.body_mut().as_reader();
    let sonuc = yaz_ve_dogrula(govde, hedef, sha256, boyut, &mut ilerleme);
    if sonuc.is_err() {
        let _ = fs::remove_file(hedef);
    }
    sonuc
}

fn yaz_ve_dogrula(
    mut govde: impl Read,
    hedef: &Path,
    sha256: &str,
    boyut: u64,
    ilerleme: &mut impl FnMut(f64),
) -> Sonuc<()> {
    let mut dosya = fs::File::create(hedef)?;
    let mut ozet = Sha256::new();
    let mut tampon = vec![0; 64 * 1024];
    let mut inen = 0u64;
    loop {
        let n = govde.read(&mut tampon).map_err(ag)?;
        if n == 0 {
            break;
        }
        inen += n as u64;
        if inen > boyut {
            return Err(Hata::Dogrulama);
        }
        ozet.update(&tampon[..n]);
        dosya.write_all(&tampon[..n])?;
        ilerleme(inen as f64 / boyut as f64);
    }
    if inen < boyut {
        return Err(Hata::Ag("indirme yarım kaldı".into()));
    }
    if format!("{:x}", ozet.finalize()) != sha256 {
        return Err(Hata::Dogrulama);
    }
    dosya.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::*;

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn ozet_ve_boyut_denetlenir() {
        let k = tempfile::tempdir().unwrap();
        let y = k.path().join("d");
        let dene =
            |veri: &[u8], ozet: &str, boyut| yaz_ve_dogrula(veri, &y, ozet, boyut, &mut |_| {});
        assert!(dene(b"abc", ABC, 3).is_ok());
        assert!(matches!(dene(b"abd", ABC, 3), Err(Hata::Dogrulama)));
        assert!(matches!(dene(b"abcd", ABC, 3), Err(Hata::Dogrulama)));
        assert!(matches!(dene(b"ab", ABC, 3), Err(Hata::Ag(_))));
    }
}
