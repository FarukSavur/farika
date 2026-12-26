//! Arayüz metinleri. Dil sistemden veya ayardan gelir, çalışırken değişebilir.

use crate::hata::Hata;
use gtk::glib;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dil {
    Turkce,
    Ingilizce,
}

static INGILIZCE_SECILI: AtomicBool = AtomicBool::new(false);

fn dil_sec(diller: impl IntoIterator<Item = impl AsRef<str>>) -> Dil {
    let ilk = diller.into_iter().next();
    let kod = ilk.as_ref().map(|d| d.as_ref()).unwrap_or("");
    match kod.split(['_', '.', '@', '-']).next() {
        Some("tr") => Dil::Turkce,
        _ => Dil::Ingilizce,
    }
}

/// Dili ayarlar; None sistem dilidir.
pub fn ayarla(dil: Option<Dil>) {
    let dil = dil.unwrap_or_else(|| dil_sec(glib::language_names()));
    INGILIZCE_SECILI.store(dil == Dil::Ingilizce, Ordering::Relaxed);
}

pub fn ingilizce() -> bool {
    INGILIZCE_SECILI.load(Ordering::Relaxed)
}

pub fn metin() -> &'static Metinler {
    if ingilizce() { &INGILIZCE } else { &TURKCE }
}

macro_rules! metinler {
    ($($ad:ident: $tr:expr, $en:expr;)*
     @islev $($fad:ident($($tip:ty),*): $ftr:expr, $fen:expr;)*) => {
        /// Bir dilin bütün metinleri. Her satırda önce Türkçe, sonra İngilizce.
        pub struct Metinler {
            $(pub $ad: &'static str,)*
            $(pub $fad: fn($($tip),*) -> String,)*
        }
        static TURKCE: Metinler = Metinler { $($ad: $tr,)* $($fad: $ftr,)* };
        static INGILIZCE: Metinler = Metinler { $($ad: $en,)* $($fad: $fen,)* };
        #[cfg(test)]
        const CIFTLER: &[(&str, &str)] = &[$(($tr, $en),)*];
    };
}

metinler! {
    karsilama: "Küçük araçlar, büyük kolaylık", "Small tools, big help";
    karsilama_alt: "Ücretsiz, açık kaynak ve reklamsız Linux uygulamaları. Tek tıkla kur, hep güncel kalsın.", "Free, open source, ad-free Linux apps. Install in one click and keep them up to date.";
    ara: "Uygulama ara", "Search apps";
    menu: "Menü", "Menu";
    yenile: "Güncellemeleri denetle", "Check for updates";
    ayarlar: "Ayarlar", "Settings";
    hakkinda: "Farika hakkında", "About Farika";
    kur: "Kur", "Install";
    guncelle: "Güncelle", "Update";
    ac: "Aç", "Open";
    kaldir: "Kaldır", "Uninstall";
    vazgec: "Vazgeç", "Cancel";
    tamam: "Tamam", "OK";
    yine_de_kur: "Yine de kur", "Install anyway";
    surdur: "Sürdür", "Continue";
    diger_islemler: "Diğer işlemler", "More actions";
    sirada: "Sırada", "Waiting";
    kuruluyor: "Kuruluyor…", "Installing…";
    kaldiriliyor: "Kaldırılıyor…", "Removing…";
    kurulu: "Kurulu", "Installed";
    tumunu_guncelle: "Tümünü güncelle", "Update all";
    yeniden_baslat: "Yeniden başlat", "Restart";
    farika_hazir: "Farika güncellendi. Yeni sürüm için yeniden başlat.", "Farika was updated. Restart to use the new version.";
    hepsi_guncel: "Her şey güncel", "Everything is up to date";
    yukleniyor: "Uygulamalar getiriliyor…", "Loading apps…";
    ulasilamadi: "Uygulama listesine ulaşılamadı", "Couldn’t load the app list";
    ulasilamadi_alt: "İnternet bağlantını denetleyip yeniden dene.", "Check your internet connection and try again.";
    eski_liste: "Bazı bilgiler yenilenemedi, son bilinen hâli gösteriliyor", "Some details couldn’t be refreshed, showing the last known version";
    yeniden_dene: "Yeniden dene", "Try again";
    sonuc_yok: "Aramana uyan uygulama yok", "No apps match your search";
    yenilikler: "Bu sürümdeki yenilikler", "What’s new";
    ozellikler: "Neler yapar?", "What it does";
    bilgiler: "Bilgiler", "Details";
    surum: "Sürüm", "Version";
    kurulu_surum: "Kurulu sürüm", "Installed version";
    bilinmiyor: "Bilinmiyor (elle kurulmuş)", "Unknown (installed manually)";
    yayin_tarihi: "Yayın tarihi", "Released";
    indirme_boyutu: "İndirme boyutu", "Download size";
    kaynak_kod: "Kaynak kod", "Source code";
    sorun_bildir: "Sorun bildir", "Report a problem";
    acilamadi: "Açılamadı", "Couldn’t open it";
    x11_baslik: "Bu uygulama X11 oturumu istiyor", "This app needs an X11 session";
    x11_aciklama: "Şu an Wayland oturumundasın, uygulama eksik çalışabilir. Giriş ekranındaki dişli simgesinden “Xorg” içeren oturumu seçebilirsin.", "You’re using a Wayland session, so parts of the app may not work. You can pick a session with “Xorg” in its name from the gear icon on the login screen.";
    kaldir_aciklama: "Uygulama kaldırılır. Ayarların ve verilerin bilgisayarında kalır.", "The app will be removed. Your settings and data stay on your computer.";
    dil: "Dil", "Language";
    dil_alt: "Uygulama adları ve açıklamaları da değişir", "Also changes the app descriptions";
    sistem_dili: "Sistem dili", "System language";
    genel: "Genel", "General";
    guncellemeler: "Güncellemeler", "Updates";
    gunluk: "Günde bir kez denetle", "Check once a day";
    gunluk_alt: "Yeni sürüm çıkınca bildirim gösterir", "Shows a notification when a new version is out";
    otomatik: "Kendiliğinden güncelle", "Update automatically";
    otomatik_alt: "Açık olan uygulamalara dokunmaz", "Leaves running apps alone";
    gorunum: "Görünüm", "Appearance";
    sistem_gorunumu: "Sisteme uy", "Follow system";
    acik: "Açık", "Light";
    koyu: "Koyu", "Dark";
    hakkinda_metin: "FarukSavur’un açık kaynak uygulamalarını kurar ve güncel tutar. Farika, Arapça kökenli bir sözcüktür ve “ayırt edici” demektir.", "Installs FarukSavur’s open source apps and keeps them up to date. “Farika” is a Turkish word of Arabic origin meaning “distinctive”.";
    kullanim: "Kullanım: farika [--denetle | --surum]", "Usage: farika [--denetle | --surum]";
    hata_ag: "İndirilemedi. İnternet bağlantını denetle.", "Download failed. Check your internet connection.";
    hata_dogrulama: "İndirilen dosya doğrulanamadı, bu yüzden kurulmadı.", "The download couldn’t be verified, so it wasn’t installed.";
    hata_mesgul: "Farika arka planda başka bir işlem yapıyor. Biraz sonra yeniden dene.", "Farika is busy in the background. Try again in a moment.";
    @islev
    n_guncelleme(usize): |n| format!("{n} güncelleme hazır"), |n| format!("{n} {} available", if n == 1 { "update" } else { "updates" });
    surum_hazir(String, String): |a, s| format!("{a} {s} hazır"), |a, s| format!("{a} {s} is available");
    bildirim_alt(String): |a| format!("Yenilikleri görmek ve {a} uygulamasını güncellemek için tıkla."), |a| format!("Click to see what’s new and update {a}.");
    guncellendi(String): |a| format!("{a} güncellendi"), |a| format!("{a} was updated");
    kuruldu(String): |a| format!("{a} kuruldu"), |a| format!("{a} was installed");
    kaldirildi(String): |a| format!("{a} kaldırıldı"), |a| format!("{a} was uninstalled");
    olmadi(String): |a| format!("{a}: işlem tamamlanamadı"), |a| format!("{a}: something went wrong");
    kaldir_baslik(String): |a| format!("{a} kaldırılsın mı?"), |a| format!("Uninstall {a}?");
    acik_baslik(String): |a| format!("{a} şu an açık"), |a| format!("{a} is running");
    gerek_baslik(String): |p| format!("Önce {p} kurulmalı"), |p| format!("{p} is required first");
    gerek_aciklama(String, String): |a, p| format!("{a}, sistemindeki {p} programını kullanır. Kurmak için parolan sorulacak."), |a, p| format!("{a} uses {p} from your system. You’ll be asked for your password to install it.");
    gerek_hata(String): |p| format!("Şu programlar kurulamadı: {p}. Dağıtımının paket yöneticisiyle kurup yeniden dene."), |p| format!("Couldn’t install: {p}. Install it with your distribution’s package manager and try again.");
    hata_disk(String): |h| format!("Dosya yazılamadı: {h}"), |h| format!("Couldn’t write the files: {h}");
    yuzde(u32): |y| format!("%{y}"), |y| format!("{y}%");
    boyut(f64): |mb| format!("{mb:.1} MB").replace('.', ","), |mb| format!("{mb:.1} MB");
    ekran_alt(String): |a| format!("{a} ekran görüntüsü"), |a| format!("Screenshot of {a}");
}

impl Metinler {
    /// None, gösterilecek bir şey olmadığını belirtir.
    pub fn hata(&self, h: &Hata) -> Option<String> {
        Some(match h {
            Hata::Ag(_) => self.hata_ag.into(),
            Hata::Dogrulama => self.hata_dogrulama.into(),
            Hata::Disk(h) => (self.hata_disk)(h.to_string()),
            Hata::Betik(m) => m.clone(),
            Hata::Mesgul => self.hata_mesgul.into(),
            Hata::Gerek(p) => (self.gerek_hata)(p.clone()),
            Hata::Vazgecildi => return None,
        })
    }
}

/// `2026-12-26` biçimindeki tarihi okunur yazar.
pub fn tarih(ham: &str) -> String {
    const TR: [&str; 12] = [
        "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
        "Kasım", "Aralık",
    ];
    const EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let p: Vec<usize> = ham.split('-').filter_map(|s| s.parse().ok()).collect();
    match p[..] {
        [y, a @ 1..=12, g] if ingilizce() => format!("{} {g}, {y}", EN[a - 1]),
        [y, a @ 1..=12, g] => format!("{g} {} {y}", TR[a - 1]),
        _ => ham.to_owned(),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn dil_secimi() {
        assert_eq!(dil_sec(["tr_TR.UTF-8", "en"]), Dil::Turkce);
        assert_eq!(dil_sec(["en_US", "tr"]), Dil::Ingilizce);
        assert_eq!(dil_sec(["trv_TW"]), Dil::Ingilizce);
        assert_eq!(dil_sec(Vec::<String>::new()), Dil::Ingilizce);
    }

    #[test]
    fn hicbir_metin_bos_degil() {
        assert!(CIFTLER.iter().all(|(t, e)| !t.is_empty() && !e.is_empty()));
    }

    #[test]
    fn bozuk_tarih_oldugu_gibi_kalir() {
        assert_eq!(tarih("dün"), "dün");
        assert_eq!(tarih("2026-13-01"), "2026-13-01");
    }
}
