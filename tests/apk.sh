#!/bin/bash
set -eu
"$BT/apksigner" verify --verbose "$1"
"$BT/zipalign" -c -P 16 4 "$1"
"$BT/aapt" dump badging "$1" | grep "launchable-activity: name='space.aster.Main'"
for entry in assets/{thunder,surf,falls,grove,bells,rain,wind,score,grass,snow,sand,rock,tablet}.wav classes.dex lib/arm64-v8a/libaster.so lib/armeabi-v7a/libaster.so; do
 unzip -p "$1" "$entry" >/dev/null
done
# SoundPool uses AssetManager.openFd. Compressed assets and decoded clips
# larger than 1 MiB cannot be played intact on all supported devices.
python3 - "$1" <<'PY'
import sys
import wave
from zipfile import ZipFile, ZIP_STORED

with ZipFile(sys.argv[1]) as package:
    for path in package.namelist():
        if path.endswith(".wav"):
            assert package.getinfo(path).compress_type == ZIP_STORED, path
            with package.open(path) as audio, wave.open(audio) as wav:
                size = wav.getnframes() * wav.getnchannels() * wav.getsampwidth()
                assert 0 < size <= 1048576, (path, size)
PY
