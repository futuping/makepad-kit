"""Verify v0.4 Batch C1 `graph` controls (`K-041 KitCanvasViewport` & `K-044 KitGraphControls`)
in the standalone `kit-only` consumer (`--features graph` solo!) across Light/Dark themes
and 200% / 125% DPI scales.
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
APP = TARGET / "debug/examples/graph_controls"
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
    raise RuntimeError(f"graph_controls failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, st):
    raw = node.get("states", "")
    if isinstance(raw, list):
        return st in raw
    return st in [s.strip() for s in str(raw).split(",") if s.strip()]


def parse_norm_center(hit_text):
    m = re.search(r"norm_center=\(([-\d.]+),([-\d.]+)\)", hit_text)
    if not m:
        raise AssertionError(f"Could not parse norm_center from {hit_text!r}")
    return float(m.group(1)), float(m.group(2))


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"graph-c1-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "graph_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"960x660@{scale}", "--seed", "1"],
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
                    st = remote("settled")
                    if st["settled"]:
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

            def click_node(node):
                x, y, w, h = node["bounds"]
                remote("click", f"x={x + w / 2}", f"y={y + h / 2}", "wait=1")
                settle()

            def click_button(name):
                hits = [n for n in nodes() if n["role"] == "button" and n["name"] == name]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one {name!r} button, found {len(hits)}")
                click_node(hits[0])

            def press(code):
                remote("key", "k=press", f"c={code}", "wait=1")
                remote("step", "frames=4", "wait_loads=1")
                settle()

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=viewport", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("graph_controls did not publish its UI tree")
                time.sleep(0.1)
            settle()

            # 1. Verify nested offset bounds (`origin != (0, 0)`) & accessible controls toolbar:
            vp_node = by_suffix("viewport")
            vx, vy, vw, vh = vp_node["bounds"]
            if vx < 150 or vy < 140 or vw < 650 or vh < 320:
                raise AssertionError(f"Unexpected nested viewport bounds: {vp_node['bounds']}")

            # 2. Shared mouse & keyboard command handler on `KitGraphControls`:
            click_button("Fit all")
            click_button("Zoom in")
            press("Minus")
            press("KeyF")
            press("KeyS")
            press("Key0")
            disp = by_suffix("dispatch_status")["name"]
            if "shared=6 mouse=2 key=4 blocked=0" not in disp:
                raise AssertionError(f"Expected shared=6 mouse=2 key=4 blocked=0, got {disp!r}")

            # 3. Text-input focus guard (`输入框编辑时不截获加减键`):
            click_node(by_suffix("note_input"))
            for kc in ("Equals", "Minus", "Key0", "KeyF", "KeyS"):
                press(kc)
            disp_guarded = by_suffix("dispatch_status")["name"]
            if "shared=6 mouse=2 key=4 blocked=5" not in disp_guarded:
                raise AssertionError(
                    f"Focused text input failed to block graph shortcuts: {disp_guarded!r}"
                )
            click_button("Canvas Focus")

            # 4. 4-corner cursor anchor zoom & ±10^9 world teleport + exact post-projection node click:
            click_button("Zoom Corners")
            prec = by_suffix("precision_status")["name"]
            if "finite=true rebased_ok=true corner_ok=true" not in prec:
                raise AssertionError(f"Corner anchor zoom / precision check failed: {prec!r}")

            click_button("Teleport 10^9")
            prec_far = by_suffix("precision_status")["name"]
            if "finite=true rebased_ok=true corner_ok=true" not in prec_far:
                raise AssertionError(f"±10^9 precision check failed: {prec_far!r}")
            nx, ny = parse_norm_center(by_suffix("hit_status")["name"])
            remote("click", f"x={nx}", f"y={ny}", "wait=1")
            settle()
            hit_txt = by_suffix("hit_status")["name"]
            if "Hit: last=n-norm " not in hit_txt:
                raise AssertionError(f"Clicking drawn n-norm at ±10^9 failed: {hit_txt!r}")

            # 5. Collapse to 0×0 -> finite matrix -> restore:
            click_button("Collapse 0x0")
            if "finite=true" not in by_suffix("precision_status")["name"]:
                raise AssertionError("0x0 viewport produced non-finite matrix!")
            click_button("Expand View")

            # 6. Min/Max zoom & empty-selection button disabling + empty-graph FitAll reset:
            click_button("Max Zoom")
            if not has_state(by_suffix("controls.zoom_in_btn"), "disabled"):
                raise AssertionError("Zoom in button must disable at max zoom")
            click_button("Min Zoom")
            if not has_state(by_suffix("controls.zoom_out_btn"), "disabled"):
                raise AssertionError("Zoom out button must disable at min zoom")
            click_button("Clear Sel")
            if not has_state(by_suffix("controls.fit_sel_btn"), "disabled"):
                raise AssertionError("Fit selection button must disable when selection is empty")
            click_button("Empty Scene")
            click_button("Fit all")
            if "kind=ResetEmpty" not in by_suffix("cam_status")["name"]:
                raise AssertionError(
                    f"Empty graph Fit all must return ResetEmpty, got {by_suffix('cam_status')['name']!r}"
                )

            # 7. Restore scene, capture Light & Dark screenshots, verify pixel ink & zero echoes:
            click_button("Restore Scene")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Expected Echoes: 0, got {by_suffix('echo_status')['name']!r}")

            light_png = output / "light.png"
            remote("grab", f"out={light_png}")
            img_l = srgb(light_png)
            # Assert real rendered node/edge ink variation inside the canvas area:
            crop_l = img_l.crop(
                (
                    int((vx + 20) * scale),
                    int((vy + 20) * scale),
                    int((vx + vw - 20) * scale),
                    int((vy + vh - 20) * scale),
                )
            )
            extrema_l = crop_l.getextrema()
            if all(hi - lo < 24 for lo, hi in extrema_l):
                raise AssertionError(f"Light canvas rendered blank! Extrema: {extrema_l}")

            cam_before_theme = by_suffix("cam_status")["name"]
            click_button("Toggle theme")
            settle()
            if by_suffix("cam_status")["name"] != cam_before_theme:
                raise AssertionError(
                    f"Theme reload lost camera state: {cam_before_theme!r} -> {by_suffix('cam_status')['name']!r}"
                )
            dark_png = output / "dark.png"
            remote("grab", f"out={dark_png}")
            img_d = srgb(dark_png)
            crop_d = img_d.crop(
                (
                    int((vx + 20) * scale),
                    int((vy + 20) * scale),
                    int((vx + vw - 20) * scale),
                    int((vy + vh - 20) * scale),
                )
            )
            extrema_d = crop_d.getextrema()
            if all(hi - lo < 24 for lo, hi in extrema_d):
                raise AssertionError(f"Dark canvas rendered blank! Extrema: {extrema_d}")

            remote("quit")
            proc.wait(timeout=10)
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                proc.wait(timeout=5)

    raw_log = log.read_text(errors="replace")
    if "panicked at" in raw_log:
        raise AssertionError(f"Panic detected in graph_controls.log:\n{raw_log[:1200]}")
    return output


def main():
    out = [run_scale(2.0), run_scale(1.25)]
    print("graph_controls (C1): PASS (2.0x & 1.25x)", flush=True)
    return out


if __name__ == "__main__":
    main()
