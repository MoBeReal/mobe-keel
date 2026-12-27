#!/usr/bin/env bash
# Builds the Android app: android/MoBeKeel.apk, for ARM phones with Android 8.0 or later.
# GitHub runs this (.github/workflows/build.yml). It needs Rust with the targets
# aarch64-linux-android and armv7-linux-androideabi, Java 17, and the Android SDK
# (ANDROID_HOME) with an NDK (ANDROID_NDK_HOME).
#
# ABIS chooses other kinds of processors, such as ABIS=x86_64 for an emulator.
#
# To sign the app, set KEYSTORE (a file) and KEYSTORE_PASSWORD. Without them it gets a
# throwaway key: it runs, but can't update an app signed with another key.
set -euo pipefail
cd "$(dirname "$0")"

MIN_SDK=26
TARGET_SDK=35
ABIS="${ABIS:-arm64-v8a armeabi-v7a}"
latest() { ls -d "$1"/* | sort -V | tail -1; }
TOOLS="${ANDROID_BUILD_TOOLS:-$(latest "$ANDROID_HOME/build-tools")}"
JAR="${ANDROID_JAR:-$ANDROID_HOME/platforms/android-$TARGET_SDK/android.jar}"
test -f "$JAR" || { echo "Missing Android platform $TARGET_SDK: $JAR"; exit 1; }

# 0.4.0 becomes version code 400: every release needs a higher number than the last.
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' ../Cargo.toml | head -1)
IFS=. read -r MAJOR MINOR PATCH <<< "$VERSION"
CODE=$((MAJOR * 10000 + MINOR * 100 + PATCH))
echo "MoBe Keel $VERSION (code $CODE), with $TOOLS"

rm -rf build && mkdir -p build/classes build/gen build/apk

echo "- The game"
BIN="$(ls -d "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin | head -1)"
TARGETS=()
for ABI in $ABIS; do
    case $ABI in
        arm64-v8a) TARGET=aarch64-linux-android; CLANG=$TARGET ;;
        armeabi-v7a) TARGET=armv7-linux-androideabi; CLANG=armv7a-linux-androideabi ;;
        x86_64) TARGET=x86_64-linux-android; CLANG=$TARGET ;;
        *) echo "Unknown kind of phone: $ABI"; exit 1 ;;
    esac
    TARGETS+=("$ABI:$TARGET")
    NAME=${TARGET//-/_}
    export "CC_$NAME=$BIN/$CLANG$MIN_SDK-clang" "AR_$NAME=$BIN/llvm-ar"
    export "CARGO_TARGET_${NAME^^}_LINKER=$BIN/$CLANG$MIN_SDK-clang"
    # Newer phones use memory pages of 16 KB.
    export "CARGO_TARGET_${NAME^^}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384"
done
# (Not --locked: the version of the game itself changes with every release.)
cargo build --release --target-dir ../target $(printf -- '--target %s ' "${TARGETS[@]#*:}")
for T in "${TARGETS[@]}"; do
    mkdir -p "build/apk/lib/${T%%:*}"
    cp "../target/${T#*:}/release/libkeel.so" "build/apk/lib/${T%%:*}/"
done

echo "- The app around it"
"$TOOLS/aapt2" compile --dir res -o build/res.zip
"$TOOLS/aapt2" link -o build/app.apk -I "$JAR" --manifest AndroidManifest.xml --java build/gen \
    --min-sdk-version $MIN_SDK --target-sdk-version $TARGET_SDK \
    --version-code $CODE --version-name "$VERSION" build/res.zip
javac -nowarn -source 8 -target 8 -Xlint:-options -classpath "$JAR" -d build/classes \
    java/*.java $(find build/gen -name '*.java')
"$TOOLS/d8" --release --min-api $MIN_SDK --lib "$JAR" --output build/apk $(find build/classes -name '*.class')
(cd build/apk && zip -q -0 ../app.apk lib/*/libkeel.so && zip -q ../app.apk classes.dex)
"$TOOLS/zipalign" -f -P 16 4 build/app.apk build/aligned.apk

echo "- Signing"
if [ -z "${KEYSTORE:-}" ]; then
    echo "  No key given: using a throwaway one."
    KEYSTORE=build/throwaway.jks
    KEYSTORE_PASSWORD=throwaway
    keytool -genkeypair -keystore $KEYSTORE -storepass $KEYSTORE_PASSWORD -alias keel \
        -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=MoBe Keel test" 2>/dev/null
fi
export KEYSTORE_PASSWORD
"$TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-pass env:KEYSTORE_PASSWORD \
    --out MoBeKeel.apk build/aligned.apk
"$TOOLS/apksigner" verify --verbose MoBeKeel.apk
ls -l MoBeKeel.apk
