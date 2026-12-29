<div align="center">

<img src="simge/io.farika.Farika.svg" width="112" alt="Farika icon">

# Farika

**Install and update my open source Linux apps in one click.**

No terminal, no compiling. Built with Rust, GTK4 and libadwaita.

English | [Türkçe](README.tr.md)

<img src="docs/ekran-en.png" width="860" alt="The Farika window: cards for Heybe, Pano and Tebeşir with their versions and install, update and open buttons">

</div>

*Farika* is a Turkish word of Arabic origin meaning "distinctive".

## Apps

| | |
|---|---|
| [**Heybe**](https://github.com/FarukSavur/heybe) | Downloads video and audio from YouTube, Instagram, TikTok and hundreds of other sites |
| [**Körük**](https://github.com/FarukSavur/koruk) | Controls the keyboard light, fans and performance of MSI GL76 laptops |
| [**Pano**](https://github.com/FarukSavur/panoclip) | Keeps the text, links and images you copy |
| [**Tebeşir**](https://github.com/FarukSavur/tebesir) | Draws on your screen, on top of any window |
| [**Tellal**](https://github.com/FarukSavur/tellal) | Turns a song and its lyrics into a 3D lyric video |

## Install

**Zorin OS, Ubuntu 24.04 and newer:** download the `.deb` file from the
[latest release](https://github.com/FarukSavur/farika/releases/latest) and double-click it.

**Other distributions**, or without a password:

```bash
curl -fsSL https://raw.githubusercontent.com/FarukSavur/farika/main/yukle.sh | bash
```

You need GTK 4.14, libadwaita 1.5 and a 64-bit Intel or AMD processor.

## Features

- Shows each app's version, description, screenshot and release notes.
- Installs, updates, opens and removes apps. Your settings and data are kept.
- Checks for updates once a day and notifies you. It can also update apps by itself
  if you turn that on in Settings.
- Recognises apps you installed manually before.
- Installs missing system programs, such as `ffmpeg`, after asking you.
- Turkish and English, light and dark.

## Security and privacy

- Release information is signed with Ed25519, and every package is checked against the
  signed SHA-256 checksum. Farika doesn't install anything that fails the check.
- Apps are installed to `~/.local` for your user only.
- There is no account and no telemetry. Farika only connects to GitHub.

## Uninstall

If you used the `.deb` file: `sudo apt remove farika`. Otherwise:

```bash
bash ~/.local/share/farika/kaldir.sh
```

Apps you installed with Farika are kept.

## Releasing an app

1. Raise the version in both `Cargo.toml` and `farika.json`, and describe the changes under
   `yenilikler` in `farika.json`.
2. Push a tag with the same version:

   ```bash
   git push origin main
   git tag v0.2.0
   git push origin v0.2.0
   ```

GitHub Actions then tests, builds, signs and publishes the package. Farika shows the update
as soon as the release is out.

**To add a new app**, copy `farika.json` and `.github/workflows/yayin.yml` from one of the apps
above, add the `FARIKA_ANAHTAR` secret to its repository, publish a release, and add the
repository to [`liste.json`](liste.json).

## Development

```bash
cargo test
cargo run
```

`./kur.sh` builds and installs from source. Interface texts live in `src/dil.rs`, with Turkish
and English side by side. The code and its comments are in Turkish.

## License

[MIT](LICENSE)
