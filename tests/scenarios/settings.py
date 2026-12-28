"""Verify v0.1 Batch E end-to-end Workspace Settings sample (`examples/settings`)
across all 12 v0.1 controls + `KitHost`, Light/Dark themes, and 200% / 125% scales.

Proves strict separation of committed business state vs draft state (`取消不改业务值`),
theme-reload runtime state preservation while dirty/invalid, grandfathered disabled
Select rollback, controlled Switch gating, two-step nested Select/Dialog Escape
unwinding, and zero echo actions.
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
APP = TARGET / "debug/examples/settings"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))

INITIAL_SUMMARY = (
    "Committed#1: Acme Design | acme-design | eu-legacy | stable | "
    "alerts=sec | backups=on | 2fa=off | rollout=immediate"
)

UPDATED_SUMMARY = (
    "Committed#2: Nova Labs | nova-labs | eu-central | beta | "
    "alerts=all | backups=off | 2fa=on | rollout=maintenance"
)

EXPECTED_PAGE_TAB_STOPS = {
    "Copy workspace ID",
    "Toggle theme",
    "Workspace name",
    "Workspace handle",
    "Workspace ID",
    "Primary data region",
    "Release channel",
    "All notification scopes",
    "Security advisories",
    "Billing threshold",
    "Hardware key & SSO enrolled",
    "Automatic daily backups",
    "Enforce hardware 2FA",
    "Cancel",
    "Save changes",
}

EXPECTED_CONFIRM_DIALOG_STOPS = {
    "Rollout window",
    "Keep editing",
    "Apply changes",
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
    raise RuntimeError(f"Settings fixture failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_resting_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(860 * scale)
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

    # Verify all controls fit strictly inside the 860x700 window without clipping/overflow.
    for n in nodes:
        if "bounds" in n:
            x, y, w, h = n["bounds"]
            if w > 0 and h > 0 and (x < -0.5 or y < -0.5 or x + w > 860.5 or y + h > 700.5):
                raise AssertionError(f"{theme}@{scale}: node overflowed 860x700 window: {n}")

    # K-002 Icon: named status icon present, decorative header icon hidden.
    status_icon = by_suffix("status_icon")
    if status_icon["role"] != "image" or status_icon.get("name") != "Settings synced":
        raise AssertionError(f"{theme}@{scale}: unexpected status_icon: {status_icon}")
    if any(n["role"] == "image" and not n.get("name") for n in nodes):
        raise AssertionError(f"{theme}@{scale}: decorative KitIcon leaked into assistive tree")

    # K-003 Divider: horizontal + vertical separators present and >= 1px.
    separators = [n for n in nodes if n["role"] == "separator"]
    if len(separators) < 5:
        raise AssertionError(f"{theme}@{scale}: expected >= 5 separators, got {len(separators)}")

    # K-001 Label: single-line ellipsis footer keeps full accessible summary.
    summary = by_suffix("committed_summary")
    if summary.get("name") != INITIAL_SUMMARY:
        raise AssertionError(f"{theme}@{scale}: unexpected committed_summary: {summary}")

    # K-005 IconButton + K-011 Tooltip: accessible names preserved, not overwritten by tooltip text.
    for suffix, expected_name in (
        ("copy_id_btn", "Copy workspace ID"),
        ("theme_btn", "Toggle theme"),
    ):
        btn = by_suffix(suffix)
        if btn["role"] != "button" or btn.get("name") != expected_name:
            raise AssertionError(f"{theme}@{scale}: {suffix} a11y_name mismatch: {btn}")
        if has_ink(btn["bounds"]) < 24:
            raise AssertionError(f"{theme}@{scale}: {suffix} rendered blank")

    # K-009 Field & K-006 TextInput (read-only).
    for suffix in ("name_field.input", "slug_field.input"):
        inp = by_suffix(suffix)
        if inp["role"] != "text_field" or not has_state(inp, "required"):
            raise AssertionError(f"{theme}@{scale}: {suffix} missing text_field/required: {inp}")
        if abs(inp["bounds"][3] - 32.0) > 0.1 or has_ink(inp["bounds"]) < 25:
            raise AssertionError(f"{theme}@{scale}: {suffix} bad geometry/ink: {inp}")

    ro = by_suffix("workspace_id_input")
    if has_state(ro, "editable") or abs(ro["bounds"][3] - 28.0) > 0.1:
        raise AssertionError(f"{theme}@{scale}: workspace_id_input must be 28px read-only: {ro}")

    # K-010 Select (32px default on grandfathered disabled ID + 28px Sm).
    region = by_suffix("region_select")
    channel = by_suffix("channel_select")
    if region["role"] != "combo_box" or region.get("value") != "EU Legacy (Deprecated)":
        raise AssertionError(f"{theme}@{scale}: unexpected region_select: {region}")
    if channel["role"] != "combo_box" or channel.get("value") != "Stable":
        raise AssertionError(f"{theme}@{scale}: unexpected channel_select: {channel}")

    # K-007 CheckBox (tri-state) & K-008 Switch (`label_before: true` + `controlled: true`).
    if by_suffix("all_alerts_cb").get("toggle") != "mixed":
        raise AssertionError(f"{theme}@{scale}: all_alerts_cb expected mixed")
    if by_suffix("backups_sw")["role"] != "switch" or by_suffix("backups_sw").get("toggle") != "on":
        raise AssertionError(f"{theme}@{scale}: backups_sw expected switch/on")
    if by_suffix("two_fa_sw")["role"] != "switch" or by_suffix("two_fa_sw").get("toggle") != "off":
        raise AssertionError(f"{theme}@{scale}: two_fa_sw expected switch/off")

    # Closed dialogs & idle KitHost must not leak.
    if any(n.get("role") in ("dialog", "list_box", "option") for n in nodes):
        raise AssertionError(f"{theme}@{scale}: idle overlays leaked into semantic tree")


def run_at_scale(scale_label, scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix=f"settings-{scale_label}-", dir=artifacts))
    print(f"Artifacts: {output}", flush=True)
    geometry = f"860x700@{scale_label}"
    log = output / "settings.log"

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
                raise RuntimeError(f"Settings fixture did not settle: {st}")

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

            def dialogs():
                return [n for n in nodes() if n["role"] == "dialog"]

            def listboxes():
                return [n for n in nodes() if n["role"] == "list_box"]

            def tooltips():
                return [n for n in nodes() if n["role"] == "tooltip" and bool(n.get("name"))]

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

            def press(code, *, shift=False, primary=False):
                extra = []
                if shift:
                    extra.append("shift=1")
                if primary:
                    extra.append("cmd=1" if sys.platform == "darwin" else "ctrl=1")
                remote("key", "k=press", f"c={code}", *extra, "wait=1")
                remote("step", "frames=10", "wait_loads=1")
                settle()

            def replace_field_text(field_input_suffix, new_text):
                click_node(by_suffix(field_input_suffix))
                press("KeyA", primary=True)
                press("Backspace")
                if new_text:
                    remote("text", f"t={new_text}", "wait=1")
                    remote("step", "frames=8", "wait_loads=1")
                    settle()

            def focused_name():
                focused = [n for n in nodes() if has_state(n, "focused")]
                if len(focused) > 1 or any(has_state(n, "disabled") for n in focused):
                    raise AssertionError(f"Invalid focused node(s): {focused}")
                return focused[0].get("name") if focused else None

            def assert_committed_equals(expected, context):
                actual = by_suffix("committed_summary").get("name")
                if actual != expected:
                    raise AssertionError(
                        f"[{scale_label}] {context}: committed state mutated! expected={expected!r}, got={actual!r}"
                    )
                echoes = by_suffix("echo_label").get("name")
                if echoes != "Echoes: 0":
                    raise AssertionError(f"[{scale_label}] {context}: unexpected echo actions: {echoes}")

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
                    raise RuntimeError("Settings fixture did not publish its UI tree")
                time.sleep(0.1)

            settle()

            # 1. Resting Light & Dark verification + full page forward/reverse Tab ring.
            for theme in ("light", "dark"):
                shot = output / f"{theme}.png"
                remote("grab", f"out={shot}")
                snap = nodes()
                (output / f"{theme}.json").write_text(
                    json.dumps(snap, ensure_ascii=False, indent=2)
                )
                check_resting_pixels_and_semantics(shot, snap, scale, theme)
                click_button("Toggle theme")

            # Pointer click on a tooltip-wrapped IconButton must NOT leave a stuck focus tooltip.
            move_to(430.0, 350.0)
            if tooltips():
                raise AssertionError(f"Unexpected stuck tooltip after theme toggle click: {tooltips()}")

            # Verify forward & reverse Tab ring skips disabled `locked_policy_btn`.
            visited_fwd = set()
            for _ in range(len(EXPECTED_PAGE_TAB_STOPS) + 2):
                press("Tab")
                if name := focused_name():
                    visited_fwd.add(name)
            if visited_fwd != EXPECTED_PAGE_TAB_STOPS:
                raise AssertionError(
                    f"Page Tab stops mismatch: got {visited_fwd}, expected {EXPECTED_PAGE_TAB_STOPS}"
                )
            visited_rev = set()
            for _ in range(len(EXPECTED_PAGE_TAB_STOPS) + 2):
                press("Tab", shift=True)
                if name := focused_name():
                    visited_rev.add(name)
            if visited_rev != EXPECTED_PAGE_TAB_STOPS:
                raise AssertionError(
                    f"Reverse page Tab stops mismatch: got {visited_rev}, expected {EXPECTED_PAGE_TAB_STOPS}"
                )

            # 2. Controlled 2FA switch rejection before SSO enrollment + read-only input immunity.
            click_node(by_suffix("two_fa_sw"))
            if by_suffix("two_fa_sw").get("toggle") != "off":
                raise AssertionError("Controlled 2FA switch must reject turning on without SSO")
            click_node(by_suffix("workspace_id_input"))
            remote("text", "t=mutated", "wait=1")
            settle()
            if by_suffix("workspace_id_input").get("value") != "ws_01J9MAKEPADKIT":
                raise AssertionError("Read-only workspace_id_input must not accept edits")
            assert_committed_equals(INITIAL_SUMMARY, "after controlled rejection & read-only check")

            # 3. Validation error blocks Save AND survives theme reload (`cx.request_style_reload`).
            replace_field_text("slug_field.input", "A ")
            slug_inp = by_suffix("slug_field.input")
            if slug_inp.get("value") != "a-" or not has_state(slug_inp, "invalid"):
                raise AssertionError(f"Expected normalized invalid slug 'a-', got {slug_inp}")
            if by_suffix("dirty_badge").get("name") != "State: Validation error":
                raise AssertionError("Expected Validation error badge")

            # Toggle Light -> Dark -> Light while dirty & invalid: runtime state must survive!
            click_button("Toggle theme")
            click_button("Toggle theme")
            move_to(430.0, 350.0)
            slug_after_reload = by_suffix("slug_field.input")
            if slug_after_reload.get("value") != "a-" or not has_state(slug_after_reload, "invalid"):
                raise AssertionError(
                    f"Theme reload lost field text or invalid state: {slug_after_reload}"
                )

            click_button("Save changes")
            if dialogs():
                raise AssertionError("Invalid draft must block confirm_save_dialog from opening")
            if focused_name() != "Workspace handle":
                raise AssertionError(
                    f"Failed save must focus first invalid field, got {focused_name()!r}"
                )
            assert_committed_equals(INITIAL_SUMMARY, "after blocked invalid save")

            # 4. Mutate all form controls (including moving away from grandfathered `eu-legacy`),
            #    test Discard dialog Escape / Keep editing / Confirm rollback!
            replace_field_text("name_field.input", "Orbit Studio")
            replace_field_text("slug_field.input", "Orbit Studio")
            if by_suffix("slug_field.input").get("value") != "orbit-studio":
                raise AssertionError("Slug normalization failed for 'Orbit Studio'")

            # Region select: move from grandfathered disabled `eu-legacy` -> `us-east`,
            # then verify clicking disabled `EU Legacy (Deprecated)` cannot re-select it by hand.
            click_node(by_suffix("region_select"))
            click_node(option_node("US East (Virginia)"))
            if by_suffix("region_select").get("value") != "US East (Virginia)":
                raise AssertionError("Failed to select US East (Virginia)")
            click_node(by_suffix("region_select"))
            click_node(option_node("EU Legacy (Deprecated)"))
            if not listboxes() or by_suffix("region_select").get("value") != "US East (Virginia)":
                raise AssertionError("Disabled grandfathered option must not commit on user click")
            press("Escape")

            # Channel select: verify disabled `Nightly FIPS (Unsupported)` rejected, pick `Beta`.
            click_node(by_suffix("channel_select"))
            click_node(option_node("Nightly FIPS (Unsupported)"))
            if not listboxes():
                raise AssertionError("Disabled Nightly FIPS option click must leave menu open")
            click_node(option_node("Beta"))
            if by_suffix("channel_select").get("value") != "Beta":
                raise AssertionError("Failed to select Beta channel")

            # Tri-state checkbox (`Mixed -> On`), backups switch (`On -> Off`), SSO + controlled 2FA (`On`).
            click_node(by_suffix("all_alerts_cb"))
            if (
                by_suffix("all_alerts_cb").get("toggle") != "on"
                or by_suffix("alert_billing_cb").get("toggle") != "on"
            ):
                raise AssertionError("Tri-state Mixed -> On failed to check child scopes")
            click_node(by_suffix("backups_sw"))
            click_node(by_suffix("sso_cb"))
            click_node(by_suffix("two_fa_sw"))
            if by_suffix("two_fa_sw").get("toggle") != "on":
                raise AssertionError("Controlled 2FA switch should turn on once SSO is enrolled")
            if by_suffix("dirty_badge").get("name") != "State: Unsaved changes":
                raise AssertionError("Expected Unsaved changes badge")
            assert_committed_equals(INITIAL_SUMMARY, "while full draft edits are staged")

            # Cancel -> Discard dialog -> Escape keeps draft AND keeps committed untouched!
            click_button("Cancel")
            if len(dialogs()) != 1:
                raise AssertionError("Expected discard_dialog to open")
            press("Escape")
            if dialogs() or focused_name() != "Cancel":
                raise AssertionError("Escape on discard_dialog must close and restore Cancel focus")
            if by_suffix("dirty_badge").get("name") != "State: Unsaved changes":
                raise AssertionError("Escape on discard_dialog must preserve draft edits")
            assert_committed_equals(INITIAL_SUMMARY, "after Escape on discard_dialog")

            # Cancel -> Keep editing keeps draft AND keeps committed untouched!
            click_button("Cancel")
            click_button("Keep editing")
            if dialogs() or by_suffix("dirty_badge").get("name") != "State: Unsaved changes":
                raise AssertionError("Keep editing on discard_dialog must preserve draft edits")
            assert_committed_equals(INITIAL_SUMMARY, "after Keep editing on discard_dialog")

            # Cancel -> Discard changes rolls back ALL controls (including grandfathered `eu-legacy`)!
            click_button("Cancel")
            remote("grab", f"out={output / 'discard-dialog.png'}")
            click_button("Discard changes")
            if dialogs():
                raise AssertionError("discard_dialog must close on Discard changes")
            if by_suffix("name_field.input").get("value") != "Acme Design":
                raise AssertionError("Name did not roll back to Acme Design")
            if by_suffix("slug_field.input").get("value") != "acme-design":
                raise AssertionError("Slug did not roll back to acme-design")
            if by_suffix("region_select").get("value") != "EU Legacy (Deprecated)":
                raise AssertionError(
                    f"Grandfathered disabled region failed to roll back: {by_suffix('region_select')}"
                )
            if by_suffix("channel_select").get("value") != "Stable":
                raise AssertionError("Channel did not roll back to Stable")
            if by_suffix("all_alerts_cb").get("toggle") != "mixed":
                raise AssertionError("all_alerts_cb did not roll back to mixed")
            if by_suffix("backups_sw").get("toggle") != "on":
                raise AssertionError("backups_sw did not roll back to on")
            if by_suffix("sso_cb").get("toggle") != "off" or by_suffix("two_fa_sw").get("toggle") != "off":
                raise AssertionError("SSO / 2FA did not roll back to off")
            if by_suffix("dirty_badge").get("name") != "State: Saved":
                raise AssertionError("Expected Saved badge after Discard changes")
            assert_committed_equals(INITIAL_SUMMARY, "after full Discard changes rollback")

            # 5. Stage final valid draft, verify every cancel path on `confirm_save_dialog`
            #    leaves committed values untouched (`取消不改业务值`), then confirm save!
            replace_field_text("name_field.input", "Nova Labs")
            replace_field_text("slug_field.input", "Nova Labs")
            click_node(by_suffix("region_select"))
            click_node(option_node("EU Central (Frankfurt)"))
            click_node(by_suffix("channel_select"))
            click_node(option_node("Beta"))
            click_node(by_suffix("all_alerts_cb"))
            click_node(by_suffix("backups_sw"))
            click_node(by_suffix("sso_cb"))
            click_node(by_suffix("two_fa_sw"))
            assert_committed_equals(INITIAL_SUMMARY, "before opening confirm_save_dialog")

            # Open `confirm_save_dialog` -> check modal Tab trap, nested Select Escape #1, Dialog Escape #2.
            click_button("Save changes")
            if len(dialogs()) != 1:
                raise AssertionError("Expected confirm_save_dialog to open")
            remote("grab", f"out={output / 'confirm-dialog.png'}")

            modal_stops = set()
            if cur := focused_name():
                modal_stops.add(cur)
            for _ in range(len(EXPECTED_CONFIRM_DIALOG_STOPS) + 2):
                press("Tab")
                if cur := focused_name():
                    modal_stops.add(cur)
            if modal_stops != EXPECTED_CONFIRM_DIALOG_STOPS:
                raise AssertionError(
                    f"Modal Tab trap mismatch: got {modal_stops}, expected {EXPECTED_CONFIRM_DIALOG_STOPS}"
                )

            # Open nested `Rollout window` Select inside modal, pick nothing, press Escape twice:
            click_node(by_suffix("dlg_rollout_select"))
            if not listboxes():
                raise AssertionError("Expected nested Rollout window Select popup to open")
            press("Escape")
            if listboxes() or len(dialogs()) != 1 or focused_name() != "Rollout window":
                raise AssertionError("First Escape must close nested Select menu only")
            press("Escape")
            if dialogs() or focused_name() != "Save changes":
                raise AssertionError("Second Escape must close confirm_save_dialog and restore Save focus")
            assert_committed_equals(INITIAL_SUMMARY, "after two-step Escape from confirm_save_dialog")

            # Re-open -> change nested rollout select to Next maintenance window -> click `Keep editing`:
            # cancelling AFTER mutating dialog-local select must still leave committed untouched!
            click_button("Save changes")
            click_node(by_suffix("dlg_rollout_select"))
            click_node(option_node("Next maintenance window"))
            click_button("Keep editing")
            if dialogs():
                raise AssertionError("Keep editing must close confirm_save_dialog")
            assert_committed_equals(INITIAL_SUMMARY, "after Keep editing on confirm_save_dialog")

            # Re-open -> click `Close dialog` (×) button: committed still untouched!
            click_button("Save changes")
            click_button("Close dialog")
            if dialogs():
                raise AssertionError("Close dialog (×) must close confirm_save_dialog")
            assert_committed_equals(INITIAL_SUMMARY, "after Close dialog (×) on confirm_save_dialog")

            # Re-open -> backdrop click at (24, 24): committed still untouched!
            click_button("Save changes")
            click_xy(24.0, 24.0)
            if dialogs():
                raise AssertionError("Backdrop click must dismiss confirm_save_dialog")
            assert_committed_equals(INITIAL_SUMMARY, "after backdrop dismissal on confirm_save_dialog")

            # Finally: re-open -> choose `Next maintenance window` -> click `Apply changes`!
            click_button("Save changes")
            click_node(by_suffix("dlg_rollout_select"))
            click_node(option_node("Next maintenance window"))
            click_button("Apply changes")
            if dialogs():
                raise AssertionError("Apply changes must close confirm_save_dialog")
            if by_suffix("dirty_badge").get("name") != "State: Saved":
                raise AssertionError("Expected Saved badge after Apply changes")
            if by_suffix("status_icon").get("name") != "Settings synced":
                raise AssertionError("Expected status_icon 'Settings synced' after Apply changes")
            assert_committed_equals(UPDATED_SUMMARY, "after confirmed Apply changes")
            remote("grab", f"out={output / 'saved.png'}")

        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
            if socket:
                try:
                    os.unlink(socket)
                except FileNotFoundError:
                    pass
    return output


def main():
    out_2x = run_at_scale("2", 2.0)
    run_at_scale("1.25", 1.25)
    return out_2x


if __name__ == "__main__":
    main()
