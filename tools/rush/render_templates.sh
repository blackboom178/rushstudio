#!/usr/bin/env bash
# Redraws the pictures in assets/rush/{templates,pieces} from the real places.
# Needs a desktop build, xvfb and Python's Pillow. Usage:
#   cargo build --profile agent --bin rustudio
#   tools/rush/render_templates.sh [path/to/rustudio]
set -euo pipefail
cd "$(dirname "$0")/../.."
bin=$(realpath "${1:-target/agent/rustudio}")
out=$(mktemp -d)
trap 'rm -r -- "$out"' EXIT
RUSTUDIO_NO_RECENT=1 RUSH_TEMPLATE_OUT="$out" cargo test --profile agent -p rustudio --lib rush:: >/dev/null
draw() {
    local place=$1 size=960x640
    [[ $(basename "$place") == piece-* ]] && size=432x372
    # Level 10: shadows, reflections and soft edges, as a strong phone shows them.
    RUSTUDIO_AUTO_QUALITY_LEVEL=10 RUSTUDIO_PERF_RESOLUTION=100 xvfb-run -a -s "-screen 0 1280x1000x24" "$2" --window "$size" "$place" --no-ui --screenshot "${place%.rbxl}.png" >/dev/null 2>&1
}
export -f draw
find "$out" \( -name '*.pic.rbxl' -o -name 'piece-*.rbxl' \) -print0 | xargs -0 -P 4 -I{} bash -c 'draw "$1" "$2"' _ {} "$bin"
python3 - "$out" <<'PY'
import glob, os, sys
from PIL import Image
for f in sorted(glob.glob(os.path.join(sys.argv[1], "*.png"))):
    name = os.path.basename(f)[:-4]
    img = Image.open(f).convert("RGB")
    if name.startswith("piece-"):
        img.resize((324, 279), Image.LANCZOS).save(f"assets/rush/pieces/{name[6:]}.jpg", quality=86)
    elif name.endswith(".pic"):
        img.save(f"assets/rush/templates/{name[:-4]}.jpg", quality=86)
PY
