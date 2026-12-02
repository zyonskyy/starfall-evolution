#!/data/data/com.termux/files/usr/bin/bash
# Jalankan STARFALL: EVOLUTION di Termux:X11 melalui Ubuntu proot.
# Paket yang dibutuhkan (sekali saja):
#   pkg install proot-distro x11-repo termux-x11-nightly
#   proot-distro install ubuntu:24.04
set -euo pipefail

PROJECT="$(cd "$(dirname "$0")/.." && pwd)"
DISPLAY_NUM="${DISPLAY_NUM:-:0}"

command -v proot-distro >/dev/null 2>&1 || {
    echo "proot-distro belum ada: pkg install proot-distro" >&2
    exit 1
}
command -v termux-x11 >/dev/null 2>&1 || {
    echo "termux-x11 belum ada: pkg install x11-repo termux-x11-nightly" >&2
    exit 1
}

# Buka aplikasi Termux:X11 (abaikan jika intent tidak tersedia).
am start -n com.termux.x11/.MainActivity >/dev/null 2>&1 || true

# Nyalakan server X hanya jika belum berjalan.
if ! pgrep -f "termux-x11 ${DISPLAY_NUM}" >/dev/null 2>&1; then
    nohup termux-x11 "$DISPLAY_NUM" -ac >"$PREFIX/tmp/termux-x11.log" 2>&1 &
    sleep 1
fi

exec proot-distro login ubuntu \
    --bind "$PROJECT:/root/starfall-evolution" \
    -- bash -lc "export PATH=/root/.cargo/bin:\$PATH CARGO_TARGET_DIR=/root/starfall-linux-target; cd /root/starfall-evolution && DISPLAY=$DISPLAY_NUM XDG_RUNTIME_DIR=/tmp cargo run --release"
