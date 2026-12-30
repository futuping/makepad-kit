"""Verify v0.3 Batch B5 `dock` controls (`K-040 KitDockLayout`) in the standalone
dual-window `kit-only` consumer (`--features dock` solo!) across Light/Dark themes
and 200% / 125% DPI scales.
"""

from io import BytesIO
import json
import math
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
APP = TARGET / "debug/examples/dock_controls"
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
    raise RuntimeError(f"dock_controls failed to start, exit code {proc.poll()}. See {log}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"dock-b5-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "dock_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"880x620@{scale}", "--seed", "1"],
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

            def all_trees():
                return remote("ui", "json=1")["trees"]

            def nodes():
                return [n for t in all_trees() for n in t["nodes"]]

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
                remote("step", "frames=6", "wait_loads=1")
                settle()

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=dock_a", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("dock_controls did not publish its UI tree")
                time.sleep(0.1)

            # Verify dual native windows (`dock_a` in Window A and `dock_b` in Window B)
            by_suffix("dock_a")
            by_suffix("dock_b")

            # 1. Resting Light & Dark screenshots + pixel ink checks
            for theme in ("light", "dark"):
                shot = output / f"{theme}.png"
                remote("grab", f"out={shot}")
                img = srgb(shot)
                expected_w = round(880 * scale)
                expected_h = round(620 * scale)
                if img.size != (expected_w, expected_h):
                    raise AssertionError(f"{theme}@{scale}: expected {expected_w}x{expected_h}, got {img.size}")
                bg = (255, 255, 255) if theme == "light" else (10, 10, 10)
                if max(abs(c - b) for c, b in zip(img.load()[2, 2], bg)) > 4:
                    raise AssertionError(f"{theme}@{scale}: unexpected corner bg")
                # Ensure dock_a has visible ink
                dx, dy, dw, dh = by_suffix("dock_a")["bounds"]
                px_data = img.load()
                ink = 0
                for py in range(max(0, math.floor(dy * scale)), min(img.height, math.ceil((dy + dh) * scale)), 2):
                    for px in range(max(0, math.floor(dx * scale)), min(img.width, math.ceil((dx + dw) * scale)), 2):
                        if max(abs(c - b) for c, b in zip(px_data[px, py], bg)) >= 10:
                            ink += 1
                if ink < 100:
                    raise AssertionError(f"{theme}@{scale}: dock_a lacks visible ink ({ink})")
                click_button("Toggle theme")

            # 2. Split Window B to 3 groups (`WinBGroups: 3`) while Window A is still 2 groups!
            click_button("Split Win B")
            if by_suffix("dock_b_mirror")["name"] != "WinBGroups: 3":
                raise AssertionError(f"Expected WinBGroups: 3, got {by_suffix('dock_b_mirror')}")
            if "groups=2" not in by_suffix("dock_a_status")["name"]:
                raise AssertionError(f"Splitting Win B mutated Win A: {by_suffix('dock_a_status')}")

            # 3. Split Table Bottom on Window A -> Save+Reopen roundtrip -> Re-Dock Tab!
            click_button("Split Table Bottom")
            if "groups=3 prim=true" not in by_suffix("dock_a_status")["name"]:
                raise AssertionError(f"Split Table Bottom failed: {by_suffix('dock_a_status')}")
            remote("grab", f"out={output / 'dock_split_3pane_light.png'}")

            click_button("Save+Reopen")
            if "groups=3 prim=true deg=false raw=false" not in by_suffix("dock_a_status")["name"]:
                raise AssertionError(f"Save+Reopen schema:1 failed: {by_suffix('dock_a_status')}")

            click_button("Re-Dock Tab")
            if "groups=2 prim=true" not in by_suffix("dock_a_status")["name"]:
                raise AssertionError(f"Re-Dock Tab failed: {by_suffix('dock_a_status')}")

            # 4. Degraded recovery: missing plugin -> primary editor kept, raw preserved, Reset default button visible!
            click_button("Missing Plugin")
            remote("grab", f"out={output / 'dock_degraded_missing_plugin_light.png'}")
            if "groups=2 prim=true deg=true raw=true" not in by_suffix("dock_a_status")["name"]:
                raise AssertionError(f"Missing plugin degraded recovery failed: {by_suffix('dock_a_status')}")

            # Click inline `"Reset default"` button in degraded banner -> resets ONLY Window A (`WinBGroups` stays 3!)
            click_button("Reset default")
            if "groups=2 prim=true deg=false raw=false" not in by_suffix("dock_a_status")["name"]:
                raise AssertionError(f"Banner Reset default failed: {by_suffix('dock_a_status')}")
            if by_suffix("dock_b_mirror")["name"] != "WinBGroups: 3":
                raise AssertionError(f"Resetting Win A leaked into Win B: {by_suffix('dock_b_mirror')}")

            # 5. Legacy v0 + duplicate keys + empty branch + bad ratio (-8.0) recovery!
            click_button("Legacy+BadRatio")
            if "prim=true deg=true raw=true" not in by_suffix("dock_a_status")["name"]:
                raise AssertionError(f"Legacy+BadRatio recovery failed: {by_suffix('dock_a_status')}")

            # 6. Keyboard `Dock ▾` menu in Window A + Escape unwind (leaves Window B untouched!)
            dock_menus_a = [
                n
                for n in nodes()
                if n["role"] == "button"
                and n.get("name") == "Dock ▾"
                and ".dock_a." in n.get("path", "")
            ]
            if not dock_menus_a:
                raise AssertionError("Expected Dock ▾ buttons in dock_a")
            click_node(dock_menus_a[0])
            press("Escape")
            if by_suffix("dock_b_mirror")["name"] != "WinBGroups: 3":
                raise AssertionError("Escape in Win A affected Win B")

            click_button("Reset A")
            if "groups=2 prim=true deg=false raw=false" not in by_suffix("dock_a_status")["name"]:
                raise AssertionError(f"Reset A failed: {by_suffix('dock_a_status')}")

        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
    log_text = log.read_text(errors="replace")
    if "\n[E] " in log_text or log_text.startswith("[E] "):
        raise AssertionError(f"Runtime script/log error in dock_controls ({scale}x):\n{log_text}")
    return output


def main():
    out2 = None
    for scale in (2.0, 1.25):
        res = run_scale(scale)
        if scale == 2.0:
            out2 = res
    print("dock_controls (B5): PASS (2.0x & 1.25x)", flush=True)
    return out2


if __name__ == "__main__":
    main()
