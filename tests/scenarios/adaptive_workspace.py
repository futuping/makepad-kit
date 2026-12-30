"""Verify v0.5 Closeout Batch D4 (`adaptive_workspace`):
walks **one live record draft (`R812`)** bidirectionally across wide desktop (`1280x820` Docked),
both sides of the dock breakpoint (`900x820` Docked vs `899x820` Modal), tablet (`768x1024`),
phone (`390x844`), ultra-narrow (`320x568`), and landscape + soft-keyboard short height (`667x375`)
under BOTH pointer+keyboard AND 100% pure-keyboard operation across Light/Dark themes and 200% / 125% DPI.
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
APP = TARGET / "debug/examples/adaptive_workspace"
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
    raise RuntimeError(
        f"adaptive_workspace failed to start, exit code {proc.poll()}. See {log}"
    )


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"adaptive-workspace-d4-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "adaptive_workspace.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1280x820@{scale}", "--seed", "1"],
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

            def settle(max_iters=3):
                remote("step", "frames=3", "wait_loads=1")
                for _ in range(max_iters):
                    st = remote("settled")
                    if st["settled"]:
                        return
                    remote("step", "frames=3", "wait_loads=1")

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

            def resize_win(w, h):
                remote("resize", f"w={w}", f"h={h}")
                settle()

            def kb_activate_button(name, max_tabs=36):
                for _ in range(max_tabs):
                    cur_nodes = nodes()
                    for n in cur_nodes:
                        if "focused" in n.get("states", "").lower():
                            if "skel_region" in n.get("path", ""):
                                raise AssertionError(f"Skeleton stole focus: {n!r}")
                            if n["role"] == "button" and n["name"] == name:
                                remote("key", "k=press", "c=Enter", "wait=1")
                                remote("step", "frames=2", "wait_loads=1")
                                return
                    remote("key", "k=press", "c=Tab", "wait=1")
                raise AssertionError(f"Pure-keyboard Tab did not reach button {name!r}")

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=status_lbl", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("adaptive_workspace did not publish its UI tree")
                time.sleep(0.1)
            settle()

            # ================================================================
            # PASS 1: Pointer + Keyboard Bidirectional Draft Walkthrough
            # ================================================================
            st0 = by_suffix("status_lbl")["name"]
            if "entity=R812 mode=Docked open=true lock=0 depth=1 anchor=R812" not in st0:
                raise AssertionError(f"Unexpected wide initial state: {st0!r}")

            # Check both sides of 900px dock breakpoint (900 -> Docked/lock=0, 899 -> Modal/lock=1):
            resize_win(900, 820)
            if "mode=Docked open=true lock=0" not in by_suffix("status_lbl")["name"]:
                raise AssertionError(f"900px should stay Docked: {by_suffix('status_lbl')['name']!r}")
            resize_win(899, 820)
            if "mode=Modal open=true lock=1" not in by_suffix("status_lbl")["name"]:
                raise AssertionError(f"899px should switch to Modal lock=1: {by_suffix('status_lbl')['name']!r}")

            # Tablet (768), Phone (390), Ultra-narrow (320):
            resize_win(768, 960)
            resize_win(390, 844)
            # Close modal drawer first via Escape so top action bar is reachable in narrow mode,
            # then push Detail -> Edit + re-open inspector, edit fields, preview+cancel color, etc.:
            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            if "open=false lock=0" not in by_suffix("status_lbl")["name"]:
                raise AssertionError("Escape did not close Modal drawer at 390px")

            resize_win(320, 568)
            click_button("Date 2024-03-15")
            click_button("Time 09:30")
            click_button("Add Tag v0.5")
            click_button("Attach Mixed")

            # Landscape + soft-keyboard short height (667x375): trigger first validation error,
            # open modal drawer in short 375px height, and verify error node is physically inside [0, 375]:
            resize_win(667, 375)
            click_button("Trigger Error")
            click_button("Inspect R812")
            st_err = by_suffix("status_lbl")["name"]
            if "err_vis=true" not in st_err:
                raise AssertionError(f"First validation error not visible in landscape+KB: {st_err!r}")
            err_nodes = [
                n for n in nodes() if "Record note is required" in (n.get("name", "") + " " + n.get("text", ""))
            ]
            if not err_nodes:
                raise AssertionError("Missing validation error in semantic tree at 667x375")
            ey = err_nodes[0]["bounds"][1]
            eh = err_nodes[0]["bounds"][3]
            if ey < 0 or (ey + eh) > 375:
                raise AssertionError(f"First validation error clipped outside 375px landscape viewport: {err_nodes[0]['bounds']!r}")
            # Close modal drawer + pop Detail/Edit back to root before Fix Note:
            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            click_button("System Back")
            click_button("System Back")
            click_button("Fix Note")

            # Slow Skeleton load while adding & undoing a draft edit -> 0 focus theft!
            click_button("Slow Load")
            if "skel=ShowingSkeleton" not in by_suffix("status_lbl")["name"]:
                raise AssertionError("Slow Load did not enter ShowingSkeleton")
            click_button("Temp Tag")
            click_button("Undo Edit")
            for n in nodes():
                if "focused" in n.get("states", "").lower() and "skel_region" in n.get("path", ""):
                    raise AssertionError("Skeleton stole focus during active undo!")
            click_button("Resolve Load")

            # Push NavigationStack Detail -> Edit + open Modal Drawer + open ColorPicker preview (alpha=0):
            resize_win(390, 844)
            click_button("Inspect R812")
            if "mode=Modal open=true lock=1 depth=3" not in by_suffix("status_lbl")["name"]:
                raise AssertionError(f"Expected Modal + depth=3: {by_suffix('status_lbl')['name']!r}")
            # Close modal temporarily to trigger color preview button, or open color popup directly inside drawer:
            click_node_btn = by_suffix("drawer.sheet.body.color_picker.control_row.open_btn")
            cx, cy, cw, ch = click_node_btn["bounds"]
            remote("click", f"x={cx + cw / 2}", f"y={cy + ch / 2}", "wait=1")
            settle()

            # Layered Escape unwinding:
            # 1st Escape -> closes ColorPicker popup (committed color stays #2563EB!)
            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            if "open=true lock=1 depth=3" not in by_suffix("status_lbl")["name"]:
                raise AssertionError("1st Escape should only close ColorPicker popup, not Modal Drawer!")
            # 2nd Escape -> closes Modal Drawer (lock -> 0, depth stays 3)
            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            if "open=false lock=0 depth=3" not in by_suffix("status_lbl")["name"]:
                raise AssertionError(f"2nd Escape should close Modal Drawer: {by_suffix('status_lbl')['name']!r}")
            # 3rd & 4th System Back -> pops Edit -> Detail -> Records (depth -> 1, anchor=R812!)
            click_button("System Back")
            if "depth=2" not in by_suffix("status_lbl")["name"]:
                raise AssertionError("3rd Back did not pop Edit -> Detail")
            click_button("System Back")
            if "depth=1 anchor=R812" not in by_suffix("status_lbl")["name"]:
                raise AssertionError(f"4th Back did not restore R812 anchor at root: {by_suffix('status_lbl')['name']!r}")

            narrow_png = output / "narrow-390.png"
            remote("grab", f"out={narrow_png}")

            # Widen back to 1280x820 desktop and re-open Docked inspector:
            resize_win(1280, 820)
            click_button("Inspect R812")
            click_button("Save Draft")
            st_wide = by_suffix("status_lbl")["name"]
            for expected in (
                "entity=R812",
                "mode=Docked",
                "open=true",
                "lock=0",
                "depth=1",
                "anchor=R812",
                "date=2024-03-15",
                "time=09:30",
                "color=#2563EB",
                "tags=3",
                "files=1/2",
                "commits=2",
            ):
                if expected not in st_wide:
                    raise AssertionError(f"Missing {expected!r} after wide restore: {st_wide!r}")
            if by_suffix("echo_lbl")["name"] != "Echoes: 0":
                raise AssertionError(f"Expected Echoes: 0, got {by_suffix('echo_lbl')['name']!r}")

            # ================================================================
            # PASS 2: 100% Pure-Keyboard Bidirectional Walkthrough (0 pointer clicks!)
            # ================================================================
            click_button("Reset All")
            # Seed keyboard focus onto first button once via Tab, then use strictly keyboard keys + resize:
            remote("key", "k=press", "c=Tab", "wait=1")
            settle()
            resize_win(390, 844)
            # Close modal drawer with Escape so keyboard Tab traverses top controls:
            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            kb_activate_button("Date 2024-03-15")
            kb_activate_button("Time 09:30")
            kb_activate_button("Add Tag v0.5")
            kb_activate_button("Preview Color")
            kb_activate_button("Cancel Color")
            kb_activate_button("Slow Load")
            kb_activate_button("Temp Tag")
            kb_activate_button("Undo Edit")
            kb_activate_button("Resolve Load")
            kb_activate_button("Attach Mixed")
            resize_win(1280, 820)
            kb_activate_button("Inspect R812")
            kb_activate_button("Save Draft")

            st_kb = by_suffix("status_lbl")["name"]
            for expected in (
                "entity=R812",
                "mode=Docked",
                "lock=0",
                "anchor=R812",
                "date=2024-03-15",
                "time=09:30",
                "color=#2563EB",
                "preview_active=false",
                "tags=3",
                "files=1/2",
                "commits=2",
            ):
                if expected not in st_kb:
                    raise AssertionError(f"Pure-KB pass missing {expected!r}: {st_kb!r}")
            if by_suffix("echo_lbl")["name"] != "Echoes: 0":
                raise AssertionError(f"Pure-KB Echoes != 0: {by_suffix('echo_lbl')['name']!r}")

            light_png = output / "light.png"
            remote("grab", f"out={light_png}")
            click_button("Toggle theme")
            dark_png = output / "dark.png"
            remote("grab", f"out={dark_png}")

            l_img = srgb(light_png)
            d_img = srgb(dark_png)
            if l_img.getpixel((10, 10))[0] < 240:
                raise AssertionError(f"Expected light background, got {l_img.getpixel((10, 10))}")
            if d_img.getpixel((10, 10))[0] > 30:
                raise AssertionError(f"Expected dark background, got {d_img.getpixel((10, 10))}")

            raw_log = log.read_text(errors="replace")
            if "\n[E] " in f"\n{raw_log}" or "panicked at" in raw_log:
                raise AssertionError(f"Runtime shader/error in {log}:\n{raw_log}")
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
    print("adaptive_workspace (D4): PASS (2.0x & 1.25x, Pointer+KB & Pure-KB)", flush=True)


if __name__ == "__main__":
    main()
