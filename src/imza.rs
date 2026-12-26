//! Yayın bilgisinin Ed25519 imzasını doğrular.

use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey};

const ACIK_ANAHTAR: &[u8; 32] = include_bytes!("acik.anahtar");

pub fn dogrula(veri: &[u8], imza: &[u8]) -> bool {
    anahtarla_dogrula(ACIK_ANAHTAR, veri, imza)
}

fn anahtarla_dogrula(anahtar: &[u8; 32], veri: &[u8], imza: &[u8]) -> bool {
    let coz = || {
        let ham = STANDARD.decode(imza.trim_ascii()).ok()?;
        let imza = Signature::from_slice(&ham).ok()?;
        let anahtar = VerifyingKey::from_bytes(anahtar).ok()?;
        anahtar.verify_strict(veri, &imza).ok()
    };
    coz().is_some()
}

#[cfg(test)]
mod testler {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn yalnizca_dogru_anahtarin_imzasi_gecer() {
        let gizli = SigningKey::from_bytes(&[7; 32]);
        let acik = gizli.verifying_key().to_bytes();
        let imza = STANDARD.encode(gizli.sign(b"veri").to_bytes()) + "\n";
        assert!(anahtarla_dogrula(&acik, b"veri", imza.as_bytes()));
        assert!(!anahtarla_dogrula(&acik, b"veri2", imza.as_bytes()));
        assert!(!dogrula(b"veri", imza.as_bytes()));
        assert!(!anahtarla_dogrula(&acik, b"veri", b"bozuk"));
        assert!(!anahtarla_dogrula(&acik, b"veri", b""));
    }
}
