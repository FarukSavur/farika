//! Kullanıcıya gösterilen hatalar.

use std::fmt;

#[derive(Debug)]
pub enum Hata {
    /// Sunucuya ulaşılamadı veya indirme yarım kaldı.
    Ag(String),
    /// İmza veya özet tutmuyor.
    Dogrulama,
    Disk(std::io::Error),
    /// Kurulum veya kaldırma betiği başarısız oldu; son iletileri taşır.
    Betik(String),
    /// Başka bir Farika işlemi sürüyor.
    Mesgul,
    /// Kullanıcı parola penceresini kapattı.
    Vazgecildi,
    /// Sistem programı kurulamadı; elle kurulacak paket adları.
    Gerek(String),
}

pub type Sonuc<T> = Result<T, Hata>;

impl From<std::io::Error> for Hata {
    fn from(h: std::io::Error) -> Self {
        Self::Disk(h)
    }
}

/// Uçbirim için ayrıntılı metin. Arayüz metni `Metinler::hata` ile üretilir.
impl fmt::Display for Hata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
