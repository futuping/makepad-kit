"""Verify v0.1 Batch B (`TextInput`, `Field`) and Batch C (`CheckBox`, `Switch`)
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
import sys
import tempfile
import time

from PIL import Image, ImageCms


ROOT = Path(__file__).resolve().parents[2]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
APP = TARGET / "debug/examples/forms"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))

EXPECTED_TAB_STOPS = {
    "Toggle error",
    "Reset form",
    "Toggle theme",
    "Small input",
    "Default input",
    "Large input",
    "Invalid input",
    "Controlled handle",
    "Normalize",
    "IME preedit",
    "Workspace slug",
    "Release note",
    "Accept terms",
    "Weekly digest",
    "Select all scopes",
    "Mandatory audit log",
    "Airplane mode",
    "Compact mode",
    "Key enrolled",
    "Require hardware key",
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
    raise RuntimeError(f"Forms fixture failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(780 * scale)
    expected_h = round(740 * scale)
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

    # 1. TextInput sizes (28 / 32 / 36 px) and chrome visibility across 2x and 1.25x.
    for suffix, expected_h_px in (
        ("size_sm", 28.0),
        ("size_md", 32.0),
        ("size_lg", 36.0),
    ):
        inp = by_suffix(suffix)
        if inp["role"] != "text_field":
            raise AssertionError(f"{suffix}: expected text_field role, got {inp['role']}")
        if abs(inp["bounds"][3] - expected_h_px) > 0.05:
            raise AssertionError(
                f"{theme}@{scale}: {suffix} height {inp['bounds'][3]} != {expected_h_px}"
            )
        if not has_state(inp, "editable") or has_state(inp, "disabled"):
            raise AssertionError(f"{suffix}: expected enabled editable states, got {inp}")
        if has_ink(inp["bounds"], min_delta=8) < 20:
            raise AssertionError(f"{theme}@{scale}: {suffix} border/placeholder not visible")

    invalid_inp = by_suffix("invalid_input")
    if not has_state(invalid_inp, "invalid"):
        raise AssertionError(f"invalid_input missing invalid state: {invalid_inp}")
    if has_red_dominant_ink(invalid_inp["bounds"]) < 20:
        raise AssertionError(f"{theme}@{scale}: invalid_input destructive border/ring not visible")

    disabled_inp = by_suffix("disabled_input")
    if not has_state(disabled_inp, "disabled") or has_state(disabled_inp, "editable"):
        raise AssertionError(f"disabled_input states wrong: {disabled_inp}")

    # 2. Field: label association, required/invalid states, and multi-line wrapped error
    #    that grows downward without shrinking the 32px input control.
    slug_input = by_suffix("slug_field.input")
    if slug_input["role"] != "text_field" or slug_input["name"] != "Workspace slug":
        raise AssertionError(f"slug_field.input lost label name: {slug_input}")
    if not has_state(slug_input, "required") or not has_state(slug_input, "invalid"):
        raise AssertionError(f"slug_field.input missing required/invalid states: {slug_input}")
    if abs(slug_input["bounds"][2] - 240.0) > 0.5 or abs(slug_input["bounds"][3] - 32.0) > 0.05:
        raise AssertionError(
            f"{theme}@{scale}: slug_field.input box distorted by long error: {slug_input['bounds']}"
        )
    if has_red_dominant_ink(slug_input["bounds"]) < 20:
        raise AssertionError(f"{theme}@{scale}: slug_field.input destructive border not visible")

    err_label = by_suffix("slug_field.error_label")
    if err_label["bounds"][3] < 34.0:
        raise AssertionError(
            f"{theme}@{scale}: expected multi-line wrapped error height >= 34px, got {err_label['bounds']}"
        )
    if err_label["bounds"][1] + 0.05 < slug_input["bounds"][1] + slug_input["bounds"][3]:
        raise AssertionError(
            f"{theme}@{scale}: error overlapped input ({slug_input['bounds']} vs {err_label['bounds']})"
        )
    if has_red_dominant_ink(err_label["bounds"]) < 20:
        raise AssertionError(f"{theme}@{scale}: error_label destructive text not visible")

    # Required asterisk is decorative (hidden from a11y tree so screen readers rely on States::REQUIRED).
    if any(n.get("path", "").endswith("slug_field.required_mark") for n in nodes):
        raise AssertionError("slug_field.required_mark must be hidden from assistive tree")

    locked_input = by_suffix("locked_field.input")
    if not has_state(locked_input, "disabled") or has_state(locked_input, "editable"):
        raise AssertionError(f"locked_field.input must be disabled and non-editable: {locked_input}")

    # 3. CheckBox (tri-state off/on/mixed + disabled) & Switch (32x18 default, 24x14 sm + disabled).
    for suffix, expected_toggle in (
        ("cb_unchecked", "off"),
        ("cb_checked", "on"),
        ("cb_mixed", "mixed"),
        ("cb_rollback", "on"),
        ("cb_disabled", "on"),
    ):
        cb = by_suffix(suffix)
        if cb["role"] != "check_box" or cb.get("toggle") != expected_toggle:
            raise AssertionError(
                f"{theme}@{scale}: {suffix} expected check_box/{expected_toggle}, got {cb}"
            )
        box_bounds = [cb["bounds"][0], cb["bounds"][1], 16.0, cb["bounds"][3]]
        if has_ink(box_bounds, min_delta=10) < 12:
            raise AssertionError(f"{theme}@{scale}: {suffix} 16x16 mark box did not render")

    if not has_state(by_suffix("cb_disabled"), "disabled") or by_suffix("cb_disabled")["actions"]:
        raise AssertionError(f"cb_disabled must be disabled with no actions: {by_suffix('cb_disabled')}")

    for suffix, expected_toggle, min_track_w in (
        ("sw_default", "off", 32.0),
        ("sw_small", "on", 24.0),
        ("sw_rejected", "off", 32.0),
        ("sw_disabled", "on", 32.0),
    ):
        sw = by_suffix(suffix)
        if sw["role"] != "switch" or sw.get("toggle") != expected_toggle:
            raise AssertionError(
                f"{theme}@{scale}: {suffix} expected switch/{expected_toggle}, got {sw}"
            )
        pill_bounds = [sw["bounds"][0], sw["bounds"][1], min_track_w, sw["bounds"][3]]
        if has_ink(pill_bounds, min_delta=10) < 16:
            raise AssertionError(f"{theme}@{scale}: {suffix} pill track/thumb did not render")

    if not has_state(by_suffix("sw_disabled"), "disabled") or by_suffix("sw_disabled")["actions"]:
        raise AssertionError(f"sw_disabled must be disabled with no actions: {by_suffix('sw_disabled')}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"forms-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "forms.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"780x740@{scale}", "--seed", "1"],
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
                raise RuntimeError(f"Forms fixture did not settle: {st}")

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
                    remote("ui", "wait", "q=path=controlled_input", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("Forms fixture did not publish its UI tree")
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

            # 1. Clicking FieldLabel focuses its input; clicking disabled FieldLabel/Input does not.
            click_node(by_suffix("note_field.label_text"))
            if focused_name() != "Release note":
                raise AssertionError(
                    f"Clicking Field label did not focus its input: focused={focused_name()!r}"
                )
            click_node(by_suffix("locked_field.label_text"))
            if focused_name() == "Organization ID":
                raise AssertionError("Clicking disabled Field label must not focus disabled input")
            click_node(by_suffix("disabled_input"))
            if focused_name() == "Disabled input":
                raise AssertionError("Clicking disabled TextInput must not grant focus")

            # 2. Toggling Field error clears and restores States::INVALID while keeping States::REQUIRED.
            click_button("Toggle error")
            cleared_slug = by_suffix("slug_field.input")
            if has_state(cleared_slug, "invalid") or not has_state(cleared_slug, "required"):
                raise AssertionError(
                    f"Clearing error should clear invalid and keep required: {cleared_slug}"
                )
            click_button("Toggle error")
            restored_slug = by_suffix("slug_field.input")
            if not has_state(restored_slug, "invalid") or abs(restored_slug["bounds"][3] - 32.0) > 0.05:
                raise AssertionError(f"Restoring error broke invalid state or 32px box: {restored_slug}")

            # 3. Controlled write-back preserves selection & undo history without echo Changed actions.
            click_node(by_suffix("controlled_input"))
            type_text("hello")
            press("ArrowLeft")
            press("ArrowRight")
            type_text(" world")
            if by_suffix("controlled_input").get("value") != "hello world":
                raise AssertionError(f"Unexpected typed value: {by_suffix('controlled_input')}")
            if by_suffix("change_status")["name"] != "Changes: 2":
                raise AssertionError(f"Expected 2 user changes, got {by_suffix('change_status')}")

            press("Home")
            for _ in range(5):
                press("ArrowRight", shift=True)
            if by_suffix("selection_status")["name"] != "Selected: hello":
                raise AssertionError(
                    f"Expected 'Selected: hello' before write-back, got {by_suffix('selection_status')}"
                )

            # F2 triggers widget.set_text(cx, "hello_world") externally.
            press("F2")
            if by_suffix("controlled_input").get("value") != "hello_world":
                raise AssertionError(
                    f"External write-back failed: {by_suffix('controlled_input')}"
                )
            if by_suffix("change_status")["name"] != "Changes: 2":
                raise AssertionError(
                    f"External write-back emitted echo Changed: {by_suffix('change_status')}"
                )
            if by_suffix("selection_status")["name"] != "Selected: hello":
                raise AssertionError(
                    f"External write-back destroyed selection: {by_suffix('selection_status')}"
                )

            # Cmd+Z / Ctrl+Z step 1 undoes the external normalization; step 2 undoes user typing.
            press("KeyZ", primary=True)
            if by_suffix("controlled_input").get("value") != "hello world":
                raise AssertionError(
                    f"First undo did not revert external write-back: {by_suffix('controlled_input')}"
                )
            press("KeyZ", primary=True)
            if by_suffix("controlled_input").get("value") != "hello":
                raise AssertionError(
                    f"Second undo lost user edit history: {by_suffix('controlled_input')}"
                )

            # 4. IME composition Enter guard: first ReturnKey finalizes preedit without submitting;
            #    second ReturnKey outside composition submits normally.
            click_button("IME preedit")
            if focused_name() != "Controlled handle":
                raise AssertionError(f"IME preedit did not focus controlled_input: {focused_name()}")
            press("ReturnKey")
            if focused_name() != "Controlled handle":
                raise AssertionError("IME candidate ReturnKey dropped focus")
            if by_suffix("controlled_input").get("value") != "nihao":
                raise AssertionError(
                    f"IME candidate ReturnKey lost preedit text: {by_suffix('controlled_input')}"
                )
            if by_suffix("submit_status")["name"] != "Submits: 0":
                raise AssertionError(
                    f"IME candidate ReturnKey prematurely submitted: {by_suffix('submit_status')}"
                )
            press("ReturnKey")
            if by_suffix("submit_status")["name"] != "Submits: 1 · nihao":
                raise AssertionError(
                    f"Plain ReturnKey after composition did not submit: {by_suffix('submit_status')}"
                )

            # 5. CheckBox tri-state, Space activation, rollback, Switch click/Space/Enter parity
            #    and controlled value rejection/acceptance.
            click_node(by_suffix("cb_disabled"))
            if focused_name() == "Archived consent" or by_suffix("toggle_status")["name"] != "Toggle: Idle":
                raise AssertionError("Disabled CheckBox must not focus or toggle")
            click_node(by_suffix("sw_disabled"))
            if focused_name() == "Managed SSO" or by_suffix("toggle_status")["name"] != "Toggle: Idle":
                raise AssertionError("Disabled Switch must not focus or toggle")

            # Mixed CheckBox -> click resolves to On, Space toggles Off -> On.
            if by_suffix("cb_mixed").get("toggle") != "mixed":
                raise AssertionError("Expected cb_mixed to start mixed")
            click_node(by_suffix("cb_mixed"))
            if by_suffix("cb_mixed").get("toggle") != "on":
                raise AssertionError(f"Mixed click did not resolve to on: {by_suffix('cb_mixed')}")
            press("Space")
            if by_suffix("cb_mixed").get("toggle") != "off":
                raise AssertionError(f"Space did not uncheck cb_mixed: {by_suffix('cb_mixed')}")
            press("Space")
            if by_suffix("cb_mixed").get("toggle") != "on":
                raise AssertionError(f"Space did not re-check cb_mixed: {by_suffix('cb_mixed')}")

            # Application rollback on CheckBox: Space attempts to uncheck mandatory audit log,
            # app rolls it back to checked without echo action.
            click_node(by_suffix("cb_rollback"))
            if by_suffix("cb_rollback").get("toggle") != "on" or by_suffix("toggle_status")["name"] != "Toggle: RolledBack:audit":
                raise AssertionError(
                    f"Click rollback failed on cb_rollback: {by_suffix('cb_rollback')} / {by_suffix('toggle_status')}"
                )
            press("Space")
            if by_suffix("cb_rollback").get("toggle") != "on" or by_suffix("toggle_status")["name"] != "Toggle: RolledBack:audit":
                raise AssertionError(
                    f"Space rollback failed on cb_rollback: {by_suffix('cb_rollback')} / {by_suffix('toggle_status')}"
                )

            # Switch click, Space and ReturnKey parity.
            click_node(by_suffix("sw_default"))
            if by_suffix("sw_default").get("toggle") != "on":
                raise AssertionError(f"Switch click failed: {by_suffix('sw_default')}")
            press("Space")
            if by_suffix("sw_default").get("toggle") != "off":
                raise AssertionError(f"Switch Space failed: {by_suffix('sw_default')}")
            press("ReturnKey")
            if by_suffix("sw_default").get("toggle") != "on":
                raise AssertionError(f"Switch ReturnKey failed: {by_suffix('sw_default')}")

            # Controlled Switch rejection when Key enrolled is off, then acceptance once enrolled.
            click_node(by_suffix("sw_rejected"))
            if by_suffix("sw_rejected").get("toggle") != "off" or by_suffix("toggle_status")["name"] != "Toggle: Rejected:2FA":
                raise AssertionError(
                    f"Controlled Switch click was not rejected: {by_suffix('sw_rejected')} / {by_suffix('toggle_status')}"
                )
            press("Space")
            if by_suffix("sw_rejected").get("toggle") != "off" or by_suffix("toggle_status")["name"] != "Toggle: Rejected:2FA":
                raise AssertionError("Controlled Switch Space was not rejected")
            press("ReturnKey")
            if by_suffix("sw_rejected").get("toggle") != "off" or by_suffix("toggle_status")["name"] != "Toggle: Rejected:2FA":
                raise AssertionError("Controlled Switch ReturnKey was not rejected")

            click_node(by_suffix("allow_2fa"))
            if by_suffix("allow_2fa").get("toggle") != "on":
                raise AssertionError("Enrolling 2FA CheckBox failed")
            click_node(by_suffix("sw_rejected"))
            if by_suffix("sw_rejected").get("toggle") != "on" or by_suffix("toggle_status")["name"] != "Toggle: Accepted:2FA=true":
                raise AssertionError(
                    f"Controlled Switch was not accepted after enrolling key: {by_suffix('sw_rejected')}"
                )
            press("Space")
            if by_suffix("sw_rejected").get("toggle") != "off" or by_suffix("toggle_status")["name"] != "Toggle: Accepted:2FA=false":
                raise AssertionError("Controlled Switch Space off failed after enrolling key")

            # 6. Full Tab & Shift+Tab traversal across buttons + TextInputs + Fields + CheckBoxes + Switches skips disabled stops.
            click_button("Reset form")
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
                    if cur == "Reset form":
                        break
                if seen != EXPECTED_TAB_STOPS:
                    raise AssertionError(
                        f"Unexpected Tab stops (diff={seen ^ EXPECTED_TAB_STOPS}): {order}"
                    )
                if not reverse:
                    forward = order
                elif order != list(reversed(forward[:-1])) + ["Reset form"]:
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
        f"PASS ({scale}x): TextInput, Field, CheckBox (tri-state/Space/rollback) "
        "& Switch (click/Space/Enter/controlled-reject/Tab)"
    )
    return output


def main():
    return [run_scale(2), run_scale(1.25)]


if __name__ == "__main__":
    main()
