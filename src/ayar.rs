//! Kullanıcı ayarları.

use crate::dil::Dil;
use crate::yollar;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gorunum {
    Sistem,
    Acik,
    Koyu,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ayar {
    /// None sistem dilidir.
    pub dil: Option<Dil>,
    pub gorunum: Gorunum,
    pub gunluk_denetim: bool,
    pub otomatik_guncelle: bool,
}

impl Default for Ayar {
    fn default() -> Self {
        Self {
            dil: None,
            gorunum: Gorunum::Sistem,
            gunluk_denetim: true,
            otomatik_guncelle: false,
        }
    }
}

impl Ayar {
    pub fn ac() -> Self {
        yollar::json_oku(&yollar::ayar()).unwrap_or_default()
    }

    pub fn kaydet(&self) {
        if let Err(h) = yollar::json_yaz(&yollar::ayar(), self) {
            eprintln!("farika: ayar.json: {h}");
        }
    }

    pub fn gorunumu_uygula(&self) {
        adw::StyleManager::default().set_color_scheme(match self.gorunum {
            Gorunum::Sistem => adw::ColorScheme::Default,
            Gorunum::Acik => adw::ColorScheme::ForceLight,
            Gorunum::Koyu => adw::ColorScheme::ForceDark,
        });
    }
}
