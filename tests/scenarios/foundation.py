"""Verify v0.1 Batch A (`Label`, `Icon`, `Divider`, `IconButton`) in the
standalone `kit-only` consumer across Light/Dark themes and 200% / 125% scales.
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
APP = TARGET / "debug/examples/foundation"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))

EXPECTED_ENABLED_BUTTONS = (
    "Toggle theme",
    "Create item",
    "Copy item",
    "Open settings",
    "Close panel",
    "Delete item",
    "Add tag",
    "Confirm edit",
    "More info",
    "Search workspace",
)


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
    raise RuntimeError(f"Foundation fixture failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(760 * scale)
    expected_h = round(560 * scale)
    if img.size != (expected_w, expected_h):
        raise AssertionError(f"{theme}@{scale}: expected {expected_w}x{expected_h}, got {img.size}")
    pixels = img.load()
    bg = (255, 255, 255) if theme == "light" else (10, 10, 10)

    def by_tail(tail):
        hits = [n for n in nodes if n.get("path", "").split(".")[-1] == tail]
        if len(hits) != 1:
            raise AssertionError(f"{theme}@{scale}: expected one path ending {tail!r}, got {len(hits)}")
        return hits[0]

    def has_ink(bounds, min_delta=12):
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

    # 1. K-001 Label: EN, ZH, mixed and empty share identical top origin and line-box height.
    baseline_tails = ("base_en", "base_zh", "base_mix", "base_empty")
    tops = []
    heights = []
    for tail in baseline_tails:
        node = by_tail(tail)
        if node["role"] != "static_text":
            raise AssertionError(f"{tail} must be static_text, got {node['role']}")
        tops.append(node["bounds"][1])
        heights.append(node["bounds"][3])
    if max(tops) - min(tops) > 0.02:
        raise AssertionError(f"{theme}@{scale}: top drift across EN/ZH/mixed/empty: {tops}")
    if max(heights) - min(heights) > 0.02 or min(heights) < 12.0:
        raise AssertionError(f"{theme}@{scale}: line-box height drift across EN/ZH/mixed/empty: {heights}")
    if has_ink(by_tail("base_zh")["bounds"]) < 10:
        raise AssertionError(f"{theme}@{scale}: CJK label glyphs did not render visible ink")

    # 2. K-001 Label: single-line ellipsis truncates box width while preserving full accessible name & text.
    full_zh = "中文长标题在受限宽度容器内单行省略但无障碍语义树仍保留完整原文说明"
    full_en = "Long helper description truncated visually while preserving full accessible content"
    for tail, full_text, max_w in (
        ("ellipsis_zh", full_zh, 220.5),
        ("ellipsis_en", full_en, 240.5),
    ):
        node = by_tail(tail)
        if node["name"] != full_text or node.get("text") != full_text:
            raise AssertionError(f"{tail}: full accessible text lost after truncation: {node}")
        if node["bounds"][2] > max_w or node["bounds"][2] < 80:
            raise AssertionError(f"{tail}: unexpected truncated bounds {node['bounds']}")

    # 3. K-002 Icon: decorative icons are pruned (zero extra a11y nodes/focus);
    #    named and missing-fallback icons keep non-collapsed bounds and visible pixels.
    images = [n for n in nodes if n["role"] == "image"]
    image_names = {n["name"] for n in images}
    if image_names != {"Sync verified", "Missing glyph"}:
        raise AssertionError(
            f"{theme}@{scale}: decorative icons leaked or named icons missing: {images}"
        )
    for node in images:
        if has_state(node, "focusable"):
            raise AssertionError(f"Icon must not be focusable: {node}")
    for hidden_tail in (
        "decorative_icon",
        "icon_xs",
        "icon_sm",
        "icon_md",
        "icon_lg",
        "icon_muted",
        "icon_missing_hidden",
    ):
        if any(n.get("path", "").split(".")[-1] == hidden_tail for n in nodes):
            raise AssertionError(f"Decorative icon {hidden_tail} should be hidden from a11y tree")

    named_icon = by_tail("icon_named")
    if any(abs(d - 16.0) > 0.05 for d in named_icon["bounds"][2:]):
        raise AssertionError(f"Expected 16x16 named icon, got {named_icon['bounds']}")
    if has_ink(named_icon["bounds"]) < 6:
        raise AssertionError(f"{theme}@{scale}: bundled Lucide SVG did not render visible pixels")

    missing_icon = by_tail("icon_missing_named")
    if any(abs(d - 20.0) > 0.05 for d in missing_icon["bounds"][2:]):
        raise AssertionError(f"Missing icon collapsed instead of 20x20: {missing_icon['bounds']}")
    if has_ink(missing_icon["bounds"]) < 10:
        raise AssertionError(f"{theme}@{scale}: missing icon placeholder did not render visible pixels")

    # 4. K-003 Divider: role="separator" and unbroken hairline across horizontal & vertical axes,
    #    including at 125% fractional scaling.
    for hr_tail in ("top_hr", "bottom_hr"):
        hr = by_tail(hr_tail)
        if hr["role"] != "separator" or has_state(hr, "focusable"):
            raise AssertionError(f"Invalid horizontal divider semantics: {hr}")
        x, y, w, h = hr["bounds"]
        x0 = math.ceil((x + 2.0) * scale)
        x1 = math.floor((x + w - 2.0) * scale)
        y0 = max(0, math.floor((y - 1.5) * scale))
        y1 = min(img.height, math.ceil((y + h + 1.5) * scale))
        span = x1 - x0
        if span < 50:
            raise AssertionError(f"{hr_tail}: horizontal span too short ({span}px)")
        best_row = max(
            sum(
                1
                for px in range(x0, x1)
                if max(abs(c - b) for c, b in zip(pixels[px, py], bg)) >= 8
            )
            for py in range(y0, y1)
        )
        if best_row != span:
            raise AssertionError(
                f"{theme}@{scale}: {hr_tail} fractured ({best_row}/{span} continuous pixels)"
            )

    labelled = by_tail("labelled_hr")
    if labelled["role"] != "separator":
        raise AssertionError(f"Invalid labelled divider role: {labelled}")
    lx, ly, lw, lh = labelled["bounds"]
    # Both outer ends of a centred labelled divider must carry an unbroken rule segment.
    for seg_x0, seg_x1 in (
        (math.ceil((lx + 2.0) * scale), math.floor((lx + lw * 0.25) * scale)),
        (math.ceil((lx + lw * 0.75) * scale), math.floor((lx + lw - 2.0) * scale)),
    ):
        y0 = max(0, math.floor((ly - 1.5) * scale))
        y1 = min(img.height, math.ceil((ly + lh + 1.5) * scale))
        span = seg_x1 - seg_x0
        best = max(
            sum(
                1
                for px in range(seg_x0, seg_x1)
                if max(abs(c - b) for c, b in zip(pixels[px, py], bg)) >= 8
            )
            for py in range(y0, y1)
        )
        if best != span:
            raise AssertionError(
                f"{theme}@{scale}: labelled divider segment fractured ({best}/{span})"
            )

    for vr_tail in ("header_vr", "status_vr"):
        vr = by_tail(vr_tail)
        if vr["role"] != "separator" or has_state(vr, "focusable"):
            raise AssertionError(f"Invalid vertical divider semantics: {vr}")
        x, y, w, h = vr["bounds"]
        y0 = math.ceil((y + 2.0) * scale)
        y1 = math.floor((y + h - 2.0) * scale)
        x0 = max(0, math.floor((x - 1.5) * scale))
        x1 = min(img.width, math.ceil((x + w + 1.5) * scale))
        span = y1 - y0
        if span < 12:
            raise AssertionError(f"{vr_tail}: vertical span too short ({span}px, bounds={vr['bounds']})")
        best_col = max(
            sum(
                1
                for py in range(y0, y1)
                if max(abs(c - b) for c, b in zip(pixels[px, py], bg)) >= 8
            )
            for px in range(x0, x1)
        )
        if best_col != span:
            raise AssertionError(
                f"{theme}@{scale}: {vr_tail} fractured ({best_col}/{span} continuous pixels)"
            )

    # 5. K-005 IconButton: exact square sizes, explicit accessible names, and tooltip non-replacement.
    expected_boxes = {
        "xs_icon_btn": 24.0,
        "sm_icon_btn": 28.0,
        "create_btn": 32.0,
        "lg_icon_btn": 36.0,
    }
    for tail, side in expected_boxes.items():
        btn = by_tail(tail)
        if btn["role"] != "button":
            raise AssertionError(f"{tail}: expected button role, got {btn['role']}")
        if abs(btn["bounds"][2] - side) > 0.05 or abs(btn["bounds"][3] - side) > 0.05:
            raise AssertionError(f"{tail}: expected {side}x{side}, got {btn['bounds']}")
        if has_ink(btn["bounds"]) < 8:
            raise AssertionError(f"{theme}@{scale}: {tail} did not render visible pixels")

    tipped = by_tail("tipped_search_btn")
    if tipped["name"] != "Search workspace":
        raise AssertionError(
            f"Tooltip overwrote IconButton accessible name: expected 'Search workspace', got {tipped['name']!r}"
        )
    tips = [n for n in nodes if n.get("class") == "KitTooltip"]
    if len(tips) != 1 or tips[0]["bounds"] != tipped["bounds"]:
        raise AssertionError(
            f"Expected KitTooltip wrapper aligned to tipped_search_btn, found {tips}"
        )


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"foundation-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "foundation.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"760x560@{scale}", "--seed", "1"],
            env=dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_MUTE="1"),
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
                raise RuntimeError(f"Foundation fixture did not settle: {st}")

            def nodes():
                tree = remote("ui", "json=1")
                return [n for t in tree["trees"] for n in t["nodes"]]

            def button(name):
                hits = [n for n in nodes() if n["role"] == "button" and n["name"] == name]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one {name!r} button, found {len(hits)}")
                return hits[0]

            def click(name):
                x, y, w, h = button(name)["bounds"]
                remote("click", f"x={x + w / 2}", f"y={y + h / 2}", "wait=1")
                settle()

            def press(code, reverse=False):
                remote("key", "k=press", f"c={code}", f"shift={int(reverse)}", "wait=1")
                remote("step", "frames=16", "wait_loads=1")
                settle()

            def status_text():
                hits = [n for n in nodes() if n.get("path", "").endswith(".status")]
                if len(hits) != 1:
                    raise AssertionError(f"Missing status label: {hits}")
                return hits[0]["name"]

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=create_btn", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("Foundation fixture did not publish its UI tree")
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
                click("Toggle theme")

            # Verify IconButton click, Space, ReturnKey, disabled no-op and Tab traversal
            if not has_state(button("Locked action"), "disabled"):
                raise AssertionError("Locked action IconButton must report disabled state")
            click("Locked action")
            if status_text() != "Ready":
                raise AssertionError(f"Disabled IconButton fired an action: {status_text()}")

            click("Create item")
            if status_text() != "Create item · 1":
                raise AssertionError(f"Unexpected click status: {status_text()}")
            press("Space")
            if status_text() != "Create item · 2":
                raise AssertionError(f"Unexpected Space status: {status_text()}")
            press("ReturnKey")
            if status_text() != "Create item · 3":
                raise AssertionError(f"Unexpected ReturnKey status: {status_text()}")

            # Full Tab & Shift+Tab cycle must visit all enabled buttons and skip disabled IconButton,
            # and reaching the tipped IconButton by keyboard must still keep its accessible name.
            for reverse in (False, True):
                seen = set()
                order = []
                for _ in range(len(EXPECTED_ENABLED_BUTTONS) + 2):
                    press("Tab", reverse)
                    focused = [n for n in nodes() if has_state(n, "focused")]
                    if len(focused) != 1 or has_state(focused[0], "disabled"):
                        raise AssertionError(f"Invalid focus state: {focused}")
                    name = focused[0]["name"]
                    if name == "Search workspace":
                        # Advance virtual clock past TipLayer's 0.5s dwell and verify name is still intact
                        remote("step", "frames=45", "wait_loads=1")
                        if button("Search workspace")["name"] != "Search workspace":
                            raise AssertionError("Revealed tooltip replaced IconButton name")
                    if name in seen:
                        raise AssertionError(f"Tab loop repeated {name}: {order}")
                    seen.add(name)
                    order.append(name)
                    if name == "Create item":
                        break
                if seen != set(EXPECTED_ENABLED_BUTTONS):
                    raise AssertionError(f"Unexpected Tab stops: {order}")
                if not reverse:
                    forward = order
                elif order != list(reversed(forward[:-1])) + ["Create item"]:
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
        f"PASS ({scale}x): Label baseline/ellipsis, Icon decorative/missing, "
        "Divider H/V continuity, IconButton a11y/tip/Tab"
    )
    return output


def main():
    return [run_scale(2), run_scale(1.25)]


if __name__ == "__main__":
    main()
