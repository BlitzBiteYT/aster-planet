#!/usr/bin/env bash
# Run the two renderer profiles from an APK without installing or replacing an app.
set -euo pipefail
: "${NDK:?Set NDK to the Android NDK root}"
apk=${1:?Pass an Aster APK}
abi=$(adb shell getprop ro.product.cpu.abi | tr -d '\r')
case "$abi" in
    arm64-v8a) triple=aarch64-linux-android ;;
    armeabi-v7a) triple=armv7a-linux-androideabi ;;
    *) echo "Expected an ARM phone, got $abi" >&2; exit 1 ;;
esac
root="${CARGO_TARGET_DIR:-target}/profile/$abi"
mkdir -p "$root"
unzip -p "$apk" "lib/$abi/libaster.so" > "$root/libaster.so"
"$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/${triple}23-clang" -O2 \
    -Wl,-z,max-page-size=16384 "$(dirname "$0")/arrival.c" -L"$root" \
    -laster -lEGL -lGLESv3 -lm -o "$root/arrival"
remote=$(adb shell mktemp -d /data/local/tmp/aster.XXXXXXXX | tr -d '\r')
[[ "$remote" =~ ^/data/local/tmp/aster\.[[:alnum:]]+$ ]]
trap 'adb shell "cd $remote && rm -f arrival libaster.so && rmdir $remote" >&2' EXIT
adb push "$root/arrival" "$root/libaster.so" "$remote/" >&2
printf '# %s | %s | Android %s | %s\n' "$(adb shell getprop ro.product.model)" "$abi" \
    "$(adb shell getprop ro.build.version.release)" "$(sha256sum "$apk" | cut -d' ' -f1)"
for q in 100 55; do
    adb shell "cd $remote && chmod 700 arrival && LD_LIBRARY_PATH=. ./arrival $q"
done
