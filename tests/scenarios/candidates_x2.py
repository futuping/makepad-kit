"""Verify Candidate Batch X2 (`K-058 CodeEditor` 50k lines + 20k col, `K-059 RichTextEditor`)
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
APP = TARGET / "debug/examples/candidates_x2"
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
    raise RuntimeError(f"candidates_x2 failed to start ({proc.poll()}). See {log}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"candidates-x2-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "candidates_x2.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1180x760@{scale}", "--seed", "1"],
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
                    remote("ui", "wait", "q=path=code_status", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("candidates_x2 did not publish its UI tree")
                time.sleep(0.1)
            settle()

            print("  " + by_suffix("code_bench_lbl")["name"], flush=True)

            # 1. K-058 CodeEditor: 50,000 lines, 20k+ long line, atomic CJK IME undo, indent, grammar fallback!
            click_button("Code CJK IME")
            if "lines=50000" not in by_suffix("code_status")["name"] or "undo=1" not in by_suffix("code_status")["name"]:
                raise AssertionError(f"CodeEditor atomic IME undo failed: {by_suffix('code_status')['name']!r}")
            click_button("Indent L10..12")
            if "undo=2" not in by_suffix("code_status")["name"]:
                raise AssertionError("CodeEditor indent failed")
            click_button("Jump 20k Line")
            if "L25000 | let ultra_long_line" not in by_suffix("code_viewport")["name"]:
                raise AssertionError("CodeEditor 20k long line slice missing")
            click_button("Grammar Fail Fallback")
            if "plain_fallback=true" not in by_suffix("code_status")["name"]:
                raise AssertionError("CodeEditor grammar fallback failed")

            # 2. K-059 RichTextEditor: atomic CJK IME undo, Bold + safe Link (rejecting javascript:),
            #    cross-paragraph <script>-stripping paste, and exact Export/Import roundtrip!
            click_button("Rich CJK IME")
            if "undo=1" not in by_suffix("rich_status")["name"]:
                raise AssertionError("RichTextEditor atomic IME undo failed")
            click_button("Bold + Safe Link")
            click_button("Cross-Para <script> Paste")
            click_button("Export/Import Roundtrip")
            rs = by_suffix("rich_status")["name"]
            if "blocks=3" not in rs or "js_rejected=true script_stripped=true roundtrip_equal=true" not in rs:
                raise AssertionError(f"RichTextEditor assertions failed: {rs!r}")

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
    print("candidates_x2 (X2): PASS (2.0x & 1.25x)", flush=True)


if __name__ == "__main__":
    main()
