#!/usr/bin/env bash
# Farika'yı kaldırır. Farika ile kurulan uygulamalara dokunmaz.
set -euo pipefail

# İletileri sistem dilinde yazar: ileti "Türkçe" "English"
ileti() {
    case "${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}" in
    tr | tr_* | tr:*) echo "$1" ;;
    *) echo "$2" ;;
    esac
}

veri="${XDG_DATA_HOME:-$HOME/.local/share}"
ayar="${XDG_CONFIG_HOME:-$HOME/.config}"
systemctl --user disable --now farika-denetle.timer >/dev/null 2>&1 || true
rm -f "$HOME/.local/bin/farika" "$veri/farika/kaldir.sh" \
    "$ayar/systemd/user/farika-denetle.service" \
    "$ayar/systemd/user/farika-denetle.timer" \
    "$ayar/autostart/farika-denetle.desktop" \
    "$veri/applications/io.farika.Farika.desktop" \
    "$veri/dbus-1/services/io.farika.Farika.service" \
    "$veri/icons/hicolor/scalable/apps/io.farika.Farika.svg"

ileti "Kaldırıldı. Kurduğun uygulamalar duruyor." "Removed. The apps you installed are kept."
