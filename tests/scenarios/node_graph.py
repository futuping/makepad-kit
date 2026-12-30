"""Verify v0.4 Batch C2 `graph` controls (`K-042 KitNodeGraph` & `K-043 KitMiniMap`)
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
APP = TARGET / "debug/examples/node_graph"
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
    raise RuntimeError(f"node_graph failed to start, exit code {proc.poll()}. See {log}")


def parse_coords(text):
    out = {}
    for key, sx, sy in re.findall(r"(\w+)=\(([-\d.]+),([-\d.]+)\)", text):
        out[key] = (float(sx), float(sy))
    return out


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"graph-c2-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "node_graph.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1020x700@{scale}", "--seed", "1"],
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

            def drag_pointer(p0, p1, steps=8):
                x0, y0 = p0
                x1, y1 = p1
                remote("mouse", "k=down", f"x={x0}", f"y={y0}", "wait=1")
                for i in range(1, steps + 1):
                    t = i / steps
                    mx = x0 + (x1 - x0) * t
                    my = y0 + (y1 - y0) * t
                    remote("mouse", "k=move", f"x={mx}", f"y={my}", "wait=1")
                remote("mouse", "k=up", f"x={x1}", f"y={y1}", "wait=1")
                settle()

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=graph", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("node_graph did not publish its UI tree")
                time.sleep(0.1)
            settle()
            click_button("Fit all")

            coords = parse_coords(by_suffix("coords_status")["name"])

            # 1. Explicit hit priority (`Port > Node > Edge > Bg`) & connection rejections / commit:
            drag_pointer(coords["norm_out"], coords["norm_rows"], steps=5)
            tx1 = by_suffix("tx_status")["name"]
            if "history=0" not in tx1 or "ConnectRejected(SelfLoop)" not in tx1:
                raise AssertionError(f"Expected SelfLoop rejection with 0 history, got {tx1!r}")

            drag_pointer(coords["sink_fb"], coords["norm_rows"], steps=5)
            tx2 = by_suffix("tx_status")["name"]
            if "history=0" not in tx2 or "ConnectRejected(CycleDetected)" not in tx2:
                raise AssertionError(f"Expected CycleDetected rejection with 0 history, got {tx2!r}")

            drag_pointer(coords["src_metrics"], coords["norm_scale"], steps=6)
            tx3 = by_suffix("tx_status")["name"]
            if "history=1" not in tx3 or "edges=5" not in tx3 or "Connected(e-new-1)" not in tx3:
                raise AssertionError(f"Expected valid port connection commit, got {tx3!r}")

            # 2. Hyperedge hub click returns business edge ID `he-events-fanout` with 0 extra nodes:
            hx, hy = parse_coords(by_suffix("coords_status")["name"])["hub"]
            remote("click", f"x={hx}", f"y={hy}", "wait=1")
            settle()
            tx_he = by_suffix("tx_status")["name"]
            if "nodes=5" not in tx_he or "EdgeSelected(he-events-fanout)" not in tx_he:
                raise AssertionError(f"Hyperedge click failed: {tx_he!r}")

            # 3. 3-node multi-move drag -> strictly +1 history entry; Esc & HostReject -> 0 history!
            click_button("Select 3")
            nx, ny = parse_coords(by_suffix("coords_status")["name"])["norm"]
            drag_pointer((nx, ny), (nx + 42.0, ny + 22.0), steps=12)
            tx_mv = by_suffix("tx_status")["name"]
            if "history=2" not in tx_mv or "MoveCommitted(3)" not in tx_mv:
                raise AssertionError(f"3-node multi-move failed to commit once: {tx_mv!r}")

            # Mid-drag Escape abort -> history stays 2!
            nx2, ny2 = parse_coords(by_suffix("coords_status")["name"])["norm"]
            remote("mouse", "k=down", f"x={nx2}", f"y={ny2}", "wait=1")
            remote("mouse", "k=move", f"x={nx2 + 30.0}", f"y={ny2 + 16.0}", "wait=1")
            remote("key", "k=press", "c=Escape", "wait=1")
            remote("mouse", "k=up", f"x={nx2 + 30.0}", f"y={ny2 + 16.0}", "wait=1")
            settle()
            tx_esc = by_suffix("tx_status")["name"]
            if "history=2" not in tx_esc:
                raise AssertionError(f"Mid-drag Escape mutated history: {tx_esc!r}")

            # Host reject mode -> history stays 2!
            click_button("Reject: OFF")
            drag_pointer((nx2, ny2), (nx2 + 26.0, ny2 + 14.0), steps=5)
            tx_rej = by_suffix("tx_status")["name"]
            if "history=2" not in tx_rej or "MoveRejected" not in tx_rej:
                raise AssertionError(f"Host reject failed to keep 0 history delta: {tx_rej!r}")
            click_button("Reject: ON")

            # Undo restores previous snapshot cleanly:
            click_button("Undo")
            if "history=1" not in by_suffix("tx_status")["name"]:
                raise AssertionError(f"Undo failed: {by_suffix('tx_status')['name']!r}")

            # 4. `KitMiniMap` one-way navigation (`0` recursive camera feedback, `Echoes: 0`):
            mm_node = by_suffix("minimap")
            mx, my, mw, mh = mm_node["bounds"]
            remote("click", f"x={mx + mw * 0.28}", f"y={my + mh * 0.35}", "wait=1")
            settle()
            mm_txt1 = by_suffix("mm_status")["name"]
            if "intents=1 " not in mm_txt1 or "echoes=0" not in mm_txt1:
                raise AssertionError(f"MiniMap single click failed one-way contract: {mm_txt1!r}")

            click_button("Teleport 10^9")
            remote("click", f"x={mx + mw * 0.65}", f"y={my + mh * 0.55}", "wait=1")
            settle()
            if "intents=2 " not in by_suffix("mm_status")["name"]:
                raise AssertionError(
                    f"MiniMap ±10^9 click failed: {by_suffix('mm_status')['name']!r}"
                )

            click_button("Empty DAG")
            remote("click", f"x={mx + mw * 0.5}", f"y={my + mh * 0.5}", "wait=1")
            settle()
            if "intents=3 " not in by_suffix("mm_status")["name"]:
                raise AssertionError(
                    f"MiniMap empty-graph click failed: {by_suffix('mm_status')['name']!r}"
                )

            # 5. Restore DAG, verify `Echoes: 0`, and capture Light & Dark screenshots:
            click_button("Restore DAG")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(
                    f"Expected Echoes: 0, got {by_suffix('echo_status')['name']!r}"
                )

            gx, gy, gw, gh = by_suffix("graph")["bounds"]
            light_png = output / "light.png"
            remote("grab", f"out={light_png}")
            img_l = srgb(light_png)
            ext_l = img_l.crop(
                (
                    int((gx + 16) * scale),
                    int((gy + 16) * scale),
                    int((gx + gw - 16) * scale),
                    int((gy + gh - 16) * scale),
                )
            ).getextrema()
            if all(hi - lo < 24 for lo, hi in ext_l):
                raise AssertionError(f"Light NodeGraph rendered blank! Extrema: {ext_l}")
            mm_ext_l = img_l.crop(
                (
                    int((mx + 4) * scale),
                    int((my + 4) * scale),
                    int((mx + mw - 4) * scale),
                    int((my + mh - 4) * scale),
                )
            ).getextrema()
            if all(hi - lo < 20 for lo, hi in mm_ext_l):
                raise AssertionError(f"Light MiniMap rendered blank! Extrema: {mm_ext_l}")

            click_button("Toggle theme")
            settle()
            dark_png = output / "dark.png"
            remote("grab", f"out={dark_png}")
            img_d = srgb(dark_png)
            ext_d = img_d.crop(
                (
                    int((gx + 16) * scale),
                    int((gy + 16) * scale),
                    int((gx + gw - 16) * scale),
                    int((gy + gh - 16) * scale),
                )
            ).getextrema()
            if all(hi - lo < 24 for lo, hi in ext_d):
                raise AssertionError(f"Dark NodeGraph rendered blank! Extrema: {ext_d}")

            remote("quit")
            proc.wait(timeout=10)
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                proc.wait(timeout=5)

    raw_log = log.read_text(errors="replace")
    if "panicked at" in raw_log:
        raise AssertionError(f"Panic detected in node_graph.log:\n{raw_log[:1200]}")
    return output


def main():
    out = [run_scale(2.0), run_scale(1.25)]
    print("node_graph (C2): PASS (2.0x & 1.25x)", flush=True)
    return out


if __name__ == "__main__":
    main()
