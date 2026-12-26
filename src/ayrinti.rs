//! Bir uygulamanın ayrıntı sayfası.

use crate::dil::{self, metin};
use crate::eylem::Eylem;
use crate::katalog::Uygulama;
use crate::kurulum::Durum;
use crate::model::Oge;
use adw::prelude::*;
use gtk::{gdk, glib};
use std::thread;

pub struct Ayrinti {
    pub sayfa: adw::NavigationPage,
    pub kimlik: String,
    kurulu: adw::ActionRow,
    eylem: Eylem,
}

fn baslik(yazi: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(yazi)
        .xalign(0.0)
        .css_classes(["title-4"])
        .build()
}

/// Başlıklı, madde imli metin kartı.
fn maddeler(yazi: &str, liste: &[String]) -> gtk::Box {
    let kutu = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(10)
        .css_classes(["card", "bolum"])
        .build();
    kutu.append(&baslik(yazi));
    for m in liste {
        let satir = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        satir.append(
            &gtk::Image::builder()
                .icon_name("object-select-symbolic")
                .valign(gtk::Align::Start)
                .margin_top(2)
                .css_classes(["accent"])
                .accessible_role(gtk::AccessibleRole::Presentation)
                .build(),
        );
        satir.append(
            &gtk::Label::builder()
                .label(m)
                .xalign(0.0)
                .wrap(true)
                .hexpand(true)
                .build(),
        );
        kutu.append(&satir);
    }
    kutu
}

fn satir(baslik: &str, deger: &str) -> adw::ActionRow {
    adw::ActionRow::builder()
        .title(baslik)
        .subtitle(deger)
        .css_classes(["property"])
        .build()
}

fn baglanti(baslik: &str, adres: String) -> adw::ActionRow {
    let s = adw::ActionRow::builder()
        .title(baslik)
        .activatable(true)
        .build();
    s.add_suffix(&gtk::Image::from_icon_name("adw-external-link-symbolic"));
    s.connect_activated(move |s| {
        let pencere = s.root().and_downcast::<gtk::Window>();
        gtk::UriLauncher::new(&adres).launch(pencere.as_ref(), gtk::gio::Cancellable::NONE, |_| {});
    });
    s
}

fn ekran_goruntusu(u: &Uygulama) -> gtk::Widget {
    let resim = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::ScaleDown)
        .can_shrink(true)
        .css_classes(["ekran"])
        .overflow(gtk::Overflow::Hidden)
        .halign(gtk::Align::Center)
        .alternative_text((metin().ekran_alt)(u.ad.clone()))
        .visible(false)
        .build();
    let (g, a) = async_channel::bounded(1);
    let u = u.clone();
    thread::spawn(move || {
        let _ = g.send_blocking(u.ekran_dosyasi());
    });
    let r = resim.clone();
    glib::spawn_future_local(async move {
        // Görüntü alınamazsa sayfa onsuz gösterilir.
        if let Ok(Ok(Some(yol))) = a.recv().await
            && let Ok(doku) = gdk::Texture::from_filename(yol)
        {
            // Kaydırılan alan en küçük boyu verir, bu yüzden yükseklik açıkça istenir.
            let (en, boy) = (f64::from(doku.width()), f64::from(doku.height()));
            r.set_height_request((boy * (720.0 / en).min(1.0)).min(460.0) as i32);
            r.set_paintable(Some(&doku));
            r.set_visible(true);
        }
    });
    resim.upcast()
}

impl Ayrinti {
    pub fn yeni(oge: &Oge) -> Self {
        let m = metin();
        let u = &oge.uygulama;

        let simge = gtk::Image::builder()
            .icon_name(&u.uygulama_kimligi)
            .pixel_size(112)
            .css_classes(["kart-simge"])
            .build();
        let yazilar = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(6)
            .valign(gtk::Align::Center)
            .hexpand(true)
            .build();
        yazilar.append(
            &gtk::Label::builder()
                .label(&u.ad)
                .xalign(0.0)
                .css_classes(["title-1"])
                .build(),
        );
        yazilar.append(
            &gtk::Label::builder()
                .label(u.ozet.al())
                .xalign(0.0)
                .wrap(true)
                .build(),
        );
        let eylem = Eylem::yeni(&u.kimlik);
        eylem.kok.set_halign(gtk::Align::Start);
        eylem.kok.set_margin_top(8);
        // Menü, geniş alanda ana düğmenin sağında durur.
        eylem.kok.reorder_child_after(
            &eylem.kok.first_child().expect("menü düğmesi"),
            eylem.kok.last_child().as_ref(),
        );
        yazilar.append(&eylem.kok);
        let ust = gtk::Box::builder()
            .spacing(24)
            .css_classes(["card", "ayrinti-ust", &format!("renk-{}", u.kimlik)])
            .build();
        ust.append(&simge);
        ust.append(&yazilar);

        let icerik = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(18)
            .margin_top(12)
            .margin_bottom(32)
            .margin_start(18)
            .margin_end(18)
            .build();
        icerik.append(&ust);
        icerik.append(&ekran_goruntusu(u));
        icerik.append(
            &gtk::Label::builder()
                .label(u.aciklama.al())
                .xalign(0.0)
                .wrap(true)
                .css_classes(["aciklama"])
                .build(),
        );
        for (b, l) in [(m.yenilikler, &u.yenilikler), (m.ozellikler, &u.ozellikler)] {
            if !l.al().is_empty() {
                icerik.append(&maddeler(b, l.al()));
            }
        }

        let bilgiler = adw::PreferencesGroup::builder().title(m.bilgiler).build();
        bilgiler.add(&satir(m.surum, &u.surum.to_string()));
        let kurulu = satir(m.kurulu_surum, "");
        bilgiler.add(&kurulu);
        bilgiler.add(&satir(m.yayin_tarihi, &dil::tarih(&u.tarih)));
        bilgiler.add(&satir(
            m.indirme_boyutu,
            &(m.boyut)(u.paket.boyut as f64 / 1e6),
        ));
        bilgiler.add(&baglanti(m.kaynak_kod, u.depo_adresi()));
        bilgiler.add(&baglanti(
            m.sorun_bildir,
            format!("{}/issues/new", u.depo_adresi()),
        ));
        icerik.append(&bilgiler);

        let govde = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(
                &adw::Clamp::builder()
                    .maximum_size(820)
                    .child(&icerik)
                    .build(),
            )
            .build();
        let gorunum = adw::ToolbarView::builder().content(&govde).build();
        gorunum.add_top_bar(&adw::HeaderBar::builder().show_title(false).build());
        let sayfa = adw::NavigationPage::builder()
            .title(&u.ad)
            .child(&gorunum)
            .build();
        let a = Self {
            sayfa,
            kimlik: u.kimlik.clone(),
            kurulu,
            eylem,
        };
        a.goster(oge);
        a
    }

    pub fn goster(&self, oge: &Oge) {
        self.eylem.goster(oge);
        self.kurulu.set_visible(oge.durum != Durum::Yok);
        if let Durum::Kurulu(s) = oge.durum {
            let yazi = s.map_or(metin().bilinmiyor.to_owned(), |s| s.to_string());
            self.kurulu.set_subtitle(&yazi);
        }
    }
}
