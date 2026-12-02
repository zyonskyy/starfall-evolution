#!/data/data/com.termux/files/usr/bin/bash
# Rakit APK STARFALL: EVOLUTION langsung di Termux (tanpa Android Studio/NDK).
#
# Kebutuhan sekali saja:
#   pkg install rust aapt2 d8 apksigner openjdk-21 zip unzip
#   # unduh android.jar (platform 35) lalu taruh di $HOME/android-platform/android.jar
#
# Pemakaian:
#   scripts/build-apk.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ANDROID_DIR="$ROOT/android"
BUILD="$ROOT/target/android-apk"
PACKAGE="com.starfall.evolution"
LIBRARY="starfall_evolution"
ANDROID_JAR="${ANDROID_JAR:-$HOME/android-platform/android.jar}"
MIN_SDK="${MIN_SDK:-24}"
TARGET_SDK="${TARGET_SDK:-35}"
KEYSTORE="${KEYSTORE:-$HOME/.android/starfall-debug.keystore}"
OUTPUT="$ROOT/starfall-evolution.apk"

for tool in cargo javac jar d8 aapt2 apksigner keytool zip; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "Tool '$tool' tidak ditemukan. Lihat komentar di atas." >&2
        exit 1
    }
done

if [ ! -f "$ANDROID_JAR" ]; then
    echo "android.jar tidak ditemukan di $ANDROID_JAR" >&2
    echo "Unduh platform-35_r02.zip dari dl.google.com, ekstrak android.jar," >&2
    echo "lalu simpan sebagai $ANDROID_JAR (atau set ANDROID_JAR=...)." >&2
    exit 1
fi

echo "[1/6] Build native library (cdylib Android)…"
cd "$ROOT"
cargo build --release --lib
SO="$ROOT/target/release/lib${LIBRARY}.so"
[ -f "$SO" ] || { echo "File $SO tidak dihasilkan" >&2; exit 1; }

echo "[2/6] Siapkan sumber Java…"
rm -rf "$BUILD"
mkdir -p "$BUILD/classes" "$BUILD/dex" "$BUILD/java/$PACKAGE" \
    "$BUILD/java/quad_native" "$BUILD/apk/lib/arm64-v8a"
sed "s/TARGET_PACKAGE_NAME/$PACKAGE/g; s/LIBRARY_NAME/$LIBRARY/g" \
    "$ANDROID_DIR/java/MainActivity.java" >"$BUILD/java/$PACKAGE/MainActivity.java"
cp "$ANDROID_DIR/java/QuadNative.java" "$BUILD/java/quad_native/QuadNative.java"

echo "[3/6] Compile Java + dex…"
javac -source 8 -target 8 -Xlint:-options -classpath "$ANDROID_JAR" \
    -d "$BUILD/classes" \
    "$BUILD/java/$PACKAGE/MainActivity.java" \
    "$BUILD/java/quad_native/QuadNative.java"
jar --create --file "$BUILD/classes.jar" -C "$BUILD/classes" .
d8 --min-api "$MIN_SDK" --lib "$ANDROID_JAR" --output "$BUILD/dex" "$BUILD/classes.jar"

echo "[4/6] Package resources + manifest…"
aapt2 link -o "$BUILD/unaligned.apk" \
    -I "$ANDROID_JAR" \
    --manifest "$ANDROID_DIR/AndroidManifest.xml" \
    --min-sdk-version "$MIN_SDK" \
    --target-sdk-version "$TARGET_SDK"
cp "$SO" "$BUILD/apk/lib/arm64-v8a/lib${LIBRARY}.so"
cp "$BUILD/dex/classes.dex" "$BUILD/apk/classes.dex"
(cd "$BUILD/apk" && zip -q -j "$BUILD/unaligned.apk" classes.dex && zip -q -r "$BUILD/unaligned.apk" lib)

echo "[5/6] Siapkan debug keystore…"
mkdir -p "$(dirname "$KEYSTORE")"
if [ ! -f "$KEYSTORE" ]; then
    keytool -genkeypair -keystore "$KEYSTORE" -storepass android \
        -alias androiddebugkey -keypass android \
        -dname "CN=Android Debug,O=Android,C=US" \
        -keyalg RSA -keysize 2048 -validity 10000 -noprompt >/dev/null
fi

echo "[6/6] Sign + verifikasi…"
apksigner sign --ks "$KEYSTORE" --ks-pass pass:android --key-pass pass:android \
    --out "$OUTPUT" "$BUILD/unaligned.apk"
apksigner verify --verbose "$OUTPUT" | sed -n '1,12p'
aapt2 dump badging "$OUTPUT" | grep -E "^(package|launchable-activity|sdkVersion|targetSdkVersion|native-code)"

echo
echo "APK siap: $OUTPUT"
echo "Instal lewat: termux-open \"$OUTPUT\""
