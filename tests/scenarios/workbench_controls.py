"""Verify v0.3 Batch B1 + B2 `workbench` controls (`K-027 KitToolbar`,
`K-028 KitTabs`, `K-029 KitSidebar`, `K-030 KitSplitPane`,
`K-031 KitCommandPalette`, `K-032 KitShortcutRecorder`, `K-033 KitBreadcrumb`)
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
APP = TARGET / "debug/examples/workbench_controls"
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
    raise RuntimeError(f"workbench_controls failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(960 * scale)
    expected_h = round(780 * scale)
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

    # K-027 Toolbar, K-028 Tabs, K-029 Sidebar, K-030 SplitPane, K-032 ShortcutRecorder, K-033 Breadcrumb
    tb = by_suffix("tb_main")
    if tb["role"] != "toolbar" or has_ink(tb["bounds"], min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: tb_main expected visible toolbar, got {tb}")

    tabs = by_suffix("tabs_main")
    if tabs["role"] != "tab_list" or tabs.get("value") != "tab-2" or has_ink(tabs["bounds"], min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: tabs_main expected tab_list=tab-2, got {tabs}")

    sb = by_suffix("sb_main")
    if sb["role"] != "navigation" or sb.get("value") != "orders" or has_ink(sb["bounds"], min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: sb_main expected navigation=orders, got {sb}")

    sp = by_suffix("sp_main")
    if sp["role"] != "splitter" or sp.get("value") != "40%":
        raise AssertionError(f"{theme}@{scale}: sp_main expected splitter=40%, got {sp}")

    bc = by_suffix("bc_main")
    if bc["role"] != "navigation" or "orders.parquet" not in (bc.get("value") or ""):
        raise AssertionError(f"{theme}@{scale}: bc_main expected 20-level breadcrumb, got {bc}")

    rec_pal = by_suffix("rec_palette")
    if rec_pal["role"] != "button" or rec_pal.get("value") != "⇧⌘P":
        raise AssertionError(f"{theme}@{scale}: rec_palette expected ⇧⌘P, got {rec_pal}")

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
    output = Path(tempfile.mkdtemp(prefix=f"workbench-b2-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "workbench_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"960x780@{scale}", "--seed", "1"],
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

            # 2. K-027 Toolbar: narrow to 1 item -> open `More actions` overflow -> Enter executes
            #    identical `CommandInvoke("data.export", "table-orders", "win-a")` -> restore width 0 duplicates!
            click_node(by_suffix("tb_narrow_sw"))
            if by_suffix("tb_status")["name"] != "TB: 1/3":
                raise AssertionError(f"Expected TB: 1/3 in narrow mode, got {by_suffix('tb_status')}")
            click_button("More actions")
            remote("grab", f"out={output / 'toolbar_overflow_light.png'}")
            press("ReturnKey")  # Highlights first enabled overflow item (`data.export`)
            if by_suffix("invoked_status")["name"] != "Invoked: data.export@win-a:table-orders (1)":
                raise AssertionError(f"Overflow invoke mismatch: {by_suffix('invoked_status')}")
            click_node(by_suffix("tb_narrow_sw"))  # Restore full width -> 0 duplicates!
            if by_suffix("tb_status")["name"] != "TB: 4/0":
                raise AssertionError(
                    f"Expected TB: 4/0 after restoring width, got tb={by_suffix('tb_status')} sw={by_suffix('tb_narrow_sw')} focus={focused_node()}"
                )

            # 3. K-033 Breadcrumb: 20-level collapsed `More breadcrumbs` -> Esc restores focus to `…`,
            #    reopen + ArrowDown + Enter navigates to exact collapsed ancestor ID!
            click_button("More breadcrumbs")
            press("Escape")
            fn = focused_node()
            if not fn or fn.get("name") != "More breadcrumbs":
                raise AssertionError(f"Breadcrumb Esc failed to return focus to ellipsis: {fn}")
            click_button("More breadcrumbs")
            press("ArrowDown")
            press("ArrowDown")
            press("ReturnKey")
            if by_suffix("bc_status")["name"] != "BC: seg-3 (true)":
                raise AssertionError(
                    f"Expected duplicate-CJK ancestor seg-3 selected, got {by_suffix('bc_status')}"
                )
            # Clicking current leaf `orders.parquet` MUST NOT reopen!
            leaf_btns = [n for n in nodes() if n["role"] == "button" and n["name"] == "orders.parquet"]
            if leaf_btns:
                raise AssertionError(f"Current breadcrumb leaf exposed as interactive button: {leaf_btns}")
            leaf_nodes = [
                n for n in nodes() if n["role"] == "static_text" and n["name"] == "orders.parquet"
            ]
            if len(leaf_nodes) != 1:
                raise AssertionError(f"Expected static_text leaf 'orders.parquet', got {leaf_nodes}")
            click_node(leaf_nodes[0])
            if by_suffix("bc_status")["name"] != "BC: seg-3 (true)":
                raise AssertionError("Current breadcrumb leaf must not be reopenable!")

            # 4. K-028 Tabs: host-rejected dirty close keeps order; allowed close of middle active `tab-2`
            #    selects right neighbor `tab-3`, then left neighbor `tab-1`, then actionable empty state!
            click_node(by_suffix("reject_dirty_sw"))
            tab2 = [n for n in nodes() if n["role"] == "tab" and n.get("value") == "tab-2"][0]
            click_node(tab2)
            press("Delete")
            if (
                by_suffix("tabs_status")["name"] != "Tab: tab-2 (3)"
                or by_suffix("reject_status")["name"] != "Reject: DirtyTabCloseRejected"
            ):
                raise AssertionError(f"Rejected dirty tab close mutated state: {by_suffix('tabs_status')}")
            click_node(by_suffix("reject_dirty_sw"))
            click_node(tab2)
            press("Delete")  # Closes middle active `tab-2` -> right neighbor `tab-3`!
            if by_suffix("tabs_status")["name"] != "Tab: tab-3 (2)":
                raise AssertionError(f"Expected right neighbor tab-3, got {by_suffix('tabs_status')}")
            press("Delete")  # Closes rightmost active `tab-3` -> left neighbor `tab-1`!
            if by_suffix("tabs_status")["name"] != "Tab: tab-1 (1)":
                raise AssertionError(f"Expected left neighbor tab-1, got {by_suffix('tabs_status')}")
            press("Delete")  # Closes last tab `tab-1` -> actionable empty state!
            if by_suffix("tabs_status")["name"] != "Tab: empty (0)":
                raise AssertionError(f"Expected empty state, got {by_suffix('tabs_status')}")
            click_button("+ New Tab")
            if by_suffix("tabs_status")["name"] != "Tab: tab-new (1)":
                raise AssertionError(f"Empty CTA failed: {by_suffix('tabs_status')}")

            # 5. K-029 Sidebar: collapse group + collapse to 48px rail + theme reload keeps `orders`
            #    and full accessible name; deletion falls back to `overview`!
            click_button("Toggle sidebar")
            if by_suffix("sb_status")["name"] != "SB: orders (true)":
                raise AssertionError(f"Sidebar rail collapse lost selection: {by_suffix('sb_status')}")
            rail_orders = [
                n for n in nodes() if n["role"] == "button" and n.get("value") == "orders"
            ]
            if len(rail_orders) != 1 or "Datasets · Orders (42)" not in rail_orders[0]["name"]:
                raise AssertionError(f"Collapsed rail item lost accessible name: {rail_orders}")
            remote("grab", f"out={output / 'sidebar_rail_light.png'}")
            press("F3")
            press("F3")
            if by_suffix("sb_status")["name"] != "SB: orders (true)":
                raise AssertionError("Theme reload lost collapsed sidebar selection")
            click_button("Toggle sidebar")
            click_button("Delete SB sel")
            if by_suffix("sb_status")["name"] != "SB: overview (false)":
                raise AssertionError(f"Sidebar deletion fallback failed: {by_suffix('sb_status')}")

            # 6. K-030 SplitPane: tight mins prioritize primary pane; restoring mins has 0px drift;
            #    keyboard arrow commits once and Enter resets to default!
            click_node(by_suffix("sp_tight_sw"))
            if "400/200" not in by_suffix("sp_status")["name"]:
                raise AssertionError(
                    f"Expected primary pane prioritized to 400/200, got {by_suffix('sp_status')}"
                )
            click_node(by_suffix("sp_tight_sw"))
            if "0.40 (240/360) c=0" not in by_suffix("sp_status")["name"]:
                raise AssertionError(f"SplitPane ratio drifted after tight clamp: {by_suffix('sp_status')}")
            click_node(by_suffix("sp_main"))
            press("ArrowRight")
            if "0.45" not in by_suffix("sp_status")["name"] or "c=1" not in by_suffix("sp_status")["name"]:
                raise AssertionError(f"SplitPane keyboard resize failed: {by_suffix('sp_status')}")
            press("ReturnKey")
            if "0.40" not in by_suffix("sp_status")["name"] or "c=2" not in by_suffix("sp_status")["name"]:
                raise AssertionError(f"SplitPane Enter reset failed: {by_suffix('sp_status')}")

            # 7. B1 regression inside combined fixture: CommandPalette CJK, disabled guard, dual-window ⌘S,
            #    TextEditor yield, and ShortcutRecorder conflict gate (`WinASaves` untouched)!
            click_button("Reset")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Programmatic reset leaked echo: {by_suffix('echo_status')}")

            click_button("Open win-a")
            type_text("导出")
            press("ReturnKey")
            if by_suffix("invoked_status")["name"] != "Invoked: data.export@win-a:table-orders (1)":
                raise AssertionError(f"Palette CJK invoke failed: {by_suffix('invoked_status')}")
            if is_palette_visible():
                raise AssertionError("Palette failed to close after command execution")

            press("KeyP", shift=True, primary=True)
            press("F2")  # Disable `file.save` while highlighted
            press("ReturnKey")
            if by_suffix("reject_status")["name"] != "Reject: Disabled(file.save)" or not is_palette_visible():
                raise AssertionError("Disabled highlighted command guard failed")
            press("Escape")
            press("F2")

            press("KeyS", primary=True)
            click_node(by_suffix("ctx_sw"))
            press("KeyS", primary=True)
            click_node(by_suffix("ctx_sw"))
            if (
                by_suffix("win_a_status")["name"] != "WinASaves: 1"
                or by_suffix("win_b_status")["name"] != "WinBSaves: 1"
            ):
                raise AssertionError("Dual-window shortcut target isolation failed")

            click_node(by_suffix("inline_editor"))
            press("KeyA", primary=True)
            if by_suffix("reject_status")["name"] != "Reject: YieldedToTextEditor":
                raise AssertionError(f"Expected YieldedToTextEditor, got {by_suffix('reject_status')}")

            click_node(by_suffix("rec_export"))
            press("KeyS", primary=True)
            if by_suffix("win_a_status")["name"] != "WinASaves: 1":
                raise AssertionError("Recording ⌘S fired Save!")
            press("Escape")
            if by_suffix("rec_export").get("value") != "⇧⌘E":
                raise AssertionError("Conflict cancel lost original shortcut")

            # Verify no disabled control ever receives focus across 18 Tab & Shift+Tab steps!
            click_button("Reset")
            for _ in range(18):
                press("Tab")
                fn = focused_node()
                if fn and has_state(fn, "disabled"):
                    raise AssertionError(f"Disabled control focused during Tab: {fn}")
            for _ in range(18):
                press("Tab", shift=True)
                fn = focused_node()
                if fn and has_state(fn, "disabled"):
                    raise AssertionError(f"Disabled control focused during Shift+Tab: {fn}")

        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
    log_text = log.read_text(errors="replace")
    if "\n[E] " in log_text or log_text.startswith("[E] "):
        raise AssertionError(f"Runtime script/log error in workbench_controls ({scale}x):\n{log_text}")
    return output


def main():
    out2 = None
    for scale in (2.0, 1.25):
        res = run_scale(scale)
        if scale == 2.0:
            out2 = res
    print("workbench_controls (B1 + B2): PASS (2.0x & 1.25x)", flush=True)
    return out2


if __name__ == "__main__":
    main()
