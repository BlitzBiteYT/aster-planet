#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${BT:?Android build-tools directory}" "${NDK:?Android NDK root}" "${ANDROID_JAR:?Path to platform android.jar}"
root="${CARGO_TARGET_DIR:-$PWD/target}"
dir="$root/apk"
mkdir -p "$dir"
tmp=$(mktemp -d "$dir/build.XXXXXX")
bin="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$bin/aarch64-linux-android23-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$bin/armv7a-linux-androideabi23-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
native(){
 cargo build --locked --release --target "$1"
 mkdir -p "$tmp/lib/$2"
 cp "$root/$1/release/libaster.so" "$tmp/lib/$2/"
}
native aarch64-linux-android arm64-v8a
native armv7-linux-androideabi armeabi-v7a
if [[ "${EMULATOR:-0}" == 1 ]]; then
 export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$bin/x86_64-linux-android23-clang"
 native x86_64-linux-android x86_64
fi
compiler=(javac)
if [[ -n "${ECJ:-}" ]]; then compiler=(java -jar "$ECJ"); fi
mkdir "$tmp/classes" "$tmp/tests"
"${compiler[@]}" -source 8 -target 8 -proc:none -bootclasspath "$ANDROID_JAR:$BT/core-lambda-stubs.jar" -d "$tmp/classes" android/*.java
"${compiler[@]}" -source 8 -target 8 -proc:none -bootclasspath "$ANDROID_JAR" -classpath "$tmp/classes" -d "$tmp/tests" tests/PacingTest.java tests/ZoomTest.java tests/JournalTest.java tests/ExpeditionTest.java tests/FieldTest.java
test_cp="$tmp/tests:$tmp/classes:$ANDROID_JAR"
java -ea -cp "$test_cp" space.aster.PacingTest
java -ea -cp "$test_cp" space.aster.ZoomTest
java -ea -cp "$test_cp" space.aster.JournalTest "$tmp/saves"
java -ea -cp "$test_cp" space.aster.ExpeditionTest
java -ea -cp "$test_cp" space.aster.FieldTest
"$BT/d8" --min-api 23 --lib "$ANDROID_JAR" --output "$tmp" "$tmp"/classes/space/aster/*.class
mkdir -p "$tmp/assets"
python3 tools/thunder.py "$tmp/assets/thunder.wav"
python3 tools/ambience.py "$tmp/assets"
"$BT/aapt2" compile --dir android/res -o "$tmp/resources.zip"
manifest=android/AndroidManifest.xml
apk="$dir/Aster.apk"
if [[ "${EMULATOR:-0}" == 1 ]]; then apk="$dir/Aster-emulator.apk"; fi
if [[ "${PERFORMANCE_PREVIEW:-0}" == 1 ]]; then
 # Independent test certificate. Leave both existing installations intact.
 manifest="$tmp/AndroidManifest.xml"
 sed -e 's/package="space.aster"/package="space.aster.performance"/' \
     -e 's/android:name=".Main"/android:name="space.aster.Main"/' \
     -e 's/android:label="Aster"/android:label="Aster Performance"/' android/AndroidManifest.xml > "$manifest"
 apk="$dir/Aster-Performance.apk"
elif [[ "${SIDE_BY_SIDE:-0}" == 1 ]]; then
 # Keep the Activity and JNI class names while installing under a distinct ID.
 manifest="$tmp/AndroidManifest.xml"
 sed -e 's/package="space.aster"/package="space.aster.preview"/' \
     -e 's/android:name=".Main"/android:name="space.aster.Main"/' \
     -e 's/android:label="Aster"/android:label="Aster Preview"/' android/AndroidManifest.xml > "$manifest"
 apk="$dir/Aster-preview.apk"
fi
"$BT/aapt2" link -A "$tmp/assets" -0 wav -I "$ANDROID_JAR" --manifest "$manifest" -o "$tmp/base.apk" "$tmp/resources.zip"
(cd "$tmp" && zip -q base.apk classes.dex lib/*/*.so)
"$BT/zipalign" -P 16 4 "$tmp/base.apk" "$tmp/aligned.apk"
if [[ ! -f "$dir/debug.p12" ]]; then
 keytool -genkeypair -keystore "$dir/debug.p12" -storepass android -keypass android -alias prototype -keyalg RSA -keysize 2048 -validity 3650 -dname CN=AsterDebug
fi
"$BT/apksigner" sign --ks "$dir/debug.p12" --ks-pass pass:android --out "$apk" "$tmp/aligned.apk"
bash tests/apk.sh "$apk"
echo "$apk"
