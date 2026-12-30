"""Verify v0.5 Batch D1 `adaptive` controls (`K-049 KitDrawer` & `K-050 KitNavigationStack`)
in the standalone `kit-only` consumer (`--features adaptive` solo!) across Light/Dark themes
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
APP = TARGET / "debug/examples/adaptive_controls"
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
    raise RuntimeError(f"adaptive_controls failed to start, exit code {proc.poll()}. See {log}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"adaptive-d1-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "adaptive_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1140x740@{scale}", "--seed", "1"],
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
                    remote("ui", "wait", "q=path=nav_stack", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("adaptive_controls did not publish its UI tree")
                time.sleep(0.1)
            settle()

            # 1. Initial Wide Docked Drawer (`mode=Docked`, `lock=false`, `global_lock=false`) + R812 List:
            d0 = by_suffix("drawer_status")["name"]
            if "open=true mode=Docked" not in d0 or "lock=false global_lock=false" not in d0:
                raise AssertionError(f"Unexpected initial wide docked drawer status: {d0!r}")
            n0 = by_suffix("nav_status")["name"]
            if "route=list depth=1 sel=R812" not in n0:
                raise AssertionError(f"Unexpected initial nav_stack status: {n0!r}")

            # 2. Edit live draft & scroll inner body to 92px, then switch Wide (1280) -> Bottom -> Narrow (390 Modal):
            click_node(by_suffix("drawer_draft"))
            remote("text", "t=_Edited", "wait=1")
            settle()
            click_button("Scroll Body 92")
            click_button("Side Bottom")
            click_button("Narrow 390px")

            d_narrow = by_suffix("drawer_status")["name"]
            if (
                "open=true mode=Modal side=Bottom lock=true global_lock=true" not in d_narrow
                or "scroll=92" not in d_narrow
                or "draft=草稿 Draft R812_Edited" not in d_narrow
            ):
                raise AssertionError(f"Narrow modal transition lost draft/scroll/lock: {d_narrow!r}")

            # 3. Inner scroll NOT at top edge (`scroll=92 > 0`) MUST block body swipe-close!
            #    Use `close_btn` (in the non-scrolling drawer header!) to locate the visible body area:
            close_box = by_suffix("close_btn")["bounds"]
            dx0 = close_box[0] - 140.0
            dy0 = close_box[1] + 72.0
            drag_pointer((dx0, dy0), (dx0, min(732.0, dy0 + 96.0)), steps=8)
            d_after_blocked_swipe = by_suffix("drawer_status")["name"]
            if "open=true mode=Modal" not in d_after_blocked_swipe:
                raise AssertionError(
                    f"Downward drag while inner scroll=92 falsely swipe-closed drawer: {d_after_blocked_swipe!r}"
                )

            # Resize viewport back to Wide 1280px (`F7` resize while modal scrim is active!)
            # -> scrim lock drops to 0, draft & scroll stay intact!
            remote("key", "k=press", "c=F7", "wait=1")
            settle()
            d_wide2 = by_suffix("drawer_status")["name"]
            if (
                "open=true mode=Docked" not in d_wide2
                or "lock=false global_lock=false" not in d_wide2
                or "scroll=92" not in d_wide2
                or "draft=草稿 Draft R812_Edited" not in d_wide2
            ):
                raise AssertionError(f"Return to Wide Docked leaked lock or lost draft: {d_wide2!r}")

            # 4. K-050 NavigationStack: `R812 -> Detail -> Edit -> Back x 2` restores exact `R812` scroll & selection!
            r812_scroll_str = re.search(r"scroll=(\d+)", by_suffix("nav_status")["name"]).group(1)
            click_button("Push Detail")
            click_button("Edit Selected ->")
            if "route=edit depth=3" not in by_suffix("nav_status")["name"]:
                raise AssertionError(f"Failed to push edit: {by_suffix('nav_status')['name']!r}")

            # Open modal drawer on top of `edit` (`depth=3`) and verify layered Escape unwinds:
            # 1st Escape -> closes modal drawer (focus restored, `depth` stays 3!)
            # 2nd Escape -> pops `edit -> detail` (`depth=2`)
            # 3rd Escape -> pops `detail -> list` (`depth=1`, exact `R812` restored!)
            click_button("Narrow 390px")
            if "mode=Modal" not in by_suffix("drawer_status")["name"]:
                raise AssertionError("Expected modal drawer before layered Escape")

            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            if "open=false" not in by_suffix("drawer_status")["name"]:
                raise AssertionError("1st Escape failed to close modal drawer")
            if "depth=3" not in by_suffix("nav_status")["name"]:
                raise AssertionError("1st Escape double-popped navigation_stack behind modal drawer!")

            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            if "route=detail depth=2" not in by_suffix("nav_status")["name"]:
                raise AssertionError(f"2nd Escape failed to pop edit->detail: {by_suffix('nav_status')['name']!r}")

            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            n_restored = by_suffix("nav_status")["name"]
            if (
                f"route=list depth=1 sel=R812 scroll={r812_scroll_str} fallback=false"
                not in n_restored
            ):
                raise AssertionError(f"3rd Escape failed to restore R812 scroll/selection: {n_restored!r}")

            # 5. Delete `R812` while inside `Detail`, then pop -> selects surviving neighbor `R813`!
            click_button("Push Detail")
            click_button("Delete R812")
            click_node(by_suffix("nav_stack.back_btn"))
            n_del = by_suffix("nav_status")["name"]
            if "route=list depth=1 sel=R813" not in n_del or "fallback=true" not in n_del:
                raise AssertionError(f"Deleted R812 neighbor fallback failed: {n_del!r}")

            # 6. Deep-link `edit(id=R500)` with missing `list` & `detail` parents -> recovers `depth=3`:
            click_button("Deep-Link R500")
            n_dl = by_suffix("nav_status")["name"]
            if "route=edit depth=3" not in n_dl or "deeplink=list+detail" not in n_dl:
                raise AssertionError(f"Deep-link missing-parent recovery failed: {n_dl!r}")

            # 7. Restore clean visual state, verify `Echoes: 0`, and capture Light & Dark screenshots:
            click_button("Restore All")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Expected Echoes: 0, got {by_suffix('echo_status')['name']!r}")

            light_png = output / "light.png"
            remote("grab", f"out={light_png}")
            img_l = srgb(light_png)
            if all(hi - lo < 24 for lo, hi in img_l.getextrema()):
                raise AssertionError("Light adaptive_controls screenshot rendered blank")

            click_button("Toggle theme")
            settle()
            dark_png = output / "dark.png"
            remote("grab", f"out={dark_png}")
            img_d = srgb(dark_png)
            if all(hi - lo < 24 for lo, hi in img_d.getextrema()):
                raise AssertionError("Dark adaptive_controls screenshot rendered blank")

            remote("quit")
            proc.wait(timeout=10)
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                proc.wait(timeout=5)

    raw_log = log.read_text(errors="replace")
    if "panicked at" in raw_log:
        raise AssertionError(f"Panic detected in adaptive_controls.log:\n{raw_log[:1200]}")
    return output


def main():
    out = [run_scale(2.0), run_scale(1.25)]
    print("adaptive_controls (D1): PASS (2.0x & 1.25x)", flush=True)
    return out


if __name__ == "__main__":
    main()
