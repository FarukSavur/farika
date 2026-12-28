# Farika tasarımı

Durum: onaylandı (2026-12-26).

## Amaç

Teknik bilgisi olmayan bir Linux kullanıcısı, FarukSavur'un açık kaynak
uygulamalarını tek yerden görür, tek tıkla kurar, günceller, açar ve kaldırır.
Bugün uygulamalar kullanıcının bilgisayarında derleniyor; Farika hazır paket kurar.

## Hedef dışı

Windows ve macOS, aarch64 (ilk sürüm), başkalarının uygulamaları, hesap, telemetri.

## Yaklaşımlar

| Yol | Artı | Eksi |
|---|---|---|
| **Kullanıcı klasörüne tar.gz (seçildi)** | Her dağıtımda çalışır, parola istemez, eldeki `kur.sh` ile aynı yerlere kurar | Paket yöneticisi uygulamayı bilmez |
| Flatpak | Her yerde aynı ortam | Pano ve Tebeşir'in kısayol, X11 ve otomatik başlatma işleri yalıtıma takılır |
| .deb / apt deposu | Sistemle bütünleşik | Yalnızca Debian ailesi, her işlemde parola |

## Dağıtım

- `farika/liste.json` yalnızca depo adlarını tutar. Yeni uygulama tek satırla eklenir.
- Her uygulama deposunda `farika.json` vardır: ad, metinler (tr/en), renkler, simge,
  gerekler, bu sürümün yenilikleri.
- `vX.Y.Z` etiketi gönderilince ortak GitHub iş akışı (`farika/.github/workflows/paket.yml`)
  sınar, derler, paketler, imzalar ve yayımlar. Yayın: `<kimlik>-X.Y.Z-x86_64.tar.gz`,
  `surum.json`, `surum.json.imza`, ekran görüntüleri.
- `surum.json`, paketin sha256 özetini taşır ve Ed25519 ile imzalanır. Farika açık anahtarı
  içinde taşır. İmzası tutmayan bilgi gösterilmez, özeti tutmayan paket kurulmaz.
- Listeyi imzalamak gerekmez: listeye giren yabancı deponun imzası tutmaz.

## Kurulum

- Paket `~/.local/share/farika/uygulamalar/<kimlik>` altına açılır, içindeki `kur.sh` çalışır.
  `kur.sh`, pakette `hazir/<program>` varsa derlemeden onu kurar.
- Kurulu sürüm `.desktop` dosyasındaki `X-Farika-Version` anahtarından okunur.
  Anahtar yoksa uygulama önceden elle kurulmuştur, güncelleme önerilir.
- Kaldırma paketin `kaldir.sh` betiğini çalıştırır; kullanıcının verileri kalır.
- Eksik sistem programları (`ffmpeg` gibi) kullanıcıya söylenir ve dağıtımın paket
  yöneticisiyle, `pkexec` üzerinden kurulur.
- X11 isteyen uygulama Wayland'da kurulmadan önce uyarı çıkar.
- Uygulama açıksa ve kapanınca bir şey kaybolacaksa önce sorulur.

## Güncelleme

- Açılışta ve günde bir kez (systemd kullanıcı zamanlayıcısı, yoksa oturum açılışı)
  `farika --denetle` çalışır, yeni sürüm için bir kez bildirim gösterir.
- Otomatik güncelleme ayarı vardır, varsayılan kapalıdır. Açık olan uygulamaya dokunmaz.
- Farika kendini de aynı yolla günceller. `.deb` ile kurulduysa parola istenir.

## Görünüm

Rust, GTK 4.14, libadwaita 1.5. Renkli karşılama şeridi, güncelleme şeridi, uygulama
kartları (renk uygulamanın simgesinden), ayrıntı sayfası (ekran görüntüsü, yenilikler,
özellikler, bağlantılar), arama, açık ve koyu tema, dar pencerede tek sütun. Simge: mor mum
mühür üstünde, kolları esinti gibi kıvrılan F harfi. Dil sistemden gelir, ayarlardan seçilir.

## Hata durumları

İnternet yoksa son bilinen liste gösterilir. Tek uygulamanın bilgisi alınamazsa diğerleri
etkilenmez. Yarım inen paket kurulmaz. Kurulum betiği başarısız olursa iletisi gösterilir.
