#!/bin/bash
set -eu
"$BT/apksigner" verify --verbose "$1"
"$BT/zipalign" -c -P 16 4 "$1"
"$BT/aapt" dump badging "$1" | grep "launchable-activity: name='space.aster.Main'"
for entry in assets/thunder.wav classes.dex lib/arm64-v8a/libaster.so lib/armeabi-v7a/libaster.so; do
 unzip -p "$1" "$entry" >/dev/null
done
