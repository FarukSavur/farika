//! Kartta ve ayrıntı sayfasında aynı olan düğme takımı: kur, güncelle, aç, kaldır.

use crate::dil::metin;
use crate::kurulum::Durum;
use crate::model::{Is, Oge};
use gtk::prelude::*;
use gtk::{gio, glib};

pub struct Eylem {
    pub kok: gtk::Box,
    yigin: gtk::Stack,
    ana: gtk::Button,
    cubuk: gtk::ProgressBar,
    cubuk_yazi: gtk::Label,
    menu: gtk::MenuButton,
}

impl Eylem {
    pub fn yeni(kimlik: &str) -> Self {
        let m = metin();
        let hedef = kimlik.to_variant();

        let ana = gtk::Button::builder()
            .css_classes(["pill", "eylem"])
            .build();
        ana.set_action_target_value(Some(&hedef));

        let cubuk = gtk::ProgressBar::builder()
            .css_classes(["eylem-cubuk"])
            .valign(gtk::Align::Fill)
            .build();
        let cubuk_yazi = gtk::Label::builder()
            .css_classes(["eylem-yazi", "numeric"])
            .build();
        let ust = gtk::Overlay::builder().child(&cubuk).build();
        ust.add_overlay(&cubuk_yazi);
        ust.set_measure_overlay(&cubuk_yazi, true);

        let yigin = gtk::Stack::builder()
            .transition_type(gtk::StackTransitionType::Crossfade)
            .valign(gtk::Align::Center)
            .build();
        yigin.add_named(&ana, Some("dugme"));
        yigin.add_named(&ust, Some("ilerleme"));

        let secenekler = gio::Menu::new();
        let oge = gio::MenuItem::new(Some(m.kaldir), None);
        oge.set_action_and_target_value(Some("win.kaldir"), Some(&hedef));
        secenekler.append_item(&oge);
        let menu = gtk::MenuButton::builder()
            .icon_name("view-more-symbolic")
            .tooltip_text(m.diger_islemler)
            .menu_model(&secenekler)
            .valign(gtk::Align::Center)
            .css_classes(["flat", "circular"])
            .build();

        let kok = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        kok.append(&menu);
        kok.append(&yigin);
        Self {
            kok,
            yigin,
            ana,
            cubuk,
            cubuk_yazi,
            menu,
        }
    }

    pub fn goster(&self, oge: &Oge) {
        let m = metin();
        let (yazi, eylem, sinif) = match oge.durum {
            Durum::Yok => (m.kur, "win.kur", Some("suggested-action")),
            _ if oge.guncelleme_var() => (m.guncelle, "win.guncelle", Some("guncelle")),
            _ => (m.ac, "win.ac", None),
        };
        self.ana.set_label(yazi);
        self.ana.set_action_name(Some(eylem));
        for s in ["suggested-action", "guncelle"] {
            if Some(s) == sinif {
                self.ana.add_css_class(s);
            } else {
                self.ana.remove_css_class(s);
            }
        }
        self.menu
            .set_visible(oge.durum != Durum::Yok && oge.is == Is::Bos);

        let (oran, yazi) = match oge.is {
            Is::Bos => {
                self.yigin.set_visible_child_name("dugme");
                return;
            }
            Is::Sirada => (0.0, m.sirada.to_owned()),
            Is::Iniyor(o) => (o, (m.yuzde)((o * 100.0) as u32)),
            Is::Kuruluyor => (1.0, m.kuruluyor.to_owned()),
            Is::Kaldiriliyor => (0.0, m.kaldiriliyor.to_owned()),
        };
        self.cubuk.set_fraction(oran);
        self.cubuk_yazi.set_label(&yazi);
        self.yigin.set_visible_child_name("ilerleme");
    }
}

/// Uygulamanın menü dosyasından açılışı.
pub fn uygulamayi_ac(oge: &Oge, ekran: &gtk::gdk::Display) -> Result<(), glib::Error> {
    let yol = crate::kurulum::masaustu_dosyasi(&oge.uygulama);
    let bilgi = gio_unix::DesktopAppInfo::from_filename(yol)
        .ok_or_else(|| glib::Error::new(gio::IOErrorEnum::NotFound, "menü dosyası okunamadı"))?;
    bilgi.launch(&[], Some(&ekran.app_launch_context()))
}
