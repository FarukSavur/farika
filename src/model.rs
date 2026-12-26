//! Listenin durumu ve sırayla yürüyen kurulum işleri.

use crate::gerek::{self, Gerek};
use crate::hata::{Hata, Sonuc};
use crate::katalog::{self, Katalog, Uygulama};
use crate::kurulum::{self, Durum};
use crate::surum::Surum;
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::thread;

/// Farika'nın kendi yayınının kimliği.
pub const FARIKA: &str = "farika";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Is {
    Bos,
    Sirada,
    Iniyor(f64),
    Kuruluyor,
    Kaldiriliyor,
}

#[derive(Debug, Clone)]
pub struct Oge {
    pub uygulama: Uygulama,
    pub durum: Durum,
    pub is: Is,
}

impl Oge {
    pub fn guncelleme_var(&self) -> bool {
        self.durum.guncelleme_var(self.uygulama.surum)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tur {
    Kur,
    Guncelle,
    Kaldir,
}

struct Gorev {
    kimlik: String,
    tur: Tur,
    gerekler: Vec<Gerek>,
}

pub enum Olay {
    /// Bir uygulamanın durumu veya ilerlemesi değişti.
    Degisti,
    /// Liste baştan yüklendi.
    Liste,
    ListeHatasi,
    Bitti(Oge, Tur),
    Olmadi(Oge, Hata),
}

enum Haber {
    Asama(Option<f64>),
    Bitti(Sonuc<()>),
}

type Dinleyici = Rc<dyn Fn(Olay)>;

#[derive(Default)]
pub struct Model {
    ogeler: RefCell<Vec<Oge>>,
    kuyruk: RefCell<VecDeque<Gorev>>,
    calisan: Cell<bool>,
    yukleniyor: Cell<bool>,
    pub eski: Cell<bool>,
    /// Bu oturumda kurulan, yeniden başlatmayı bekleyen Farika sürümü.
    kurulan_farika: Cell<Option<Surum>>,
    dinleyici: RefCell<Option<Dinleyici>>,
}

impl Model {
    /// Son bilinen listeyle başlar.
    pub fn yeni() -> Rc<Self> {
        let m = Rc::new(Self::default());
        m.yerlestir(katalog::onbellek());
        m
    }

    pub fn dinle(&self, f: impl Fn(Olay) + 'static) {
        self.dinleyici.replace(Some(Rc::new(f)));
    }

    fn duyur(&self, o: Olay) {
        let d = self.dinleyici.borrow().clone();
        if let Some(d) = d {
            d(o);
        }
    }

    pub fn yukleniyor(&self) -> bool {
        self.yukleniyor.get()
    }

    pub fn mesgul(&self) -> bool {
        self.calisan.get()
    }

    pub fn farika_hazir(&self) -> bool {
        self.kurulan_farika.get().is_some()
    }

    /// Listelenecek uygulamalar; Farika'nın kendisi bunlarda yoktur.
    pub fn uygulamalar(&self) -> Vec<Oge> {
        let o = self.ogeler.borrow();
        o.iter()
            .filter(|o| o.uygulama.kimlik != FARIKA)
            .cloned()
            .collect()
    }

    pub fn guncellemeler(&self) -> Vec<Oge> {
        let o = self.ogeler.borrow();
        o.iter().filter(|o| o.guncelleme_var()).cloned().collect()
    }

    pub fn bul(&self, kimlik: &str) -> Option<Oge> {
        let o = self.ogeler.borrow();
        o.iter().find(|o| o.uygulama.kimlik == kimlik).cloned()
    }

    fn durum(&self, u: &Uygulama) -> Durum {
        if u.kimlik == FARIKA {
            Durum::Kurulu(Some(self.kurulan_farika.get().unwrap_or(Surum::farika())))
        } else {
            kurulum::durum(u)
        }
    }

    fn yerlestir(&self, k: Katalog) {
        self.eski.set(k.eski);
        let yeni = k.uygulamalar.into_iter().chain(k.farika).map(|u| Oge {
            durum: self.durum(&u),
            is: self.bul(&u.kimlik).map_or(Is::Bos, |o| o.is),
            uygulama: u,
        });
        let yeni = yeni.collect();
        self.ogeler.replace(yeni);
    }

    /// Kurulu sürümleri yeniden okur; uygulama elle kurulmuş olabilir.
    pub fn durumlari_oku(&self) {
        for o in self.ogeler.borrow_mut().iter_mut() {
            o.durum = self.durum(&o.uygulama);
        }
        self.duyur(Olay::Degisti);
    }

    /// Listeyi internetten yeniler.
    pub fn yenile(self: &Rc<Self>) {
        if self.yukleniyor.replace(true) {
            return;
        }
        let (g, a) = async_channel::bounded(1);
        thread::spawn(move || {
            let _ = g.send_blocking(katalog::getir());
        });
        let ben = self.clone();
        glib::spawn_future_local(async move {
            let sonuc = a.recv().await;
            ben.yukleniyor.set(false);
            match sonuc {
                Ok(Ok(k)) => {
                    ben.yerlestir(k);
                    ben.duyur(Olay::Liste);
                }
                _ => ben.duyur(Olay::ListeHatasi),
            }
        });
    }

    fn is_yaz(&self, kimlik: &str, is: Is) {
        let mut ogeler = self.ogeler.borrow_mut();
        if let Some(o) = ogeler.iter_mut().find(|o| o.uygulama.kimlik == kimlik) {
            o.is = is;
        }
    }

    /// İşi sıraya koyar. Uygulamanın süren bir işi varsa yok sayılır.
    pub fn ekle(self: &Rc<Self>, kimlik: &str, tur: Tur, gerekler: Vec<Gerek>) {
        if self.bul(kimlik).is_none_or(|o| o.is != Is::Bos) {
            return;
        }
        self.is_yaz(kimlik, Is::Sirada);
        self.kuyruk.borrow_mut().push_back(Gorev {
            kimlik: kimlik.to_owned(),
            tur,
            gerekler,
        });
        self.duyur(Olay::Degisti);
        self.siradaki();
    }

    fn siradaki(self: &Rc<Self>) {
        if self.calisan.get() {
            return;
        }
        let Some(gorev) = self.kuyruk.borrow_mut().pop_front() else {
            return;
        };
        let Some(oge) = self.bul(&gorev.kimlik) else {
            return self.siradaki();
        };
        self.calisan.set(true);
        let (tur, kimlik) = (gorev.tur, gorev.kimlik.clone());
        let ilk = match tur {
            Tur::Kaldir => Is::Kaldiriliyor,
            _ if !gorev.gerekler.is_empty() => Is::Kuruluyor,
            _ => Is::Iniyor(0.0),
        };
        self.is_yaz(&kimlik, ilk);
        self.duyur(Olay::Degisti);

        let (g, a) = async_channel::unbounded();
        let u = oge.uygulama.clone();
        thread::spawn(move || {
            let mut son = -1.0;
            let asama = |o: Option<f64>| {
                // Arayüzü her veri parçasında uyandırmamak için yüzde birlik adımlar.
                if o.is_none_or(|o| o - son >= 0.01) {
                    son = o.unwrap_or(son);
                    let _ = g.send_blocking(Haber::Asama(o));
                }
            };
            let sonuc = calistir(&u, &gorev, asama);
            let _ = g.send_blocking(Haber::Bitti(sonuc));
        });

        let ben = self.clone();
        glib::spawn_future_local(async move {
            let mut sonuc = Err(Hata::Betik("beklenmeyen hata".into()));
            while let Ok(h) = a.recv().await {
                match h {
                    Haber::Asama(o) => {
                        ben.is_yaz(&kimlik, o.map_or(Is::Kuruluyor, Is::Iniyor));
                        ben.duyur(Olay::Degisti);
                    }
                    Haber::Bitti(s) => {
                        sonuc = s;
                        break;
                    }
                }
            }
            if sonuc.is_ok() && kimlik == FARIKA {
                ben.kurulan_farika.set(Some(oge.uygulama.surum));
            }
            ben.is_yaz(&kimlik, Is::Bos);
            ben.calisan.set(false);
            ben.durumlari_oku();
            let oge = ben.bul(&kimlik).unwrap_or(oge);
            ben.duyur(match sonuc {
                Ok(()) => Olay::Bitti(oge, tur),
                Err(h) => {
                    eprintln!("farika: {kimlik}: {h}");
                    Olay::Olmadi(oge, h)
                }
            });
            ben.siradaki();
        });
    }
}

fn calistir(u: &Uygulama, g: &Gorev, asama: impl FnMut(Option<f64>)) -> Sonuc<()> {
    if g.tur == Tur::Kaldir {
        return kurulum::kaldir(u);
    }
    if !g.gerekler.is_empty() {
        gerek::kur(&g.gerekler)?;
    }
    if u.kimlik == FARIKA {
        kurulum::farikayi_guncelle(u, asama)
    } else {
        kurulum::kur(u, asama)
    }
}
