#!/bin/sh
# Installs BTube for the current user (no root needed).
# Usage: ./install.sh            install
#        ./install.sh --uninstall remove
set -e
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
icons="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"

if [ "$1" = "--uninstall" ]; then
    rm -f "$bin/btube" "$apps/btube.desktop" "$icons/btube.png"
    echo "BTube removed. Your existing data is still in its original folder"
    exit 0
fi

mkdir -p "$bin" "$apps" "$icons"
install -m 755 "$here/btube" "$bin/btube"
install -m 644 "$here/btube.png" "$icons/btube.png"
sed "s|^Exec=btube|Exec=$bin/btube|" "$here/btube.desktop" > "$apps/btube.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$apps" >/dev/null 2>&1 || true
# btube:// links (the browser userscript) open the app
command -v xdg-mime >/dev/null 2>&1 && xdg-mime default btube.desktop x-scheme-handler/btube x-scheme-handler/biltube x-scheme-handler/streamtube >/dev/null 2>&1 || true

echo "BTube installed to $bin/btube"
if ! ldconfig -p 2>/dev/null | grep -q "libmpv\.so"; then
    echo
    echo "BTube plays video through libmpv, which isn't installed yet:"
    echo "  Debian/Ubuntu:  sudo apt install libmpv2   (Ubuntu 22.04: libmpv1)"
    echo "  Fedora:         sudo dnf install mpv-libs"
    echo "  Arch:           sudo pacman -S mpv"
fi
echo "Downloads above 360p use yt-dlp and FFmpeg. Install them with your package manager,"
echo "or let BTube fetch them (Settings -> Downloads)."
