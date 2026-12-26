#!/usr/bin/env bash
# Farika'yı indirir, imzasını doğrular ve yalnızca bu kullanıcı için kurar.
# Kullanım: curl -fsSL https://raw.githubusercontent.com/FarukSavur/farika/main/yukle.sh | bash
set -euo pipefail

ileti() {
    case "${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}" in
    tr | tr_* | tr:*) echo "$1" ;;
    *) echo "$2" ;;
    esac
}
dur() {
    ileti "$1" "$2" >&2
    exit 1
}
indir() {
    if command -v curl >/dev/null; then
        curl -fsSL --retry 3 -o "$2" "$1"
    else
        wget -qO "$2" "$1"
    fi
}

# Bütün betik inmeden hiçbir satır çalışmasın diye iş bir işlevin içindedir.
kur() {
    [ "$(id -u)" -ne 0 ] || dur "sudo olmadan çalıştır." "Run this without sudo."
    [ "$(uname -m)" = x86_64 ] ||
        dur "Şimdilik yalnızca 64 bit Intel/AMD destekleniyor." "Only 64-bit Intel/AMD is supported for now."
    command -v openssl >/dev/null || dur "Önce openssl kurulmalı." "openssl is required first."

    gecici="$(mktemp -d)"
    trap 'rm -rf "$gecici"' EXIT
    cd "$gecici"
    adres="${FARIKA_KOK:-https://github.com}/FarukSavur/farika/releases"

    ileti "Farika indiriliyor…" "Downloading Farika…"
    indir "$adres/latest/download/surum.json" surum.json
    indir "$adres/latest/download/surum.json.imza" surum.json.imza
    cat >acik.pem <<'ANAHTAR'
-----BEGIN PUBLIC KEY-----
MCowBQYDK2VwAyEAhFGOs2cfgR1LYzHSxOY24Or5IoK4bX4T45Q7thfUH9k=
-----END PUBLIC KEY-----
ANAHTAR
    base64 -d surum.json.imza >imza
    openssl pkeyutl -verify -pubin -inkey acik.pem -rawin -in surum.json -sigfile imza >/dev/null 2>&1 ||
        dur "İmza doğrulanamadı, kurulum durdu." "The signature check failed, nothing was installed."

    surum="$(sed -n 's/^  "surum": "\([0-9.]*\)".*/\1/p' surum.json)"
    paket="farika-$surum-x86_64.tar.gz"
    ozet="$(grep -A1 "\"dosya\": \"$paket\"" surum.json | sed -n 's/.*"sha256": "\([0-9a-f]*\)".*/\1/p')"
    indir "$adres/download/v$surum/$paket" "$paket"
    echo "$ozet  $paket" | sha256sum -c --status - ||
        dur "İndirilen paket doğrulanamadı." "The downloaded package failed verification."
    mkdir ac
    tar --no-same-owner -xzf "$paket" -C ac

    if ! LC_ALL=C ac/hazir/farika --surum >/dev/null 2>&1; then
        dur "GTK 4.14 ve libadwaita 1.5 veya daha yenisi gerekli. Kurmak için:
  Ubuntu, Debian, Zorin: sudo apt install libgtk-4-1 libadwaita-1-0
  Fedora: sudo dnf install gtk4 libadwaita
  Arch: sudo pacman -S gtk4 libadwaita" "GTK 4.14 and libadwaita 1.5 or newer are required. To install them:
  Ubuntu, Debian, Zorin: sudo apt install libgtk-4-1 libadwaita-1-0
  Fedora: sudo dnf install gtk4 libadwaita
  Arch: sudo pacman -S gtk4 libadwaita"
    fi
    bash ac/kur.sh
}

kur
