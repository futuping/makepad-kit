"""Compare native Gallery regions with the shadcn/ui Base Button reference.

Run after tests/scenarios/button.py. No scaling, tolerance or best-fit offset.
Use --strict for a zero-difference gate. This gate intentionally fails at M0.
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


def measure(reference, native, ref_rect, rect):
    width, height = [math.floor(2 * d + .5) for d in ref_rect[2:]]
    a = region(reference, ref_rect, width, height)
    b = region(native, rect, width, height)
    exact = sum(x == y for x, y in zip(a, b))
    error = sum(abs(u - v) for x, y in zip(a, b) for u, v in zip(x, y))
    return {
        "pixels": len(a), "exact": exact, "absolute_error": error,
        "mae": error / (3 * len(a)),
        "box_error": max(abs(u - v) for u, v in zip(ref_rect[2:], rect[2:])),
        "same_dominant_color": Counter(a).most_common(1)[0][0] == Counter(b).most_common(1)[0][0],
    }


def compare(folder, strict):
    reference = srgb(HERE / "shadcn-base.png")
    bounds = json.loads((HERE / "bounds.json").read_text())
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
    print(f"Overall: {exact}/{total} exact ({100*exact/total:.3f}%), MAE {mae:.3f}/255")
    (folder / "comparison.json").write_text(json.dumps(result, indent=2) + "\n")
    if failures:
        raise SystemExit("Outside comparison thresholds: " + ", ".join(failures))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", nargs="?", type=Path)
    parser.add_argument("--strict", action="store_true")
    args = parser.parse_args()
    folder = args.folder or max(
        (p for p in (TARGET / "scenarios").glob("button-*")
         if all((p / f"{t}.{ext}").is_file() for t in THEMES for ext in ("png", "json"))),
        key=lambda p: (p / "dark.png").stat().st_mtime,
        default=None,
    )
    if folder is None:
        parser.error("No captures. Run the Button scenario first.")
    compare(folder, args.strict)
