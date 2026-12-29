"""Verify v0.2 `forms` controls (`K-013 KitTextArea`) in the standalone `kit-only`
consumer across Light/Dark themes and 200% / 125% DPI scales.
"""

from io import BytesIO
import json
import math
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time

from PIL import Image, ImageCms


ROOT = Path(__file__).resolve().parents[2]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
APP = TARGET / "debug/examples/advanced_forms"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))

EXPECTED_TAB_STOPS = {
    "Reset",
    "Toggle theme",
    "Release notes",
    "Normalize",
    "IME preedit",
    "Shortcut submit",
    "Invalid mitigation",
    "Read-only policy",
}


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
    raise RuntimeError(f"advanced_forms failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(780 * scale)
    expected_h = round(640 * scale)
    if img.size != (expected_w, expected_h):
        raise AssertionError(f"{theme}@{scale}: expected {expected_w}x{expected_h}, got {img.size}")
    pixels = img.load()
    bg = (255, 255, 255) if theme == "light" else (10, 10, 10)

    def by_suffix(suffix):
        hits = [
            n
            for n in nodes
            if n.get("path", "") == suffix or n.get("path", "").endswith(f".{suffix}")
        ]
        if len(hits) != 1:
            raise AssertionError(
                f"{theme}@{scale}: expected one path ending {suffix!r}, got {len(hits)}: {hits}"
            )
        return hits[0]

    def has_ink(bounds, min_delta=10):
        x, y, w, h = bounds
        x0 = max(0, math.floor(x * scale))
        y0 = max(0, math.floor(y * scale))
        x1 = min(img.width, math.ceil((x + w) * scale))
        y1 = min(img.height, math.ceil((y + h) * scale))
        count = 0
        for py in range(y0, y1):
            for px in range(x0, x1):
                if max(abs(c - b) for c, b in zip(pixels[px, py], bg)) >= min_delta:
                    count += 1
        return count

    def has_red_dominant_ink(bounds):
        x, y, w, h = bounds
        x0 = max(0, math.floor((x - 3) * scale))
        y0 = max(0, math.floor((y - 3) * scale))
        x1 = min(img.width, math.ceil((x + w + 3) * scale))
        y1 = min(img.height, math.ceil((y + h + 3) * scale))
        count = 0
        for py in range(y0, y1):
            for px in range(x0, x1):
                r, g, b = pixels[px, py]
                if r - max(g, b) >= 24:
                    count += 1
        return count

    ta_def = by_suffix("ta_default")
    if ta_def["role"] != "text_area" or not has_state(ta_def, "multiline"):
        raise AssertionError(f"ta_default expected text_area/multiline, got {ta_def}")
    if ta_def["bounds"][3] < 64.0:
        raise AssertionError(f"{theme}@{scale}: ta_default height {ta_def['bounds'][3]} < 64px")
    if has_ink(ta_def["bounds"], min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: ta_default border/placeholder not visible")

    ta_inv = by_suffix("ta_invalid")
    if ta_inv["role"] != "text_area" or not has_state(ta_inv, "invalid"):
        raise AssertionError(f"ta_invalid missing text_area/invalid: {ta_inv}")
    if has_red_dominant_ink(ta_inv["bounds"]) < 24:
        raise AssertionError(f"{theme}@{scale}: ta_invalid destructive border/ring not visible")

    ta_ro = by_suffix("ta_readonly")
    if not has_state(ta_ro, "read_only") or has_state(ta_ro, "editable"):
        raise AssertionError(f"ta_readonly expected read_only & !editable: {ta_ro}")

    ta_dis = by_suffix("ta_disabled")
    if not has_state(ta_dis, "disabled") or has_state(ta_dis, "editable"):
        raise AssertionError(f"ta_disabled expected disabled & !editable: {ta_dis}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"advanced-forms-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "advanced_forms.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"780x640@{scale}", "--seed", "1"],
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
        socket = None
        try:
            socket = wait_for_socket(proc, log)

            def remote(*args):
                res = subprocess.run(
                    [REMOTE, "app", socket, *args], capture_output=True, text=True, timeout=40
                )
                if res.returncode:
                    raise RuntimeError(f"{args}: {res.stdout} {res.stderr}")
                return json.loads(res.stdout)

            def settle():
                remote("step", "frames=4", "wait_loads=1")
                for _ in range(20):
                    st = remote("settled")
                    if st["settled"]:
                        return
                    remote("step", "frames=8", "wait_loads=1")
                raise RuntimeError(f"advanced_forms did not settle: {st}")

            def nodes():
                tree = remote("ui", "json=1")
                return [n for t in tree["trees"] for n in t["nodes"]]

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

            def press(code, *, shift=False, primary=False):
                extra = []
                if shift:
                    extra.append("shift=1")
                if primary:
                    extra.append("cmd=1" if sys.platform == "darwin" else "ctrl=1")
                remote("key", "k=press", f"c={code}", *extra, "wait=1")
                remote("step", "frames=12", "wait_loads=1")
                settle()

            def type_text(value):
                remote("text", f"t={value}", "wait=1")
                remote("step", "frames=8", "wait_loads=1")
                settle()

            def focused_name():
                focused = [n for n in nodes() if has_state(n, "focused")]
                if len(focused) > 1 or any(has_state(n, "disabled") for n in focused):
                    raise AssertionError(f"Invalid focus state: {focused}")
                return focused[0]["name"] if focused else None

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=ta_default", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("advanced_forms did not publish its UI tree")
                time.sleep(0.1)

            settle()
            for theme in ("light", "dark"):
                shot = output / f"{theme}.png"
                remote("grab", f"out={shot}")
                snap = nodes()
                (output / f"{theme}.json").write_text(
                    json.dumps(snap, ensure_ascii=False, indent=2)
                )
                check_pixels_and_semantics(shot, snap, scale, theme)
                click_button("Toggle theme")

            # 1. IME preedit ReturnKey finalizes candidate with 0 extra newlines and 0 submits.
            click_button("IME preedit")
            if focused_name() != "Release notes":
                raise AssertionError(f"IME preedit did not focus ta_default: {focused_name()}")
            press("ReturnKey")
            if by_suffix("ta_default").get("value") != "甲乙":
                raise AssertionError(f"IME ReturnKey altered text: {by_suffix('ta_default')}")
            if by_suffix("submit_status")["name"] != "Submits: 0":
                raise AssertionError(f"IME ReturnKey submitted: {by_suffix('submit_status')}")
            if by_suffix("line_status")["name"] != "Lines: 1":
                raise AssertionError(f"IME ReturnKey added newline: {by_suffix('line_status')}")

            # 2. Move caret between 甲 and 乙, press plain ReturnKey -> "甲\n乙", 0 submits.
            press("ArrowLeft")
            press("ReturnKey")
            if by_suffix("ta_default").get("value") != "甲\n乙":
                raise AssertionError(f"Plain ReturnKey failed to split 甲\\n乙: {by_suffix('ta_default')}")
            if by_suffix("line_status")["name"] != "Lines: 2":
                raise AssertionError(f"Expected 2 lines, got {by_suffix('line_status')}")
            if by_suffix("submit_status")["name"] != "Submits: 0":
                raise AssertionError(f"Plain ReturnKey must not submit: {by_suffix('submit_status')}")

            # 3. Cmd+Enter / Ctrl+Enter submits once without adding a newline.
            press("ReturnKey", primary=True)
            if by_suffix("submit_status")["name"] != "Submits: 1":
                raise AssertionError(f"Shortcut ReturnKey did not submit once: {by_suffix('submit_status')}")
            if by_suffix("ta_default").get("value") != "甲\n乙":
                raise AssertionError(f"Shortcut ReturnKey mutated text: {by_suffix('ta_default')}")

            # 4. External normalization preserves selection and undo with Echoes: 0.
            press("End")
            type_text(" release note")
            for _ in range(4):
                press("ArrowLeft", shift=True)
            if by_suffix("sel_status")["name"] != "SelectedLen: 4":
                raise AssertionError(f"Expected SelectedLen: 4, got {by_suffix('sel_status')}")
            changes_before = by_suffix("change_status")["name"]
            press("F2")
            if by_suffix("ta_default").get("value") != "甲\n乙_release_note":
                raise AssertionError(f"External sync failed: {by_suffix('ta_default')}")
            if by_suffix("echo_status")["name"] != "Echoes: 0" or by_suffix("change_status")["name"] != changes_before:
                raise AssertionError(
                    f"External sync emitted echo: {by_suffix('echo_status')} / {by_suffix('change_status')}"
                )
            if by_suffix("sel_status")["name"] != "SelectedLen: 4":
                raise AssertionError(f"External sync lost selection: {by_suffix('sel_status')}")
            press("KeyZ", primary=True)
            if by_suffix("ta_default").get("value") != "甲\n乙 release note":
                raise AssertionError(f"Undo after external sync failed: {by_suffix('ta_default')}")

            # 5. Read-only rejects edits/Enter; disabled skips Tab & Shift+Tab.
            click_node(by_suffix("ta_readonly"))
            type_text("X")
            press("ReturnKey")
            if by_suffix("ta_readonly").get("value") != "只读条款首行\nRead-only line 2":
                raise AssertionError(f"Read-only textarea mutated: {by_suffix('ta_readonly')}")

            click_node(by_suffix("ta_disabled"))
            if focused_name() == "Disabled notes":
                raise AssertionError("Clicking disabled KitTextArea must not grant focus")

            click_button("Reset")
            for reverse in (False, True):
                seen = set()
                order = []
                for _ in range(len(EXPECTED_TAB_STOPS) + 2):
                    press("Tab", shift=reverse)
                    cur = focused_name()
                    if cur is None:
                        raise AssertionError(f"Tab lost focus after {order}")
                    if cur in seen:
                        raise AssertionError(f"Tab repeated {cur}: {order}")
                    seen.add(cur)
                    order.append(cur)
                    if cur == "Reset":
                        break
                if seen != EXPECTED_TAB_STOPS:
                    raise AssertionError(
                        f"Unexpected Tab stops (diff={seen ^ EXPECTED_TAB_STOPS}): {order}"
                    )
                if not reverse:
                    forward = order
                elif order != list(reversed(forward[:-1])) + ["Reset"]:
                    raise AssertionError(f"Shift+Tab did not reverse forward order: {order}")
        finally:
            try:
                if socket and proc.poll() is None:
                    subprocess.run([REMOTE, "app", socket, "quit"], timeout=5, capture_output=True)
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait(timeout=5)

    if any(
        line.startswith("[E]") or "panicked at" in line
        for line in log.read_text(errors="replace").splitlines()
    ):
        raise AssertionError(f"Makepad logged a runtime or shader error in {log}")
    print(
        f"PASS ({scale}x): KitTextArea (IME Enter guard, plain newline, Cmd/Ctrl+Enter submit, "
        "echo-free sync+undo, read-only, disabled Tab skip)"
    )
    return output


def main():
    return [run_scale(2), run_scale(1.25)]


if __name__ == "__main__":
    main()
