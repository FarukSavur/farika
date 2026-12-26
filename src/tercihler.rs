//! Ayarlar penceresi.

use crate::ayar::{Ayar, Gorunum};
use crate::denetim;
use crate::dil::{Dil, metin};
use adw::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

fn secim(baslik: &str, alt: &str, secenekler: &[&str], secili: u32) -> adw::ComboRow {
    adw::ComboRow::builder()
        .title(baslik)
        .subtitle(alt)
        .model(&gtk::StringList::new(secenekler))
        .selected(secili)
        .build()
}

/// `dil_degisti`, pencere kapandıktan sonra bir kez çağrılır.
pub fn goster(
    ust: &impl IsA<gtk::Widget>,
    ayar: &Rc<RefCell<Ayar>>,
    dil_degisti: impl Fn() + 'static,
) {
    let m = metin();
    let ilk = ayar.borrow().clone();
    let degistir = {
        let ayar = ayar.clone();
        Rc::new(move |f: &dyn Fn(&mut Ayar)| {
            f(&mut ayar.borrow_mut());
            ayar.borrow().kaydet();
        })
    };

    const DILLER: [Option<Dil>; 3] = [None, Some(Dil::Turkce), Some(Dil::Ingilizce)];
    let dil = secim(
        m.dil,
        m.dil_alt,
        &[m.sistem_dili, "Türkçe", "English"],
        DILLER.iter().position(|d| *d == ilk.dil).unwrap_or(0) as u32,
    );
    let d = degistir.clone();
    dil.connect_selected_notify(move |s| d(&|a| a.dil = DILLER[s.selected() as usize % 3]));

    const GORUNUMLER: [Gorunum; 3] = [Gorunum::Sistem, Gorunum::Acik, Gorunum::Koyu];
    let gorunum = secim(
        m.gorunum,
        "",
        &[m.sistem_gorunumu, m.acik, m.koyu],
        GORUNUMLER
            .iter()
            .position(|g| *g == ilk.gorunum)
            .unwrap_or(0) as u32,
    );
    let d = degistir.clone();
    gorunum.connect_selected_notify(move |s| {
        d(&|a| {
            a.gorunum = GORUNUMLER[s.selected() as usize % 3];
            a.gorunumu_uygula();
        })
    });

    let otomatik = adw::SwitchRow::builder()
        .title(m.otomatik)
        .subtitle(m.otomatik_alt)
        .active(ilk.otomatik_guncelle)
        .sensitive(ilk.gunluk_denetim)
        .build();
    let d = degistir.clone();
    otomatik.connect_active_notify(move |s| d(&|a| a.otomatik_guncelle = s.is_active()));

    let gunluk = adw::SwitchRow::builder()
        .title(m.gunluk)
        .subtitle(m.gunluk_alt)
        .active(ilk.gunluk_denetim)
        .build();
    let (d, o) = (degistir, otomatik.clone());
    gunluk.connect_active_notify(move |s| {
        let acik = s.is_active();
        d(&|a| a.gunluk_denetim = acik);
        o.set_sensitive(acik);
        denetim::zamanla(acik);
    });

    let genel = adw::PreferencesGroup::builder().title(m.genel).build();
    genel.add(&dil);
    genel.add(&gorunum);
    let guncellemeler = adw::PreferencesGroup::builder()
        .title(m.guncellemeler)
        .build();
    guncellemeler.add(&gunluk);
    guncellemeler.add(&otomatik);
    let sayfa = adw::PreferencesPage::new();
    sayfa.add(&genel);
    sayfa.add(&guncellemeler);
    let pencere = adw::PreferencesDialog::builder().title(m.ayarlar).build();
    pencere.add(&sayfa);
    let ayar = ayar.clone();
    pencere.connect_closed(move |_| {
        if ayar.borrow().dil != ilk.dil {
            dil_degisti();
        }
    });
    pencere.present(Some(ust));
}
