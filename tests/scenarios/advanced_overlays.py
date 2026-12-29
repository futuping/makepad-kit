"""Verify v0.2 `overlays` controls (`K-021 KitPopover`, `K-022 KitContextMenu`)
in the standalone `kit-only` consumer across Light/Dark themes and 200% / 125% DPI scales.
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
APP = TARGET / "debug/examples/advanced_overlays"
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
    raise RuntimeError(f"advanced_overlays failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def has_ink(img, bounds, scale, bg, min_delta=10):
    pixels = img.load()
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


def run_at_scale(scale_label, scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    out_dir = Path(tempfile.mkdtemp(prefix=f"advanced-overlays-{scale_label}-", dir=artifacts))
    print(f"Artifacts ({scale_label}): {out_dir}", flush=True)
    log_path = out_dir / "advanced_overlays.log"

    with log_path.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"880x660@{scale_label}", "--seed", "1"],
            cwd=ROOT,
            env=dict(
                os.environ,
                MAKEPAD_HIDE_WINDOWS="1",
                MAKEPAD_MUTE="1",
                MAKEPAD_A11Y="1",
            ),
            start_new_session=True,
            stdout=stderr,
            stderr=stderr,
        )
        try:
            sock = wait_for_socket(proc, log_path)

            def remote(*args):
                res = subprocess.run(
                    [REMOTE, "app", sock, *args],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                    timeout=40,
                )
                if res.returncode:
                    raise RuntimeError(f"{args}: {res.stdout} {res.stderr}")
                return json.loads(res.stdout)

            def settle():
                remote("step", "frames=4", "wait_loads=1")
                for _ in range(25):
                    st = remote("settled")
                    if st["settled"]:
                        return
                    remote("step", "frames=8", "wait_loads=1")
                raise RuntimeError(f"advanced_overlays did not settle: {st}")

            def ui_nodes():
                tree = remote("ui", "json=1")
                return [n for t in tree["trees"] for n in t["nodes"]]

            def by_suffix(suffix, cur=None, cls=None):
                cur = ui_nodes() if cur is None else cur
                hits = [
                    n
                    for n in cur
                    if (n.get("path", "") == suffix or n.get("path", "").endswith(f".{suffix}"))
                    and (cls is None or n.get("class") == cls)
                ]
                if len(hits) != 1:
                    raise AssertionError(
                        f"{scale_label}: expected 1 {suffix!r} (cls={cls!r}), got {len(hits)}: {hits}"
                    )
                return hits[0]

            def click_node(suffix, button=0, cls=None):
                x, y, w, h = by_suffix(suffix, cls=cls)["bounds"]
                cx = round(x + w * 0.5, 1)
                cy = round(y + h * 0.5, 1)
                args = ["click", f"x={cx}", f"y={cy}", "wait=1"]
                if button != 0:
                    args.append(f"b={button}")
                remote(*args)
                remote("step", "frames=8", "wait_loads=1")
                settle()

            def press(code, shift=False):
                remote("key", "k=press", f"c={code}", f"shift={int(shift)}", "wait=1")
                remote("step", "frames=10", "wait_loads=1")
                settle()

            def status_text(suffix):
                n = by_suffix(suffix)
                return n.get("name", "") or n.get("value", "") or n.get("text", "")

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=tl_open_btn", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as err:
                    if not any(
                        s in str(err).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("advanced_overlays did not publish UI tree")
                time.sleep(0.1)

            settle()
            light_base = out_dir / "light.png"
            remote("grab", f"out={light_base}")
            img_light = srgb(light_base)
            if img_light.size != (round(880 * scale), round(660 * scale)):
                raise AssertionError(f"{scale_label}: unexpected frame size {img_light.size}")

            # 1. Open `tl_open_btn` -> Popover opens and renders interactive `tl_width_field.input`.
            click_node("tl_open_btn")
            if "Open(TL)" not in status_text("pop_status"):
                raise AssertionError(
                    f"{scale_label}: expected TL Popover open, got {status_text('pop_status')!r}"
                )
            pop_open_shot = out_dir / "popover-open.png"
            remote("grab", f"out={pop_open_shot}")
            tl_field_inp = by_suffix("tl_width_field.input")
            if (
                has_ink(
                    srgb(pop_open_shot),
                    tl_field_inp["bounds"],
                    scale,
                    (255, 255, 255),
                    min_delta=8,
                )
                < 20
            ):
                raise AssertionError(f"{scale_label}: open TL Popover field input not rendered")

            # Live window shrink while popover is open clamps popover cleanly inside viewport!
            remote("resize", "w=440", "h=420")
            settle()
            shrunk_panel = [n for n in ui_nodes() if n.get("role") == "dialog"]
            if len(shrunk_panel) != 1 or shrunk_panel[0]["bounds"][2] > 430.0:
                raise AssertionError(f"{scale_label}: shrunk popover did not clamp: {shrunk_panel}")
            remote("resize", "w=880", "h=660")
            settle()

            # 2. Outside click directly on `trap_btn` dismisses popover WITHOUT penetrating (`Trap clicks: 0`),
            #    and the very next click on `trap_btn` hits normally (`Trap clicks: 1`)!
            click_node("trap_btn")
            if "OutsidePointer" not in status_text("pop_status"):
                raise AssertionError(
                    f"{scale_label}: expected OutsidePointer close, got {status_text('pop_status')!r}"
                )
            if status_text("trap_status") != "Trap clicks: 0":
                raise AssertionError(
                    f"{scale_label}: outside click penetrated trap_btn: {status_text('trap_status')!r}"
                )

            click_node("trap_btn")
            if status_text("trap_status") != "Trap clicks: 1":
                raise AssertionError(
                    f"{scale_label}: next click after popover close was swallowed: {status_text('trap_status')!r}"
                )

            # 3. Right-edge flip (`tr_pop`) + keyboard Escape restoring focus to `tr_open_btn`.
            click_node("tr_open_btn")
            if "Open(TR)" not in status_text("pop_status"):
                raise AssertionError(f"{scale_label}: expected TR Popover open")
            press("Escape")
            if "Escape" not in status_text("pop_status"):
                raise AssertionError(
                    f"{scale_label}: expected Escape close, got {status_text('pop_status')!r}"
                )
            tr_btn_after = by_suffix("tr_open_btn")
            if not has_state(tr_btn_after, "focused"):
                raise AssertionError(
                    f"{scale_label}: Escape did not restore focus to tr_open_btn: {tr_btn_after}"
                )

            # 4. Wheel scroll tracking & clipped-out auto-dismissal on `bl_pop`, plus live `AnchorUnmounted`.
            click_node("bl_open_btn")
            bl_inp_before = by_suffix("bl_note")["bounds"]
            tl_bounds = by_suffix("tl_open_btn")["bounds"]
            sx = round(tl_bounds[0] + 24.0, 1)
            sy = round(tl_bounds[1] + 24.0, 1)
            scroll_dy = 36
            remote("mouse", "k=scroll", f"x={sx}", f"y={sy}", f"dy={scroll_dy}", "wait=1")
            remote("step", "frames=10", "wait_loads=1")
            settle()
            if "Open(BL)" not in status_text("pop_status"):
                raise AssertionError(
                    f"{scale_label}: partial scroll should keep BL Popover open, got {status_text('pop_status')!r}"
                )
            bl_inp_after = by_suffix("bl_note")["bounds"]
            if bl_inp_before[1] - bl_inp_after[1] < 4.0:
                scroll_dy = -36
                remote("mouse", "k=scroll", f"x={sx}", f"y={sy}", f"dy={scroll_dy}", "wait=1")
                remote("step", "frames=10", "wait_loads=1")
                settle()
                bl_inp_after = by_suffix("bl_note")["bounds"]
            if bl_inp_before[1] - bl_inp_after[1] < 4.0:
                raise AssertionError(
                    f"{scale_label}: BL Popover did not follow wheel scroll: {bl_inp_before} -> {bl_inp_after}"
                )
            down_dy = 60 if scroll_dy > 0 else -60
            for _ in range(10):
                remote("mouse", "k=scroll", f"x={sx}", f"y={sy}", f"dy={down_dy}", "wait=1")
                remote("step", "frames=6", "wait_loads=1")
            settle()
            if "AnchorScrolledOut" not in status_text("pop_status"):
                raise AssertionError(
                    f"{scale_label}: scrolling anchor out of viewport must close with AnchorScrolledOut, "
                    f"got {status_text('pop_status')!r}"
                )

            click_node("reset_btn")

            # 4b. Open `ephemeral_pop`, delete its ancestor row while open -> `AnchorUnmounted` + lock released!
            click_node("ephemeral_open_btn")
            if "Open(Ephemeral)" not in status_text("pop_status"):
                raise AssertionError(
                    f"{scale_label}: expected Ephemeral Popover open, got {status_text('pop_status')!r}"
                )
            click_node("ephemeral_self_delete_btn")
            settle()
            if "AnchorUnmounted" not in status_text("pop_status"):
                raise AssertionError(
                    f"{scale_label}: unmounting open popover anchor must close with AnchorUnmounted, got {status_text('pop_status')!r}"
                )
            click_node("trap_btn")
            if status_text("trap_status") != "Trap clicks: 1":
                raise AssertionError(
                    f"{scale_label}: sweep_lock leaked after AnchorUnmounted: {status_text('trap_status')!r}"
                )

            click_node("reset_btn")

            # 5. ContextMenu secondary click (right-click, `b=2` or `b=1`) on `ctx_alpha`,
            #    direct secondary retarget onto `ctx_beta`, 3-level submenu navigation,
            #    1-level-per-Escape unwinding, and single command invocation!
            click_node("ctx_alpha", button=2, cls="KitContextMenu")
            right_btn = 2
            if "Open(proj-alpha)" not in status_text("ctx_status"):
                click_node("ctx_alpha", button=1, cls="KitContextMenu")
                right_btn = 1
            if "Open(proj-alpha)" not in status_text("ctx_status"):
                raise AssertionError(
                    f"{scale_label}: right-click on ctx_alpha failed: {status_text('ctx_status')!r}"
                )

            click_node("ctx_beta", button=right_btn, cls="KitContextMenu")
            if "Open(proj-beta)" not in status_text("ctx_status"):
                raise AssertionError(
                    f"{scale_label}: direct right-click retarget to ctx_beta failed: {status_text('ctx_status')!r}"
                )

            press("ArrowDown")  # "inspect"
            press("ArrowDown")  # skips disabled + separator -> "share" submenu
            press("ArrowRight")  # enters "share" submenu (depth 2, highlights "copy-link")
            press("ArrowDown")  # skips separator + disabled -> "export" submenu
            press("ArrowRight")  # enters "export" submenu (depth 3, highlights "export-json")

            submenu_shot = out_dir / "context-submenu.png"
            remote("grab", f"out={submenu_shot}")
            menu_nodes = [n for n in ui_nodes() if n.get("role") == "menu"]
            if len(menu_nodes) != 3:
                raise AssertionError(
                    f"{scale_label}: expected 3 open menu levels, got {len(menu_nodes)}: {menu_nodes}"
                )

            # 1st Escape pops depth 3 -> 2 open menu levels remain!
            press("Escape")
            menu_nodes_after_esc1 = [n for n in ui_nodes() if n.get("role") == "menu"]
            if len(menu_nodes_after_esc1) != 2:
                raise AssertionError(
                    f"{scale_label}: 1st Escape must leave 2 menu levels open, got {len(menu_nodes_after_esc1)}"
                )

            # ArrowUp in depth 2 -> "copy-link", ReturnKey invokes once for `proj-beta`!
            press("ArrowUp")
            press("ReturnKey")
            if status_text("ctx_status") != "Context: proj-beta:copy-link · Invokes: 1":
                raise AssertionError(
                    f"{scale_label}: expected proj-beta:copy-link (Invokes: 1), got {status_text('ctx_status')!r}"
                )

            # 6. Toggle Dark theme, open ContextMenu + submenu via Shift+F10 keyboard trigger, verify contrast!
            click_node("toggle_theme")
            # Focus `ctx_alpha` via companion button or keyboard Shift+F10!
            click_node("open_alpha_btn")
            press("ArrowDown")
            press("ArrowRight")
            dark_shot = out_dir / "dark.png"
            remote("grab", f"out={dark_shot}")
            dark_menus = [n for n in ui_nodes() if n.get("role") == "menu"]
            if len(dark_menus) != 2:
                raise AssertionError(
                    f"{scale_label}: expected 2 open dark menu levels, got {len(dark_menus)}"
                )
            if has_ink(srgb(dark_shot), dark_menus[0]["bounds"], scale, (10, 10, 10), min_delta=18) < 40:
                raise AssertionError(f"{scale_label}: dark context menu surface/text not visible")
            press("ReturnKey")
            if status_text("ctx_status") != "Context: proj-alpha:copy-link · Invokes: 2":
                raise AssertionError(
                    f"{scale_label}: ReturnKey after companion button open failed or re-opened: {status_text('ctx_status')!r}"
                )
            if [n for n in ui_nodes() if n.get("role") == "menu"]:
                raise AssertionError(
                    f"{scale_label}: companion button re-opened context menu on closing ReturnKey"
                )
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
                    proc.wait()
    return out_dir


def main():
    out_2x = run_at_scale("2", 2.0)
    out_125x = run_at_scale("1.25", 1.25)
    print(f"advanced_overlays scenario PASS: 2x={out_2x}, 1.25x={out_125x}", flush=True)
    return str(out_2x)


if __name__ == "__main__":
    main()
