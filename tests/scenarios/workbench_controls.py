"""Verify v0.3 Batch B1 `workbench` controls (`K-031 KitCommandPalette`,
`K-032 KitShortcutRecorder`) in the standalone `kit-only` consumer across
Light/Dark themes and 200% / 125% DPI scales.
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
APP = TARGET / "debug/examples/workbench_controls"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))

EXPECTED_TAB_STOP_PATHS = {
    "reset_btn",
    "toggle_theme",
    "open_a_btn",
    "open_b_btn",
    "ctx_sw",
    "std_style_sw",
    "inline_editor",
    "rec_palette",
    "rec_palette.clear_btn",
    "rec_export",
    "rec_export.clear_btn",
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
    raise RuntimeError(f"workbench_controls failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(920 * scale)
    expected_h = round(700 * scale)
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
            raise AssertionError(f"{theme}@{scale}: expected one {suffix!r}, got {len(hits)}")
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

    rec_pal = by_suffix("rec_palette")
    if rec_pal["role"] != "button" or rec_pal.get("value") != "⇧⌘P":
        raise AssertionError(f"{theme}@{scale}: rec_palette expected ⇧⌘P, got {rec_pal}")
    if has_ink(rec_pal["bounds"], min_delta=10) < 40:
        raise AssertionError(f"{theme}@{scale}: rec_palette chrome/keycap not visible")

    rec_exp = by_suffix("rec_export")
    if rec_exp.get("value") != "⇧⌘E":
        raise AssertionError(f"{theme}@{scale}: rec_export expected ⇧⌘E, got {rec_exp}")

    # Geometric containment check: inline Clear button strictly inside recorder bounds!
    for parent_id, child_id in (
        ("rec_palette", "rec_palette.clear_btn"),
        ("rec_export", "rec_export.clear_btn"),
    ):
        px, py, pw, ph = by_suffix(parent_id)["bounds"]
        cx_b, cy_b, cw, ch = by_suffix(child_id)["bounds"]
        if cx_b < px - 1.0 or cx_b + cw > px + pw + 1.5 or cy_b < py - 1.0 or cy_b + ch > py + ph + 1.5:
            raise AssertionError(
                f"{child_id} overflowed {parent_id}: child={[cx_b, cy_b, cw, ch]}, parent={[px, py, pw, ph]}"
            )

    rec_dis = by_suffix("rec_disabled")
    if not has_state(rec_dis, "disabled") or has_state(rec_dis, "focusable"):
        raise AssertionError(f"rec_disabled expected disabled & !focusable: {rec_dis}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"workbench-b1-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "workbench_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"920x700@{scale}", "--seed", "1"],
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
                tree = remote("ui", "json=1")
                return [n for t in tree["trees"] for n in t["nodes"]]

            def is_palette_visible():
                return any(
                    (
                        n.get("path", "") == "cmd_palette"
                        or n.get("path", "").endswith(".cmd_palette")
                    )
                    and not has_state(n, "hidden")
                    for n in nodes()
                )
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
                remote("step", "frames=8", "wait_loads=1")
                settle()

            def type_text(value):
                remote("text", f"t={value}", "wait=1")
                remote("step", "frames=8", "wait_loads=1")
                settle()

            def focused_node():
                focused = [n for n in nodes() if has_state(n, "focused")]
                if len(focused) > 1 or any(has_state(n, "disabled") for n in focused):
                    raise AssertionError(f"Invalid focus state: {focused}")
                return focused[0] if focused else None

            def focused_suffix():
                fn = focused_node()
                if not fn:
                    return None
                path = fn.get("path", "")
                for cand in EXPECTED_TAB_STOP_PATHS:
                    if path == cand or path.endswith(f".{cand}"):
                        return cand
                return path

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=rec_palette", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("workbench_controls did not publish its UI tree")
                time.sleep(0.1)

            # 1. Resting Light & Dark screenshots + pixel & semantics assertions
            for theme in ("light", "dark"):
                shot = output / f"{theme}.png"
                remote("grab", f"out={shot}")
                snap = nodes()
                (output / f"{theme}.json").write_text(
                    json.dumps(snap, ensure_ascii=False, indent=2)
                )
                check_pixels_and_semantics(shot, snap, scale, theme)
                click_button("Toggle theme")

            # 2. K-031 CommandPalette: open from `open_a_btn`, capture Light & Dark open-palette
            #    screenshots, verify CJK filter ("导出"), ArrowDown/Enter execution & focus restore!
            click_button("Open win-a")
            pal_node = by_suffix("cmd_palette")
            if has_state(pal_node, "hidden") or not has_state(pal_node, "modal"):
                raise AssertionError(f"Expected open modal cmd_palette, got {pal_node}")
            remote("grab", f"out={output / 'palette_open_light.png'}")
            press("F3")
            remote("grab", f"out={output / 'palette_open_dark.png'}")
            press("F3")

            type_text("导出")
            press("ReturnKey")
            if by_suffix("invoked_status")["name"] != "Invoked: data.export@win-a:table-orders (1)":
                raise AssertionError(
                    f"CJK CommandPalette execution failed: {by_suffix('invoked_status')}"
                )
            if is_palette_visible():
                raise AssertionError("CommandPalette should close after executing enabled command")
            if focused_suffix() != "open_a_btn":
                raise AssertionError(
                    f"Expected focus restored to open_a_btn, got {focused_suffix()!r}"
                )

            # 3. Open via `⇧⌘P` / `Ctrl+Shift+P`; disable highlighted `file.save` mid-session via F2
            #    -> Enter MUST reject without closing; Escape closes & restores focus!
            press("KeyP", shift=True, primary=True)
            if not is_palette_visible():
                raise AssertionError("⇧⌘P / Ctrl+Shift+P failed to open CommandPalette")
            press("F2")  # Disables `file.save` while it is already highlighted!
            press("ReturnKey")
            if by_suffix("reject_status")["name"] != "Reject: Disabled(file.save)":
                raise AssertionError(
                    f"Disabled highlighted command was not rejected: {by_suffix('reject_status')}"
                )
            if not is_palette_visible():
                raise AssertionError("Rejected disabled command must keep palette open")
            press("Escape")
            if is_palette_visible():
                raise AssertionError("Escape failed to close CommandPalette")
            if focused_suffix() != "open_a_btn":
                raise AssertionError(
                    f"Escape failed to restore focus to open_a_btn, got {focused_suffix()!r}"
                )
            press("F2")  # Re-enable `file.save`

            # 4. Dual-window shortcut scope isolation (`win-a` vs `win-b`) & TextEditor priority!
            press("KeyS", primary=True)
            if by_suffix("win_a_status")["name"] != "WinASaves: 1":
                raise AssertionError(f"Expected WinASaves: 1, got {by_suffix('win_a_status')}")
            click_node(by_suffix("ctx_sw"))  # Switch to `win-b`
            press("KeyS", primary=True)
            if by_suffix("win_b_status")["name"] != "WinBSaves: 1":
                raise AssertionError(f"Expected WinBSaves: 1, got {by_suffix('win_b_status')}")
            click_node(by_suffix("ctx_sw"))  # Back to `win-a`

            # Focus `inline_editor` -> Panel-scoped `⌘A` (`panel.select_all`) yields to editor!
            click_node(by_suffix("inline_editor"))
            press("KeyA", primary=True)
            if by_suffix("reject_status")["name"] != "Reject: YieldedToTextEditor":
                raise AssertionError(
                    f"Panel shortcut inside focused TextEditor did not yield: {by_suffix('reject_status')}"
                )
            # Window-scoped `⌘S` still works while focused in `inline_editor`!
            press("KeyS", primary=True)
            if by_suffix("win_a_status")["name"] != "WinASaves: 2":
                raise AssertionError(f"Expected WinASaves: 2, got {by_suffix('win_a_status')}")

            # 5. K-032 ShortcutRecorder: recording `⌘S` MUST NOT trigger Save (`WinASaves` stays 2!),
            #    surfaces inline conflict buttons strictly inside recorder bounds, and cancels on Esc!
            click_node(by_suffix("rec_export"))
            if by_suffix("rec_export").get("value") != "Press shortcut…":
                raise AssertionError(f"Expected Press shortcut…, got {by_suffix('rec_export')}")
            press("KeyS", primary=True)
            if by_suffix("win_a_status")["name"] != "WinASaves: 2":
                raise AssertionError(
                    f"CRITICAL BUG: recording ⌘S fired underlying Save! {by_suffix('win_a_status')}"
                )
            if by_suffix("reject_status")["name"] != "Reject: BlockedByRecorder":
                raise AssertionError(
                    f"Expected BlockedByRecorder, got {by_suffix('reject_status')}"
                )
            if "Conflicts with Save Record" not in (by_suffix("rec_export").get("value") or ""):
                raise AssertionError(
                    f"Expected conflict badge on rec_export, got {by_suffix('rec_export')}"
                )
            remote("grab", f"out={output / 'recorder_conflict_light.png'}")

            # Verify all 3 conflict action buttons sit strictly inside `rec_export` bounds!
            px, py, pw, ph = by_suffix("rec_export")["bounds"]
            for cid in (
                "rec_export.override_btn",
                "rec_export.retry_btn",
                "rec_export.cancel_conflict_btn",
            ):
                cx_b, cy_b, cw, ch = by_suffix(cid)["bounds"]
                if cx_b < px - 1.0 or cx_b + cw > px + pw + 1.5:
                    raise AssertionError(
                        f"{cid} overflowed rec_export: child={[cx_b, cy_b, cw, ch]}, parent={[px, py, pw, ph]}"
                    )

            # Cancel conflict via Escape -> original `⇧⌘E` remains intact!
            press("Escape")
            if by_suffix("rec_export").get("value") != "⇧⌘E":
                raise AssertionError(
                    f"Cancelling conflict failed to preserve ⇧⌘E: {by_suffix('rec_export')}"
                )

            # Re-record: bare 'K' rejected -> valid `⇧⌘M` committed -> Clear -> Default restore!
            click_node(by_suffix("rec_export"))
            press("KeyK")
            if "Include" not in (by_suffix("rec_export").get("value") or ""):
                raise AssertionError(
                    f"Bare unmodified KeyK should reject with modifier hint: {by_suffix('rec_export')}"
                )
            press("KeyM", shift=True, primary=True)
            if (
                by_suffix("rec_export").get("value") != "⇧⌘M"
                or by_suffix("rec_changes_status")["name"] != "RecChanges: 1"
            ):
                raise AssertionError(
                    f"Expected ⇧⌘M / RecChanges: 1, got {by_suffix('rec_export')} / {by_suffix('rec_changes_status')}"
                )
            click_node(by_suffix("rec_export.clear_btn"))
            if (
                by_suffix("rec_export").get("value") != "Unassigned"
                or by_suffix("rec_changes_status")["name"] != "RecChanges: 2"
            ):
                raise AssertionError(f"Clear failed: {by_suffix('rec_export')}")
            click_node(by_suffix("rec_export.reset_btn"))
            if (
                by_suffix("rec_export").get("value") != "⇧⌘E"
                or by_suffix("rec_changes_status")["name"] != "RecChanges: 3"
            ):
                raise AssertionError(f"Restore Default failed: {by_suffix('rec_export')}")

            # 6. Programmatic Reset produces Echoes: 0; Tab & Shift+Tab ring skips `rec_disabled`!
            click_button("Reset")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Programmatic reset leaked echo: {by_suffix('echo_status')}")

            visited = []
            for _ in range(len(EXPECTED_TAB_STOP_PATHS)):
                press("Tab")
                cur = focused_suffix()
                if cur == "rec_disabled":
                    raise AssertionError("Disabled recorder entered Tab ring!")
                visited.append(cur)
                if cur == "reset_btn":
                    break
            if set(visited) != EXPECTED_TAB_STOP_PATHS:
                raise AssertionError(
                    f"Forward Tab ring mismatch: visited={visited}, expected={EXPECTED_TAB_STOP_PATHS}"
                )

            rev_visited = []
            for _ in range(len(EXPECTED_TAB_STOP_PATHS)):
                press("Tab", shift=True)
                cur = focused_suffix()
                if cur == "rec_disabled":
                    raise AssertionError("Disabled recorder entered Shift+Tab ring!")
                rev_visited.append(cur)
                if cur == "reset_btn":
                    break
            if set(rev_visited) != EXPECTED_TAB_STOP_PATHS:
                raise AssertionError(
                    f"Reverse Shift+Tab ring mismatch: visited={rev_visited}, expected={EXPECTED_TAB_STOP_PATHS}"
                )

        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
    return output


def main():
    out2 = None
    for scale in (2.0, 1.25):
        res = run_scale(scale)
        if scale == 2.0:
            out2 = res
    print("workbench_controls: PASS (2.0x & 1.25x)", flush=True)
    return out2


if __name__ == "__main__":
    main()
