#!/usr/bin/env bash
# Farika'yı yalnızca bu kullanıcı için kurar. Yeniden çalıştırmak güvenlidir.
# Hazır paketin içindeki programı, kaynak klasöründe ise derlediğini kurar.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

# İletileri sistem dilinde yazar: ileti "Türkçe" "English"
ileti() {
    case "${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}" in
    tr | tr_* | tr:*) echo "$1" ;;
    *) echo "$2" ;;
    esac
}

program="$HOME/.local/bin/farika"
veri="${XDG_DATA_HOME:-$HOME/.local/share}"
surum="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"

if [ -x hazir/farika ]; then
    kaynak=hazir/farika
else
    ileti "Derleniyor…" "Building…"
    cargo build --release --locked
    kaynak=target/release/farika
fi

install -D -m 755 "$kaynak" "$program"
install -D -m 644 simge/io.farika.Farika.svg "$veri/icons/hicolor/scalable/apps/io.farika.Farika.svg"
# Masaüstü, klasörün tarihi değişince ikonları yeniden okur.
touch "$veri/icons/hicolor"

install -D -m 755 kaldir.sh "$veri/farika/kaldir.sh"

mkdir -p "$veri/applications" "$veri/dbus-1/services"
sed -e "s|@PROGRAM@|$program|" -e "s|@SURUM@|$surum|" \
    betik/io.farika.Farika.desktop >"$veri/applications/io.farika.Farika.desktop"
sed "s|@PROGRAM@|$program|" \
    betik/io.farika.Farika.service >"$veri/dbus-1/services/io.farika.Farika.service"
# Oturum, bildirime tıklanınca Farika'yı açabilmek için yeni hizmeti okur.
dbus-send --session --type=method_call --dest=org.freedesktop.DBus / \
    org.freedesktop.DBus.ReloadConfig >/dev/null 2>&1 || true

ileti "Kuruldu. Uygulama menüsünden Farika'yı aç." "Installed. Open Farika from the app menu."
