//! Ana ekrandaki uygulama kartı.

use crate::dil::metin;
use crate::eylem::Eylem;
use crate::kurulum::Durum;
use crate::model::Oge;
use gtk::pango;
use gtk::prelude::*;

pub struct Kart {
    pub kok: gtk::FlowBoxChild,
    pub kimlik: String,
    /// Aramada bakılan küçük harfli metin.
    pub aranan: String,
    surum: gtk::Label,
    eylem: Eylem,
}

/// `İ` gibi harfler de eşleşsin diye arama metnini sadeleştirir.
pub fn sadelestir(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            'İ' | 'I' | 'ı' => 'i'.to_lowercase(),
            'Ş' | 'ş' => 's'.to_lowercase(),
            'Ğ' | 'ğ' => 'g'.to_lowercase(),
            'Ç' | 'ç' => 'c'.to_lowercase(),
            'Ö' | 'ö' => 'o'.to_lowercase(),
            'Ü' | 'ü' => 'u'.to_lowercase(),
            c => c.to_lowercase(),
        })
        .collect()
}

impl Kart {
    pub fn yeni(oge: &Oge) -> Self {
        let u = &oge.uygulama;
        let simge = gtk::Image::builder()
            .icon_name(&u.uygulama_kimligi)
            .pixel_size(80)
            .css_classes(["kart-simge"])
            .build();
        let kapak = gtk::Box::builder()
            .css_classes(["kart-kapak", &format!("renk-{}", u.kimlik)])
            .build();
        simge.set_hexpand(true);
        kapak.append(&simge);

        let ad = gtk::Label::builder()
            .label(&u.ad)
            .xalign(0.0)
            .css_classes(["title-3"])
            .build();
        let ozet = gtk::Label::builder()
            .label(u.ozet.al())
            .xalign(0.0)
            .yalign(0.0)
            .wrap(true)
            .lines(3)
            .ellipsize(pango::EllipsizeMode::End)
            .width_chars(24)
            .max_width_chars(34)
            .vexpand(true)
            .css_classes(["kart-ozet"])
            .build();
        let yazilar = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(4)
            .margin_top(14)
            .margin_start(18)
            .margin_end(18)
            .build();
        yazilar.append(&ad);
        yazilar.append(&ozet);

        let ust = gtk::Box::new(gtk::Orientation::Vertical, 0);
        ust.append(&kapak);
        ust.append(&yazilar);
        // Kartın üst bölümü ayrıntıyı açar; klavyeyle de seçilir.
        let ac = gtk::Button::builder()
            .child(&ust)
            .vexpand(true)
            .css_classes(["flat", "kart-ust"])
            .action_name("win.goster")
            .action_target(&u.kimlik.to_variant())
            .build();
        ac.update_property(&[gtk::accessible::Property::Label(&u.ad)]);

        let surum = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(pango::EllipsizeMode::End)
            .css_classes(["caption", "numeric", "kart-ozet"])
            .build();
        let eylem = Eylem::yeni(&u.kimlik);
        let alt = gtk::Box::builder()
            .spacing(6)
            .margin_start(18)
            .margin_end(14)
            .margin_top(10)
            .margin_bottom(14)
            .build();
        alt.append(&surum);
        alt.append(&eylem.kok);

        let kutu = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .css_classes(["card", "kart"])
            .overflow(gtk::Overflow::Hidden)
            .build();
        kutu.append(&ac);
        kutu.append(&alt);

        let kok = gtk::FlowBoxChild::builder()
            .child(&kutu)
            .focusable(false)
            .build();
        let k = Self {
            kok,
            kimlik: u.kimlik.clone(),
            aranan: sadelestir(&format!(
                "{} {} {} {}",
                u.ad, u.kimlik, u.ozet.tr, u.ozet.en
            )),
            surum,
            eylem,
        };
        k.goster(oge);
        k
    }

    pub fn goster(&self, oge: &Oge) {
        let yeni = oge.uygulama.surum;
        let yazi = match oge.durum {
            Durum::Kurulu(Some(eski)) if oge.guncelleme_var() => format!("{eski} → {yeni}"),
            Durum::Kurulu(_) if !oge.guncelleme_var() => format!("{yeni} · {}", metin().kurulu),
            _ => yeni.to_string(),
        };
        self.surum.set_label(&yazi);
        self.eylem.goster(oge);
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn turkce_harfler_aramada_eslesir() {
        assert_eq!(sadelestir("Tebeşir ÇİZIM"), "tebesir cizim");
    }
}
