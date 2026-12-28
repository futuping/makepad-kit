"""Verify v0.1 Batch D (`KitHost`, `K-010 Select`, `K-011 Tooltip`, `K-012 Dialog`)
in the standalone `kit-only` consumer across Light/Dark themes and 200% / 125% scales.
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
APP = TARGET / "debug/examples/overlays"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))

EXPECTED_PAGE_TAB_STOPS = {
    "Top anchor",
    "Toggle theme",
    "Hide target",
    "Ephemeral target",
    "Right anchor",
    "Primary region",
    "Reorder options",
    "Channel",
    "Underneath trap",
    "Open dialog",
    "Bottom anchor",
}

EXPECTED_DIALOG_TAB_STOPS = {
    "Dialog environment",
    "Rollout note",
    "Cancel",
    "Save dialog",
    "Close dialog",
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
    raise RuntimeError(f"Overlays fixture failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(780 * scale)
    expected_h = round(560 * scale)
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

    region = by_suffix("region_select")
    compact = by_suffix("compact_select")
    disabled = by_suffix("disabled_select")

    if region["role"] != "combo_box" or abs(region["bounds"][3] - 32.0) > 0.05:
        raise AssertionError(f"{theme}@{scale}: invalid region_select geometry/role: {region}")
    if region.get("value") != "US East" or not has_state(region, "collapsed"):
        raise AssertionError(f"{theme}@{scale}: unexpected region_select value/state: {region}")
    if compact["role"] != "combo_box" or abs(compact["bounds"][3] - 28.0) > 0.05:
        raise AssertionError(f"{theme}@{scale}: invalid compact_select geometry/role: {compact}")
    if not has_state(disabled, "disabled"):
        raise AssertionError(f"{theme}@{scale}: disabled_select missing disabled state: {disabled}")

    for name, node in (("region_select", region), ("compact_select", compact)):
        if has_ink(node["bounds"]) < 20:
            raise AssertionError(f"{theme}@{scale}: {name} rendered blank")

    # Closed dialog and its inner controls must not leak into the visible semantic tree.
    if any(n.get("role") == "dialog" for n in nodes):
        raise AssertionError(f"{theme}@{scale}: closed KitDialog leaked into semantic tree")
    if any(
        n.get("role") in ("list_box", "option")
        or (n.get("role") == "tooltip" and n.get("name"))
        for n in nodes
    ):
        raise AssertionError(f"{theme}@{scale}: idle KitHost leaked popup/tooltip parts: {nodes}")


def run_at_scale(scale_label, scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix=f"overlays-{scale_label}-", dir=artifacts))
    print(f"Artifacts: {output}", flush=True)
    geometry = f"780x560@{scale_label}"
    log = output / "overlays.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", geometry, "--seed", "1"],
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
                    [REMOTE, "app", socket, *args],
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
                raise RuntimeError(f"Overlays fixture did not settle: {st}")

            def nodes():
                tree = remote("ui", "json=1")
                (output / "last.json").write_text(
                    json.dumps(tree, ensure_ascii=False, indent=2)
                )
                return [n for t in tree["trees"] for n in t["nodes"]]

            def by_suffix(suffix):
                cur = nodes()
                hits = [
                    n
                    for n in cur
                    if n.get("path", "") == suffix or n.get("path", "").endswith(f".{suffix}")
                ]
                if len(hits) != 1:
                    raise AssertionError(
                        f"Expected one node ending {suffix!r}, got {len(hits)}: {hits}"
                    )
                return hits[0]

            def button(name):
                hits = [n for n in nodes() if n["role"] == "button" and n.get("name") == name]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one button {name!r}, got {len(hits)}: {hits}")
                return hits[0]

            def option_node(label):
                hits = [n for n in nodes() if n["role"] == "option" and n.get("name") == label]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one option {label!r}, got {len(hits)}: {hits}")
                return hits[0]

            def tooltips():
                return [
                    n for n in nodes() if n["role"] == "tooltip" and bool(n.get("name"))
                ]

            def dialogs():
                return [n for n in nodes() if n["role"] == "dialog"]

            def listboxes():
                return [n for n in nodes() if n["role"] == "list_box"]

            def click_xy(x, y):
                remote("click", f"x={x}", f"y={y}", "wait=1")
                remote("step", "frames=8", "wait_loads=1")
                settle()

            def click_node(node):
                x, y, w, h = node["bounds"]
                click_xy(x + w / 2, y + h / 2)

            def click_button(name):
                click_node(button(name))

            def move_to(x, y):
                remote("move", f"x={x}", f"y={y}", "wait=1")
                remote("step", "frames=8", "wait_loads=1")
                settle()

            def hover_node(node):
                x, y, w, h = node["bounds"]
                move_to(x + w / 2, y + h / 2)

            def press(code, shift=False):
                remote(
                    "key",
                    "k=press",
                    f"c={code}",
                    f"shift={int(shift)}",
                    "wait=1",
                )
                remote("step", "frames=8", "wait_loads=1")
                settle()

            def focused_name():
                focused = [n for n in nodes() if has_state(n, "focused")]
                if len(focused) > 1:
                    raise AssertionError(f"Multiple focused nodes: {focused}")
                if focused and has_state(focused[0], "disabled"):
                    raise AssertionError(f"Disabled node received focus: {focused[0]}")
                return focused[0]["name"] if focused else None

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=region_select", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("Overlays fixture did not publish its UI tree")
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

            # Move pointer to neutral blank area before interactive tests.
            move_to(400, 360)

            # 1. Disabled KitSelect rejects click and never opens or focuses.
            click_node(by_suffix("disabled_select"))
            if focused_name() == "Archived tier" or listboxes():
                raise AssertionError("Disabled KitSelect must not focus or open a menu")

            # 2. KitSelect: open popup, reject disabled option commit, commit enabled option,
            #    preserve selected ID across option reordering, and cancel cleanly on Escape.
            click_node(by_suffix("region_select"))
            if not has_state(by_suffix("region_select"), "expanded") or len(listboxes()) != 1:
                raise AssertionError("Clicking region_select did not open single ListBox in KitHost")
            remote("grab", f"out={output / 'select-open.png'}")

            gov_opt = option_node("GovCloud (Unsupported)")
            if not has_state(gov_opt, "disabled"):
                raise AssertionError(f"Expected disabled state on unsupported option: {gov_opt}")
            click_node(gov_opt)
            if len(listboxes()) != 1 or by_suffix("region_status")["name"] != "Region: us-east":
                raise AssertionError(
                    "Clicking disabled option must leave menu open and selection unchanged"
                )

            click_node(option_node("EU Central"))
            if listboxes() or not has_state(by_suffix("region_select"), "collapsed"):
                raise AssertionError("Selecting enabled option did not close menu")
            if (
                by_suffix("region_select").get("value") != "EU Central"
                or by_suffix("region_status")["name"] != "Region: eu-central"
            ):
                raise AssertionError(
                    f"Enabled option commit failed: {by_suffix('region_select')} / {by_suffix('region_status')}"
                )

            # Reorder options (reverse + insert leading South America): selected ID stays eu-central!
            click_button("Reorder options")
            if by_suffix("order_status")["name"] != "Order: Reordered":
                raise AssertionError("Expected Reorder options to flip order status")
            if (
                by_suffix("region_select").get("value") != "EU Central"
                or by_suffix("region_status")["name"] != "Region: eu-central"
            ):
                raise AssertionError(
                    f"Option reordering corrupted selected ID: {by_suffix('region_select')}"
                )

            # Re-open, navigate with ArrowDown, then press Escape: cancels without mutating ID and returns focus.
            click_node(by_suffix("region_select"))
            if len(listboxes()) != 1:
                raise AssertionError("Failed to re-open region_select after reorder")
            # Verify reordered option list starts with South America at pos 1.
            sa_opt = option_node("South America")
            if sa_opt["bounds"][1] >= option_node("EU Central")["bounds"][1]:
                raise AssertionError("Expected South America above EU Central after reorder")
            press("ArrowDown")
            press("Escape")
            if listboxes():
                raise AssertionError("Escape did not close KitSelect popup menu")
            if (
                by_suffix("region_select").get("value") != "EU Central"
                or by_suffix("region_status")["name"] != "Region: eu-central"
            ):
                raise AssertionError("Escape mutated KitSelect value")
            if focused_name() != "Primary region":
                raise AssertionError(
                    f"Escape did not restore focus to KitSelect trigger: focused={focused_name()!r}"
                )

            # 3. KitTooltip: edge flipping (Top->Bottom, Right->Left, Bottom->Top), hover + focus,
            #    preserving anchor a11y_name, and immediate dismissal when anchor disappears.
            top_btn = button("Top anchor")
            hover_node(top_btn)
            active_tips = tooltips()
            if len(active_tips) != 1 or active_tips[0]["name"] != "Pinned near top edge":
                raise AssertionError(f"Hovering Top anchor did not reveal single tooltip: {active_tips}")
            tx, ty, tw, th = active_tips[0]["bounds"]
            ax, ay, aw, ah = top_btn["bounds"]
            if ty < ay + ah - 0.5:
                raise AssertionError(
                    f"Top-edge tooltip did not flip below anchor: tip={active_tips[0]['bounds']}, anchor={top_btn['bounds']}"
                )
            remote("grab", f"out={output / 'tooltip-top-flipped.png'}")

            right_btn = button("Right anchor")
            hover_node(right_btn)
            active_tips = tooltips()
            if len(active_tips) != 1 or active_tips[0]["name"] != "Pinned near right window edge":
                raise AssertionError(f"Hovering Right anchor did not reveal tooltip: {active_tips}")
            if button("Right anchor")["name"] != "Right anchor":
                raise AssertionError("Tooltip overwrote IconButton a11y_name")
            rx, ry, rw, rh = right_btn["bounds"]
            btx, bty, btw, bth = active_tips[0]["bounds"]
            if btx + btw > rx + 0.5 or btx < 3.5 or btx + btw > 776.5:
                raise AssertionError(
                    f"Right-edge tooltip did not flip/clamp left of anchor: tip={active_tips[0]['bounds']}, anchor={right_btn['bounds']}"
                )

            # Clear hover, then navigate by keyboard onto Bottom anchor to test focus reveal + Bottom->Top flip.
            move_to(400, 360)
            if tooltips():
                raise AssertionError(f"Moving off anchor left stale tooltip: {tooltips()}")

            click_button("Open dialog")
            press("Escape")
            if focused_name() != "Open dialog":
                raise AssertionError(f"Expected focus on Open dialog, got {focused_name()!r}")
            press("Tab")
            if focused_name() != "Bottom anchor":
                raise AssertionError(f"Expected Tab to reach Bottom anchor, got {focused_name()!r}")
            active_tips = tooltips()
            if len(active_tips) != 1 or active_tips[0]["name"] != "Pinned near bottom edge":
                raise AssertionError(
                    f"Keyboard focus on Bottom anchor did not reveal tooltip: {active_tips}"
                )
            bot_anchor = button("Bottom anchor")["bounds"]
            bot_tip = active_tips[0]["bounds"]
            if bot_tip[1] + bot_tip[3] > bot_anchor[1] + 0.5:
                raise AssertionError(
                    f"Bottom-edge tooltip did not flip above anchor: tip={bot_tip}, anchor={bot_anchor}"
                )

            # Tab forward to Ephemeral target -> tooltip appears via keyboard focus -> F4 hides anchor -> tooltip vanishes!
            for _ in range(5):
                press("Tab")
                if focused_name() == "Ephemeral target":
                    break
            if focused_name() != "Ephemeral target":
                raise AssertionError(f"Failed to focus Ephemeral target: {focused_name()!r}")
            if [t["name"] for t in tooltips()] != ["Ephemeral anchor tip"]:
                raise AssertionError(f"Expected Ephemeral anchor tip on focus, got {tooltips()}")
            press("F4")
            if tooltips():
                raise AssertionError(
                    f"Tooltip remained visible after its anchor disappeared: {tooltips()}"
                )
            # Restore Ephemeral target so the full page Tab ring can verify all 11 stops.
            press("F4")

            # 4. KitDialog + inner KitSelect + KitHost:
            #    - Modal Tab & Shift+Tab trap (never escapes to background, skips disabled inner button)
            #    - Escape #1 closes inner Select menu & returns focus to Select inside Dialog
            #    - Escape #2 closes Dialog & returns focus to Open dialog trigger
            #    - Backdrop click directly over Underneath trap closes Dialog with 0 click-through!
            under_bounds = button("Underneath trap")["bounds"]
            click_button("Open dialog")
            active_dialogs = dialogs()
            if len(active_dialogs) != 1 or not has_state(active_dialogs[0], "modal"):
                raise AssertionError(f"Expected one modal dialog node, got {active_dialogs}")
            if focused_name() != "Dialog environment":
                raise AssertionError(
                    f"Opening dialog did not focus first inner control: {focused_name()!r}"
                )
            remote("grab", f"out={output / 'dialog-open.png'}")

            # Verify modal Tab & Shift+Tab cycle stays strictly inside EXPECTED_DIALOG_TAB_STOPS.
            for reverse in (False, True):
                seen = set()
                order = []
                for _ in range(len(EXPECTED_DIALOG_TAB_STOPS) + 2):
                    press("Tab", shift=reverse)
                    cur = focused_name()
                    if cur is None:
                        raise AssertionError(f"Modal Tab lost focus after {order}")
                    if cur not in EXPECTED_DIALOG_TAB_STOPS:
                        raise AssertionError(
                            f"Modal Tab escaped trap or hit disabled button ({cur!r}): {order}"
                        )
                    if cur in seen:
                        raise AssertionError(f"Modal Tab repeated {cur!r} early: {order}")
                    seen.add(cur)
                    order.append(cur)
                    if cur == "Dialog environment":
                        break
                if seen != EXPECTED_DIALOG_TAB_STOPS:
                    raise AssertionError(
                        f"Modal Tab missed dialog stops (diff={seen ^ EXPECTED_DIALOG_TAB_STOPS}): {order}"
                    )
                if not reverse:
                    dlg_forward = order
                elif order != list(reversed(dlg_forward[:-1])) + ["Dialog environment"]:
                    raise AssertionError(
                        f"Modal Shift+Tab did not reverse forward order: {order} vs {dlg_forward}"
                    )

            # Open inner KitSelect inside the open KitDialog.
            press("Space")
            if len(listboxes()) != 1 or len(dialogs()) != 1:
                raise AssertionError("Inner KitSelect menu did not open inside KitDialog")
            remote("grab", f"out={output / 'dialog-select-open.png'}")

            # Disabled option inside Dialog's Select also cannot commit.
            click_node(option_node("Legacy (Unsupported)"))
            if len(listboxes()) != 1 or by_suffix("dlg_env_select").get("value") != "Staging":
                raise AssertionError("Disabled option inside Dialog Select must not commit")

            # Escape #1: closes ONLY the inner Select menu; Dialog stays open and focus returns to Dialog environment.
            press("Escape")
            if listboxes():
                raise AssertionError("First Escape inside Dialog Select menu did not close menu")
            if len(dialogs()) != 1 or by_suffix("dialog_status")["name"] != "Dialog: Open":
                raise AssertionError("First Escape closed KitDialog instead of only the Select menu")
            if focused_name() != "Dialog environment":
                raise AssertionError(
                    f"First Escape did not return focus to Dialog Select: {focused_name()!r}"
                )

            # Escape #2: closes KitDialog and restores focus to Open dialog button.
            press("Escape")
            if dialogs() or by_suffix("dialog_status")["name"] != "Dialog: Dismissed":
                raise AssertionError("Second Escape did not dismiss KitDialog")
            if focused_name() != "Open dialog":
                raise AssertionError(
                    f"Second Escape did not return focus to Open dialog trigger: {focused_name()!r}"
                )

            # Re-open KitDialog and click backdrop directly over Underneath trap's center!
            # Underneath trap sits at x ~ [20..150], outside the centered 420px card x ~ [180..600].
            click_button("Open dialog")
            if len(dialogs()) != 1:
                raise AssertionError("Failed to re-open KitDialog for backdrop test")
            card_x = dialogs()[0]["bounds"][0]
            ux, uy, uw, uh = under_bounds
            trap_x = ux + 24.0
            trap_y = uy + uh / 2.0
            if trap_x >= card_x - 4.0 and card_x > 0:
                trap_x = 40.0
            click_xy(trap_x, trap_y)
            if dialogs() or by_suffix("dialog_status")["name"] != "Dialog: Dismissed":
                raise AssertionError(
                    f"Backdrop click at ({trap_x}, {trap_y}) did not dismiss KitDialog"
                )
            if by_suffix("trap_status")["name"] != "Trap clicks: 0":
                raise AssertionError(
                    f"Backdrop close leaked click-through to Underneath trap: {by_suffix('trap_status')}"
                )

            # 5. Full forward & reverse Tab ring on the background page (with Dialog closed)
            #    must visit all 11 enabled controls and skip disabled_select.
            move_to(400, 360)
            click_button("Top anchor")
            for reverse in (False, True):
                seen = set()
                order = []
                for _ in range(len(EXPECTED_PAGE_TAB_STOPS) + 2):
                    press("Tab", shift=reverse)
                    cur = focused_name()
                    if cur is None:
                        raise AssertionError(f"Page Tab lost focus after {order}")
                    if cur in seen:
                        raise AssertionError(f"Page Tab loop repeated {cur}: {order}")
                    seen.add(cur)
                    order.append(cur)
                    if cur == "Top anchor":
                        break
                if seen != EXPECTED_PAGE_TAB_STOPS:
                    raise AssertionError(
                        f"Unexpected page Tab stops (diff={seen ^ EXPECTED_PAGE_TAB_STOPS}): {order}"
                    )
                if not reverse:
                    page_forward = order
                elif order != list(reversed(page_forward[:-1])) + ["Top anchor"]:
                    raise AssertionError(
                        f"Page Shift+Tab did not reverse forward order: {order}"
                    )
        finally:
            try:
                if socket and proc.poll() is None:
                    subprocess.run(
                        [REMOTE, "app", socket, "quit"], timeout=5, capture_output=True
                    )
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait(timeout=5)

    log_text = log.read_text(errors="replace")
    if any(
        line.startswith("[E]") or "panicked at" in line or '"level":"error"' in line
        for line in log_text.splitlines()
    ):
        raise AssertionError(f"Makepad logged a runtime or shader error in {log}")
    print(
        f"PASS: overlays consumer ({geometry}) verified KitHost, Select reorder/disabled/Esc, "
        f"Tooltip edge-flip/focus/anchor-hide, and Dialog Tab-trap/2-step-Esc/zero-click-through"
    )
    return output


def main():
    out_2x = run_at_scale("2", 2.0)
    run_at_scale("1.25", 1.25)
    return out_2x


if __name__ == "__main__":
    main()
