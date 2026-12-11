#!/bin/sh
# Engram living-screencast — rebuild everything from the lemo-opuscar library.
#   sh build.sh            (from this folder, in Git Bash)
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
LIB=${LIB:-/c/Users/Eumer/lemo-opuscar}
export LIB
PY="$LIB/.venv/bin/python"
sh "$HERE/tools/fonts.sh"
cd "$LIB"
node core/render/events.mjs "$HERE"
"$PY" core/audio/sampler.py --need "$HERE/sound.py" || true
"$PY" "$HERE/sound.py"
node core/render/video.mjs "$HERE" --fps 30 --workers 3 --out "$HERE/out/video.mp4"
sh core/render/mux.sh "$HERE/out/video.mp4" "$HERE/mix.wav" "$HERE/engram-living-screencast.mp4" 30 0
node "$HERE/tools/subs.mjs"
"$PY" core/render/srt.py "$HERE/out/subs.json" "$HERE/subtitles_en.srt"
node core/render/still.mjs "$HERE" 12 --q nosubs=1 --prefix po_ --out "$HERE/out/stills"
cp "$HERE/out/stills/po_12.jpg" "$HERE/poster.jpg"
echo "built $HERE/engram-living-screencast.mp4"