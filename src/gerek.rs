//! Uygulamaların istediği sistem programları.

use crate::hata::{Hata, Sonuc};
use crate::yollar::yolda_var;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::process::Command;

/// Aranan komut ve onu her paket yöneticisinde sağlayan paket.
#[derive(Debug, Clone, Deserialize)]
pub struct Gerek {
    pub komut: String,
    #[serde(flatten)]
    pub paketler: BTreeMap<String, String>,
}

impl Gerek {
    pub(crate) fn gecerli(&self) -> bool {
        self.paketler.values().chain([&self.komut]).all(|s| {
            s.starts_with(|c: char| c.is_ascii_alphanumeric())
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"+._-".contains(&b))
        })
    }
}

/// Paket yöneticisinin anahtarı, programı ve kurulum betiği.
const YONETICILER: [(&str, &str, &str); 4] = [
    (
        "apt",
        "apt-get",
        "export DEBIAN_FRONTEND=noninteractive; apt-get install -y \"$@\" || { apt-get update && apt-get install -y \"$@\"; }",
    ),
    ("dnf", "dnf", "dnf install -y \"$@\""),
    ("pacman", "pacman", "pacman -S --needed --noconfirm \"$@\""),
    (
        "zypper",
        "zypper",
        "zypper --non-interactive install \"$@\"",
    ),
];

pub fn eksikler(gerekler: &[Gerek]) -> Vec<Gerek> {
    gerekler
        .iter()
        .filter(|g| !yolda_var(&g.komut))
        .cloned()
        .collect()
}

/// Eksik programları sistemin paket yöneticisiyle kurar; parola sorulur.
pub fn kur(eksik: &[Gerek]) -> Sonuc<()> {
    let adlar = || {
        let a: Vec<_> = eksik.iter().map(|g| g.komut.as_str()).collect();
        Hata::Gerek(a.join(" "))
    };
    let (anahtar, _, betik) = YONETICILER
        .iter()
        .find(|(_, program, _)| yolda_var(program))
        .ok_or_else(adlar)?;
    let paketler: Option<Vec<&String>> = eksik.iter().map(|g| g.paketler.get(*anahtar)).collect();
    let paketler = paketler.ok_or_else(adlar)?;
    yetkiyle(betik, paketler.iter().map(|p| p.as_str()))?;
    if eksikler(eksik).is_empty() {
        Ok(())
    } else {
        Err(adlar())
    }
}

/// Betiği parola sorarak yönetici yetkisiyle çalıştırır.
pub fn yetkiyle<'a>(betik: &str, argumanlar: impl IntoIterator<Item = &'a str>) -> Sonuc<()> {
    let c = Command::new("pkexec")
        .args(["/bin/sh", "-c", betik, "farika"])
        .args(argumanlar)
        .output()
        .map_err(|h| Hata::Betik(format!("pkexec: {h}")))?;
    match c.status.code() {
        Some(0) => Ok(()),
        Some(126) => Err(Hata::Vazgecildi),
        _ => Err(Hata::Betik(crate::kurulum::son_satirlar(&c.stderr))),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yalnizca_eksikler_doner() {
        let g = |k: &str| Gerek {
            komut: k.into(),
            paketler: BTreeMap::new(),
        };
        let e = eksikler(&[g("sh"), g("boyle-bir-komut-yok")]);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].komut, "boyle-bir-komut-yok");
    }
}
