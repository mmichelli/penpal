#!/usr/bin/env bash
# Makes out/penpal.apk from write/ (see ../build.sh). Needs Android's own tools and a JDK, and no Gradle.
#   ANDROID_HOME=<folder>   KEY=<keystore> KEYPASS=<password>   (default: a key for trying out, made here)
set -euo pipefail
cd "$(dirname "$0")"
sdk="${ANDROID_HOME:-$HOME/Android/Sdk}"
tools="$(printf '%s\n' "$sdk"/build-tools/* | sort -V | tail -1)"
android="$sdk/platforms/android-35/android.jar"
out=../out/android
rm -rf "$out"
mkdir -p "$out"/{assets,gen,classes}
cp -r ../../write "$out/assets/write"
rm -f "$out/assets/write/offline.js"
cp worker.js "$out/assets/"
"$tools/aapt2" compile --dir res -o "$out/res.zip"
"$tools/aapt2" link -o "$out/plain.apk" -I "$android" --manifest AndroidManifest.xml --java "$out/gen" -A "$out/assets" -0 gz \
    --min-sdk-version 29 --target-sdk-version 35 --version-code "${CODE:-1}" --version-name "${VERSION:-0.1}" "$out/res.zip"
find java "$out/gen" -name '*.java' -print0 | xargs -0 javac -nowarn -source 17 -target 17 -classpath "$android" -d "$out/classes" 2> "$out/javac.log" || { cat "$out/javac.log"; exit 1; }
find "$out/classes" -name '*.class' -print0 | xargs -0 "$tools/d8" --release --min-api 29 --lib "$android" --output "$out"
(cd "$out" && zip -q plain.apk classes.dex)
"$tools/zipalign" -f 4 "$out/plain.apk" "$out/even.apk"
if [ -z "${KEY:-}" ]; then
    KEY="$HOME/.android/penpal-try.keystore" KEYPASS=android
    [ -f "$KEY" ] || { mkdir -p "$HOME/.android"; keytool -genkeypair -keystore "$KEY" -storepass android -alias penpal -keyalg RSA -keysize 2048 -validity 10000 -dname CN=Penpal; }
fi
KEYPASS="$KEYPASS" "$tools/apksigner" sign --ks "$KEY" --ks-pass env:KEYPASS --out ../out/penpal.apk "$out/even.apk"
ls -l ../out/penpal.apk
