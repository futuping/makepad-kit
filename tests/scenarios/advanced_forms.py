"""Verify v0.2 `forms` controls (`K-013 KitTextArea`, `K-014 KitPasswordInput`,
`K-015 KitNumberInput`, `K-016 KitRadioGroup`, `K-017 KitSlider`,
`K-018 KitSearchInput`, `K-019 KitComboBox`, `K-020 KitForm`) in the standalone
`kit-only` consumer across Light/Dark themes and 200% / 125% DPI scales.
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

EXPECTED_TAB_STOP_PATHS = {
    "form_modal_btn",
    "reset_btn",
    "toggle_theme",
    "ta_default",
    "normalize_btn",
    "ime_btn",
    "shortcut_sw",
    "ta_invalid",
    "ta_readonly",
    "pw_default.input",
    "pw_default.show_btn",
    "pw_emoji_sel_btn",
    "pw_invalid.input",
    "pw_invalid.show_btn",
    "srch_default.input",
    "srch_ime_btn",
    "srch_invalid.input",
    "srch_invalid.clear_btn",
    "num_default.input",
    "num_default.dec_btn",
    "num_default.inc_btn",
    "rg_default.item_0",
    "sl_default",
    "sl_invalid",
    "cb_default.input",
    "cb_async.input",
    "cb_race_btn",
    "cb_err_btn",
    "cb_modal_btn",
    "cb_invalid.input",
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
    expected_w = round(960 * scale)
    expected_h = round(960 * scale)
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

    def union_bounds(*boxes):
        x0 = min(b[0] for b in boxes)
        y0 = min(b[1] for b in boxes)
        x1 = max(b[0] + b[2] for b in boxes)
        y1 = max(b[1] + b[3] for b in boxes)
        return [x0, y0, x1 - x0, y1 - y0]

    # K-014 PasswordInput semantics, bullets-only privacy, and invalid ring
    pw_def = by_suffix("pw_default.input")
    if pw_def["role"] != "password_field" or not has_state(pw_def, "protected"):
        raise AssertionError(f"pw_default.input expected password_field+protected: {pw_def}")
    pw_show = by_suffix("pw_default.show_btn")
    if pw_show["role"] != "button" or pw_show["name"] != "Show password":
        raise AssertionError(f"pw_default.show_btn expected 'Show password': {pw_show}")
    pw_def_outer = union_bounds(pw_def["bounds"], pw_show["bounds"])
    if has_ink(pw_def_outer, min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: pw_default chrome/icon not visible")

    pw_inv = by_suffix("pw_invalid.input")
    pw_inv_show = by_suffix("pw_invalid.show_btn")
    pw_inv_outer = union_bounds(pw_inv["bounds"], pw_inv_show["bounds"])
    if not has_state(pw_inv, "invalid") or not has_state(pw_inv, "protected"):
        raise AssertionError(f"pw_invalid.input missing invalid+protected: {pw_inv}")
    if "sample_err" in pw_inv.get("value", "") or not all(
        c == "•" for c in pw_inv.get("value", "")
    ):
        raise AssertionError(f"pw_invalid leaked plaintext in semantics: {pw_inv}")
    if has_red_dominant_ink(pw_inv_outer) < 18:
        raise AssertionError(f"{theme}@{scale}: pw_invalid destructive border/ring not visible")

    pw_dis = by_suffix("pw_disabled.input")
    if not has_state(pw_dis, "disabled") or "revoked_01" in pw_dis.get("value", ""):
        raise AssertionError(f"pw_disabled leaked plaintext or missing disabled: {pw_dis}")

    # K-018 SearchInput semantics, decorative leading icon, and invalid ring
    srch_def = by_suffix("srch_default.input")
    if srch_def["role"] != "search_field" or srch_def["name"] != "Member search":
        raise AssertionError(f"srch_default.input expected search_field: {srch_def}")
    sx, sy, sw, sh = srch_def["bounds"]
    srch_def_outer = [sx - 28.0, sy, sw + 34.0, sh]
    if has_ink(srch_def_outer, min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: srch_default chrome/search icon not visible")

    srch_inv = by_suffix("srch_invalid.input")
    srch_inv_clear = by_suffix("srch_invalid.clear_btn")
    ix, iy, iw, ih = union_bounds(srch_inv["bounds"], srch_inv_clear["bounds"])
    srch_inv_outer = [ix - 28.0, iy, iw + 32.0, ih]
    if srch_inv["role"] != "search_field" or not has_state(srch_inv, "invalid"):
        raise AssertionError(f"srch_invalid.input missing search_field/invalid: {srch_inv}")
    if has_red_dominant_ink(srch_inv_outer) < 18:
        raise AssertionError(f"{theme}@{scale}: srch_invalid destructive border/ring not visible")

    srch_dis = by_suffix("srch_disabled.input")
    if not has_state(srch_dis, "disabled"):
        raise AssertionError(f"srch_disabled.input missing disabled: {srch_dis}")

    # K-015 NumberInput, K-016 RadioGroup, K-017 Slider semantics and pixel presence
    num_def = by_suffix("num_default.input")
    num_dec = by_suffix("num_default.dec_btn")
    num_inc = by_suffix("num_default.inc_btn")
    if num_def["role"] != "spin_button" or num_def["name"] != "Quota GiB":
        raise AssertionError(f"num_default.input expected spin_button: {num_def}")
    if has_ink(union_bounds(num_def["bounds"], num_dec["bounds"], num_inc["bounds"]), min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: num_default chrome/steppers not visible")
    if not has_state(by_suffix("num_disabled.input"), "disabled"):
        raise AssertionError("num_disabled.input missing disabled")

    rg_def = by_suffix("rg_default")
    if rg_def["role"] != "radio_group" or rg_def["name"] != "Billing tier":
        raise AssertionError(f"rg_default expected radio_group: {rg_def}")
    r0 = by_suffix("rg_default.item_0")
    r1 = by_suffix("rg_default.item_1")
    r2 = by_suffix("rg_default.item_2")
    if r0["role"] != "radio" or r0["toggle"] != "on" or not has_state(r0, "focusable"):
        raise AssertionError(f"rg_default.item_0 expected checked+focusable radio: {r0}")
    if not has_state(r1, "disabled") or has_state(r1, "focusable"):
        raise AssertionError(f"rg_default.item_1 expected disabled+!focusable: {r1}")
    if r2["toggle"] != "off" or has_state(r2, "focusable"):
        raise AssertionError(f"rg_default.item_2 expected unchecked+!focusable roving sibling: {r2}")
    if has_ink(rg_def["bounds"], min_delta=8) < 30:
        raise AssertionError(f"{theme}@{scale}: rg_default circles/labels not visible")
    r0_label_box = [r0["bounds"][0] + 20.0, r0["bounds"][1], max(r0["bounds"][2] - 20.0, 10.0), r0["bounds"][3]]
    if has_ink(r0_label_box, min_delta=40) < 20:
        raise AssertionError(f"{theme}@{scale}: rg_default.item_0 label text lacks foreground contrast")
    if has_state(by_suffix("rg_all_disabled.item_0"), "focusable") or has_state(
        by_suffix("rg_all_disabled.item_1"), "focusable"
    ):
        raise AssertionError("All-disabled RadioGroup must expose 0 focusable items")

    sl_def = by_suffix("sl_default")
    if sl_def["role"] != "slider" or sl_def["value"] != "20":
        raise AssertionError(f"sl_default expected slider=20: {sl_def}")
    if has_ink(sl_def["bounds"], min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: sl_default track/thumb not visible")

    sl_inv = by_suffix("sl_invalid")
    if not has_state(sl_inv, "invalid") or has_red_dominant_ink(sl_inv["bounds"]) < 12:
        raise AssertionError(f"{theme}@{scale}: sl_invalid destructive ring not visible")
    if not has_state(by_suffix("sl_disabled"), "disabled"):
        raise AssertionError("sl_disabled missing disabled")

    # K-019 ComboBox semantics, single Tab-stop chrome, and destructive invalid ring
    cb_def = by_suffix("cb_default.input")
    cb_tog = by_suffix("cb_default.toggle_btn")
    if cb_def["role"] != "combo_box" or not has_state(cb_def, "has_popup"):
        raise AssertionError(f"cb_default.input expected combo_box+has_popup: {cb_def}")
    if has_ink(union_bounds(cb_def["bounds"], cb_tog["bounds"]), min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: cb_default chrome/chevron not visible")

    cb_inv = by_suffix("cb_invalid.input")
    cb_inv_tog = by_suffix("cb_invalid.toggle_btn")
    cb_inv_outer = union_bounds(cb_inv["bounds"], cb_inv_tog["bounds"])
    if cb_inv["role"] != "combo_box" or not has_state(cb_inv, "invalid"):
        raise AssertionError(f"cb_invalid.input expected combo_box+invalid: {cb_inv}")
    if has_red_dominant_ink(cb_inv_outer) < 18:
        raise AssertionError(f"{theme}@{scale}: cb_invalid destructive border/ring not visible")

    cb_dis = by_suffix("cb_disabled.input")
    if not has_state(cb_dis, "disabled"):
        raise AssertionError(f"cb_disabled.input missing disabled: {cb_dis}")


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
            [APP, "--remote", "--virtual-clock", "--window", f"960x960@{scale}", "--seed", "1"],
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

            def focused_node():
                focused = [n for n in nodes() if has_state(n, "focused")]
                if len(focused) > 1 or any(has_state(n, "disabled") for n in focused):
                    raise AssertionError(f"Invalid focus state: {focused}")
                return focused[0] if focused else None

            def focused_name():
                fn = focused_node()
                return fn["name"] if fn else None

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

            # 6. K-014 KitPasswordInput: CJK + space + ZWJ Emoji masked privacy, reveal toggle
            #    preserving exact UTF-8 selection & focus, and automatic re-mask on blur.
            click_node(by_suffix("pw_default.input"))
            type_text("示 例👩‍💻01")
            pw_val = by_suffix("pw_default.input").get("value", "")
            if "示" in pw_val or "01" in pw_val or pw_val != "••••••":
                raise AssertionError(f"Masked password leaked or wrong bullet count: {pw_val!r}")
            if by_suffix("pw_summary_status")["name"] != "PwSummary: ••••••••":
                raise AssertionError(f"Unexpected PwSummary: {by_suffix('pw_summary_status')}")

            press("F4")
            if by_suffix("pw_sel_status")["name"] != "PwSelLen: 3":
                raise AssertionError(f"Expected ZWJ Emoji PwSelLen: 3, got {by_suffix('pw_sel_status')}")

            click_node(by_suffix("pw_default.show_btn"))
            if by_suffix("pw_mode_status")["name"] != "PwMode: Revealed":
                raise AssertionError(f"Show password did not reveal: {by_suffix('pw_mode_status')}")
            if by_suffix("pw_sel_status")["name"] != "PwSelLen: 3":
                raise AssertionError(f"Revealing password lost Emoji selection: {by_suffix('pw_sel_status')}")
            if focused_name() != "API secret":
                raise AssertionError(f"Pointer reveal toggle lost input focus: {focused_name()}")
            if by_suffix("pw_default.hide_btn")["name"] != "Hide password":
                raise AssertionError("Expected Hide password button while revealed")

            # Moving focus to Member search automatically re-masks (`mask_on_blur: true`)!
            click_node(by_suffix("srch_default.input"))
            if by_suffix("pw_mode_status")["name"] != "PwMode: Masked":
                raise AssertionError(f"Blur did not re-mask password: {by_suffix('pw_mode_status')}")
            if by_suffix("pw_default.input").get("value") != "••••••":
                raise AssertionError("Password input failed to re-mask semantic value on blur")

            # 7. K-018 KitSearchInput: IME preedit suppresses Query, candidate Enter emits 1 Query
            #    without submitting, Clear bumps epoch & keeps focus, empty Escape emits 0 extras.
            click_button("Search IME")
            if focused_name() != "Member search":
                raise AssertionError(f"Search IME did not focus srch_default: {focused_name()}")
            if by_suffix("srch_draft_status")["name"] != "SrchDrafts: 1":
                raise AssertionError(f"Expected SrchDrafts: 1, got {by_suffix('srch_draft_status')}")
            if by_suffix("srch_query_status")["name"] != "SrchQueries: 0":
                raise AssertionError(
                    f"IME preedit must suppress Query: {by_suffix('srch_query_status')}"
                )

            press("ReturnKey")
            if by_suffix("srch_query_status")["name"] != "SrchQueries: 1":
                raise AssertionError(
                    f"IME ReturnKey must emit 1 Query: {by_suffix('srch_query_status')}"
                )
            if by_suffix("srch_epoch_status")["name"] != "SrchEpoch: 1":
                raise AssertionError(f"Expected SrchEpoch: 1, got {by_suffix('srch_epoch_status')}")
            if by_suffix("srch_submit_status")["name"] != "SrchSubmits: 0":
                raise AssertionError(
                    f"IME ReturnKey must not submit SearchInput: {by_suffix('srch_submit_status')}"
                )

            click_node(by_suffix("srch_default.clear_btn"))
            if by_suffix("srch_default.input").get("value", "") != "":
                raise AssertionError(f"Clear button did not empty search: {by_suffix('srch_default.input')}")
            if by_suffix("srch_clear_status")["name"] != "SrchClears: 1":
                raise AssertionError(f"Expected SrchClears: 1, got {by_suffix('srch_clear_status')}")
            if by_suffix("srch_epoch_status")["name"] != "SrchEpoch: 2":
                raise AssertionError(f"Clear must bump SrchEpoch to 2: {by_suffix('srch_epoch_status')}")
            if focused_name() != "Member search":
                raise AssertionError(f"Clear button lost search focus: {focused_name()}")

            # Immediate typing without re-clicking works and bumps epoch to 3.
            type_text("Lee")
            if by_suffix("srch_default.input").get("value") != "Lee":
                raise AssertionError(f"Immediate typing after clear failed: {by_suffix('srch_default.input')}")
            if by_suffix("srch_epoch_status")["name"] != "SrchEpoch: 3":
                raise AssertionError(f"Expected SrchEpoch: 3, got {by_suffix('srch_epoch_status')}")

            # Standalone Escape clears once (epoch -> 4), second Escape while empty is a no-op.
            press("Escape")
            if (
                by_suffix("srch_default.input").get("value", "") != ""
                or by_suffix("srch_clear_status")["name"] != "SrchClears: 2"
                or by_suffix("srch_epoch_status")["name"] != "SrchEpoch: 4"
            ):
                raise AssertionError("Standalone Escape failed to clear search once")
            press("Escape")
            if (
                by_suffix("srch_clear_status")["name"] != "SrchClears: 2"
                or by_suffix("srch_epoch_status")["name"] != "SrchEpoch: 4"
            ):
                raise AssertionError("Empty Escape emitted duplicate Clear action")

            # 8. K-015 KitNumberInput: +0.1 ten times == exact "1", partial "-" draft keeps
            #    committed=1 and rejects on Enter, Escape reverts draft cleanly.
            click_node(by_suffix("num_default.input"))
            for _ in range(10):
                press("ArrowUp")
            if (
                by_suffix("num_default.input").get("value") != "1"
                or by_suffix("num_val_status")["name"] != "NumVal: 1"
                or by_suffix("num_draft_status")["name"] != "NumDraft: 1"
            ):
                raise AssertionError(
                    f"0.1 * 10 fixed-point step drifted: {by_suffix('num_default.input')} / {by_suffix('num_val_status')}"
                )

            press("Backspace")
            type_text("-")
            if (
                by_suffix("num_draft_status")["name"] != "NumDraft: -"
                or by_suffix("num_val_status")["name"] != "NumVal: 1"
            ):
                raise AssertionError("Partial '-' draft failed to preserve committed=1")
            press("ReturnKey")
            if (
                by_suffix("num_err_status")["name"] != "NumErr: Incomplete"
                or by_suffix("num_val_status")["name"] != "NumVal: 1"
                or not has_state(by_suffix("num_default.input"), "invalid")
            ):
                raise AssertionError("Submitting '-' draft did not report Incomplete error cleanly")
            press("Escape")
            if (
                by_suffix("num_draft_status")["name"] != "NumDraft: 1"
                or by_suffix("num_err_status")["name"] != "NumErr: none"
                or has_state(by_suffix("num_default.input"), "invalid")
            ):
                raise AssertionError("Escape failed to revert invalid draft to committed '1'")

            # 9. K-016 KitRadioGroup: ArrowDown skips disabled middle item to select duplicate-label
            #    "tier-b", second ArrowDown wraps back to "tier-a".
            click_node(by_suffix("rg_default.item_0"))
            press("ArrowDown")
            if by_suffix("rg_id_status")["name"] != "RgId: tier-b":
                raise AssertionError(f"ArrowDown did not skip disabled to tier-b: {by_suffix('rg_id_status')}")
            press("ArrowDown")
            if by_suffix("rg_id_status")["name"] != "RgId: tier-a":
                raise AssertionError(f"ArrowDown did not wrap to tier-a: {by_suffix('rg_id_status')}")

            # 10. K-017 KitSlider: drag across track overshooting right edge commits once clamped to 100,
            #     mid-drag Escape cancels preview with 0 extra commits, and Home+ArrowRight quantizes cleanly.
            sl_box = by_suffix("sl_default")["bounds"]
            sx0 = sl_box[0] + 12.0
            sy = sl_box[1] + sl_box[3] * 0.5
            sx1 = sl_box[0] + sl_box[2] + 30.0
            remote(
                "mouse",
                "k=drag",
                f"x={sx0}",
                f"y={sy}",
                f"x1={sx1}",
                f"y1={sy}",
                "steps=12",
                "wait=1",
            )
            settle()
            if (
                by_suffix("sl_val_status")["name"] != "SlVal: 100"
                or by_suffix("sl_commit_status")["name"] != "SlCommits: 1"
            ):
                raise AssertionError(
                    f"Slider drag expected SlVal=100 & SlCommits=1: {by_suffix('sl_val_status')} / {by_suffix('sl_commit_status')}"
                )

            # Mid-drag Escape cancels preview back to 100 with 0 extra commits!
            remote("mouse", "k=down", f"x={sx1 - 40.0}", f"y={sy}", "wait=1")
            remote("mouse", "k=move", f"x={sx0 + 10.0}", f"y={sy}", "wait=1")
            settle()
            press("Escape")
            remote("mouse", "k=up", f"x={sx0 + 10.0}", f"y={sy}", "wait=1")
            settle()
            if (
                by_suffix("sl_val_status")["name"] != "SlVal: 100"
                or by_suffix("sl_cancel_status")["name"] != "SlCanceled: 1"
                or by_suffix("sl_commit_status")["name"] != "SlCommits: 1"
            ):
                raise AssertionError(
                    f"Mid-drag Escape failed: {by_suffix('sl_val_status')} / {by_suffix('sl_cancel_status')} / {by_suffix('sl_commit_status')}"
                )

            press("Home")
            press("ArrowRight")
            if (
                by_suffix("sl_val_status")["name"] != "SlVal: 5"
                or by_suffix("sl_commit_status")["name"] != "SlCommits: 3"
            ):
                raise AssertionError(f"Slider Home+ArrowRight failed: {by_suffix('sl_val_status')}")

            # 11. K-019 KitComboBox: duplicate-label "Lee" (`u7` -> `u9`) commits by stable ID,
            #     out-of-order async `B` before `A` rejects stale result+error, Error+Retry button
            #     inside KitHost recovers list, and modal 3-step Escape unwinds IME -> Popup -> Dialog!
            click_node(by_suffix("cb_default.input"))
            press("ArrowDown")
            if not has_state(by_suffix("cb_default.input"), "expanded"):
                raise AssertionError("ArrowDown did not expand cb_default combobox popup")
            press("ArrowDown")
            press("ReturnKey")
            if by_suffix("cb_id_status")["name"] != "CbId: u9":
                raise AssertionError(
                    f"Duplicate 'Lee' failed to commit stable ID u9: {by_suffix('cb_id_status')}"
                )
            if has_state(by_suffix("cb_default.input"), "expanded"):
                raise AssertionError("ReturnKey commit did not close cb_default popup")

            # Out-of-order async B-before-A simulation rejects both stale A result and stale A error.
            click_button("Combo B<A")
            if (
                by_suffix("cb_stale_status")["name"] != "CbStale: 2"
                or by_suffix("cb_async_status")["name"] != "CbAsyncState: Idle"
            ):
                raise AssertionError(
                    f"Async B<A race failed: {by_suffix('cb_stale_status')} / {by_suffix('cb_async_status')}"
                )

            # Async error popup exposes accessible "Retry" button in KitHost; clicking recovers!
            click_button("Combo Err")
            if by_suffix("cb_async_status")["name"] != "CbAsyncState: Error":
                raise AssertionError(f"Expected CbAsyncState: Error, got {by_suffix('cb_async_status')}")
            click_button("Retry")
            if (
                by_suffix("cb_retry_status")["name"] != "CbRetries: 1"
                or by_suffix("cb_async_status")["name"] != "CbAsyncState: Idle"
            ):
                raise AssertionError(
                    f"Combobox Retry failed: {by_suffix('cb_retry_status')} / {by_suffix('cb_async_status')}"
                )
            press("Escape")

            # Modal KitDialog + open KitComboBox + IME preedit 3-step Escape!
            click_button("Combo Modal")
            if has_state(by_suffix("cb_dialog"), "hidden") or not has_state(
                by_suffix("dlg_combo.input"), "expanded"
            ):
                raise AssertionError("Combo Modal did not open dialog + dlg_combo popup")
            press("F6")
            # Escape #1: exits IME composition ONLY (popup & dialog stay open!)
            press("Escape")
            if has_state(by_suffix("cb_dialog"), "hidden") or not has_state(
                by_suffix("dlg_combo.input"), "expanded"
            ):
                raise AssertionError("1st Escape during IME prematurely closed popup or dialog")
            # Escape #2: closes dlg_combo popup ONLY (dialog stays open!)
            press("Escape")
            if has_state(by_suffix("dlg_combo.input"), "expanded") or has_state(
                by_suffix("cb_dialog"), "hidden"
            ):
                raise AssertionError("2nd Escape failed to close only dlg_combo popup")
            # Escape #3: closes enclosing cb_dialog!
            press("Escape")
            if any(
                (n.get("path", "") == "cb_dialog" or n.get("path", "").endswith(".cb_dialog"))
                and not has_state(n, "hidden")
                for n in nodes()
            ):
                raise AssertionError("3rd Escape failed to close enclosing cb_dialog")

            # 12. K-020 KitForm: off-screen first-invalid scroll+focus in focus order, rapid
            #     Enter + double-click single in-flight submit lock, server reject preserving
            #     draft + Role::Alert banner + stale rejection, Light/Dark visual capture,
            #     and zero-echo Cancel restoring grandfathered disabled "eu-legacy"!
            click_button("Form Modal")
            if by_suffix("proj_form")["role"] != "form":
                raise AssertionError(f"Expected role=form, got {by_suffix('proj_form')}")

            # Make top fm_name AND bottom fm_quota invalid while scrolled to bottom:
            click_button("Prep Offscreen")
            if by_suffix("fm_name.input")["bounds"][3] > 1.0:
                raise AssertionError(
                    f"Expected fm_name clipped out above viewport before submit, got {by_suffix('fm_name.input')['bounds']}"
                )

            press("ReturnKey")
            if (
                by_suffix("form_req_status")["name"] != "FormReqs: 0"
                or by_suffix("form_bad_status")["name"] != "FormFirstBad: name"
                or focused_name() != "Project name"
            ):
                raise AssertionError(
                    f"Off-screen first-invalid focus-order failed: {by_suffix('form_req_status')} / {by_suffix('form_bad_status')} / focus={focused_name()}"
                )
            if (
                by_suffix("fm_name.input")["bounds"][3] < 14.0
                or by_suffix("fm_name.input")["bounds"][1] < by_suffix("proj_form")["bounds"][1] - 1.0
            ):
                raise AssertionError(
                    f"KitForm did not scroll off-screen fm_name back into view: {by_suffix('fm_name.input')['bounds']}"
                )

            # Fix fm_name, select "US East", then submit from fm_slug while bottom fm_quota is
            # still off-screen & invalid ("-") -> KitForm scrolls DOWN to fm_quota & focuses it!
            type_text("Nova Studio")
            click_node(by_suffix("fm_region"))
            press("Home")
            press("ReturnKey")
            click_node(by_suffix("fm_slug.input"))
            press("ReturnKey")
            if (
                by_suffix("form_req_status")["name"] != "FormReqs: 0"
                or by_suffix("form_bad_status")["name"] != "FormFirstBad: quota"
                or focused_name() != "Form quota GiB"
            ):
                raise AssertionError(
                    f"Expected scroll-down to off-screen invalid quota: {by_suffix('form_bad_status')} / focus={focused_name()}"
                )
            # Fix "-" to "25", then fire rapid Enter + clicks on Save!
            press("End")
            press("Backspace")
            type_text("25")
            press("ReturnKey")
            press("ReturnKey")
            # Even if user also clicks the disabled "Saving..." button twice while in flight -> still 1 request!
            save_hits = [n for n in nodes() if n["role"] == "button" and n["name"] == "Saving..."]
            if len(save_hits) != 1 or not has_state(save_hits[0], "disabled"):
                raise AssertionError(f"Expected disabled 'Saving...' button in flight, got {save_hits}")
            if not has_state(by_suffix("proj_form"), "busy"):
                raise AssertionError("Expected proj_form States::BUSY while submitting")
            click_node(save_hits[0])
            click_node(save_hits[0])
            if by_suffix("form_req_status")["name"] != "FormReqs: 1":
                raise AssertionError(
                    f"Rapid Enter + clicks emitted != 1 request: {by_suffix('form_req_status')}"
                )

            # Server rejection displays Role::Alert banner, focuses slug, preserves draft, and rejects stale!
            click_button("Reject+Stale")
            if (
                by_suffix("form_stale_status")["name"] != "FormStale: 1"
                or by_suffix("form_bad_status")["name"] != "FormFirstBad: slug"
                or by_suffix("fm_name.input").get("value") != "Nova Studio"
            ):
                raise AssertionError(
                    f"Server reject failed to preserve draft or reject stale: {by_suffix('form_stale_status')} / {by_suffix('form_bad_status')}"
                )
            alert_hits = [
                n for n in nodes()
                if n["role"] == "alert" and "Handle conflict" in n.get("name", "")
            ]
            if len(alert_hits) != 1:
                raise AssertionError(f"Expected Role::Alert form error banner, got {alert_hits}")

            # Grab Light & Dark screenshots of open KitForm with alert banner & field error!
            remote("grab", f"out={output / 'form_light.png'}")
            # Zero-echo Cancel restores grandfathered disabled "EU Legacy (Deprecated)"!
            echo_before_cancel = by_suffix("echo_status")["name"]
            click_button("Discard form")
            if (
                by_suffix("fm_name.input").get("value") != "Acme Cloud"
                or by_suffix("fm_region").get("value") != "EU Legacy (Deprecated)"
                or by_suffix("echo_status")["name"] != echo_before_cancel
            ):
                raise AssertionError(
                    f"Form cancel rollback failed: name={by_suffix('fm_name.input')}, region={by_suffix('fm_region')}, echo={by_suffix('echo_status')}"
                )
            press("Escape")
            click_button("Toggle theme")
            click_button("Form Modal")
            remote("grab", f"out={output / 'form_dark.png'}")
            press("Escape")
            click_button("Toggle theme")

            click_button("Reset")
            for reverse in (False, True):
                seen = set()
                order = []
                for _ in range(len(EXPECTED_TAB_STOP_PATHS) + 3):
                    press("Tab", shift=reverse)
                    cur = focused_suffix()
                    if cur is None:
                        raise AssertionError(f"Tab lost focus after {order}")
                    if cur in seen:
                        raise AssertionError(f"Tab repeated {cur}: {order}")
                    seen.add(cur)
                    order.append(cur)
                    if cur == "reset_btn":
                        break
                if seen != EXPECTED_TAB_STOP_PATHS:
                    raise AssertionError(
                        f"Unexpected Tab stops (diff={seen ^ EXPECTED_TAB_STOP_PATHS}): {order}"
                    )
                if not reverse:
                    forward = order
                elif order != list(reversed(forward[:-1])) + ["reset_btn"]:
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
    for artifact_file in (output / "light.json", output / "dark.json", log):
        txt = artifact_file.read_text(errors="replace")
        for forbidden in ("示 例", "sample_err", "revoked_01"):
            if forbidden in txt:
                raise AssertionError(
                    f"Plaintext password sample {forbidden!r} leaked into {artifact_file}"
                )

    print(
        f"PASS ({scale}x): K-013..K-020 forms (TextArea, PasswordInput, NumberInput, "
        "RadioGroup, Slider, SearchInput, ComboBox, Form + single roving Tab ring)"
    )
    return output


def main():
    return [run_scale(2), run_scale(1.25)]


if __name__ == "__main__":
    main()
