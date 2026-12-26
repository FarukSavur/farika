//! Arka planda günlük denetim, bildirim ve otomatik güncelleme.

use crate::ayar::Ayar;
use crate::dil::metin;
use crate::katalog::{self, Uygulama};
use crate::kurulum::{self, Durum};
use crate::surum::Surum;
use crate::{gerek, yollar};
use adw::prelude::*;
use gtk::{gio, glib};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, thread};

struct Bildirim {
    kimlik: String,
    baslik: String,
    govde: String,
}

/// Yeni sürümleri bulur, ayar açıksa kurar. Her sürüm bir kez bildirilir.
fn denetle(ayar: &Ayar) -> Vec<Bildirim> {
    let m = metin();
    let k = match katalog::getir() {
        Ok(k) => k,
        Err(h) => {
            eprintln!("farika: {h}");
            return Vec::new();
        }
    };
    let defter = yollar::veri().join("bildirilen.json");
    let mut bildirilen: BTreeMap<String, Surum> = yollar::json_oku(&defter).unwrap_or_default();
    let mut sonuc = Vec::new();
    let kendisi = k.farika.iter().map(|u| (u, true));
    for (u, farika) in k.uygulamalar.iter().map(|u| (u, false)).chain(kendisi) {
        let durum = if farika {
            Durum::Kurulu(Some(Surum::farika()))
        } else {
            kurulum::durum(u)
        };
        if !durum.guncelleme_var(u.surum) {
            continue;
        }
        if ayar.otomatik_guncelle && kendiliginden(u, farika) {
            sonuc.push(Bildirim {
                kimlik: u.kimlik.clone(),
                baslik: (m.guncellendi)(format!("{} {}", u.ad, u.surum)),
                govde: u.yenilikler.al().join("\n"),
            });
        } else if bildirilen.get(&u.kimlik) != Some(&u.surum) {
            sonuc.push(Bildirim {
                kimlik: u.kimlik.clone(),
                baslik: (m.surum_hazir)(u.ad.clone(), u.surum.to_string()),
                govde: (m.bildirim_alt)(u.ad.clone()),
            });
        } else {
            continue;
        }
        bildirilen.insert(u.kimlik.clone(), u.surum);
    }
    if !sonuc.is_empty()
        && let Err(h) = yollar::json_yaz(&defter, &bildirilen)
    {
        eprintln!("farika: {}: {h}", defter.display());
    }
    sonuc
}

/// Kullanıcıya soru gerektirmeyen güncellemeyi kurar. Olduysa true döner.
fn kendiliginden(u: &Uygulama, farika: bool) -> bool {
    let soru_gerekir = if farika {
        kurulum::sistem_kurulumu()
    } else {
        // Uyarısı olmayan uygulama açıkken de güvenle güncellenir.
        (u.acikken.is_some() && kurulum::calisiyor(&u.program))
            || !gerek::eksikler(&u.gerekler).is_empty()
    };
    if soru_gerekir {
        return false;
    }
    kurulum::kur(u, |_| {})
        .inspect_err(|h| eprintln!("farika: {}: {h}", u.kimlik))
        .is_ok()
}

/// Denetimi penceresiz yürütür; bitince program kendiliğinden kapanır.
pub fn baslat(app: &adw::Application, ayar: Ayar) {
    let tut = app.hold();
    let app = app.clone();
    let (g, a) = async_channel::bounded(1);
    thread::spawn(move || {
        let _ = g.send_blocking(denetle(&ayar));
    });
    glib::spawn_future_local(async move {
        for b in a.recv().await.unwrap_or_default() {
            let n = gio::Notification::new(&b.baslik);
            n.set_body(Some(&b.govde));
            n.set_default_action_and_target_value("app.goster", Some(&b.kimlik.to_variant()));
            app.send_notification(Some(&format!("guncelleme-{}", b.kimlik)), &n);
        }
        // Bildirim yola çıkmadan program kapanmasın.
        if let Some(b) = app.dbus_connection() {
            let _ = b.flush_future().await;
        }
        drop(tut);
    });
}

/// Kurulu programın yolu; derleme klasöründen çalışırken None döner.
fn kurulu_program() -> Option<PathBuf> {
    let y = env::current_exe().ok()?;
    let ad = y.file_name()?.to_str()?.trim_end_matches(" (deleted)");
    let y = y.with_file_name(ad);
    let k = y.parent()?;
    (k.ends_with(".local/bin") || k == Path::new("/usr/bin")).then_some(y)
}

fn systemctl(argumanlar: &[&str]) -> bool {
    Command::new("systemctl")
        .arg("--user")
        .args(argumanlar)
        .output()
        .is_ok_and(|c| c.status.success())
}

/// Günlük denetimi açar veya kapatır. Systemd yoksa oturum açılışına ekler.
pub fn zamanla(acik: bool) {
    let Some(program) = kurulu_program() else {
        return;
    };
    // Komutlar arayüzü bekletmesin.
    thread::spawn(move || {
        if let Err(h) = zamanlayici_yaz(&program, acik) {
            eprintln!("farika: günlük denetim: {h}");
        }
    });
}

fn zamanlayici_yaz(program: &Path, acik: bool) -> std::io::Result<()> {
    let klasor = yollar::ayar_koku().join("systemd/user");
    let hizmet = klasor.join("farika-denetle.service");
    let zaman = klasor.join("farika-denetle.timer");
    let oturum = yollar::ayar_koku().join("autostart/farika-denetle.desktop");
    let sil = |y: &Path| match fs::remove_file(y) {
        Err(h) if h.kind() != std::io::ErrorKind::NotFound => Err(h),
        _ => Ok(()),
    };
    if !acik {
        systemctl(&["disable", "--now", "farika-denetle.timer"]);
        sil(&hizmet)?;
        sil(&zaman)?;
        return sil(&oturum);
    }
    // KillMode: güncellenince yeniden açılan uygulama hizmetle birlikte kapanmasın.
    let hizmet_metni = format!(
        "[Unit]\nDescription=Farika update check\nConditionPathExists={0}\n\n[Service]\nType=oneshot\nKillMode=process\nExecStart=\"{0}\" --denetle\n",
        program.display()
    );
    let zaman_metni = "[Unit]\nDescription=Daily Farika update check\n\n[Timer]\nOnCalendar=daily\nPersistent=true\nRandomizedDelaySec=10m\n\n[Install]\nWantedBy=timers.target\n";
    let ayni = |y: &Path, m: &str| fs::read_to_string(y).is_ok_and(|v| v == m);
    if !ayni(&hizmet, &hizmet_metni) || !ayni(&zaman, zaman_metni) {
        yollar::yaz(&hizmet, hizmet_metni.as_bytes())?;
        yollar::yaz(&zaman, zaman_metni.as_bytes())?;
        systemctl(&["daemon-reload"]);
    }
    if systemctl(&["enable", "--now", "farika-denetle.timer"]) {
        return sil(&oturum);
    }
    let giris = format!(
        "[Desktop Entry]\nType=Application\nName=Farika\nExec=\"{}\" --denetle\nIcon=io.farika.Farika\nNoDisplay=true\n",
        program.display()
    );
    yollar::yaz(&oturum, giris.as_bytes())
}
