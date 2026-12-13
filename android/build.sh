#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
sdk=${ANDROID_HOME:-/opt/homebrew/share/android-commandlinetools}
export JAVA_HOME=${JAVA_HOME:-/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home}
export PATH="$JAVA_HOME/bin:$sdk/build-tools/35.0.0:$PATH"
jar="$sdk/platforms/android-35/android.jar"
ndk=${ANDROID_NDK_HOME:-$sdk/ndk/27.3.13750724}
case "$(uname)" in Darwin) host=darwin-x86_64;; Linux) host=linux-x86_64;; esac
llvm="$ndk/toolchains/llvm/prebuilt/$host/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$llvm/aarch64-linux-android28-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$llvm/x86_64-linux-android28-clang"
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
version=$(sed -n 's/^version = "\([^"]*\)"$/\1/p' Cargo.toml)
code=$(echo "$version" | awk -F. '{ print $1*1000000+$2*1000+$3 }')
out="${1:-target/bundles/$version/Meridian-android.apk}"
mkdir -p "$(dirname "$out")" target
work=$(mktemp -d "target/android.XXXXXX")
mkdir "$work/classes"
for arch in aarch64 x86_64; do
    abi=$arch
    if [ "$arch" = aarch64 ]; then abi=arm64-v8a; fi
    cargo build --locked --release --no-default-features --target "$arch-linux-android" --example meridian_android
    mkdir -p "$work/lib/$abi"
    cp "target/$arch-linux-android/release/examples/libmeridian_android.so" "$work/lib/$abi/"
done
aapt2 compile --dir android/res -o "$work/res.zip"
aapt2 link --java "$work" -I "$jar" --manifest android/AndroidManifest.xml --version-code "$code" --version-name "$version" -o "$work/base.apk" "$work/res.zip"
javac --release 11 -classpath "$jar" -d "$work/classes" android/*.java "$work/app/meridian/mobile/R.java"
d8 --min-api 28 --lib "$jar" --output "$work" "$work"/classes/app/meridian/mobile/*.class
(cd "$work" && zip -q -0 base.apk classes.dex lib/*/*.so)
zipalign -P 16 4 "$work/base.apk" "$work/aligned.apk"
key=${MERIDIAN_KEYSTORE:-$HOME/.android/debug.keystore}
if [ -z "${MERIDIAN_KEYSTORE:-}" ]; then
    mkdir -p "$HOME/.android"
    if [ ! -f "$key" ]; then
        keytool -genkeypair -keystore "$key" -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug" -storepass android -keypass android
    fi
    export MERIDIAN_STORE_PASS=android
fi
apksigner sign --ks "$key" --ks-pass env:MERIDIAN_STORE_PASS --v4-signing-enabled false --out "$out" "$work/aligned.apk"
apksigner verify "$out"
zipalign -c -P 16 4 "$out"
echo "$out"
