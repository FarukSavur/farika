//! Ana pencere.

use crate::ayar::Ayar;
use crate::ayrinti::Ayrinti;
use crate::dil::metin;
use crate::hata::Hata;
use crate::kart::{Kart, sadelestir};
use crate::katalog::Uygulama;
use crate::model::{FARIKA, Model, Oge, Olay, Tur};
use crate::surum::Surum;
use crate::{eylem, gerek, kurulum, tercihler, uygulama, yollar};
use adw::prelude::*;
use gtk::{gio, glib};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

pub struct Pencere {
    pub kok: adw::ApplicationWindow,
    app: adw::Application,
    model: Rc<Model>,
    ayar: Rc<RefCell<Ayar>>,
    gezinti: adw::NavigationView,
    bildirimler: adw::ToastOverlay,
    yigin: gtk::Stack,
    izgara: gtk::FlowBox,
    arama: gtk::SearchEntry,
    serit: gtk::Revealer,
    serit_yazi: gtk::Label,
    serit_dugme: gtk::Button,
    eski: adw::Banner,
    renkler: gtk::CssProvider,
    kartlar: RefCell<Vec<Kart>>,
    ayrinti: RefCell<Option<Ayrinti>>,
    /// Kullanıcı yenilemeyi kendisi istedi, sonuç söylenir.
    yenileme_istendi: Cell<bool>,
}

fn karsilama() -> gtk::Box {
    let m = metin();
    let yazilar = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .build();
    for (yazi, sinif) in [
        (m.karsilama, "karsilama-baslik"),
        (m.karsilama_alt, "karsilama-alt"),
    ] {
        yazilar.append(
            &gtk::Label::builder()
                .label(yazi)
                .xalign(0.0)
                .wrap(true)
                .max_width_chars(52)
                .css_classes([sinif])
                .build(),
        );
    }
    let kutu = gtk::Box::builder()
        .spacing(24)
        .css_classes(["karsilama"])
        .build();
    kutu.append(&yazilar);
    kutu.append(
        &gtk::Image::builder()
            .icon_name(uygulama::UYGULAMA_KIMLIGI)
            .pixel_size(112)
            .css_classes(["karsilama-simge"])
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build(),
    );
    kutu
}

impl Pencere {
    pub fn yeni(app: &adw::Application, model: &Rc<Model>, ayar: &Rc<RefCell<Ayar>>) -> Rc<Self> {
        let m = metin();

        let izgara = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .homogeneous(true)
            .valign(gtk::Align::Start)
            .min_children_per_line(1)
            .max_children_per_line(3)
            .column_spacing(18)
            .row_spacing(18)
            .build();

        let serit_yazi = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .wrap(true)
            .css_classes(["heading"])
            .build();
        let serit_dugme = gtk::Button::builder()
            .css_classes(["pill", "eylem", "guncelle"])
            .valign(gtk::Align::Center)
            .build();
        let serit_kutu = gtk::Box::builder()
            .spacing(12)
            .css_classes(["serit"])
            .build();
        serit_kutu.append(&gtk::Image::from_icon_name(
            "software-update-available-symbolic",
        ));
        serit_kutu.append(&serit_yazi);
        serit_kutu.append(&serit_dugme);
        let serit = gtk::Revealer::builder().child(&serit_kutu).build();

        let icerik = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(18)
            .margin_top(6)
            .margin_bottom(32)
            .margin_start(18)
            .margin_end(18)
            .build();
        let karsilama = karsilama();
        icerik.append(&karsilama);
        icerik.append(&serit);
        icerik.append(&izgara);
        let liste = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(
                &adw::Clamp::builder()
                    .maximum_size(1120)
                    .tightening_threshold(1000)
                    .child(&icerik)
                    .build(),
            )
            .build();

        let bekleme = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(16)
            .valign(gtk::Align::Center)
            .build();
        bekleme.append(
            &gtk::Spinner::builder()
                .spinning(true)
                .width_request(36)
                .height_request(36)
                .halign(gtk::Align::Center)
                .build(),
        );
        bekleme.append(&gtk::Label::new(Some(m.yukleniyor)));

        let hata = adw::StatusPage::builder()
            .icon_name("network-offline-symbolic")
            .title(m.ulasilamadi)
            .description(m.ulasilamadi_alt)
            .child(
                &gtk::Button::builder()
                    .label(m.yeniden_dene)
                    .halign(gtk::Align::Center)
                    .css_classes(["pill", "suggested-action"])
                    .action_name("win.yenile")
                    .build(),
            )
            .build();
        let bos = adw::StatusPage::builder()
            .icon_name("system-search-symbolic")
            .title(m.sonuc_yok)
            .build();

        let yigin = gtk::Stack::builder()
            .transition_type(gtk::StackTransitionType::Crossfade)
            .build();
        yigin.add_named(&liste, Some("liste"));
        yigin.add_named(&bekleme, Some("bekleme"));
        yigin.add_named(&hata, Some("hata"));
        yigin.add_named(&bos, Some("bos"));

        let arama = gtk::SearchEntry::builder()
            .placeholder_text(m.ara)
            .hexpand(true)
            .build();
        let arama_cubugu = gtk::SearchBar::builder()
            .child(
                &adw::Clamp::builder()
                    .maximum_size(420)
                    .child(&arama)
                    .build(),
            )
            .build();
        arama_cubugu.connect_entry(&arama);
        let arama_dugmesi = gtk::ToggleButton::builder()
            .icon_name("system-search-symbolic")
            .tooltip_text(m.ara)
            .build();
        arama_dugmesi
            .bind_property("active", &arama_cubugu, "search-mode-enabled")
            .bidirectional()
            .build();

        let secenekler = gio::Menu::new();
        for (yazi, ad) in [
            (m.yenile, "win.yenile"),
            (m.ayarlar, "win.ayarlar"),
            (m.hakkinda, "win.hakkinda"),
        ] {
            secenekler.append(Some(yazi), Some(ad));
        }
        let baslik = adw::HeaderBar::builder()
            .title_widget(&adw::WindowTitle::new("Farika", ""))
            .build();
        baslik.pack_start(&arama_dugmesi);
        baslik.pack_end(
            &gtk::MenuButton::builder()
                .icon_name("open-menu-symbolic")
                .tooltip_text(m.menu)
                .primary(true)
                .menu_model(&secenekler)
                .build(),
        );

        let eski = adw::Banner::builder()
            .title(m.eski_liste)
            .button_label(m.yeniden_dene)
            .action_name("win.yenile")
            .build();
        let gorunum = adw::ToolbarView::builder().content(&yigin).build();
        gorunum.add_top_bar(&baslik);
        gorunum.add_top_bar(&arama_cubugu);
        gorunum.add_top_bar(&eski);
        let gezinti = adw::NavigationView::new();
        gezinti.add(
            &adw::NavigationPage::builder()
                .title("Farika")
                .tag("ana")
                .child(&gorunum)
                .build(),
        );
        let bildirimler = adw::ToastOverlay::new();
        bildirimler.set_child(Some(&gezinti));

        let kok = adw::ApplicationWindow::builder()
            .application(app)
            .title("Farika")
            .default_width(1020)
            .default_height(760)
            .width_request(360)
            .height_request(420)
            .content(&bildirimler)
            .build();
        arama_cubugu.set_key_capture_widget(Some(&kok));

        // Dar pencerede karşılama simgesi yer kaplamasın.
        if let Ok(kosul) = adw::BreakpointCondition::parse("max-width: 640sp") {
            let dar = adw::Breakpoint::new(kosul);
            if let Some(simge) = karsilama.last_child() {
                dar.add_setter(&simge, "visible", Some(&false.to_value()));
            }
            kok.add_breakpoint(dar);
        }

        let renkler = gtk::CssProvider::new();
        let ekran = gtk::prelude::WidgetExt::display(&kok);
        gtk::style_context_add_provider_for_display(
            &ekran,
            &renkler,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let p = Rc::new(Self {
            kok,
            app: app.clone(),
            model: model.clone(),
            ayar: ayar.clone(),
            gezinti,
            bildirimler,
            yigin,
            izgara,
            arama,
            serit,
            serit_yazi,
            serit_dugme,
            eski,
            renkler,
            kartlar: RefCell::default(),
            ayrinti: RefCell::default(),
            yenileme_istendi: Cell::new(false),
        });
        p.bagla(&arama_cubugu);
        p.listeyi_kur();
        p
    }

    fn bagla(self: &Rc<Self>, arama_cubugu: &gtk::SearchBar) {
        let zayif = Rc::downgrade(self);
        let olay = zayif.clone();
        self.model.dinle(move |o| {
            if let Some(p) = olay.upgrade() {
                p.olay(o);
            }
        });

        let eylem = |ad: &str, tur: Option<&glib::VariantTy>, f: fn(&Rc<Self>, String)| {
            let e = gio::SimpleAction::new(ad, tur);
            let z: Weak<Self> = zayif.clone();
            e.connect_activate(move |_, hedef| {
                if let Some(p) = z.upgrade() {
                    f(&p, hedef.and_then(|h| h.get()).unwrap_or_default());
                }
            });
            self.kok.add_action(&e);
        };
        let kimlikli = Some(glib::VariantTy::STRING);
        eylem("kur", kimlikli, |p, k| p.kur_iste(vec![k], Tur::Kur));
        eylem("guncelle", kimlikli, |p, k| {
            p.kur_iste(vec![k], Tur::Guncelle)
        });
        eylem("kaldir", kimlikli, |p, k| p.kaldir_iste(k));
        eylem("ac", kimlikli, |p, k| p.ac(&k));
        eylem("goster", kimlikli, |p, k| p.ayrinti_goster(&k));
        eylem("tumunu-guncelle", None, |p, _| {
            let hepsi = p.model.guncellemeler();
            let kimlikler = hepsi.into_iter().map(|o| o.uygulama.bilgi.kimlik);
            p.kur_iste(kimlikler.collect(), Tur::Guncelle);
        });
        eylem("yeniden-baslat", None, |p, _| {
            uygulama::yeniden_baslat(&p.app)
        });
        eylem("yenile", None, |p, _| {
            p.yenileme_istendi.set(true);
            p.model.yenile();
            p.gorunumu_sec();
        });
        eylem("ayarlar", None, |p, _| {
            let app = p.app.clone();
            tercihler::goster(&p.kok, &p.ayar, move || uygulama::dil_degisti(&app));
        });
        eylem("hakkinda", None, |p, _| p.hakkinda());
        let ara = gio::SimpleAction::new("ara", None);
        let (cubuk, giris) = (arama_cubugu.clone(), self.arama.clone());
        ara.connect_activate(move |_, _| {
            cubuk.set_search_mode(true);
            giris.grab_focus();
        });
        self.kok.add_action(&ara);

        let z = zayif.clone();
        self.arama.connect_search_changed(move |_| {
            if let Some(p) = z.upgrade() {
                p.ara();
            }
        });
        let z = zayif.clone();
        self.gezinti.connect_popped(move |_, _| {
            if let Some(p) = z.upgrade() {
                p.ayrinti.replace(None);
            }
        });
        // Uygulama başka yoldan kurulmuş veya kaldırılmış olabilir.
        let z = zayif;
        self.kok.connect_is_active_notify(move |k| {
            if let Some(p) = z.upgrade()
                && k.is_active()
            {
                p.model.durumlari_oku();
            }
        });
        // Kurulum sürerken pencere kapanırsa iş yarıda kalmaz: program açık tutulur.
        let (model, app) = (self.model.clone(), self.app.clone());
        self.kok.connect_close_request(move |_| {
            uygulama::pencere_kapandi();
            if model.mesgul() {
                let (tut, model) = (app.hold(), model.clone());
                glib::timeout_add_seconds_local(1, move || {
                    let _ = &tut;
                    if model.mesgul() {
                        glib::ControlFlow::Continue
                    } else {
                        glib::ControlFlow::Break
                    }
                });
            }
            glib::Propagation::Proceed
        });
    }

    fn olay(self: &Rc<Self>, o: Olay) {
        let m = metin();
        match o {
            Olay::Degisti => self.yenile(),
            Olay::Liste => {
                self.listeyi_kur();
                if self.yenileme_istendi.replace(false)
                    && !self.model.eski.get()
                    && self.model.guncellemeler().is_empty()
                {
                    self.soyle(m.hepsi_guncel);
                }
            }
            Olay::ListeHatasi => {
                if self.yenileme_istendi.replace(false) && !self.kartlar.borrow().is_empty() {
                    self.soyle(m.ulasilamadi);
                }
                self.yenile();
            }
            Olay::Bitti(oge, tur) => {
                let ad = oge.uygulama.ad.clone();
                if oge.uygulama.kimlik == FARIKA {
                    return;
                }
                let yazi = match tur {
                    Tur::Kur => (m.kuruldu)(ad),
                    Tur::Guncelle => (m.guncellendi)(ad),
                    Tur::Kaldir => (m.kaldirildi)(ad),
                };
                let t = adw::Toast::new(&glib::markup_escape_text(&yazi));
                if tur == Tur::Kur {
                    t.set_button_label(Some(m.ac));
                    t.set_action_name(Some("win.ac"));
                    t.set_action_target_value(Some(&oge.uygulama.kimlik.to_variant()));
                }
                self.bildirimler.add_toast(t);
            }
            Olay::Olmadi(oge, h) => self.hatayi_goster(&oge.uygulama, &h),
        }
    }

    fn soyle(&self, yazi: &str) {
        self.bildirimler
            .add_toast(adw::Toast::new(&glib::markup_escape_text(yazi)));
    }

    fn hatayi_goster(&self, u: &Uygulama, h: &Hata) {
        let m = metin();
        let Some(yazi) = m.hata(h) else {
            return;
        };
        let d = adw::AlertDialog::new(Some(&(m.olmadi)(u.ad.clone())), Some(&yazi));
        d.add_response("tamam", m.tamam);
        d.present(Some(&self.kok));
    }

    /// Kartları baştan oluşturur.
    fn listeyi_kur(self: &Rc<Self>) {
        let ogeler = self.model.uygulamalar();
        if simgeleri_yaz(&ogeler) || self.kartlar.borrow().is_empty() {
            // Yolu yeniden vermek, tema önbelleğinin yeni simgeleri görmesini sağlar.
            let tema = gtk::IconTheme::for_display(&gtk::prelude::WidgetExt::display(&self.kok));
            let mut yollar = tema.search_path();
            yollar.retain(|y| *y != simge_koku());
            yollar.push(simge_koku());
            let yollar: Vec<_> = yollar.iter().map(|y| y.as_path()).collect();
            tema.set_search_path(&yollar);
        }
        let mut bicim = String::new();
        for o in &ogeler {
            let ([a, b], k) = (&o.uygulama.renk, &o.uygulama.kimlik);
            bicim += &format!(
                ".renk-{k} {{ background-image: linear-gradient(135deg, alpha({a}, 0.42), alpha({b}, 0.16)); }}\n"
            );
        }
        self.renkler.load_from_string(&bicim);
        self.izgara.remove_all();
        let kartlar: Vec<Kart> = ogeler.iter().map(Kart::yeni).collect();
        for k in &kartlar {
            self.izgara.append(&k.kok);
        }
        self.kartlar.replace(kartlar);
        self.ara();
        self.yenile();
    }

    fn ara(&self) {
        let aranan = sadelestir(self.arama.text().trim());
        for k in self.kartlar.borrow().iter() {
            k.kok.set_visible(k.aranan.contains(&aranan));
        }
        self.gorunumu_sec();
    }

    fn gorunumu_sec(&self) {
        let kartlar = self.kartlar.borrow();
        let ad = if kartlar.is_empty() {
            if self.model.yukleniyor() {
                "bekleme"
            } else {
                "hata"
            }
        } else if kartlar.iter().any(|k| k.kok.get_visible()) {
            "liste"
        } else {
            "bos"
        };
        self.yigin.set_visible_child_name(ad);
    }

    /// Kartları, şeridi ve açık ayrıntıyı güncel duruma getirir.
    fn yenile(&self) {
        let m = metin();
        for k in self.kartlar.borrow().iter() {
            if let Some(o) = self.model.bul(&k.kimlik) {
                k.goster(&o);
            }
        }
        if let Some(a) = self.ayrinti.borrow().as_ref()
            && let Some(o) = self.model.bul(&a.kimlik)
        {
            a.goster(&o);
        }

        let hepsi = self.model.guncellemeler();
        if self.model.farika_hazir() && hepsi.is_empty() {
            self.serit_yazi.set_label(m.farika_hazir);
            self.serit_dugme.set_label(m.yeniden_baslat);
            self.serit_dugme.set_action_name(Some("win.yeniden-baslat"));
        } else if !hepsi.is_empty() {
            let yazi = match hepsi.as_slice() {
                [o] => (m.surum_hazir)(o.uygulama.ad.clone(), o.uygulama.surum.to_string()),
                _ => {
                    let adlar: Vec<_> = hepsi.iter().map(|o| o.uygulama.ad.as_str()).collect();
                    format!("{}: {}", (m.n_guncelleme)(hepsi.len()), adlar.join(", "))
                }
            };
            self.serit_yazi.set_label(&yazi);
            self.serit_dugme.set_label(if hepsi.len() == 1 {
                m.guncelle
            } else {
                m.tumunu_guncelle
            });
            self.serit_dugme
                .set_action_name(Some("win.tumunu-guncelle"));
        }
        self.serit
            .set_reveal_child(self.model.farika_hazir() || !hepsi.is_empty());
        self.serit
            .set_visible(self.model.farika_hazir() || !hepsi.is_empty());
        self.serit_dugme.set_sensitive(!self.model.mesgul());
        self.eski.set_revealed(
            self.model.eski.get() && !self.model.yukleniyor() && !self.kartlar.borrow().is_empty(),
        );
        self.gorunumu_sec();
    }

    pub fn ayrinti_goster(self: &Rc<Self>, kimlik: &str) {
        let Some(o) = self.model.bul(kimlik).filter(|_| kimlik != FARIKA) else {
            return;
        };
        self.gezinti.pop_to_tag("ana");
        let a = Ayrinti::yeni(&o);
        self.gezinti.push(&a.sayfa);
        self.ayrinti.replace(Some(a));
    }

    fn ac(&self, kimlik: &str) {
        let Some(o) = self.model.bul(kimlik) else {
            return;
        };
        if let Err(h) = eylem::uygulamayi_ac(&o, &gtk::prelude::WidgetExt::display(&self.kok)) {
            eprintln!("farika: {kimlik}: {h}");
            self.soyle(metin().acilamadi);
        }
    }

    async fn sor(&self, baslik: &str, govde: &str, onay: &str, tehlikeli: bool) -> bool {
        let d = adw::AlertDialog::new(Some(baslik), Some(govde));
        d.add_responses(&[("vazgec", metin().vazgec), ("onay", onay)]);
        d.set_close_response("vazgec");
        d.set_response_appearance(
            "onay",
            if tehlikeli {
                adw::ResponseAppearance::Destructive
            } else {
                adw::ResponseAppearance::Suggested
            },
        );
        d.choose_future(Some(&self.kok)).await == "onay"
    }

    /// Gereken soruları sorar, onaylananları sıraya koyar.
    fn kur_iste(self: &Rc<Self>, kimlikler: Vec<String>, tur: Tur) {
        let p = self.clone();
        glib::spawn_future_local(async move {
            for k in kimlikler {
                let Some(o) = p.model.bul(&k) else { continue };
                if let Some(gerekler) = p.kurmadan_once(&o.uygulama, tur).await {
                    p.model.ekle(&k, tur, gerekler);
                }
            }
        });
    }

    /// Vazgeçilirse None, yoksa önce kurulacak sistem programları döner.
    async fn kurmadan_once(&self, u: &Uygulama, tur: Tur) -> Option<Vec<gerek::Gerek>> {
        let m = metin();
        let wayland = std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland");
        if u.x11
            && wayland
            && tur == Tur::Kur
            && !self
                .sor(m.x11_baslik, m.x11_aciklama, m.yine_de_kur, false)
                .await
        {
            return None;
        }
        if let Some(uyari) = &u.acikken
            && u.kimlik != FARIKA
            && kurulum::calisiyor(&u.program)
            && !self
                .sor(
                    &(m.acik_baslik)(u.ad.clone()),
                    uyari.al(),
                    m.guncelle,
                    false,
                )
                .await
        {
            return None;
        }
        let eksik = gerek::eksikler(&u.gerekler);
        if !eksik.is_empty() {
            let adlar: Vec<_> = eksik.iter().map(|g| g.komut.as_str()).collect();
            let adlar = adlar.join(", ");
            if !self
                .sor(
                    &(m.gerek_baslik)(adlar.clone()),
                    &(m.gerek_aciklama)(u.ad.clone(), adlar),
                    m.surdur,
                    false,
                )
                .await
            {
                return None;
            }
        }
        Some(eksik)
    }

    fn kaldir_iste(self: &Rc<Self>, kimlik: String) {
        let p = self.clone();
        glib::spawn_future_local(async move {
            let Some(o) = p.model.bul(&kimlik) else {
                return;
            };
            let m = metin();
            let baslik = (m.kaldir_baslik)(o.uygulama.ad.clone());
            if p.sor(&baslik, m.kaldir_aciklama, m.kaldir, true).await {
                p.model.ekle(&kimlik, Tur::Kaldir, Vec::new());
            }
        });
    }

    fn hakkinda(&self) {
        adw::AboutDialog::builder()
            .application_name("Farika")
            .application_icon(uygulama::UYGULAMA_KIMLIGI)
            .version(Surum::farika().to_string())
            .developer_name("FarukSavur")
            .comments(metin().hakkinda_metin)
            .website(env!("CARGO_PKG_REPOSITORY"))
            .issue_url(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"))
            .license_type(gtk::License::MitX11)
            .build()
            .present(Some(&self.kok));
    }
}

fn simge_koku() -> std::path::PathBuf {
    yollar::onbellek().join("simge")
}

/// Kurulu olmayan uygulamaların simgeleri de görünsün diye önbelleğe yazar.
/// Yeni simge yazıldıysa true döner.
fn simgeleri_yaz(ogeler: &[Oge]) -> bool {
    let mut yazildi = false;
    for o in ogeler {
        let yol = simge_koku()
            .join("hicolor/scalable/apps")
            .join(format!("{}.svg", o.uygulama.uygulama_kimligi));
        let veri = o.uygulama.simge_svg.as_bytes();
        if std::fs::read(&yol).is_ok_and(|v| v == veri) {
            continue;
        }
        if let Err(h) = yollar::yaz(&yol, veri) {
            eprintln!("farika: {}: {h}", yol.display());
        }
        yazildi = true;
    }
    yazildi
}
