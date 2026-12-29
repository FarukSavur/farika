<div align="center">

<img src="simge/io.farika.Farika.svg" width="112" alt="Farika simgesi">

# Farika

**Açık kaynak Linux uygulamalarımı tek tıkla kur ve güncelle.**

Uçbirim yok, derleme yok. Rust, GTK4 ve libadwaita ile yazıldı.

[English](README.md) | Türkçe

<img src="docs/ekran-tr.png" width="860" alt="Farika penceresi: Heybe, Pano ve Tebeşir kartları, sürümleri ve kurma, güncelleme, açma düğmeleri">

</div>

*Farika*, Arapça kökenli bir sözcüktür ve "ayırt edici" demektir.

## Uygulamalar

| | |
|---|---|
| [**Heybe**](https://github.com/FarukSavur/heybe) | YouTube, Instagram, TikTok ve yüzlerce siteden video ve ses indirir |
| [**Körük**](https://github.com/FarukSavur/koruk) | MSI GL76 dizüstülerin klavye ışığını, fanını ve performansını yönetir |
| [**Pano**](https://github.com/FarukSavur/panoclip) | Kopyaladığın metin, bağlantı ve görüntüleri saklar |
| [**Tebeşir**](https://github.com/FarukSavur/tebesir) | Ekranda, her pencerenin üstüne çizer |
| [**Tellal**](https://github.com/FarukSavur/tellal) | Şarkıdan ve sözlerinden 3B sözlü video yapar |

## Kurulum

**Zorin OS, Ubuntu 24.04 ve sonrası:** [son sürümden](https://github.com/FarukSavur/farika/releases/latest)
`.deb` dosyasını indirip çift tıkla.

**Diğer dağıtımlar** veya parolasız kurulum:

```bash
curl -fsSL https://raw.githubusercontent.com/FarukSavur/farika/main/yukle.sh | bash
```

GTK 4.14, libadwaita 1.5 ve 64 bit Intel veya AMD işlemci gerekir.

## Özellikler

- Her uygulamanın sürümünü, açıklamasını, ekran görüntüsünü ve yeniliklerini gösterir.
- Uygulamaları kurar, günceller, açar ve kaldırır. Ayarların ve verilerin kalır.
- Günde bir kez güncelleme arar ve bildirir. Ayarlardan açarsan uygulamaları kendiliğinden günceller.
- Önceden elle kurduğun uygulamaları tanır.
- `ffmpeg` gibi eksik sistem programlarını sana sorarak kurar.
- Türkçe ve İngilizce, açık ve koyu tema.

## Güvenlik ve gizlilik

- Sürüm bilgileri Ed25519 ile imzalanır, her paket imzalı SHA-256 özetiyle karşılaştırılır.
  Denetimden geçmeyen hiçbir şey kurulmaz.
- Uygulamalar yalnızca senin kullanıcın için `~/.local` altına kurulur.
- Hesap ve telemetri yoktur. Farika yalnızca GitHub'a bağlanır.

## Kaldırma

`.deb` ile kurduysan: `sudo apt remove farika`. Öbür türlü:

```bash
bash ~/.local/share/farika/kaldir.sh
```

Farika ile kurduğun uygulamalar kalır.

## Uygulama yayımlama

1. `Cargo.toml` ve `farika.json` içindeki sürümü yükselt, değişiklikleri `farika.json` içinde
   `yenilikler` altına yaz.
2. Aynı sürümle etiket gönder:

   ```bash
   git push origin main
   git tag v0.2.0
   git push origin v0.2.0
   ```

GitHub Actions paketi sınar, derler, imzalar ve yayımlar. Yayın çıkar çıkmaz Farika güncellemeyi gösterir.

**Yeni uygulama eklemek için** yukarıdaki uygulamaların birinden `farika.json` ve
`.github/workflows/yayin.yml` dosyalarını kopyala, deposuna `FARIKA_ANAHTAR` gizli değerini ekle,
bir sürüm yayımla ve depoyu [`liste.json`](liste.json) dosyasına yaz.

## Geliştirme

```bash
cargo test
cargo run
```

`./kur.sh` kaynaktan derleyip kurar. Arayüz metinleri `src/dil.rs` içinde, Türkçe ve İngilizce
yan yana durur.

## Lisans

[MIT](LICENSE)
