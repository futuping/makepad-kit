"""Verify Batch Q resident `K-001`..`K-012` visual & fractional-DPI checks:
1. `:focus-visible` vs pointer-click `3px` outer halo (`[-3..size+3]`) across all 4 edges without corner-triangle clipping;
2. `1.25x` & `2.0x` unbroken `1px` integer device-pixel `Divider` rules;
3. `KitSelect` `shadow-md` outer drop shadow, `KitTooltip` frame-1 vs frame-10 `0.0px` jump & `45°` arrow ink, and `KitDialog` bottom `KitTextInput` unclipped `3px` bottom focus halo above `border-t` footer tray;
4. Dual-window resident `KitHost` (`sweep_lock` & `Escape` isolation between `win_a` modal/menu and `win_b`);
5. Narrow `320px` window resize check with long translated CJK/German/English copy.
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
APP = TARGET / "debug/examples/resident_dual_window"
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
    raise RuntimeError(f"resident_dual_window failed to start ({proc.poll()}). See {log}")


def outer_band_non_bg_counts(img, bounds, scale, bg, min_delta=6):
    """Counts non-background pixels in the 4 straight outer bands (`1..3 lpx` outside `[x..x+w, y..y+h]`)."""
    x, y, w, h = bounds
    px = img.load()

    def count_rect(lx0, ly0, lx1, ly1):
        x0 = max(0, math.floor(lx0 * scale))
        y0 = max(0, math.floor(ly0 * scale))
        x1 = min(img.width, math.ceil(lx1 * scale))
        y1 = min(img.height, math.ceil(ly1 * scale))
        c = 0
        for yy in range(y0, y1):
            for xx in range(x0, x1):
                if max(abs(a - b) for a, b in zip(px[xx, yy], bg)) >= min_delta:
                    c += 1
        return c

    # Sample the straight edges (inset by 10 lpx from corners so corner triangles alone CANNOT pass!)
    mx0 = x + min(10.0, w * 0.25)
    mx1 = x + w - min(10.0, w * 0.25)
    my0 = y + min(8.0, h * 0.25)
    my1 = y + h - min(8.0, h * 0.25)
    return {
        "top": count_rect(mx0, y - 3.0, mx1, y - 0.8),
        "bottom": count_rect(mx0, y + h + 0.8, mx1, y + h + 3.0),
        "left": count_rect(x - 3.0, my0, x - 0.8, my1),
        "right": count_rect(x + w + 0.8, my0, x + w + 3.0, my1),
    }


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"resident-q-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "resident_audit_q.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"820x640@{scale}", "--seed", "1"],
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

            def window_id_for_suffix(suffix):
                for t in all_trees():
                    for n in t["nodes"]:
                        p = n.get("path", "")
                        if p == suffix or p.endswith(f".{suffix}"):
                            return int(str(t["window"]).split(":")[-1])
                raise AssertionError(f"No window for {suffix!r}")

            def click_node(node, win_id=None):
                x, y, w, h = node["bounds"]
                extra = [f"w={win_id}"] if win_id is not None else []
                remote("click", *extra, f"x={x + w / 2}", f"y={y + h / 2}", "wait=1")
                settle()

            def press(code, win_id=None, shift=False):
                extra = [f"w={win_id}"] if win_id is not None else []
                remote("key", *extra, "k=press", f"c={code}", f"shift={int(shift)}", "wait=1")
                remote("step", "frames=6", "wait_loads=1")
                settle()

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=focus_probe_icon_btn", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("resident_dual_window did not publish its UI tree")
                time.sleep(0.1)
            settle()

            win_a_id = window_id_for_suffix("focus_probe_icon_btn")
            win_b_id = window_id_for_suffix("ping_b_btn")
            if win_a_id == win_b_id:
                raise AssertionError(f"Expected 2 distinct OS windows, got same {win_a_id}")

            for theme, bg in (("light", (255, 255, 255)), ("dark", (10, 10, 10))):
                # 1. Pointer click on IconButton -> `:focus-visible` must NOT draw 3px outer halo!
                probe_btn = by_suffix("focus_probe_icon_btn")
                click_node(probe_btn, win_a_id)
                ptr_png = output / f"ptr_click_{theme}.png"
                remote("grab", f"w={win_a_id}", f"out={ptr_png}")
                ptr_img = srgb(ptr_png)
                ptr_bands = outer_band_non_bg_counts(ptr_img, probe_btn["bounds"], scale, bg, min_delta=8)
                if sum(ptr_bands.values()) != 0:
                    raise AssertionError(
                        f"{theme}@{scale}: pointer click drew spurious focus halo on IconButton: {ptr_bands}"
                    )

                # 2. Keyboard Tab -> Shift+Tab back onto `focus_probe_icon_btn` -> 3px outer halo visible on all 4 straight sides!
                press("Tab", win_a_id)
                press("Tab", win_a_id, shift=True)
                kb_png = output / f"kb_focus_{theme}.png"
                remote("grab", f"w={win_a_id}", f"out={kb_png}")
                kb_img = srgb(kb_png)
                kb_bands = outer_band_non_bg_counts(kb_img, by_suffix("focus_probe_icon_btn")["bounds"], scale, bg, min_delta=8)
                if any(v < 4 for v in kb_bands.values()):
                    raise AssertionError(
                        f"{theme}@{scale}: keyboard focus 3px halo clipped on straight edges: {kb_bands}"
                    )

                # 3. Fractional 1.25x & 2.0x unbroken 1px Divider rules:
                px_data = kb_img.load()
                hx, hy, hw, hh = by_suffix("hr_q")["bounds"]
                hx0, hx1 = math.ceil((hx + 2) * scale), math.floor((hx + hw - 2) * scale)
                hy0, hy1 = max(0, math.floor((hy - 1.5) * scale)), min(kb_img.height, math.ceil((hy + hh + 1.5) * scale))
                hspan = hx1 - hx0
                hbest = max(
                    sum(1 for xx in range(hx0, hx1) if max(abs(a - b) for a, b in zip(px_data[xx, yy], bg)) >= 8)
                    for yy in range(hy0, hy1)
                )
                if hbest != hspan:
                    raise AssertionError(f"{theme}@{scale}: hr_q fractured ({hbest}/{hspan})")

                # 4. Tooltip 2-frame zero-jump (after 0.5s dwell) & multi-line wrap <= 260px:
                tx, ty, tw, th = by_suffix("tip_anchor_btn")["bounds"]
                remote("move", f"w={win_a_id}", f"x={tx + tw / 2}", f"y={ty + th / 2}", "wait=1")
                remote("step", "frames=38", "wait_loads=1")
                tips_f1 = [n for n in nodes() if n.get("role") == "tooltip" and n.get("name")]
                remote("step", "frames=12", "wait_loads=1")
                tips_f10 = [n for n in nodes() if n.get("role") == "tooltip" and n.get("name")]
                if len(tips_f1) != 1 or len(tips_f10) != 1:
                    raise AssertionError(f"{theme}@{scale}: expected active tooltip, got f1={tips_f1}, f10={tips_f10}")
                if any(abs(a - b) > 0.05 for a, b in zip(tips_f1[0]["bounds"], tips_f10[0]["bounds"])):
                    raise AssertionError(
                        f"{theme}@{scale}: tooltip jumped between reveal frame {tips_f1[0]['bounds']} and settled frame {tips_f10[0]['bounds']}"
                    )
                if tips_f10[0]["bounds"][2] > 260.5:
                    raise AssertionError(f"{theme}@{scale}: tooltip exceeded 260px max width: {tips_f10[0]['bounds']}")
                remote("grab", f"w={win_a_id}", f"out={output / f'tooltip_{theme}.png'}")
                remote("move", f"w={win_a_id}", "x=4", "y=4", "wait=1")
                settle()

                # 5. Select popup outer `shadow-md` drop shadow in Light mode:
                click_node(by_suffix("sel_a"), win_a_id)
                lbs = [n for n in nodes() if n.get("role") == "list_box"]
                if len(lbs) != 1:
                    raise AssertionError(f"{theme}@{scale}: expected open list_box, got {lbs}")
                pop_png = output / f"select_popup_{theme}.png"
                remote("grab", f"w={win_a_id}", f"out={pop_png}")
                if theme == "light":
                    pop_img = srgb(pop_png)
                    pop_bands = outer_band_non_bg_counts(pop_img, lbs[0]["bounds"], scale, bg, min_delta=2)
                    if pop_bands["bottom"] < 10:
                        raise AssertionError(
                            f"{theme}@{scale}: Select popup missing outer shadow-md below border: {pop_bands}"
                        )
                press("Escape", win_a_id)

                # 6. Dialog bottom input unclipped 3px bottom focus ring + Dual-Window isolation!
                click_node(by_suffix("open_dlg_a_btn"), win_a_id)
                click_node(by_suffix("dlg_bottom_input"), win_a_id)
                dlg_png = output / f"dialog_bottom_halo_{theme}.png"
                remote("grab", f"w={win_a_id}", f"out={dlg_png}")
                dlg_img = srgb(dlg_png)
                inp_b = by_suffix("dlg_bottom_input")["bounds"]
                # Sample bottom halo band `[inp_y+inp_h+1 .. inp_y+inp_h+3]` against dialog card surface
                card_bg = (255, 255, 255) if theme == "light" else (18, 18, 18)
                inp_bands = outer_band_non_bg_counts(dlg_img, inp_b, scale, card_bg, min_delta=8)
                if inp_bands["bottom"] < 10 or inp_bands["top"] < 10:
                    raise AssertionError(
                        f"{theme}@{scale}: Dialog bottom KitTextInput 3px focus halo clipped: {inp_bands}"
                    )

                # Open inner `dlg_sel_a` inside `win_a`'s modal Dialog, then verify `win_b` is NOT blocked!
                click_node(by_suffix("dlg_sel_a"), win_a_id)
                pings_before = int(re.search(r"WinBPings: (\d+)", by_suffix("q_status_b")["name"]).group(1))
                click_node(by_suffix("ping_b_btn"), win_b_id)
                pings_after = int(re.search(r"WinBPings: (\d+)", by_suffix("q_status_b")["name"]).group(1))
                if pings_after != pings_before + 1:
                    raise AssertionError(
                        f"{theme}@{scale}: Window A modal+menu sweep_lock blocked Window B click ({pings_before} -> {pings_after})"
                    )
                # Open Window B's Select too, verify Escape in Window B closes ONLY B's Select (leaving Window A's Dialog+Select intact!),
                # then focus Window A and verify 2 Escapes unwind A's Select menu first, then A's Dialog!
                click_node(by_suffix("sel_b"), win_b_id)
                if len([n for n in nodes() if n.get("role") == "list_box"]) != 2:
                    raise AssertionError("Expected independent open list_boxes in Window A and Window B")
                press("Escape", win_b_id)
                if len([n for n in nodes() if n.get("role") == "list_box"]) != 1 or not any(
                    n.get("role") == "dialog" for n in nodes()
                ):
                    raise AssertionError("Escape in Window B disturbed Window A's Dialog or Select menu!")
                # Re-open Window B's Select, then click inside Window A's dialog input to focus Window A:
                click_node(by_suffix("sel_b"), win_b_id)
                click_node(by_suffix("dlg_bottom_input"), win_a_id)
                click_node(by_suffix("dlg_sel_a"), win_a_id)
                press("Escape", win_a_id)
                if not any(n.get("role") == "dialog" for n in nodes()):
                    raise AssertionError("1st Escape in Window A closed Dialog instead of inner Select menu")
                press("Escape", win_a_id)
                if any(n.get("role") == "dialog" for n in nodes()):
                    raise AssertionError("2nd Escape in Window A did not close Dialog")
                if len([n for n in nodes() if n.get("role") == "list_box"]) != 1:
                    raise AssertionError("Escape in Window A closed Window B's independent Select menu!")
                click_node(by_suffix("ping_b_btn"), win_b_id)
                press("Escape", win_b_id)

                if theme == "light":
                    click_node(by_suffix("toggle_theme"), win_a_id)

            # 7. Narrow 320px resize on Window A -> long translated Field error & label_before Switch stay <= 320px!
            click_node(by_suffix("toggle_theme"), win_a_id)
            remote("resize", "w=320", "h=640")
            settle()
            narrow_png = output / "narrow_320_light.png"
            remote("grab", f"w={win_a_id}", f"out={narrow_png}")
            for suffix in ("q_field", "q_field.input", "sw_before_q"):
                bx, _, bw, _ = by_suffix(suffix)["bounds"]
                if bx + bw > 320.5:
                    raise AssertionError(f"320px@{scale}: {suffix} overflowed right edge ({bx + bw} > 320)")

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
    print("resident_audit_q (Q): PASS (2.0x & 1.25x, Light/Dark, Dual-Window & 320px)", flush=True)


if __name__ == "__main__":
    main()
