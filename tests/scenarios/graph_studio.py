"""Verify v0.4 Closeout Batch C4 (`examples/graph_studio.rs`) in the standalone `kit-only`
consumer (`--features forms,feedback,workbench,graph,inspector,rich-text`) across Light/Dark
themes and 200% / 125% DPI scales.

Runs the full workflow:
  "locate -> multi-select -> drag -> connect (+ cycle reject) -> rename -> batch edit -> step-by-step undo"
TWICE per DPI scale:
  Pass 1: Mouse + Keyboard
  Pass 2: 100% Pure Keyboard (0 mouse/pointer commands!)
Proving byte-for-byte serialized snapshot equality (`parity=true`), valid selection IDs
(`sel_valid=true`), zero synthetic hyperedge nodes (`nodes=6`), and `Echoes: 0`.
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
APP = TARGET / "debug/examples/graph_studio"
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
    raise RuntimeError(f"graph_studio failed to start, exit code {proc.poll()}. See {log}")


def parse_coords(text):
    out = {}
    for key, sx, sy in re.findall(r"(\w+)=\(([-\d.]+),([-\d.]+)\)", text):
        out[key] = (float(sx), float(sy))
    return out


def has_focused_state(node):
    states = node.get("states", "")
    if isinstance(states, str):
        return "focused" in [s.strip() for s in states.split(",")]
    return "focused" in states


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"graph-studio-c4-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "graph_studio.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1220x790@{scale}", "--seed", "1"],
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
            pointer_guard_active = False
            pass2_pointer_calls = 0

            def remote(*args):
                nonlocal pass2_pointer_calls
                if pointer_guard_active and args and args[0] in ("click", "mouse", "scroll"):
                    pass2_pointer_calls += 1
                    raise AssertionError(
                        f"Forbidden pointer command {args!r} invoked during Pass 2 (pure keyboard)!"
                    )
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

            def drag_pointer(p0, p1, steps=10):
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

            def press_key(code, shift=False, ctrl=False, logo=False):
                cmd = ["key", "k=press", f"c={code}", "wait=1"]
                if shift:
                    cmd.append("shift=1")
                if ctrl:
                    cmd.append("ctrl=1")
                if logo:
                    cmd.append("logo=1")
                remote(*cmd)
                settle()

            def tab_until_focused(predicate, desc, max_tabs=65, reverse=False):
                for _ in range(max_tabs):
                    cur_focused = [n for n in nodes() if has_focused_state(n)]
                    if any(predicate(n) for n in cur_focused):
                        return cur_focused[0]
                    press_key("Tab", shift=reverse)
                focused_dump = [
                    (n.get("path"), n.get("role"), n.get("name"))
                    for n in nodes()
                    if has_focused_state(n)
                ]
                raise AssertionError(
                    f"Pure keyboard Tab failed to reach {desc} within {max_tabs} presses; currently focused={focused_dump}"
                )

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=gs_graph", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("graph_studio did not publish its UI tree")
                time.sleep(0.1)
            settle()

            # Fit full graph once so every node/port is comfortably inside viewport:
            click_button("Fit all")
            v0 = by_suffix("gs_verify_status")["name"]
            if "rev=1 undo=0 redo=0 nodes=6 edges=5" not in v0 or "parity=true" not in v0:
                raise AssertionError(f"Unexpected initial verification status: {v0!r}")

            # =========================================================================
            # PASS 1: Mouse + Keyboard Full Workflow & Step-by-Step Undo Proof
            # =========================================================================
            # 1. Locate duplicate-named `"Feature Normalize"` nodes via `KitSearchInput`:
            srch_inp = by_suffix("gs_search.input")
            click_node(srch_inp)
            remote("text", "t=Normalize", "wait=1")
            settle()
            click_node(by_suffix("gs_node_0"))
            click_node(by_suffix("gs_search.clear_btn"))
            click_button("Fit all")
            v_loc1 = by_suffix("gs_verify_status")["name"]
            if "sel=[n-norm]" not in v_loc1 or "sel_valid=true" not in v_loc1:
                raise AssertionError(f"Pass 1 locate failed: {v_loc1!r}")

            # 2. Multi-select `["n-norm", "n-norm-b"]` via `Multi-Select` switch + canvas click:
            click_node(by_suffix("gs_additive_sw"))
            coords = parse_coords(by_suffix("coords_status")["name"])
            remote("click", f"x={coords['norm_b'][0]}", f"y={coords['norm_b'][1]}", "wait=1")
            settle()
            click_node(by_suffix("gs_additive_sw"))
            v_sel1 = by_suffix("gs_verify_status")["name"]
            if "sel=[n-norm,n-norm-b]" not in v_sel1 or "par=2/4" not in v_sel1:
                raise AssertionError(f"Pass 1 multi-select failed: {v_sel1!r}")

            # 3. Drag both selected nodes across 10 pointer move steps -> strictly +1 undo entry:
            coords = parse_coords(by_suffix("coords_status")["name"])
            nx, ny = coords["norm"]
            drag_pointer((nx, ny), (nx + 28.0, ny - 16.0), steps=10)
            v_drag1 = by_suffix("gs_verify_status")["name"]
            if "undo=1 " not in v_drag1 or "parity=false" not in v_drag1:
                raise AssertionError(f"Pass 1 multi-node drag failed: {v_drag1!r}")

            # 4. Connect: cycle attempt `n-sink.feedback -> n-norm.in_rows` rejected with 0 history,
            #    then valid connection `n-source.metrics -> n-norm.in_scale` commits (+1 undo entry):
            coords = parse_coords(by_suffix("coords_status")["name"])
            drag_pointer(coords["sink_fb"], coords["norm_rows"], steps=6)
            v_cyc1 = by_suffix("gs_verify_status")["name"]
            if "undo=1 " not in v_cyc1 or "last_reject=CycleDetected" not in v_cyc1:
                raise AssertionError(f"Pass 1 cycle rejection failed: {v_cyc1!r}")

            drag_pointer(coords["src_metrics"], coords["norm_scale"], steps=6)
            v_conn1 = by_suffix("gs_verify_status")["name"]
            if "undo=2 " not in v_conn1 or "edges=6" not in v_conn1 or "nodes=6" not in v_conn1:
                raise AssertionError(f"Pass 1 valid port connect failed: {v_conn1!r}")

            # 5. Rename primary selected `n-norm` without touching duplicate-named `n-norm-b`:
            click_node(by_suffix("gs_rename_btn"))
            remote("text", "t=_P1", "wait=1")
            press_key("ReturnKey")
            v_ren1 = by_suffix("gs_verify_status")["name"]
            if (
                "undo=3 " not in v_ren1
                or "normA=Feature Normalize_P1" not in v_ren1
                or "normB=Feature Normalize " not in v_ren1
            ):
                raise AssertionError(f"Pass 1 inline rename failed: {v_ren1!r}")

            # 6. Batch property edit across `["n-norm", "n-norm-b"]` (`Mixed` 2/4 -> `8/8`, +1 undo):
            par_inputs = [
                n for n in nodes() if n["role"] == "spin_button" and n["name"] == "Parallelism"
            ]
            if len(par_inputs) != 1:
                raise AssertionError(f"Expected 1 Parallelism input, found {len(par_inputs)}")
            click_node(par_inputs[0])
            remote("text", "t=8", "wait=1")
            press_key("ReturnKey")
            click_node(by_suffix("gs_inspector.save_btn"))
            v_prop1 = by_suffix("gs_verify_status")["name"]
            if "undo=4 " not in v_prop1 or "par=8/8" not in v_prop1:
                raise AssertionError(f"Pass 1 batch property edit failed: {v_prop1!r}")

            # 7. Step-by-step undo all 4 operations -> byte-for-byte serialized parity=true!
            for expected_undo in (3, 2, 1, 0):
                click_node(by_suffix("gs_undo_btn"))
                vu = by_suffix("gs_verify_status")["name"]
                if f"undo={expected_undo} " not in vu or "sel_valid=true" not in vu or "nodes=6" not in vu:
                    raise AssertionError(f"Pass 1 undo step {expected_undo} failed: {vu!r}")
            v_done1 = by_suffix("gs_verify_status")["name"]
            if "parity=true" not in v_done1 or "edges=5" not in v_done1:
                raise AssertionError(f"Pass 1 undo failed byte-for-byte parity: {v_done1!r}")

            # Clear selection via Reset Studio BEFORE starting Pass 2, then activate strict
            # zero-pointer enforcement for the entire Pure-Keyboard Pass 2!
            click_node(by_suffix("gs_reset_btn"))
            click_button("Fit all")
            if "undo=0 " not in by_suffix("gs_verify_status")["name"]:
                raise AssertionError("Reset before Pass 2 failed")

            # =========================================================================
            # PASS 2: 100% Pure Keyboard Full Workflow & Step-by-Step Undo Proof
            # =========================================================================
            pointer_guard_active = True

            # 1. Pure-keyboard Locate (`Tab` -> `Search studio nodes` -> `"Normalize"` -> `Tab` -> `gs_node_0` -> `Space`):
            tab_until_focused(
                lambda n: n.get("path", "").endswith("gs_search.input"),
                "gs_search.input",
            )
            remote("text", "t=Normalize", "wait=1")
            settle()
            tab_until_focused(
                lambda n: n.get("path", "").endswith("gs_node_0"),
                "filtered node button gs_node_0",
            )
            press_key("Space")
            # Clear search via keyboard (`Shift+Tab` to clear_btn -> `Space`):
            tab_until_focused(
                lambda n: n.get("path", "").endswith("gs_search.clear_btn"),
                "gs_search.clear_btn",
                reverse=True,
            )
            press_key("Space")
            v_loc2 = by_suffix("gs_verify_status")["name"]
            if "sel=[n-norm]" not in v_loc2 or "sel_valid=true" not in v_loc2:
                raise AssertionError(f"Pass 2 keyboard locate failed: {v_loc2!r}")

            # 2. Pure-keyboard Multi-select (`Tab` -> `gs_graph` -> `Shift+KeyN` adds `n-norm-b`!):
            tab_until_focused(
                lambda n: n.get("path", "").endswith("gs_graph"),
                "gs_graph DAG canvas",
            )
            press_key("KeyN", shift=True)
            v_sel2 = by_suffix("gs_verify_status")["name"]
            if "sel=[n-norm,n-norm-b]" not in v_sel2 or "par=2/4" not in v_sel2:
                raise AssertionError(f"Pass 2 keyboard multi-select failed: {v_sel2!r}")

            # 3. Pure-keyboard Drag / Move (`ArrowRight` nudges both selected nodes -> +1 undo):
            press_key("ArrowRight")
            v_drag2 = by_suffix("gs_verify_status")["name"]
            if "undo=1 " not in v_drag2 or "parity=false" not in v_drag2:
                raise AssertionError(f"Pass 2 keyboard multi-node move failed: {v_drag2!r}")

            # 4. Pure-keyboard Connect (+ Cycle Rejection):
            #    Cycle focus `n-norm-b` (3) -> `n-audit` (4) -> `n-sink` (5) via `KeyN` × 2,
            #    press `KeyC` (`n-sink.feedback -> n-norm.in_rows`) + `ReturnKey` -> CycleDetected (0 history)!
            press_key("KeyN")
            press_key("KeyN")
            press_key("KeyC")
            press_key("ReturnKey")
            v_cyc2 = by_suffix("gs_verify_status")["name"]
            if "undo=1 " not in v_cyc2 or "last_reject=CycleDetected" not in v_cyc2:
                raise AssertionError(f"Pass 2 keyboard cycle rejection failed: {v_cyc2!r}")

            #    Cycle `n-sink` (5) -> `n-source` (0) via `KeyN`, press `KeyC` × 2 (`metrics` port),
            #    `ArrowDown` × 1 (`n-norm.in_scale`), `ReturnKey` -> valid edge `e-studio-1` (+1 undo)!
            press_key("KeyN")
            press_key("KeyC")
            press_key("KeyC")
            press_key("ArrowDown")
            press_key("ReturnKey")
            v_conn2 = by_suffix("gs_verify_status")["name"]
            if "undo=2 " not in v_conn2 or "edges=6" not in v_conn2 or "nodes=6" not in v_conn2:
                raise AssertionError(f"Pass 2 keyboard valid connect failed: {v_conn2!r}")

            #    Re-select `["n-norm", "n-norm-b"]` by keyboard (`KeyN` × 2 -> `n-norm`, `Shift+KeyN` -> `+n-norm-b`):
            press_key("KeyN")
            press_key("KeyN")
            press_key("KeyN", shift=True)
            if "sel=[n-norm,n-norm-b]" not in by_suffix("gs_verify_status")["name"]:
                raise AssertionError("Pass 2 keyboard re-select [n-norm,n-norm-b] failed")

            # 5. Pure-keyboard Rename (`Tab` -> `gs_rename` trigger -> `Space` -> type `_KB` + `ReturnKey`):
            tab_until_focused(
                lambda n: "gs_rename" in n.get("path", ""),
                "gs_rename trigger button",
            )
            press_key("Space")
            remote("text", "t=_KB", "wait=1")
            press_key("ReturnKey")
            v_ren2 = by_suffix("gs_verify_status")["name"]
            if (
                "undo=3 " not in v_ren2
                or "normA=Feature Normalize_KB" not in v_ren2
                or "normB=Feature Normalize " not in v_ren2
            ):
                raise AssertionError(f"Pass 2 keyboard inline rename failed: {v_ren2!r}")

            # 6. Pure-keyboard Batch Property Edit (`Tab` -> `Parallelism` input -> `"6"` + `ReturnKey`,
            #    then `Shift+Tab` / `Tab` -> `gs_inspector.save_btn` -> `Space`!):
            tab_until_focused(
                lambda n: n.get("role") == "spin_button" and n.get("name") == "Parallelism",
                "Parallelism number input",
            )
            remote("text", "t=6", "wait=1")
            press_key("ReturnKey")
            tab_until_focused(
                lambda n: n.get("path", "").endswith("gs_inspector.save_btn"),
                "gs_inspector.save_btn",
                reverse=True,
            )
            press_key("Space")
            v_prop2 = by_suffix("gs_verify_status")["name"]
            if "undo=4 " not in v_prop2 or "par=6/6" not in v_prop2:
                raise AssertionError(f"Pass 2 keyboard batch property edit failed: {v_prop2!r}")

            # 7. Pure-keyboard Step-by-Step Undo (`Ctrl+Z` × 4) -> byte-for-byte serialized parity=true!
            for expected_undo in (3, 2, 1, 0):
                press_key("KeyZ", ctrl=True)
                vu2 = by_suffix("gs_verify_status")["name"]
                if f"undo={expected_undo} " not in vu2 or "sel_valid=true" not in vu2 or "nodes=6" not in vu2:
                    raise AssertionError(f"Pass 2 keyboard undo step {expected_undo} failed: {vu2!r}")

            v_done2 = by_suffix("gs_verify_status")["name"]
            if "parity=true" not in v_done2 or "edges=5" not in v_done2:
                raise AssertionError(f"Pass 2 keyboard undo failed byte-for-byte parity: {v_done2!r}")
            if pass2_pointer_calls != 0:
                raise AssertionError(f"Expected 0 pointer calls in Pass 2, got {pass2_pointer_calls}")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Expected Echoes: 0, got {by_suffix('echo_status')['name']!r}")

            pointer_guard_active = False

            # Capture Light & Dark screenshots with active selection visible for visual inspection:
            coords = parse_coords(by_suffix("coords_status")["name"])
            remote("click", f"x={coords['norm'][0]}", f"y={coords['norm'][1]}", "wait=1")
            settle()
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Expected Echoes: 0 before screenshot, got {by_suffix('echo_status')['name']!r}")

            gx, gy, gw, gh = by_suffix("gs_graph")["bounds"]
            light_png = output / "light.png"
            remote("grab", f"out={light_png}")
            img_l = srgb(light_png)
            ext_l = img_l.crop(
                (
                    int((gx + 12) * scale),
                    int((gy + 12) * scale),
                    int((gx + gw - 12) * scale),
                    int((gy + gh - 12) * scale),
                )
            ).getextrema()
            if all(hi - lo < 24 for lo, hi in ext_l):
                raise AssertionError(f"Light Graph Studio canvas rendered blank! Extrema: {ext_l}")

            click_button("Toggle theme")
            settle()
            dark_png = output / "dark.png"
            remote("grab", f"out={dark_png}")
            img_d = srgb(dark_png)
            ext_d = img_d.crop(
                (
                    int((gx + 12) * scale),
                    int((gy + 12) * scale),
                    int((gx + gw - 12) * scale),
                    int((gy + gh - 12) * scale),
                )
            ).getextrema()
            if all(hi - lo < 24 for lo, hi in ext_d):
                raise AssertionError(f"Dark Graph Studio canvas rendered blank! Extrema: {ext_d}")

            remote("quit")
            proc.wait(timeout=10)
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                proc.wait(timeout=5)

    raw_log = log.read_text(errors="replace")
    if "panicked at" in raw_log:
        raise AssertionError(f"Panic detected in graph_studio.log:\n{raw_log[:1200]}")
    return output


def main():
    out = [run_scale(2.0), run_scale(1.25)]
    print("graph_studio (C4): PASS (2.0x & 1.25x · Mouse+KB & Pure-KB Roundtrip)", flush=True)
    return out


if __name__ == "__main__":
    main()
