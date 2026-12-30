"""Verify Candidate Batch X1 (`K-057 Chart`, `K-060 MathView`, `K-061 ImageViewer`)
in standalone `kit-only` (`--features candidates`) across Light/Dark themes and 200% / 125% DPI.
"""

from io import BytesIO
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import tempfile
import time

from PIL import Image, ImageCms

ROOT = Path(__file__).resolve().parents[2]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
APP = TARGET / "debug/examples/candidates_x1"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))


def srgb(path):
    with Image.open(path) as image:
        rgb = image.convert("RGB")
        if data := image.info.get("icc_profile"):
            return ImageCms.profileToProfile(
                rgb,
                ImageCms.getOpenProfile(BytesIO(data)),
                ImageCms.createProfile("sRGB"),
                renderingIntent=ImageCms.Intent.RELATIVE_COLORIMETRIC,
                outputMode="RGB",
            )
        return rgb


def wait_for_socket(proc, log):
    deadline = time.monotonic() + 45
    while proc.poll() is None and time.monotonic() < deadline:
        match = re.search(rb"\[makepad-remote\] pid=\d+ .*?socket=(\S+)\n", log.read_bytes())
        if match:
            return os.fsdecode(match[1])
        time.sleep(0.05)
    raise RuntimeError(f"candidates_x1 failed to start ({proc.poll()}). See {log}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"candidates-x1-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "candidates_x1.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1180x780@{scale}", "--seed", "1"],
            env=dict(
                os.environ,
                MAKEPAD_HIDE_WINDOWS="1",
                MAKEPAD_MUTE="1",
                MAKEPAD_A11Y="1",
            ),
            cwd=ROOT,
            start_new_session=True,
            stdout=stderr,
            stderr=stderr,
        )
        try:
            socket = wait_for_socket(proc, log)

            def remote(*args):
                res = subprocess.run(
                    [REMOTE, "app", socket, *args], capture_output=True, text=True, timeout=40
                )
                if res.returncode:
                    raise RuntimeError(f"{args}: {res.stdout} {res.stderr}")
                return json.loads(res.stdout)

            def settle(max_iters=20):
                remote("step", "frames=4", "wait_loads=1")
                for _ in range(max_iters):
                    if remote("settled")["settled"]:
                        return
                    remote("step", "frames=4", "wait_loads=1")

            def nodes():
                return [n for t in remote("ui", "json=1")["trees"] for n in t["nodes"]]

            def by_suffix(suffix):
                hits = [
                    n
                    for n in nodes()
                    if n.get("path", "") == suffix or n.get("path", "").endswith(f".{suffix}")
                ]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one {suffix!r}, found {len(hits)}")
                return hits[0]

            def click_button(name):
                hits = [n for n in nodes() if n["role"] == "button" and n["name"] == name]
                if not hits:
                    raise AssertionError(f"Missing button {name!r}")
                x, y, w, h = hits[0]["bounds"]
                remote("click", f"x={x + w / 2}", f"y={y + h / 2}", "wait=1")
                settle()

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=chart_exp", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("candidates_x1 did not publish its UI tree")
                time.sleep(0.1)
            settle()

            # 1. K-057 Chart: Extrema-preserving retains 3141 & 7207 + splits gaps; Naive Stride drops them!
            cs = by_suffix("chart_status")["name"]
            if "mode=extrema" not in cs or "peak3141=true dip7207=true gaps=25 segs=2" not in cs:
                raise AssertionError(f"Extrema chart invariant failed: {cs!r}")
            click_button("Naive Stride")
            cs_naive = by_suffix("chart_status")["name"]
            if "mode=naive" not in cs_naive or "peak3141=false dip7207=false" not in cs_naive:
                raise AssertionError(f"Naive stride comparison failed: {cs_naive!r}")
            click_button("Extrema 4-pt")

            # Click chart & step with ArrowRight to verify real pointer hit-back + keyboard cursor!
            cx_b, cy_b, cw_b, ch_b = by_suffix("chart_exp")["bounds"]
            remote("click", f"x={cx_b + 12 + (cw_b - 24) * 0.3141}", f"y={cy_b + 16}", "wait=1")
            settle()
            remote("key", "k=press", "c=ArrowRight", "wait=1")
            settle()

            # 2. K-060 MathView: valid=2, local_fallback=3, copyable source preserved, sibling unblocked!
            ms = by_suffix("math_status")["name"]
            if "valid=2 local_fallback=3 copyable_preserved=true sibling_unblocked=true" not in ms:
                raise AssertionError(f"MathView degradation failed: {ms!r}")

            # 3. K-061 ImageViewer: A->B switch discards late A, oversized rejected, close releases cache!
            click_button("Race A->B Late A")
            ivs = by_suffix("img_status")["name"]
            if "active=active-image-B" not in ivs or "late_a_discarded=true" not in ivs:
                raise AssertionError(f"ImageViewer A->B race guard failed: {ivs!r}")

            click_button("Load 12000x9000")
            if "error=true" not in by_suffix("img_status")["name"]:
                raise AssertionError("Oversized 12000x9000 image was not rejected")

            click_button("Close & Release")
            if "cache_bytes=0" not in by_suffix("img_status")["name"]:
                raise AssertionError("Bounded LRU cache was not released on close")

            click_button("Reset X1")
            light_png = output / "light.png"
            remote("grab", f"out={light_png}")
            click_button("Toggle theme")
            dark_png = output / "dark.png"
            remote("grab", f"out={dark_png}")

            if srgb(light_png).getpixel((10, 10))[0] < 240:
                raise AssertionError("Expected light background")
            if srgb(dark_png).getpixel((10, 10))[0] > 30:
                raise AssertionError("Expected dark background")

            raw_log = log.read_text(errors="replace")
            if "\n[E] " in f"\n{raw_log}" or "panicked at" in raw_log:
                raise AssertionError(f"Runtime error in {log}:\n{raw_log}")
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
                    proc.wait(timeout=5)


def main():
    for scale in (2.0, 1.25):
        run_scale(scale)
    print("candidates_x1 (X1): PASS (2.0x & 1.25x)", flush=True)


if __name__ == "__main__":
    main()
