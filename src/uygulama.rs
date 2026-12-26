//! Komut satırı ve uygulama ömrü.

use crate::ayar::Ayar;
use crate::denetim;
use crate::dil;
use crate::model::Model;
use crate::pencere::Pencere;
use crate::surum::Surum;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, OnceCell, RefCell};
use std::os::unix::process::CommandExt;
use std::rc::Rc;

pub const UYGULAMA_KIMLIGI: &str = "io.farika.Farika";

thread_local! {
    static AYAR: Rc<RefCell<Ayar>> = Rc::new(RefCell::new(Ayar::ac()));
    static MODEL: OnceCell<Rc<Model>> = const { OnceCell::new() };
    static PENCERE: RefCell<Option<Rc<Pencere>>> = const { RefCell::new(None) };
    static YENIDEN: Cell<bool> = const { Cell::new(false) };
}

fn ayar() -> Rc<RefCell<Ayar>> {
    AYAR.with(Clone::clone)
}

fn pencere(app: &adw::Application) -> Rc<Pencere> {
    if let Some(p) = PENCERE.with_borrow(Clone::clone) {
        return p;
    }
    // İlk pencerede liste yenilenir ve günlük denetim kurulur.
    let model = MODEL.with(|m| {
        m.get_or_init(|| {
            let m = Model::yeni();
            m.yenile();
            denetim::zamanla(ayar().borrow().gunluk_denetim);
            m
        })
        .clone()
    });
    let p = Pencere::yeni(app, &model, &ayar());
    PENCERE.set(Some(p.clone()));
    p
}

/// Kapanan pencereyi unutur.
pub fn pencere_kapandi() {
    PENCERE.set(None);
}

/// Pencereyi seçilen dilde yeniden kurar; süren işler etkilenmez.
pub fn dil_degisti(app: &adw::Application) {
    dil::ayarla(ayar().borrow().dil);
    let app = app.clone();
    // Kapanan ayar penceresinin olayı bitince yapılır.
    glib::idle_add_local_once(move || {
        let _tut = app.hold();
        if let Some(eski) = PENCERE.take() {
            eski.kok.destroy();
        }
        pencere(&app).kok.present();
    });
}

/// Farika'yı kapatıp yeni sürümüyle açar.
pub fn yeniden_baslat(app: &adw::Application) {
    YENIDEN.set(true);
    app.quit();
}

pub fn calistir() -> glib::ExitCode {
    dil::ayarla(ayar().borrow().dil);
    let argumanlar: Vec<String> = std::env::args().skip(1).collect();
    match argumanlar
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        // İkinci seçenek, masaüstünün D-Bus üzerinden başlatması içindir.
        [] | ["--denetle"] | ["--gapplication-service"] => {}
        ["--surum"] => {
            println!("farika {}", Surum::farika());
            return glib::ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{}", dil::metin().kullanim);
            return glib::ExitCode::from(2);
        }
    }
    // Güncellemeden sonra dosyanın yolu değişmiş görünür, baştan alınır.
    let program = std::env::current_exe();

    let app = adw::Application::new(
        Some(UYGULAMA_KIMLIGI),
        gio::ApplicationFlags::HANDLES_COMMAND_LINE,
    );
    app.connect_startup(baslangic);
    app.connect_command_line(|app, satir| {
        if satir.arguments().iter().any(|a| a == "--denetle") {
            denetim::baslat(app, ayar().borrow().clone());
        } else {
            pencere(app).kok.present();
        }
        glib::ExitCode::SUCCESS
    });
    app.connect_activate(|app| pencere(app).kok.present());
    let kod = app.run();
    if YENIDEN.get()
        && let Ok(p) = program
    {
        let h = std::process::Command::new(p).exec();
        eprintln!("farika: {h}");
    }
    kod
}

fn baslangic(app: &adw::Application) {
    gtk::Window::set_default_icon_name(UYGULAMA_KIMLIGI);
    ayar().borrow().gorunumu_uygula();
    let bicim = gtk::CssProvider::new();
    bicim.load_from_string(include_str!("bicim.css"));
    if let Some(e) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &e,
            &bicim,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    // Bildirime tıklanınca o uygulamanın sayfası açılır.
    let goster = gio::SimpleAction::new("goster", Some(glib::VariantTy::STRING));
    let a = app.clone();
    goster.connect_activate(move |_, hedef| {
        let p = pencere(&a);
        p.kok.present();
        if let Some(kimlik) = hedef.and_then(|h| h.get::<String>()) {
            p.ayrinti_goster(&kimlik);
        }
    });
    app.add_action(&goster);
    app.set_accels_for_action("win.ara", &["<Control>f"]);
    app.set_accels_for_action("win.yenile", &["<Control>r", "F5"]);
    app.set_accels_for_action("win.ayarlar", &["<Control>comma"]);
    app.set_accels_for_action("window.close", &["<Control>w", "<Control>q"]);
}
