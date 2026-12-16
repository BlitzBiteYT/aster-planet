#!/usr/bin/env bash
# Optional host integration test. Run after cargo build --release --locked.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
src="$root/tests/tablet-ui"
dest="${CARGO_TARGET_DIR:-$root/target}"
mkdir -p "$dest/tablet-ui"
cd "$dest/tablet-ui"
mkdir -p classes dist
mvn -B -f "$src/pom.xml" org.apache.maven.plugins:maven-dependency-plugin:3.8.1:build-classpath -Dmdep.outputFile="$PWD/cp"
if [[ ! -s dist/android-all-15-robolectric-12650502.jar ]]; then
    mvn -B -f "$src/pom.xml" org.apache.maven.plugins:maven-dependency-plugin:3.8.1:copy -Dartifact=org.robolectric:android-all:15-robolectric-12650502 -DoutputDirectory="$PWD/dist"
fi
cp=$(cat cp)
while IFS= read -r jar; do
    case "$jar" in
        *.aar) out="dist/$(basename "$jar").jar"; unzip -p "$jar" classes.jar > "$out"; cp="$cp:$out" ;;
        *android-all-14-*.jar) ln -sf "$jar" dist/ ;;
    esac
done < <(tr ':' '\n' < cp; echo)
javac -proc:none -classpath "$cp" -d classes "$root"/android/*.java "$src/TabletUiTest.java"
java -ea -Djava.library.path="$dest/release" -Djava.awt.headless=true \
    -Daster.background="$root/docs/rework/cinematic/golden.png" \
    -Drobolectric.usePreinstrumentedJars=false -Drobolectric.offline=true \
    -Drobolectric.dependency.dir="$PWD/dist" -cp "$cp:classes" org.junit.runner.JUnitCore space.aster.TabletUiTest
