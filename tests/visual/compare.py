"""Compare native Gallery regions with the shadcn/ui Base Button reference.

Run after tests/scenarios/button.py. No scaling, tolerance or best-fit offset.
Use --strict for a zero-difference gate. This is stricter than regression mode.
"""

import argparse
import json
import math
import os
from collections import Counter
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageCms

HERE = Path(__file__).resolve().parent
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", HERE.parents[1] / "target"))
THEMES = ("light", "dark")


def srgb(path):
    with Image.open(path) as image:
        rgb = image.convert("RGB")
        if data := image.info.get("icc_profile"):
            return ImageCms.profileToProfile(
                rgb, ImageCms.getOpenProfile(BytesIO(data)), ImageCms.createProfile("sRGB"),
                renderingIntent=ImageCms.Intent.RELATIVE_COLORIMETRIC, outputMode="RGB",
            )
        return rgb


def region(image, rect, width, height):
    x, y, w, h = rect
    # Positions are logical. Snap the center-aligned comparison to a device pixel.
    x0 = math.floor(x * 2 + w - width / 2 + .5)
    y0 = math.floor(y * 2 + h - height / 2 + .5)
    if x0 < 0 or y0 < 0 or x0 + width > image.width or y0 + height > image.height:
        raise ValueError(f"out-of-bounds semantic rect {rect} in {image.size}")
    pixels = image.load()
    return [pixels[x0 + i, y0 + j] for j in range(height) for i in range(width)]


def zone(x, y, width, height):
    """Location bands in physical pixels. These labels never change the score."""
    dx = min(x, width - 1 - x)
    dy = min(y, height - 1 - y)
    if dx >= 18 and dy >= 9:
        return "text"
    if dx < 21 and dy < 21:
        return "corner"
    return "edge"


def measure(reference, native, ref_rect, rect):
    width, height = [math.floor(2 * d + .5) for d in ref_rect[2:]]
    a = region(reference, ref_rect, width, height)
    b = region(native, rect, width, height)
    exact = error = peak = 0
    changed = Counter()
    for index, (x, y) in enumerate(zip(a, b)):
        if x == y:
            exact += 1
            continue
        delta = [abs(u - v) for u, v in zip(x, y)]
        error += sum(delta)
        peak = max(peak, *delta)
        changed[zone(index % width, index // width, width, height)] += 1
        if max(delta) == 1:
            changed["one_level"] += 1
    return {
        "pixels": len(a), "exact": exact, "absolute_error": error,
        "mae": error / (3 * len(a)),
        "peak": peak,
        "differences": dict(changed),
        "box_error": max(abs(u - v) for u, v in zip(ref_rect[2:], rect[2:])),
        "same_dominant_color": Counter(a).most_common(1)[0][0] == Counter(b).most_common(1)[0][0],
    }


def compare(folder, strict, captions=False):
    reference = srgb(HERE / ("shadcn-captions.png" if captions else "shadcn-base.png"))
    bounds = json.loads((HERE / ("captions.json" if captions else "bounds.json")).read_text())
    result = {}
    failures = []
    for theme in THEMES:
        image = srgb(folder / f"{theme}.png")
        if image.size != (2240, 1600):
            raise ValueError("Expected a 1120x800@2 scenario capture")
        nodes = json.loads((folder / f"{theme}.json").read_text())
        for name, ref in bounds[theme].items():
            hits = [n for n in nodes if n["role"] == "button" and n["name"] == name]
            if len(hits) != 1:
                raise ValueError(f"{name} expected once, got {len(hits)}")
            key = f"{theme}/{name}"
            row = result[key] = measure(reference, image, ref, hits[0]["bounds"])
            pct = 100 * row["exact"] / row["pixels"]
            print(f"{key:20}  exact {pct:6.2f}%  MAE {row['mae']:.3f}  box Δ {row['box_error']:.3f}px")
            if strict:
                failed = row["exact"] != row["pixels"]
            else:
                failed = (row["box_error"] > .25 or not row["same_dominant_color"]
                          or row["mae"] > 5 or pct < 88)
            if failed:
                failures.append(key)
    total = sum(row["pixels"] for row in result.values())
    exact = sum(row["exact"] for row in result.values())
    mae = sum(row["absolute_error"] for row in result.values()) / (3 * total)
    breakdown = Counter()
    for row in result.values():
        breakdown.update(row["differences"])
    peak = max(row["peak"] for row in result.values())
    suite = "Independent captions" if captions else "Gallery"
    print(f"{suite}: {exact}/{total} exact ({100*exact/total:.3f}%), MAE {mae:.5f}/255, peak {peak}")
    print(f"Mismatch locations: text band {breakdown['text']}, corners {breakdown['corner']}, "
          f"other edges {breakdown['edge']}. Of these, {breakdown['one_level']} differ by one level.")
    if exact / total < .99 or mae > .1:
        failures.append(f"{suite} aggregate")
    (folder / "comparison.json").write_text(json.dumps(result, indent=2) + "\n")
    if failures:
        raise SystemExit("Outside comparison thresholds: " + ", ".join(failures))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", nargs="?", type=Path)
    parser.add_argument("--strict", action="store_true")
    parser.add_argument("--captions", action="store_true", help="Separate layout and additional labels")
    args = parser.parse_args()
    folder = args.folder or max(
        (p for p in (TARGET / "scenarios").glob("captions-*" if args.captions else "button-*")
         if all((p / f"{t}.{ext}").is_file() for t in THEMES for ext in ("png", "json"))),
        key=lambda p: (p / "dark.png").stat().st_mtime,
        default=None,
    )
    if folder is None:
        parser.error("No captures. Run the Button scenario first.")
    compare(folder, args.strict, args.captions)
