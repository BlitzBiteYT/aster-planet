#!/usr/bin/env bash
# Build the two-angle gallery preview after the host release and
# ATLAS_REEL=1 tests/tablet-ui/run.sh. All intermediate frames stay in target.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "${CARGO_TARGET_DIR:-$root/target}"
mkdir -p tablet-preview
cd tablet-preview
python3 "$root/tests/tablet.py" ../release/libaster.so --reel

# Hold the settled poses so the controls remain legible between actions.
sequence(){
    local clip=$1 hold=$2 i
    local files=(../tablet-ui/"$clip"-*.png)
    cat "${files[@]}"
    for ((i=0;i<hold;i++)); do cat "${files[-1]}"; done
}
test -f ../tablet-ui/raise-019.png || { echo "Run the Android test with ATLAS_REEL=1 first." >&2; exit 1; }
{
    cat rig-*.png
    sequence raise 21
    sequence turn 14
    sequence return 10
    sequence dock 10
    sequence sweep 17
    sequence trace 26
    sequence lower 10
} | ffmpeg -loglevel error -y -f image2pipe -framerate 30 -c:v png -i - \
        -c:v libwebp_anim -quality 86 -compression_level 4 -loop 0 motion.webp
