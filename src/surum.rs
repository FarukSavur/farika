//! `1.2.3` biçimindeki sürüm numaraları.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Surum(u32, u32, u32);

impl Surum {
    pub fn coz(metin: &str) -> Option<Self> {
        let mut p = metin.trim().split('.');
        let mut sayi = || -> Option<u32> {
            let s = p.next()?;
            s.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| s.parse().ok())?
        };
        let surum = Self(sayi()?, sayi()?, sayi()?);
        p.next().is_none().then_some(surum)
    }

    /// Çalışan Farika'nın sürümü.
    pub fn farika() -> Self {
        Self::coz(env!("CARGO_PKG_VERSION")).unwrap_or(Self(0, 0, 0))
    }
}

impl fmt::Display for Surum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

impl TryFrom<String> for Surum {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        Self::coz(&s).ok_or_else(|| format!("geçersiz sürüm: {s}"))
    }
}

impl From<Surum> for String {
    fn from(s: Surum) -> Self {
        s.to_string()
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn sayisal_siralanir() {
        assert!(Surum::coz("0.10.0") > Surum::coz("0.9.9"));
        assert!(Surum::coz("1.0.0") > Surum::coz("0.99.0"));
        assert_eq!(Surum::coz("0.1.0"), Some(Surum(0, 1, 0)));
    }

    #[test]
    fn bozuk_surum_reddedilir() {
        for s in ["", "1.2", "1.2.3.4", "1.2.x", "+1.2.3", "v1.2.3", "1..3"] {
            assert_eq!(Surum::coz(s), None, "{s}");
        }
    }
}
