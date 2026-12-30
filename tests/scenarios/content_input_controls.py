"""Verify v0.5 Batch D3 `feedback` + `dropzone` controls (`K-055 KitSkeleton` & `K-056 KitFileDrop`)
in the standalone `kit-only` consumer (`--features feedback,dropzone`) across Light/Dark themes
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
APP = TARGET / "debug/examples/content_input_controls"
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
        f"content_input_controls failed to start, exit code {proc.poll()}. See {log}"
    )


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"content-input-d3-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "content_input_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1120x740@{scale}", "--seed", "1"],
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
                if not hits:
                    raise AssertionError(f"Missing button {name!r}")
                click_node(hits[0])

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=sk_region", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("content_input_controls did not publish its UI tree")
                time.sleep(0.1)
            settle()

            # 1. K-055 Skeleton: parent owns BUSY, downstream anchor stays at 0px vertical drift
            #    across ShowingSkeleton -> Loaded -> EmptyResult -> ErrorState, and fast 60ms load
            #    does NOT increment skeleton flash count!
            sk_node = by_suffix("sk_region")
            if "busy" not in sk_node.get("states", "").lower():
                raise AssertionError(f"Expected busy state on sk_region, got {sk_node!r}")
            anchor_y_skel = by_suffix("anchor_probe")["bounds"][1]

            click_button("Resolve Loaded")
            if abs(by_suffix("anchor_probe")["bounds"][1] - anchor_y_skel) > 0.5:
                raise AssertionError("Layout shifted on ShowingSkeleton -> Loaded")
            if "busy" in by_suffix("sk_region").get("states", "").lower():
                raise AssertionError("sk_region stayed busy after Resolve Loaded")

            click_button("Slow 150ms")
            click_button("Resolve Empty")
            if abs(by_suffix("anchor_probe")["bounds"][1] - anchor_y_skel) > 0.5:
                raise AssertionError("Layout shifted on ShowingSkeleton -> EmptyResult")

            click_button("Slow 150ms")
            click_button("Resolve Error")
            if abs(by_suffix("anchor_probe")["bounds"][1] - anchor_y_skel) > 0.5:
                raise AssertionError("Layout shifted on ShowingSkeleton -> ErrorState")

            flashes_before = int(
                re.search(r"flashes=(\d+)", by_suffix("sk_status")["name"]).group(1)
            )
            click_button("Fast 60ms")
            flashes_after = int(
                re.search(r"flashes=(\d+)", by_suffix("sk_status")["name"]).group(1)
            )
            if flashes_after != flashes_before:
                raise AssertionError(
                    f"Fast 60ms load caused skeleton flash ({flashes_before} -> {flashes_after})"
                )

            # 2. K-056 FileDrop: identical accepted/rejected across DragAndDrop vs Button picker,
            #    nested drop claimed strictly once, cancel picker preserves accepted files, and
            #    keyboard activation works when drag-and-drop is disabled!
            click_button("Drop Mixed")
            click_button("Pick Mixed")
            fd_s = by_suffix("fd_status")["name"]
            if "outer_ok=2 outer_rej=2" not in fd_s or "parity=true" not in fd_s:
                raise AssertionError(f"Drag vs Picker parity failed: {fd_s!r}")

            click_button("Nested Drop")
            fd_nest = by_suffix("fd_status")["name"]
            if "outer_ok=2" not in fd_nest or "inner_ok=1" not in fd_nest or "nested_once=true" not in fd_nest:
                raise AssertionError(f"Nested drop single-consume failed: {fd_nest!r}")

            click_button("Cancel Picker")
            fd_cancel = by_suffix("fd_status")["name"]
            if "outer_ok=2" not in fd_cancel or "cancels=1" not in fd_cancel:
                raise AssertionError(f"Picker cancel cleared accepted files: {fd_cancel!r}")

            # Disable drag-and-drop and complete workflow via real keyboard Tab -> Enter on `Choose files...`
            # (also proving KitSkeleton bars & KitFileDrop wrapper have 0 spurious Tab stops!):
            click_button("No-Drag Mode")
            focused_pick = False
            for _ in range(12):
                remote("key", "k=press", "c=Tab", "wait=1")
                settle()
                for n in nodes():
                    if "focused" in n.get("states", "").lower() and "sk_region" in n.get("path", ""):
                        raise AssertionError(f"Skeleton stole keyboard focus: {n!r}")
                if "focused" in by_suffix("fd_outer.drop_box.pick_btn").get("states", "").lower():
                    focused_pick = True
                    break
            if not focused_pick:
                raise AssertionError("Tab did not reach fd_outer.drop_box.pick_btn")
            remote("key", "k=press", "c=Enter", "wait=1")
            settle()
            fd_kb = by_suffix("fd_status")["name"]
            if "drag=false" not in fd_kb or "outer_ok=2 outer_rej=2" not in fd_kb:
                raise AssertionError(f"Keyboard fallback with drag=false failed: {fd_kb!r}")

            # 3. Reset to clean visual showcase state (Skeleton bars visible on left + queued & rejected files on right,
            #    strictly verifying nested `fd_inner` does NOT leak duplicate reject/file rows from `fd_outer`!):
            click_button("Reset All")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Expected Echoes: 0, got {by_suffix('echo_status')['name']!r}")
            reject_nodes = [
                n for n in nodes() if "Rejected `dump_too_large.parquet`" in n.get("name", "")
            ]
            if len(reject_nodes) != 1:
                raise AssertionError(
                    f"Expected strictly 1 visible reject label on outer zone, got {len(reject_nodes)}: {reject_nodes!r}"
                )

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
    print("content_input_controls (D3): PASS (2.0x & 1.25x)", flush=True)


if __name__ == "__main__":
    main()
